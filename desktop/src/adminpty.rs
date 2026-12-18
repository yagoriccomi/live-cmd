//! Terminal de administrador (ticket 071): o daemon roda em integridade média; o shell elevado roda num
//! ajudante (`live-cmd-termd --admin-pty <nome> <pid_do_daemon>`) aberto pelo aviso do UAC (`runas`).
//!
//! Dois named pipes de mão única (handle síncrono serializa leitura e escrita no mesmo handle):
//! `\\.\pipe\live-cmd-admin-<nome>-i` (daemon→ajudante) e `...-o` (ajudante→daemon), só do usuário,
//! rótulo de integridade média explícito, 1 instância, sem clientes remotos. Cada lado confere o pid do outro.
//! Mensagem = `u8 tipo + u32 LE tamanho + corpo`. Pipe quebrado: o ajudante mata o shell e sai, então
//! reiniciar o daemon fecha o terminal de administrador.
use crate::conpty::{ConPty, Ev};
use crate::session::Pty;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_NONE, OPEN_EXISTING, PIPE_ACCESS_INBOUND, PIPE_ACCESS_OUTBOUND};
use windows::Win32::System::Pipes::*;
use windows::core::HSTRING;

// Daemon→ajudante.
const INICIO: u8 = 1;
const ENTRADA: u8 = 2;
const TAMANHO: u8 = 3;
const MATAR: u8 = 4;
// Ajudante→daemon.
const SAIDA: u8 = 1;
const FIM: u8 = 2;
const MAX: usize = 4 << 20;
const ESPERA: Duration = Duration::from_secs(60);

fn nomes(nome: &str) -> (String, String) { (format!(r"\\.\pipe\live-cmd-admin-{nome}-i"), format!(r"\\.\pipe\live-cmd-admin-{nome}-o")) }

fn escrever(w: &mut impl Write, tipo: u8, corpo: &[u8]) -> io::Result<()> {
    let mut b = Vec::with_capacity(5 + corpo.len());
    b.push(tipo);
    b.extend((corpo.len() as u32).to_le_bytes());
    b.extend(corpo);
    w.write_all(&b)
}
fn ler(r: &mut impl Read) -> io::Result<(u8, Vec<u8>)> {
    let mut h = [0u8; 5];
    r.read_exact(&mut h)?;
    let n = u32::from_le_bytes([h[1], h[2], h[3], h[4]]) as usize;
    if n > MAX { return Err(io::ErrorKind::InvalidData.into()); }
    let mut b = vec![0; n];
    r.read_exact(&mut b)?;
    Ok((h[0], b))
}

// ---------- ajudante (processo elevado) ----------

/// Corpo do `--admin-pty`: devolve o código de saída do processo.
pub fn ajudante(nome: &str, pid_daemon: u32) -> i32 { servir(nome, pid_daemon).map_or(1, |_| 0) }

fn criar(nome: &str, acesso: FILE_FLAGS_AND_ATTRIBUTES, sa: &SECURITY_ATTRIBUTES) -> io::Result<OwnedHandle> {
    let h = unsafe { CreateNamedPipeW(&HSTRING::from(nome), acesso | FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_TYPE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS, 1, 64 << 10, 64 << 10, 0, Some(sa)) };
    if h.is_invalid() { return Err(io::Error::last_os_error()); }
    Ok(unsafe { OwnedHandle::from_raw_handle(h.0) })
}
fn conectar_cliente(h: &OwnedHandle) -> io::Result<()> {
    match unsafe { ConnectNamedPipe(HANDLE(h.as_raw_handle()), None) } {
        Ok(()) => Ok(()),
        // Cliente abriu entre o Create e o Connect.
        Err(e) if e.code() == windows::Win32::Foundation::ERROR_PIPE_CONNECTED.to_hresult() => Ok(()),
        Err(e) => Err(io::Error::other(e)),
    }
}

