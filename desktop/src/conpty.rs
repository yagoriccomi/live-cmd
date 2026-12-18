//! ConPTY real (C3 §5, D3c): pseudoconsole sem janela; leitura sempre ativa em thread própria.
use crate::session::Pty;
use std::io::{self, Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::ffi::OsStrExt;
use std::sync::{mpsc, Arc, Mutex};
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Console::{SetConsoleCtrlHandler, ClosePseudoConsole, CreatePseudoConsole, ResizePseudoConsole, COORD, HPCON};
use windows::Win32::System::Pipes::CreatePipe;
use windows::Win32::System::Threading::*;

/// Sem janela visível (answers 017 item 1): o filho anexa ao pseudoconsole, que é headless.
/// CREATE_NO_WINDOW quebra o vínculo (saída vazia) e CREATE_NEW_CONSOLE abriria janela; ambos ficam fora.
pub const FLAGS: PROCESS_CREATION_FLAGS = EXTENDED_STARTUPINFO_PRESENT;

pub enum Ev { Output(Vec<u8>), Exit(i32) }

pub struct ConPty { input: mpsc::Sender<Vec<u8>>, hpc: Arc<Mutex<Option<isize>>>, process: Arc<OwnedHandle> }

fn io(e: windows::core::Error) -> io::Error { io::Error::other(e) }
fn owned(h: HANDLE) -> OwnedHandle { unsafe { OwnedHandle::from_raw_handle(h.0) } }
fn raw(h: &OwnedHandle) -> HANDLE { HANDLE(h.as_raw_handle()) }

/// Processo atual elevado (UAC)?
pub fn elevated() -> bool {
    use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
    unsafe {
        let mut t = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t).is_err() { return false; }
        let t = owned(t);
        let mut e = TOKEN_ELEVATION::default();
        let mut n = 0;
        GetTokenInformation(raw(&t), TokenElevation, Some((&mut e as *mut TOKEN_ELEVATION).cast()), size_of::<TOKEN_ELEVATION>() as u32, &mut n).is_ok() && e.TokenIsElevated != 0
    }
}

/// Elevado: token "usuário comum" do Safer (sem Administradores ativo, integridade média). Não elevado: `None`.
fn normal_token() -> Option<OwnedHandle> {
    use windows::Win32::Security::AppLocker::*;
    if !elevated() { return None; }
    unsafe {
        let mut lvl = windows::Win32::Security::SAFER_LEVEL_HANDLE::default();
        SaferCreateLevel(SAFER_SCOPEID_USER, SAFER_LEVELID_NORMALUSER, SAFER_LEVEL_OPEN, &mut lvl, None).ok()?;
        let mut t = HANDLE::default();
        let r = SaferComputeTokenFromLevel(lvl, None, &mut t, SAFER_COMPUTE_TOKEN_FROM_LEVEL_FLAGS(0), None);
        let _ = SaferCloseLevel(lvl);
        r.ok()?;
        let t = owned(t);
        // Safer mantém integridade alta; sem baixar para média o filho ainda conta como elevado para o UIPI.
        let mut sid = windows::Win32::Security::PSID::default();
        windows::Win32::Security::Authorization::ConvertStringSidToSidW(windows::core::w!("S-1-16-8192"), &mut sid).ok()?;
        let tml = windows::Win32::Security::TOKEN_MANDATORY_LABEL { Label: windows::Win32::Security::SID_AND_ATTRIBUTES { Sid: sid, Attributes: 0x20 } };
        let r = windows::Win32::Security::SetTokenInformation(raw(&t), windows::Win32::Security::TokenIntegrityLevel, &tml as *const _ as *const core::ffi::c_void, (size_of_val(&tml) + windows::Win32::Security::GetLengthSid(sid) as usize) as u32);
        let _ = windows::Win32::Foundation::LocalFree(Some(windows::Win32::Foundation::HLOCAL(sid.0)));
        r.ok()?;
        Some(t)
    }
}