fn servir(nome: &str, pid_daemon: u32) -> io::Result<()> {
    let sid = crate::ipc::user_sid().map_err(io::Error::other)?;
    let sddl = HSTRING::from(format!("D:P(A;;GA;;;{sid})S:(ML;;NW;;;ME)"));
    let mut sd = PSECURITY_DESCRIPTOR::default();
    unsafe { ConvertStringSecurityDescriptorToSecurityDescriptorW(&sddl, SDDL_REVISION_1, &mut sd, None) }.map_err(io::Error::other)?;
    let sa = SECURITY_ATTRIBUTES { nLength: size_of::<SECURITY_ATTRIBUTES>() as u32, lpSecurityDescriptor: sd.0, bInheritHandle: false.into() };
    let (ni, no) = nomes(nome);
    let pipes = criar(&ni, PIPE_ACCESS_INBOUND, &sa).and_then(|i| Ok((i, criar(&no, PIPE_ACCESS_OUTBOUND, &sa)?)));
    unsafe { let _ = LocalFree(Some(HLOCAL(sd.0))); }
    let (i, o) = pipes?;
    // Sem daemon em 60 s: o vigia abre os pipes ele mesmo para destravar o ConnectNamedPipe, e a conferência do pid falha.
    let ligado = Arc::new(AtomicBool::new(false));
    let expirou = Arc::new(AtomicBool::new(false));
    { let (l, x, ni, no) = (ligado.clone(), expirou.clone(), ni.clone(), no.clone());
      std::thread::spawn(move || {
          std::thread::sleep(ESPERA);
          if l.load(Relaxed) { return; }
          x.store(true, Relaxed);
          let _ = (abrir(&ni, GENERIC_WRITE.0), abrir(&no, GENERIC_READ.0));
      }); }
    conectar_cliente(&i)?;
    conectar_cliente(&o)?;
    ligado.store(true, Relaxed);
    let pid = |h: &OwnedHandle| { let mut p = 0u32; unsafe { GetNamedPipeClientProcessId(HANDLE(h.as_raw_handle()), &mut p) }.map(|_| p).unwrap_or(0) };
    if expirou.load(Relaxed) || pid(&i) != pid_daemon || pid(&o) != pid_daemon { return Err(io::ErrorKind::PermissionDenied.into()); }
    let mut r = File::from(i);
    let w = Arc::new(Mutex::new(File::from(o)));
    let (tipo, corpo) = ler(&mut r)?;
    let v: serde_json::Value = serde_json::from_slice(&corpo).map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
    if tipo != INICIO { return Err(io::ErrorKind::InvalidData.into()); }
    let dim = |k: &str| v[k].as_u64().filter(|n| (1..=1000).contains(n)).map(|n| n as u16).ok_or(io::Error::from(io::ErrorKind::InvalidData));
    let cwd = v["cwd"].as_str().map(std::path::PathBuf::from);
    let w2 = w.clone();
    let mut pty = ConPty::spawn_elevado(v["cmd"].as_str().unwrap_or("cmd.exe"), cwd.as_deref(), dim("cols")?, dim("rows")?, move |ev| {
        let (t, b) = match ev { Ev::Output(d) => (SAIDA, d), Ev::Exit(c) => (FIM, c.to_le_bytes().to_vec()) };
        let _ = escrever(&mut *w2.lock().unwrap(), t, &b);
    })?;
    // Pipe quebrado (daemon morreu, reiniciou ou soltou a sessão): sai do laço e mata o shell.
    while let Ok((t, d)) = ler(&mut r) {
        match t {
            ENTRADA => { let _ = pty.write(&d); }
            TAMANHO if d.len() == 4 => { let _ = pty.resize(u16::from_le_bytes([d[0], d[1]]), u16::from_le_bytes([d[2], d[3]])); }
            MATAR => { let _ = pty.kill(); }
            _ => break,
        }
    }
    let _ = pty.kill();
    Ok(())
}

// ---------- daemon ----------

fn abrir(nome: &str, acesso: u32) -> io::Result<File> {
    let h = unsafe { CreateFileW(&HSTRING::from(nome), acesso, FILE_SHARE_NONE, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None) }.map_err(io::Error::other)?;
    Ok(File::from(unsafe { OwnedHandle::from_raw_handle(h.0) }))
}

/// Ajudante lançado: pid e "ainda vivo?".
struct Lancado { pid: u32, vivo: Box<dyn Fn() -> bool + Send> }