impl ConPty {
    /// `on` roda na thread de leitura: toda a saída, na ordem, e por fim `Exit` (após o EOF).
    pub fn spawn(cmd: &str, cwd: Option<&std::path::Path>, cols: u16, rows: u16, on: impl FnMut(Ev) + Send + 'static) -> io::Result<Self> {
        Self::spawn_as(cmd, cwd, cols, rows, false, on)
    }
    /// Ticket 071: só o ajudante elevado (`--admin-pty`) usa. Mantém a elevação do processo atual no filho.
    pub fn spawn_elevado(cmd: &str, cwd: Option<&std::path::Path>, cols: u16, rows: u16, on: impl FnMut(Ev) + Send + 'static) -> io::Result<Self> {
        Self::spawn_as(cmd, cwd, cols, rows, true, on)
    }
    fn spawn_as(cmd: &str, cwd: Option<&std::path::Path>, cols: u16, rows: u16, elevado: bool, mut on: impl FnMut(Ev) + Send + 'static) -> io::Result<Self> {
        unsafe {
            // Se o host herdou "Ctrl+C ignorado" (ex.: criado com CREATE_NEW_PROCESS_GROUP), o filho herdaria e o 0x03 não interromperia nada.
            let _ = SetConsoleCtrlHandler(None, false);
            let (mut in_r, mut in_w, mut out_r, mut out_w) = (HANDLE::default(), HANDLE::default(), HANDLE::default(), HANDLE::default());
            CreatePipe(&mut in_r, &mut in_w, None, 0).map_err(io)?;
            let (in_r, in_w) = (owned(in_r), owned(in_w));
            CreatePipe(&mut out_r, &mut out_w, None, 0).map_err(io)?;
            let (out_r, out_w) = (owned(out_r), owned(out_w));
            let hpc = CreatePseudoConsole(COORD { X: cols as i16, Y: rows as i16 }, raw(&in_r), raw(&out_w), 0).map_err(io)?;
            drop((in_r, out_w));
            let mut size = 0;
            let _ = InitializeProcThreadAttributeList(None, 1, None, &mut size);
            let mut buf = vec![0u8; size];
            let list = LPPROC_THREAD_ATTRIBUTE_LIST(buf.as_mut_ptr().cast());
            let mut si = STARTUPINFOEXW::default();
            si.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
            // Handles nulos: sem isso o filho herdaria o stdio redirecionado do host em vez do pseudoconsole.
            si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            si.lpAttributeList = list;
            let mut cmd: Vec<u16> = cmd.encode_utf16().chain([0]).collect();
            let dir: Option<Vec<u16>> = cwd.map(|d| d.as_os_str().encode_wide().chain([0]).collect());
            let mut pi = PROCESS_INFORMATION::default();
            let r = InitializeProcThreadAttributeList(Some(list), 1, None, &mut size)
                .and_then(|_| UpdateProcThreadAttribute(list, 0, PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize, Some(hpc.0 as *const _), size_of::<HPCON>(), None, None))
                .and_then(|_| {
                    let (cmd, dir) = (Some(PWSTR(cmd.as_mut_ptr())), dir.as_ref().map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr())));
                    // Ticket 071: app elevado não passa a elevação ao terminal comum (token de usuário comum, Safer).
                    match if elevado { None } else { normal_token() } {
                        Some(t) => CreateProcessAsUserW(Some(raw(&t)), PCWSTR::null(), cmd, None, None, false, FLAGS, None, dir, &si.StartupInfo, &mut pi),
                        None => CreateProcessW(PCWSTR::null(), cmd, None, None, false, FLAGS, None, dir, &si.StartupInfo, &mut pi),
                    }
                });
            DeleteProcThreadAttributeList(list);
            if let Err(e) = r { ClosePseudoConsole(hpc); return Err(io(e)); }
            let _ = CloseHandle(pi.hThread);
            let process = Arc::new(owned(pi.hProcess));
            let hpc = Arc::new(Mutex::new(Some(hpc.0)));
            let (tx, rx) = mpsc::channel::<Vec<u8>>();
            // Escrita em thread própria: nunca bloqueia quem chama (o pipe pode encher).
            let mut w = std::fs::File::from(in_w);
            std::thread::spawn(move || { for d in rx { if w.write_all(&d).is_err() { break; } } });
            let (p, h) = (process.clone(), hpc.clone());
            // Fim do processo: fecha o pseudoconsole para a leitura chegar ao EOF.
            std::thread::spawn(move || {
                WaitForSingleObject(raw(&p), INFINITE);
                // Solta o lock antes: ClosePseudoConsole pode esperar a leitura drenar.
                let x = h.lock().unwrap().take();
                if let Some(x) = x { ClosePseudoConsole(HPCON(x)); }
            });
            let p = process.clone();
            let mut r = std::fs::File::from(out_r);
            std::thread::spawn(move || {
                let mut b = vec![0u8; 16384];
                while let Ok(n @ 1..) = r.read(&mut b) { on(Ev::Output(b[..n].to_vec())); }
                WaitForSingleObject(raw(&p), INFINITE);
                let mut code = 0u32;
                let _ = GetExitCodeProcess(raw(&p), &mut code);
                on(Ev::Exit(code as i32));
            });
            Ok(ConPty { input: tx, hpc, process })
        }
    }
    fn running(&self) -> bool { unsafe { WaitForSingleObject(raw(&self.process), 0) != WAIT_OBJECT_0 } }
}

/// Teclas nomeadas viram win32-input-mode (o ConPTY sempre liga `?9001h`): quem lê eventos (PSReadLine, cmd)
/// recebe VK de verdade e quem lê VT (ssh.exe, node) recebe a sequência que o ConPTY regenera a partir do VK.
/// Em VT puro o ConPTY separa o ESC do resto e o programa vê `[3~` solto.
fn win32_key(d: &[u8]) -> Option<Vec<u8>> {
    // ESC sozinho: o ConPTY espera o resto de uma sequência e o programa nunca vê a tecla.
    if d == b"\x1b" { return Some(b"\x1b[27;1;27;1;0;1_\x1b[27;1;27;0;0;1_".to_vec()); }
    let (body, fin) = match d { [0x1b, b'[' | b'O', b @ .., f] if f.is_ascii_alphabetic() || *f == b'~' => (b, *f), _ => return None };
    let mut p = std::str::from_utf8(body).ok()?.split(';').map(|x| if x.is_empty() { Some(1) } else { x.parse::<u32>().ok() });
    let (n, m) = (p.next().flatten()?, p.next().unwrap_or(Some(1))?);
    if p.next().is_some() || !(1..=8).contains(&m) { return None; }
    // (VK, scancode, ENHANCED_KEY)
    let (vk, sc, enh) = match (fin, n) {
        (b'A', 1) => (38, 72, true), (b'B', 1) => (40, 80, true), (b'C', 1) => (39, 77, true), (b'D', 1) => (37, 75, true),
        (b'H', 1) | (b'~', 1 | 7) => (36, 71, true), (b'F', 1) | (b'~', 4 | 8) => (35, 79, true),
        (b'~', 2) => (45, 82, true), (b'~', 3) => (46, 83, true), (b'~', 5) => (33, 73, true), (b'~', 6) => (34, 81, true),
        (b'P', 1) => (112, 59, false), (b'Q', 1) => (113, 60, false), (b'R', 1) => (114, 61, false), (b'S', 1) => (115, 62, false),
        (b'~', 15) => (116, 63, false), (b'~', 17) => (117, 64, false), (b'~', 18) => (118, 65, false), (b'~', 19) => (119, 66, false),
        (b'~', 20) => (120, 67, false), (b'~', 21) => (121, 68, false), (b'~', 23) => (122, 87, false), (b'~', 24) => (123, 88, false),
        // ponytail: colagem `ESC[200~` e sequências desconhecidas passam cruas; o ConPTY entrega VT e eventos certos.
        _ => return None,
    };
    // Modificador xterm (m-1: 1 Shift, 2 Alt, 4 Ctrl) para ControlKeyState: SHIFT 0x10, LEFT_ALT 0x2, LEFT_CTRL 0x8.
    let b = m - 1;
    let cs = (if enh { 256 } else { 0 }) | (b & 1) * 0x10 | (b & 2) | (b & 4) * 2;
    Some(format!("\x1b[{vk};{sc};0;1;{cs};1_\x1b[{vk};{sc};0;0;{cs};1_").into_bytes())
}
#[test]
fn win32_key_teclas_nomeadas() {
    let k = |s: &[u8]| String::from_utf8(win32_key(s).unwrap()).unwrap();
    assert_eq!(k(b"\x1b"), "\x1b[27;1;27;1;0;1_\x1b[27;1;27;0;0;1_");
    assert_eq!(k(b"\x1b[A"), "\x1b[38;72;0;1;256;1_\x1b[38;72;0;0;256;1_");
    assert_eq!(k(b"\x1bOH"), k(b"\x1b[H"));
    assert_eq!(k(b"\x1b[3~"), "\x1b[46;83;0;1;256;1_\x1b[46;83;0;0;256;1_");
    assert_eq!(k(b"\x1bOP"), "\x1b[112;59;0;1;0;1_\x1b[112;59;0;0;0;1_");
    assert_eq!(k(b"\x1b[24~"), "\x1b[123;88;0;1;0;1_\x1b[123;88;0;0;0;1_");
    assert_eq!(k(b"\x1b[1;5D"), "\x1b[37;75;0;1;264;1_\x1b[37;75;0;0;264;1_");
    assert_eq!(k(b"\x1b[3;2~"), "\x1b[46;83;0;1;272;1_\x1b[46;83;0;0;272;1_");
    // Texto e colagem passam crus: virar evento por caractere fazia o ESC apagar a linha no PSReadLine.
    for s in [&b"a"[..], "x\u{e7}".as_bytes(), b"\x1b[200~a\r\x1b[201~", b"\x1b[99~", b"\x1b[1;9A", b"\x1b[5A"] { assert!(win32_key(s).is_none(), "{s:?}"); }
}