#[cfg(not(test))]
fn lancar(nome: &str, pid: u32) -> Result<Lancado, String> {
    use windows::Win32::System::Threading::{GetProcessId, WaitForSingleObject};
    use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    let exe = HSTRING::from(std::env::current_exe().map_err(|_| "Não achei o executável do Live CMD.")?.as_os_str());
    let args = HSTRING::from(format!("--admin-pty {nome} {pid}"));
    let mut i = SHELLEXECUTEINFOW { cbSize: size_of::<SHELLEXECUTEINFOW>() as u32, fMask: SEE_MASK_NOCLOSEPROCESS, lpVerb: windows::core::w!("runas"),
        lpFile: windows::core::PCWSTR(exe.as_ptr()), lpParameters: windows::core::PCWSTR(args.as_ptr()), nShow: 0, ..Default::default() };
    if let Err(e) = unsafe { ShellExecuteExW(&mut i) } {
        return Err(if e.code() == windows::Win32::Foundation::ERROR_CANCELLED.to_hresult() { "Confirmação do Windows recusada." } else { "O Windows não abriu o terminal de administrador." }.into());
    }
    if i.hProcess.is_invalid() { return Err("O Windows não abriu o terminal de administrador.".into()); }
    let h = unsafe { OwnedHandle::from_raw_handle(i.hProcess.0) };
    let pid = unsafe { GetProcessId(HANDLE(h.as_raw_handle())) };
    Ok(Lancado { pid, vivo: Box::new(move || unsafe { WaitForSingleObject(HANDLE(h.as_raw_handle()), 0) } != windows::Win32::Foundation::WAIT_OBJECT_0) })
}

/// Testes: o "UAC" roda o ajudante numa thread deste processo (pid = o do teste); pipes e protocolo são os de verdade.
#[cfg(test)]
pub(crate) static LANCADOS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(test)]
fn lancar(nome: &str, pid: u32) -> Result<Lancado, String> {
    LANCADOS.fetch_add(1, Relaxed);
    let nome = nome.to_owned();
    let t = std::thread::spawn(move || ajudante(&nome, pid));
    Ok(Lancado { pid, vivo: Box::new(move || !t.is_finished()) })
}

/// Lança o ajudante e abre os dois pipes; devolve (escrita, leitura).
fn ligar(inicio: &str) -> Result<(File, File), String> {
    let falha = "O terminal de administrador não respondeu.";
    let mut b = [0u8; 16];
    getrandom::getrandom(&mut b).map_err(|_| falha)?;
    let nome = crate::files::hex(&b);
    let me = std::process::id();
    let l = lancar(&nome, me)?;
    let (ni, no) = nomes(&nome);
    let fim = Instant::now() + ESPERA;
    let (mut wi, mut ro) = (None, None);
    while wi.is_none() || ro.is_none() {
        if !(l.vivo)() || Instant::now() > fim { return Err(falha.into()); }
        if wi.is_none() { wi = abrir(&ni, GENERIC_WRITE.0).ok(); }
        if wi.is_some() && ro.is_none() { ro = abrir(&no, GENERIC_READ.0).ok(); }
        if ro.is_none() { std::thread::sleep(Duration::from_millis(50)); }
    }
    let (mut wi, ro) = (wi.unwrap(), ro.unwrap());
    let pid = |f: &File| { let mut p = 0u32; unsafe { GetNamedPipeServerProcessId(HANDLE(f.as_raw_handle()), &mut p) }.map(|_| p).unwrap_or(0) };
    if pid(&wi) != l.pid || pid(&ro) != l.pid { return Err(falha.into()); }
    escrever(&mut wi, INICIO, inicio.as_bytes()).map_err(|_| falha)?;
    Ok((wi, ro))
}

enum Cmd { Entrada(Vec<u8>), Tamanho(u16, u16), Matar, Fim }

/// [`Pty`] do terminal de administrador. Nasce "pendente": entrada e resize ficam na fila até o ajudante ligar.
pub struct AdminPty { tx: mpsc::Sender<Cmd>, morto: bool }

pub const AGUARDANDO: &str = "\x1b[33mAguardando a confirmação do Windows (UAC)…\x1b[0m\r\n";