impl Pty for ConPty {
    fn write(&mut self, data: &[u8]) -> io::Result<()> { self.input.send(win32_key(data).unwrap_or_else(|| data.to_vec())).map_err(|_| io::ErrorKind::BrokenPipe.into()) }
    fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()> {
        match *self.hpc.lock().unwrap() {
            Some(x) => unsafe { ResizePseudoConsole(HPCON(x), COORD { X: cols as i16, Y: rows as i16 }).map_err(io) },
            None => Ok(()),
        }
    }
    fn kill(&mut self) -> io::Result<()> { if self.running() { unsafe { TerminateProcess(raw(&self.process), 1).map_err(io)?; } } Ok(()) }
}

impl Drop for ConPty { fn drop(&mut self) { let _ = self.kill(); } }

#[cfg(test)]
mod tests {
    use super::*;
    /// Ticket 071: app elevado abre terminal comum sem elevação. Só prova quando o teste roda elevado:
    /// abrir um terminal "Como administrador" e rodar `cd desktop && cargo test --lib -- --ignored comum_de_app_elevado`.
    #[test]
    #[ignore]
    fn comum_de_app_elevado_nao_e_admin() {
        let _heavy = crate::tests::HEAVY.blocking_lock();
        assert!(super::elevated(), "rode este teste num terminal elevado");
        let net = |elevado: bool| {
            let (tx, rx) = std::sync::mpsc::channel();
            let on = move |e| if let Ev::Exit(c) = e { let _ = tx.send(c); };
            let _p = if elevado { ConPty::spawn_elevado("net session", None, 80, 25, on) } else { ConPty::spawn("net session", None, 80, 25, on) }.unwrap();
            rx.recv_timeout(std::time::Duration::from_secs(20)).unwrap()
        };
        assert_ne!(net(false), 0, "net session passou: terminal comum herdou a elevação");
        assert_eq!(net(true), 0, "terminal de administrador sem elevação");
    }
    use std::time::{Duration, Instant};

    /// Tira sequências OSC completas (`ESC ]` … `BEL` ou `ESC \`). O ConPTY injeta o título da janela
    /// (o caminho do executável) no meio da saída; em caminho longo ele cai antes do `\r\n` esperado.
    /// OSC ainda sem terminador fica, para completar no próximo pedaço.
    fn strip_osc(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        let mut rest = s;
        while let Some(i) = rest.find("\x1b]") {
            out.push_str(&rest[..i]);
            let body = &rest[i + 2..];
            match body.find(['\x07', '\x1b']) {
                Some(j) if body.as_bytes()[j] == 0x07 => rest = &body[j + 1..],
                Some(j) if body[j..].starts_with("\x1b\\") => rest = &body[j + 2..],
                Some(j) => { out.push_str(&rest[i..i + 2 + j]); rest = &body[j..]; }
                None => { out.push_str(&rest[i..]); rest = ""; }
            }
        }
        out.push_str(rest);
        out
    }