impl AdminPty {
    /// Não bloqueia: o UAC e a conexão rodam numa thread. `on` recebe a saída e, por fim, `Exit` (como o ConPty).
    pub fn spawn(cmd: &str, cwd: Option<&std::path::Path>, cols: u16, rows: u16, mut on: impl FnMut(Ev) + Send + 'static) -> AdminPty {
        let (tx, rx) = mpsc::channel();
        let tx2 = tx.clone();
        let inicio = serde_json::json!({"cmd": cmd, "cwd": cwd, "cols": cols, "rows": rows}).to_string();
        std::thread::spawn(move || {
            on(Ev::Output(AGUARDANDO.as_bytes().to_vec()));
            let (mut wi, mut ro) = match ligar(&inicio) {
                Ok(p) => p,
                Err(m) => { on(Ev::Output(format!("\x1b[31m{m}\x1b[0m\r\n").into_bytes())); on(Ev::Exit(1)); return; }
            };
            std::thread::spawn(move || {
                let mut code = 1;
                loop {
                    match ler(&mut ro) {
                        Ok((SAIDA, d)) => on(Ev::Output(d)),
                        Ok((FIM, d)) if d.len() == 4 => { code = i32::from_le_bytes([d[0], d[1], d[2], d[3]]); break; }
                        _ => break,
                    }
                }
                // Fecha a escrita: o ajudante vê o pipe quebrado e sai.
                let _ = tx2.send(Cmd::Fim);
                on(Ev::Exit(code));
            });
            for c in rx {
                let r = match c {
                    Cmd::Entrada(d) => escrever(&mut wi, ENTRADA, &d),
                    Cmd::Tamanho(c, r) => escrever(&mut wi, TAMANHO, &[c.to_le_bytes(), r.to_le_bytes()].concat()),
                    Cmd::Matar => escrever(&mut wi, MATAR, &[]),
                    Cmd::Fim => break,
                };
                if r.is_err() { break; }
            }
        });
        AdminPty { tx, morto: false }
    }
}

impl Pty for AdminPty {
    fn write(&mut self, data: &[u8]) -> io::Result<()> {
        if data.is_empty() || self.morto { return Ok(()); }
        self.tx.send(Cmd::Entrada(data.to_vec())).map_err(|_| io::ErrorKind::BrokenPipe.into())
    }
    fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()> { let _ = self.tx.send(Cmd::Tamanho(cols, rows)); Ok(()) }
    fn kill(&mut self) -> io::Result<()> { self.morto = true; let _ = self.tx.send(Cmd::Matar); Ok(()) }
}
impl Drop for AdminPty { fn drop(&mut self) { let _ = self.tx.send(Cmd::Fim); } }

#[cfg(test)]
mod tests {
    use super::*;

    /// Lançador de teste: o shell responde a um `echo` pelos dois pipes; entrada antes de ligar fica na fila; kill encerra.
    #[test]
    fn ajudante_responde_pelos_pipes() {
        let (tx, rx) = mpsc::channel();
        let mut p = AdminPty::spawn("cmd.exe", None, 80, 25, move |e| { let _ = tx.send(e); });
        p.write(b"echo admin-ok-%COMPUTERNAME:~0,0%71\r").unwrap();
        let (mut acc, fim) = (String::new(), Instant::now() + Duration::from_secs(20));
        while !acc.contains("admin-ok-71") {
            match rx.recv_timeout(fim.saturating_duration_since(Instant::now())) {
                Ok(Ev::Output(d)) => acc.push_str(&String::from_utf8_lossy(&d)),
                Ok(Ev::Exit(c)) => panic!("saiu ({c}) antes do eco: {acc:?}"),
                Err(_) => panic!("sem eco: {acc:?}"),
            }
        }
        assert!(acc.starts_with(AGUARDANDO), "aviso do UAC primeiro: {acc:?}");
        p.kill().unwrap();
        let fim = Instant::now() + Duration::from_secs(20);
        loop {
            match rx.recv_timeout(fim.saturating_duration_since(Instant::now())) {
                Ok(Ev::Exit(_)) => break,
                Ok(_) => {}
                Err(_) => panic!("kill não encerrou"),
            }
        }
    }

    #[test]
    fn mensagem_ida_e_volta() {
        let mut b = Vec::new();
        escrever(&mut b, TAMANHO, &[1, 2, 3, 4]).unwrap();
        assert_eq!(b, [3, 4, 0, 0, 0, 1, 2, 3, 4]);
        assert_eq!(ler(&mut &b[..]).unwrap(), (3, vec![1, 2, 3, 4]));
        assert!(ler(&mut &[1u8, 0xff, 0xff, 0xff, 0xff][..]).is_err(), "tamanho acima do limite");
    }
}