    /// Lê até `needle` (ignorando OSC) e devolve o texto consumido; `Err(code)` se o processo saiu antes.
    fn wait(rx: &mpsc::Receiver<Ev>, acc: &mut String, needle: &str) -> Result<String, i32> {
        let end = Instant::now() + Duration::from_secs(15);
        loop {
            *acc = strip_osc(acc);
            if acc.contains(needle) { break; }
            match rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
                Ok(Ev::Output(d)) => acc.push_str(&String::from_utf8_lossy(&d)),
                Ok(Ev::Exit(c)) => return Err(c),
                Err(_) => panic!("sem {needle:?} na saída: {acc:?}"),
            }
        }
        Ok(acc.drain(..acc.find(needle).unwrap() + needle.len()).collect())
    }

    #[test]
    fn strip_osc_tira_titulo_e_mantem_o_resto() {
        assert_eq!(strip_osc("live-cmd-ok\x1b]0;C:\\caminho\\longo\\cmd.exe\x07\r\n"), "live-cmd-ok\r\n");
        assert_eq!(strip_osc("a\x1b]0;t\x1b\\b"), "ab");
        assert_eq!(strip_osc("a\x1b]0;incomple"), "a\x1b]0;incomple", "sem terminador: espera o resto");
        assert_eq!(strip_osc("a\x1b]0;x\x1b[1mb"), "a\x1b]0;x\x1b[1mb", "ESC que não fecha a OSC não some");
        assert_eq!(strip_osc("\x1b[2Jx"), "\x1b[2Jx", "CSI fica");
    }

    #[test]
    fn hidden_conpty_io_resize_ctrl_c_exit() {
        assert_ne!(FLAGS.0 & EXTENDED_STARTUPINFO_PRESENT.0, 0);
        assert_eq!(FLAGS.0 & (CREATE_NEW_CONSOLE.0 | DETACHED_PROCESS.0 | CREATE_NO_WINDOW.0), 0, "janela própria ou desvinculado do pseudoconsole");
        let (tx, rx) = mpsc::channel();
        let mut p = ConPty::spawn("cmd.exe", None, 80, 25, move |e| { let _ = tx.send(e); }).unwrap();
        let mut acc = String::new();
        p.write(b"echo live-cmd-ok\r").unwrap();
        wait(&rx, &mut acc, "live-cmd-ok\r\n").unwrap();
        p.resize(100, 30).unwrap();
        p.write(b"mode con & echo mode-done\r").unwrap();
        // 1º: eco da linha digitada; 2º: depois da saída do `mode`.
        wait(&rx, &mut acc, "mode-done").unwrap();
        let m = wait(&rx, &mut acc, "mode-done").unwrap();
        assert!(m.contains("100") && m.contains("30"), "{m:?}");
        p.write(b"ping -t 127.0.0.1\r").unwrap();
        wait(&rx, &mut acc, "TTL=").unwrap();
        p.write(b"\x03").unwrap();
        // Só aparece se o cmd voltou a ler a linha, ou seja, o ping foi interrompido.
        p.write(b"echo after-ctrl-c\r").unwrap();
        wait(&rx, &mut acc, "after-ctrl-c\r\n").unwrap();
        p.write(b"exit 7\r").unwrap();
        assert_eq!(wait(&rx, &mut acc, "\u{0}never"), Err(7));
    }

    /// Ticket 048: rajada de resizes (arrastar o divisor); o console do filho (o ssh.exe lê dele) fica com o último.
    #[test]
    fn rajada_de_resizes_termina_no_ultimo_tamanho() {
        let (tx, rx) = mpsc::channel();
        let mut p = ConPty::spawn("cmd.exe", None, 80, 25, move |e| { let _ = tx.send(e); }).unwrap();
        let mut acc = String::new();
        p.write(b"echo pronto\r").unwrap();
        wait(&rx, &mut acc, "pronto\r\n").unwrap();
        for i in 0..40u16 { p.resize(60 + i * 3, 15 + i % 20).unwrap(); }
        p.resize(133, 41).unwrap();
        p.write(b"mode con & echo mode-done\r").unwrap();
        wait(&rx, &mut acc, "mode-done").unwrap();
        let m = wait(&rx, &mut acc, "mode-done").unwrap();
        assert!(m.contains("133") && m.contains("41"), "{m:?}");
        p.write(b"exit 0\r").unwrap();
    }

    #[test]
    fn cwd_inicial() {
        let (tx, rx) = mpsc::channel();
        let dir = std::env::temp_dir().canonicalize().unwrap();
        let _p = ConPty::spawn("cmd.exe /c cd", Some(&dir), 80, 25, move |e| { let _ = tx.send(e); }).unwrap();
        let mut acc = String::new();
        assert!(wait(&rx, &mut acc, "\u{0}never").is_err());
        let want = dir.to_string_lossy().trim_start_matches(r"\\?\").to_lowercase();
        assert!(acc.to_lowercase().contains(&want), "{acc:?}");
    }
}

