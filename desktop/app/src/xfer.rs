//! Transferência de arquivos (029): os mesmos comandos para os três destinos de uma aba.
//! Local (`std::fs`), live-cmd (C4 pelo `Client`) e SSH (SFTP pelo `ssh.exe`). Tudo em streaming, por blocos.
use std::collections::HashMap;
use std::os::windows::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};
use std::fs;

use live_cmd_echo::Client;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

use crate::sftp::{self, Sftp};
use crate::{settings, ssh, term};

type R<T> = Result<T, String>;
/// Bloco de cópia e de comparação na retomada (faixas pequena e média).
const BLOCK: usize = 1 << 20;
/// Bloco da faixa grande.
const BIG_BLOCK: usize = 8 << 20;

/// Limites das faixas (032), em `<data_dir>/xfer-tiers.json`. `rate_kbps` 0 = sem limite.
#[derive(serde::Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(default)]
pub struct Tiers { pub small_mb: u64, pub medium_mb: u64, pub rate_kbps: u64 }
impl Default for Tiers { fn default() -> Self { Tiers { small_mb: 10, medium_mb: 1024, rate_kbps: 0 } } }
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Tier { Small, Medium, Large }
/// Faixa de um arquivo de `size` bytes.
pub fn tier(size: u64, t: &Tiers) -> Tier {
    if size <= t.small_mb << 20 { Tier::Small } else if size <= t.medium_mb << 20 { Tier::Medium } else { Tier::Large }
}
/// Como copiar: bloco, retomada por bloco e limite em bytes/s (0 = livre).
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Plan { pub block: usize, pub resume: bool, pub rate: u64 }
impl Plan {
    fn of(block: usize) -> Plan { Plan { block, resume: true, rate: 0 } }
    pub fn for_size(size: u64, t: &Tiers) -> Plan {
        match tier(size, t) {
            Tier::Small => Plan { block: BLOCK, resume: false, rate: 0 },
            Tier::Medium => Plan::of(BLOCK),
            Tier::Large => Plan { block: BIG_BLOCK, resume: true, rate: t.rate_kbps * 1024 },
        }
    }
}
/// Extensão que vale comprimir (texto, código, binários); mídia e já compactados vão crus. Sem extensão: comprime.
pub fn compressible(name: &str) -> bool {
    const RAW: &[&str] = &["jpg", "jpeg", "png", "gif", "webp", "avif", "heic", "bmp", "ico", "mp4", "mkv", "mov", "avi", "webm", "m4v",
        "mp3", "aac", "ogg", "opus", "flac", "m4a", "wav", "zip", "7z", "gz", "tgz", "bz2", "rar", "xz", "zst", "lz4", "cab", "msi", "jar", "apk",
        "docx", "xlsx", "pptx", "odt", "ods", "pdf", "epub", "woff", "woff2"];
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    !RAW.contains(&ext.as_str())
}
/// `-C` do OpenSSH só nas faixas média e grande para tipo compressível.
pub fn ssh_c(size: u64, name: &str, t: &Tiers) -> bool { tier(size, t) != Tier::Small && compressible(name) }
fn tiers_path(app: &AppHandle) -> PathBuf { use tauri::Manager; app.state::<crate::App>().data_dir.join("xfer-tiers.json") }
fn tiers(app: &AppHandle) -> Tiers { fs::read(tiers_path(app)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
#[tauri::command]
pub fn get_xfer_tiers(app: AppHandle) -> Tiers { tiers(&app) }
#[tauri::command]
pub fn set_xfer_tiers(app: AppHandle, t: Tiers) -> R<()> {
    if t.small_mb == 0 || t.medium_mb < t.small_mb { return Err("INVALID_MESSAGE".into()) }
    fs::write(tiers_path(&app), serde_json::to_vec(&t).unwrap()).map_err(io)
}

/// Aba de origem do pedido: `ssh` não nulo = sessão SSH; senão `conn` local ou live-cmd remoto.
#[derive(Deserialize)]
pub struct Tab { pub(crate) conn: String, #[serde(default)] pub(crate) sid: Option<String>, #[serde(default)] pub(crate) ssh: Option<Value> }

enum Back { Local, Live(Arc<Client>, Option<String>), Ssh(settings::SshServer) }
fn back(app: &AppHandle, t: &Tab) -> R<Back> {
    if let Some(s) = t.ssh.as_ref().filter(|v| !v.is_null()) { return Ok(Back::Ssh(ssh::server_for(app, s)?)) }
    if t.conn == term::LOCAL { return Ok(Back::Local) }
    Ok(Back::Live(term::client(app, &t.conn)?, t.sid.clone()))
}

fn io(e: std::io::Error) -> String {
    // 112 = ERROR_DISK_FULL.
    if e.kind() == std::io::ErrorKind::StorageFull || e.raw_os_error() == Some(112) { "NO_SPACE" } else { "IO_ERROR" }.into()
}
fn zerr(_: zip::result::ZipError) -> String { "IO_ERROR".into() }
fn home() -> PathBuf { std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default() }
fn ms(t: std::io::Result<std::time::SystemTime>) -> u64 { t.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64) }

/// Quantos blocos e onde cai o bloco `i` (sem teto de tamanho: tudo em u64).
fn blocks(size: u64, b: usize) -> u64 { size.div_ceil(b as u64) }
fn span(i: u64, size: u64, b: usize) -> (u64, usize) { let off = i * b as u64; (off, (size - off).min(b as u64) as usize) }

/// `nome (n).ext`; `n = 0` é o próprio nome. Ponto inicial (`.bashrc`) não conta como extensão.
fn numbered(name: &str, n: u32) -> String {
    if n == 0 { return name.into() }
    match name.rfind('.').filter(|&i| i > 0) { Some(i) => format!("{} ({n}){}", &name[..i], &name[i..]), None => format!("{name} ({n})") }
}

/// Sistema de arquivos de uma ponta: este PC ou o servidor por SFTP.
enum Fs { Local, Sftp(Sftp, settings::SshServer) }
enum H { L(fs::File), S(Vec<u8>) }
impl Fs {
    fn ssh(s: settings::SshServer) -> R<Fs> { Fs::ssh_c(s, false) }
    /// `-C` do OpenSSH nesta conexão de transferência (processo à parte do terminal).
    fn ssh_c(s: settings::SshServer, c: bool) -> R<Fs> {
        let mut cmd = ssh::base(&s);
        if c { cmd.arg("-C"); }
        Ok(Fs::Sftp(Sftp::spawn(cmd, &s.host)?, s))
    }
    fn join(&self, d: &str, n: &str) -> String {
        match self { Fs::Local => Path::new(d).join(n).to_string_lossy().into_owned(), Fs::Sftp(..) => format!("{}/{n}", d.trim_end_matches('/')) }
    }
    /// `(é pasta, tamanho)`; `None` = não existe.
    fn stat(&mut self, p: &str) -> R<Option<(bool, u64)>> {
        match self {
            Fs::Local => Ok(fs::metadata(p).ok().map(|m| (m.is_dir(), m.len()))),
            Fs::Sftp(s, _) => match s.stat(p) { Ok(a) => Ok(Some((a.is_dir(), a.size.unwrap_or(0)))), Err(e) if e == "NOT_FOUND" => Ok(None), Err(e) => Err(e) },
        }
    }
    fn open(&mut self, p: &str, write: bool) -> R<H> {
        match self {
            Fs::Local => fs::OpenOptions::new().read(true).write(write).create(write).truncate(false).open(p).map(H::L).map_err(io),
            Fs::Sftp(s, _) => s.open(p, if write { sftp::F_READ | sftp::F_WRITE | sftp::F_CREAT } else { sftp::F_READ }).map(H::S),
        }
    }
    /// Até `len` bytes em `off` (menos só no fim do arquivo).
    fn read(&mut self, h: &H, off: u64, len: usize) -> R<Vec<u8>> {
        match (self, h) {
            (Fs::Sftp(s, _), H::S(h)) => s.read_at(h, off, len),
            (_, H::L(f)) => {
                let (mut b, mut n) = (vec![0; len], 0);
                while n < len { let k = f.seek_read(&mut b[n..], off + n as u64).map_err(io)?; if k == 0 { break } n += k; }
                b.truncate(n);
                Ok(b)
            }
            _ => Err("IO_ERROR".into()),
        }
    }
    fn write(&mut self, h: &H, off: u64, d: &[u8]) -> R<()> {
        match (self, h) {
            (Fs::Sftp(s, _), H::S(h)) => s.write_at(h, off, d),
            (_, H::L(f)) => { let mut n = 0; while n < d.len() { n += f.seek_write(&d[n..], off + n as u64).map_err(io)?; } Ok(()) }
            _ => Err("IO_ERROR".into()),
        }
    }
    fn close(&mut self, h: H) { if let (Fs::Sftp(s, _), H::S(h)) = (self, &h) { let _ = s.close(h); } }
    fn remove(&mut self, p: &str) {
        match self {
            Fs::Local => { let _ = fs::remove_file(p).or_else(|_| fs::remove_dir_all(p)); }
            Fs::Sftp(s, _) => { let _ = s.remove(p); }
        }
    }
    /// Publica `from` como `to` sem sobrescrever: `to` existindo = erro (hard link no arquivo; pasta só se `to` não existe).
    fn publish(&mut self, from: &str, to: &str) -> R<()> {
        match self {
            Fs::Local if Path::new(from).is_dir() => if Path::new(to).exists() { Err("EXISTS".into()) } else { fs::rename(from, to).map_err(io) },
            Fs::Local => { fs::hard_link(from, to).map_err(io)?; fs::remove_file(from).map_err(io) }
            Fs::Sftp(s, _) => s.rename(from, to),
        }
    }
    /// Primeiro `dir/nome (n).ext` livre.
    fn free(&mut self, dir: &str, name: &str) -> R<String> {
        let mut n = 0;
        loop { let c = self.join(dir, &numbered(name, n)); if self.stat(&c)?.is_none() { return Ok(c) } n += 1; }
    }
    /// SHA-256 do arquivo: no servidor por `sha256sum`/`Get-FileHash`; sem eles (ou local), relendo em blocos.
    fn sha(&mut self, p: &str) -> R<[u8; 32]> {
        if let Fs::Sftp(_, srv) = self && let Some(h) = remote_sha(srv, p) { return Ok(h) }
        let (h, mut sh, mut off) = (self.open(p, false)?, Sha256::new(), 0);
        loop { let b = self.read(&h, off, BLOCK)?; if b.is_empty() { break } off += b.len() as u64; sh.update(&b); }
        self.close(h);
        Ok(sh.finalize().into())
    }
    fn list(&mut self, p: Option<&str>) -> R<Value> {
        let (at, es): (String, Vec<Value>) = match self {
            Fs::Local => {
                let at = p.map(PathBuf::from).unwrap_or_else(home);
                let es = fs::read_dir(&at).map_err(io)?.flatten().filter_map(|e| {
                    let m = e.metadata().ok()?;
                    Some(json!({"name":e.file_name().to_string_lossy(),"dir":m.is_dir(),"size":m.len(),"mtime":ms(m.modified())}))
                }).collect();
                (at.to_string_lossy().into_owned(), es)
            }
            Fs::Sftp(s, _) => {
                let at = s.realpath(p.unwrap_or("."))?;
                let es = s.readdir(&at)?.into_iter().map(|(n, a)| json!({"name":n,"dir":a.is_dir(),"size":a.size,"mtime":a.mtime.map_or(0, |m| m as u64 * 1000)})).collect();
                (at, es)
            }
        };
        Ok(json!({"path":at,"entries":es}))
    }
}

fn hex64(s: &str) -> Option<[u8; 32]> {
    let h = s.trim().get(..64)?;
    let mut o = [0; 32];
    for (i, b) in o.iter_mut().enumerate() { *b = u8::from_str_radix(h.get(i * 2..i * 2 + 2)?, 16).ok()?; }
    Some(o)
}
/// Caminho SFTP de servidor Windows (`/C:/x`) no formato do PowerShell (`C:/x`).
fn win(p: &str) -> String { let b = p.as_bytes(); if b.len() > 2 && b[0] == b'/' && b[2] == b':' { p[1..].into() } else { p.into() } }
fn remote_sha(s: &settings::SshServer, p: &str) -> Option<[u8; 32]> {
    // ponytail: 1 h de teto para o hash remoto; arquivos de centenas de GiB em disco lento podem passar disso.
    let t = Duration::from_secs(3600);
    // Comando fixo, caminho pelo stdin: nome com `&`, aspas ou `’` nunca vira comando no sh, cmd.exe ou PowerShell.
    let sh = ssh::exec_in(s, r#"IFS= read -r p; sha256sum -- "$p" 2>/dev/null || shasum -a 256 -- "$p""#, ssh::stdin_lines(&[p]), t).and_then(|o| hex64(&o));
    sh.or_else(|| ssh::exec_in(s, &format!("{}(Get-FileHash -LiteralPath $i.ReadLine() -Algorithm SHA256).Hash", ssh::PS_STDIN), ssh::stdin_lines(&[&win(p)]), t).and_then(|o| hex64(&o)))
}

/// Copia `size` bytes bloco a bloco; bloco inteiro que já está no parcial (`have` bytes) com o mesmo SHA não é regravado.
/// Devolve o SHA da origem (calculado na mesma passada) e quantos bytes foram gravados.
#[allow(clippy::too_many_arguments)]
fn pump(src: &mut Fs, sh: &H, size: u64, dst: &mut Fs, dh: &H, have: u64, block: usize, rate: u64, prog: &dyn Fn(u64) -> bool) -> R<([u8; 32], u64)> {
    let (mut h, mut sent, t0) = (Sha256::new(), 0, Instant::now());
    for i in 0..blocks(size, block) {
        let (off, len) = span(i, size, block);
        let b = src.read(sh, off, len)?;
        if b.len() != len { return Err("IO_ERROR".into()) }
        h.update(&b);
        if off + len as u64 > have || Sha256::digest(dst.read(dh, off, len)?) != Sha256::digest(&b) { dst.write(dh, off, &b)?; sent += len as u64; }
        // Limite de banda: espera até o volume gravado caber no tempo decorrido.
        if rate > 0 && let Some(w) = Duration::from_secs_f64(sent as f64 / rate as f64).checked_sub(t0.elapsed()) { std::thread::sleep(w) }
        if !prog(off + len as u64) { return Err("CANCELED".into()) }
    }
    Ok((h.finalize().into(), sent))
}
/// Confere o parcial; divergente é apagado (a próxima tentativa recomeça do zero).
fn verify(dst: &mut Fs, part: &str, want: [u8; 32]) -> R<()> {
    if dst.sha(part)? == want { return Ok(()) }
    dst.remove(part);
    Err("SHA_MISMATCH".into())
}
/// Copia `sp` de `src` para a pasta `dir` de `dst`: parcial `.nome.lcpart` retomável, SHA conferido, publicação sem sobrescrever.
/// Cancelar apaga o parcial; outra falha (rede, disco cheio) o deixa para retomar e nunca publica.
#[allow(clippy::too_many_arguments)]
fn copy(src: &mut Fs, sp: &str, dst: &mut Fs, dir: &str, name: &str, p: Plan, prog: &dyn Fn(u64, u64) -> bool) -> R<(String, u64)> {
    let size = src.stat(sp)?.ok_or("NOT_FOUND")?.1;
    let part = dst.join(dir, &format!(".{name}.lcpart"));
    let have = if p.resume { dst.stat(&part)?.map_or(0, |s| s.1) } else { 0 };
    let (sh, dh) = (src.open(sp, false)?, dst.open(&part, true)?);
    let mut r = pump(src, &sh, size, dst, &dh, have, p.block, p.rate, &|d| prog(d, size));
    src.close(sh);
    if let (Ok(_), H::L(f)) = (&r, &dh) && let Err(e) = f.set_len(size).and_then(|_| f.sync_all()) { r = Err(io(e)) }
    dst.close(dh);
    let (want, sent) = match r { Ok(v) => v, Err(e) => { if e == "CANCELED" { dst.remove(&part) } return Err(e) } };
    verify(dst, &part, want)?;
    let fin = dst.free(dir, name)?;
    dst.publish(&part, &fin)?;
    Ok((fin, sent))
}

/// ZIP da pasta inteira (recursiva) em `out`, lendo cada arquivo em streaming.
fn zip_dir(dir: &Path, out: &Path, cancel: &AtomicBool) -> R<()> {
    let mut z = zip::ZipWriter::new(fs::File::create(out).map_err(io)?);
    let o = zip::write::SimpleFileOptions::default().large_file(true);
    let mut st = vec![dir.to_path_buf()];
    while let Some(d) = st.pop() {
        for e in fs::read_dir(&d).map_err(io)? {
            if cancel.load(Ordering::Relaxed) { return Err("CANCELED".into()) }
            let p = e.map_err(io)?.path();
            let rel = p.strip_prefix(dir).map_err(|_| "IO_ERROR")?.to_string_lossy().replace('\\', "/");
            if p.is_dir() { z.add_directory(&rel, o).map_err(zerr)?; st.push(p); continue }
            z.start_file(&rel, o).map_err(zerr)?;
            std::io::copy(&mut fs::File::open(&p).map_err(io)?, &mut z).map_err(io)?;
        }
    }
    z.finish().map_err(zerr)?;
    Ok(())
}
/// Extrai em `to`; uma entrada que escape da pasta (`../`, absoluta) rejeita o pacote inteiro antes de gravar qualquer coisa.
fn unzip_safe(zp: &Path, to: &Path) -> R<()> {
    let mut a = zip::ZipArchive::new(fs::File::open(zp).map_err(io)?).map_err(zerr)?;
    for i in 0..a.len() { if a.by_index(i).map_err(zerr)?.enclosed_name().is_none() { return Err("UNSAFE_PATH".into()) } }
    fs::create_dir_all(to).map_err(io)?;
    for i in 0..a.len() {
        let mut f = a.by_index(i).map_err(zerr)?;
        let p = to.join(f.enclosed_name().ok_or("UNSAFE_PATH")?);
        if f.is_dir() { fs::create_dir_all(&p).map_err(io)?; continue }
        if let Some(d) = p.parent() { fs::create_dir_all(d).map_err(io)?; }
        std::io::copy(&mut f, &mut fs::File::create(&p).map_err(io)?).map_err(io)?;
    }
    Ok(())
}
/// Extrai `zp` (já em `dst`) numa pasta temporária ao lado e publica como `dir/nome` livre. Apaga o ZIP.
fn extract(dst: &mut Fs, zp: &str, dir: &str, name: &str) -> R<String> {
    let tmp = dst.join(dir, &format!(".{name}.lcdir"));
    dst.remove(&tmp);
    let r = match dst {
        Fs::Local => unzip_safe(Path::new(zp), Path::new(&tmp)),
        // O ZIP foi montado aqui a partir da pasta local (sem `../`); unzip, tar e Expand-Archive também recusam escapar.
        Fs::Sftp(_, s) => {
            let t = Duration::from_secs(3600);
            // Comandos fixos; ZIP e pasta chegam pelo stdin (ver `remote_sha`).
            let sh = r#"IFS= read -r z; IFS= read -r d; rm -rf -- "$d" && mkdir -- "$d" && (unzip -q "$z" -d "$d" || tar -xf "$z" -C "$d") >/dev/null 2>&1 && echo ok"#;
            let ps = format!("$ErrorActionPreference='Stop'; {}$z=$i.ReadLine(); $d=$i.ReadLine(); Expand-Archive -LiteralPath $z -DestinationPath $d; 'ok'", ssh::PS_STDIN);
            let ok = |o: Option<String>| o.is_some_and(|o| o.trim() == "ok");
            if ok(ssh::exec_in(s, sh, ssh::stdin_lines(&[zp, &tmp]), t)) || ok(ssh::exec_in(s, &ps, ssh::stdin_lines(&[&win(zp), &win(&tmp)]), t)) { Ok(()) } else { Err("NO_UNZIP".into()) }
        }
    };
    dst.remove(zp);
    if let Err(e) = r { dst.remove(&tmp); return Err(e) }
    let fin = dst.free(dir, name)?;
    dst.publish(&tmp, &fin)?;
    Ok(fin)
}
/// Pasta temporária deste trabalho para o ZIP de origem.
fn tmp_zip(job: &str, name: &str) -> R<PathBuf> {
    let d = std::env::temp_dir().join(format!("lc-xfer-{job}"));
    fs::create_dir_all(&d).map_err(io)?;
    Ok(d.join(format!("{name}.zip")))
}
/// Arquivo ou pasta deste PC para a pasta `dir` de `dst` (Local ou SSH). Pasta vai como ZIP e é extraída lá.
fn put(src: &Path, dst: &mut Fs, dir: &str, job: &str, cancel: &AtomicBool, t: &Tiers, prog: &dyn Fn(u64, u64) -> bool) -> R<String> {
    let name = src.file_name().ok_or("INVALID_MESSAGE")?.to_string_lossy().into_owned();
    let plan = |p: &Path| Plan::for_size(fs::metadata(p).map_or(0, |m| m.len()), t);
    if !src.is_dir() { return copy(&mut Fs::Local, &src.to_string_lossy(), dst, dir, &name, plan(src), prog).map(|r| r.0) }
    let zp = tmp_zip(job, &name)?;
    let r = zip_dir(src, &zp, cancel)
        .and_then(|_| copy(&mut Fs::Local, &zp.to_string_lossy(), dst, dir, &format!(".{name}.lczip"), plan(&zp), prog))
        .and_then(|(up, _)| extract(dst, &up, dir, &name));
    let _ = fs::remove_dir_all(zp.parent().unwrap());
    r
}

/// Trabalhos em andamento: `job` -> pedido de cancelamento.
static JOBS: LazyLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = LazyLock::new(Default::default);

/// Emissor do evento `xfer` de um trabalho; progresso no máximo a cada 200 ms.
struct Ev { app: AppHandle, job: String, name: String, cancel: Arc<AtomicBool>, last: Mutex<Instant>, seen: Mutex<(u64, u64)>, note: Mutex<Option<&'static str>> }
impl Ev {
    fn send(&self, state: &str, fin: Option<&str>, err: Option<&str>) {
        let (d, t) = *self.seen.lock().unwrap();
        let mut v = json!({"job":self.job,"state":state,"done":d,"total":t,"name":self.name});
        if state == "running" && let Some(s) = *self.note.lock().unwrap() { v["status"] = s.into(); }
        if let Some(f) = fin { v["final_path"] = f.into(); }
        if let Some(e) = err { v["error"] = e.into(); }
        let _ = self.app.emit("xfer", v);
    }
    fn status(&self, s: &'static str) { *self.note.lock().unwrap() = Some(s); self.send("running", None, None); }
    fn prog(&self, d: u64, t: u64) -> bool {
        *self.seen.lock().unwrap() = (d, t);
        let mut l = self.last.lock().unwrap();
        if l.elapsed() >= Duration::from_millis(200) { *l = Instant::now(); drop(l); self.send("running", None, None); }
        !self.cancel.load(Ordering::Relaxed)
    }
    fn arc(self: &Arc<Self>) -> live_cmd_echo::Prog { let e = self.clone(); Arc::new(move |d, t| e.prog(d, t)) }
}
/// Roda `f` numa thread e devolve o id do trabalho na hora; o fim sai no evento (`done`, `error` ou `canceled`).
fn start(app: AppHandle, name: String, rec: (String, bool, String), f: impl FnOnce(&Arc<Ev>) -> R<String> + Send + 'static) -> R<String> {
    let job: String = Client::new_fid()?.iter().map(|b| format!("{b:02x}")).collect();
    let cancel = Arc::new(AtomicBool::new(false));
    JOBS.lock().unwrap().insert(job.clone(), cancel.clone());
    let ev = Arc::new(Ev { app, job: job.clone(), name, cancel, last: Mutex::new(Instant::now()), seen: Mutex::new((0, 0)), note: Mutex::new(None) });
    ev.send("queued", None, None);
    std::thread::spawn(move || {
        ev.send("running", None, None);
        let r = f(&ev);
        JOBS.lock().unwrap().remove(&ev.job);
        match r {
            Ok(p) => {
                let t = ev.seen.lock().unwrap().1; *ev.seen.lock().unwrap() = (t, t);
                crate::xhist::record(&ev.app, &rec.0, rec.1, &rec.2, &p, t);
                ev.send("done", Some(&p), None)
            }
            Err(e) if e == "CANCELED" => ev.send("canceled", None, None),
            Err(e) => ev.send("error", None, Some(&e)),
        }
    });
    Ok(job)
}

/// Lista o host live-cmd pelo `fs_list` (C4), juntando as páginas do cursor.
fn live_list(c: &Client, sid: Option<&str>, path: Option<&str>) -> R<Value> {
    let (mut es, mut cur) = (vec![], Value::Null);
    let mut at;
    loop {
        let mut b = json!({"type":"fs_list","path":path,"session_id":sid});
        if !cur.is_null() { b["cursor"] = cur; }
        let v = c.file_request(b)?;
        at = v["path"].clone();
        for e in v["entries"].as_array().ok_or("INVALID_MESSAGE")? {
            es.push(json!({"name":e["name"],"dir":e["kind"] == "dir","size":e["size_bytes"].as_str().and_then(|s| s.parse::<u64>().ok()),"mtime":e["mtime_ms"]}));
        }
        cur = v["next_cursor"].clone();
        if cur.is_null() { break }
    }
    Ok(json!({"path":at,"entries":es}))
}

/// `path` nulo = pasta inicial (perfil do usuário / home do SSH / padrão do host). Devolve `{path, entries:[{name, dir, size, mtime}]}`.
#[tauri::command(async)]
pub fn xfer_list(app: AppHandle, tab: Tab, path: Option<String>) -> R<Value> {
    match back(&app, &tab)? {
        Back::Local => Fs::Local.list(path.as_deref()),
        Back::Ssh(s) => Fs::ssh(s)?.list(path.as_deref()),
        Back::Live(c, sid) => live_list(&c, sid.as_deref(), path.as_deref()),
    }
}

/// Cria a pasta `path`. live-cmd: `fs_mkdir` (host sem a cap: `UNSUPPORTED`).
#[tauri::command(async)]
pub fn xfer_mkdir(app: AppHandle, tab: Tab, path: String) -> R<()> {
    match back(&app, &tab)? {
        Back::Local => fs::create_dir(&path).map_err(io),
        Back::Ssh(s) => match Fs::ssh(s)? { Fs::Sftp(mut f, _) => f.mkdir(&path), Fs::Local => unreachable!() },
        Back::Live(c, _) if c.caps().iter().any(|x| x == "fs_mkdir") => c.file_request(json!({"type":"fs_mkdir","path":path})).map(|_| ()),
        Back::Live(..) => Err("UNSUPPORTED".into()),
    }
}

/// Envio live-cmd com retomada: queda de conexão retoma o mesmo `fid` (o host só guarda chunks de SHA conferido);
/// origem alterada entre tentativas reprova no SHA final e recomeça do zero uma vez.
fn live_up(c: &Client, src: &Path, dir: Option<&str>, sid: Option<&str>, z: bool, kind: Option<&str>, ev: &Arc<Ev>) -> R<Option<String>> {
    let (mut fid, mut resume, mut fresh) = (Client::new_fid()?, false, false);
    let on_extract = { let e = ev.clone(); Arc::new(move || e.status("extraindo…")) };
    for _ in 0..4 {
        match c.upload_stream(&fid, resume, z, src, dir, sid, kind, ev.arc(), Some(on_extract.clone())) {
            Err(e) if e == "NOT_CONNECTED" || e == "EXPIRED" => resume = true,
            Err(e) if (e == "HASH_MISMATCH" || resume && e == "NOT_FOUND") && !fresh => {
                if e == "HASH_MISMATCH" { ev.seen.lock().unwrap().0 = 0; ev.status("o arquivo mudou durante o envio; enviando de novo"); }
                (fid, resume, fresh) = (Client::new_fid()?, false, true);
            }
            r => return r,
        }
    }
    Err("NOT_CONNECTED".into())
}

/// Envia `src` deste PC (arquivo ou pasta) para `dir` da aba (`None` = pasta inicial). Devolve o `job`.
#[tauri::command]
pub fn xfer_upload(app: AppHandle, tab: Tab, src: String, dir: Option<String>) -> R<String> {
    let b = back(&app, &tab)?;
    let rec = (crate::xhist::host_key(&tab), true, src.clone());
    let sp = PathBuf::from(src);
    let name = sp.file_name().ok_or("INVALID_MESSAGE")?.to_string_lossy().into_owned();
    let t = tiers(&app);
    start(app, name.clone(), rec, move |ev| {
        let prog = |d, t| ev.prog(d, t);
        match b {
            Back::Local => put(&sp, &mut Fs::Local, &dir.unwrap_or_else(|| home().to_string_lossy().into()), &ev.job, &ev.cancel, &t, &prog),
            Back::Ssh(s) => {
                // Pasta vai como ZIP (já compactado): sem `-C`.
                let size = fs::metadata(&sp).map_or(0, |m| m.len());
                let mut d = Fs::ssh_c(s, !sp.is_dir() && ssh_c(size, &name, &t))?;
                let dir = match (dir, &mut d) { (Some(x), _) => x, (None, Fs::Sftp(f, _)) => f.realpath(".")?, _ => unreachable!() };
                put(&sp, &mut d, &dir, &ev.job, &ev.cancel, &t, &prog)
            }
            // Pasta vai como ZIP; host com a cap `unzip` extrai e publica a pasta, host antigo deixa `nome.zip`.
            Back::Live(c, sid) => {
                let caps = c.caps();
                let zp = if sp.is_dir() { let z = tmp_zip(&ev.job, &name)?; zip_dir(&sp, &z, &ev.cancel)?; Some(z) } else { None };
                let size = fs::metadata(&sp).map_or(0, |m| m.len());
                let has = |k: &str| caps.iter().any(|x| x == k);
                let z = zp.is_none() && ssh_c(size, &name, &t) && has("zstd");
                let kind = (zp.is_some() && has("unzip")).then_some("folder_zip");
                let r = live_up(&c, zp.as_deref().unwrap_or(&sp), dir.as_deref(), sid.as_deref(), z, kind, ev);
                if let Some(z) = zp { let _ = fs::remove_dir_all(z.parent().unwrap()); }
                r.map(Option::unwrap_or_default)
            }
        }
    })
}

/// Baixa `path` da aba para a pasta local `dir` (`None` = Downloads). Pasta só no backend Local. Devolve o `job`.
#[tauri::command]
pub fn xfer_download(app: AppHandle, tab: Tab, path: String, dir: Option<String>) -> R<String> {
    let b = back(&app, &tab)?;
    let dir = dir.unwrap_or_else(|| home().join("Downloads").to_string_lossy().into());
    let name = path.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().filter(|n| !n.is_empty()).ok_or("INVALID_MESSAGE")?.to_owned();
    let rec = (crate::xhist::host_key(&tab), false, path.clone());
    let t = tiers(&app);
    start(app, name.clone(), rec, move |ev| {
        let prog = |d, t| ev.prog(d, t);
        match b {
            Back::Local => put(Path::new(&path), &mut Fs::Local, &dir, &ev.job, &ev.cancel, &t, &prog),
            Back::Ssh(s) => {
                let mut src = Fs::ssh(s.clone())?;
                let (is_dir, size) = src.stat(&path)?.ok_or("NOT_FOUND")?;
                if is_dir { return Err("UNSUPPORTED".into()) }
                // Reabre com `-C` quando a faixa e o tipo pedem (o tamanho só se sabe pelo stat).
                if ssh_c(size, &name, &t) { src = Fs::ssh_c(s, true)? }
                copy(&mut src, &path, &mut Fs::Local, &dir, &name, Plan::for_size(size, &t), &prog).map(|r| r.0)
            }
            Back::Live(c, sid) => {
                let mut l = Fs::Local;
                let part = l.join(&dir, &format!(".{name}.lcpart"));
                // Mesma regra do upload: tipo compressível e faixa média/grande. O tamanho vem do `fs_list` da pasta-mãe (falha = sem zstd).
                let z = compressible(&name) && c.caps().iter().any(|x| x == "zstd") && {
                    let parent = path.trim_end_matches(['/', '\\']).rsplit_once(['/', '\\']).map(|p| p.0).filter(|p| !p.is_empty());
                    let size = parent.and_then(|p| live_list(&c, sid.as_deref(), Some(p)).ok()).and_then(|v| v["entries"].as_array()
                        .and_then(|es| es.iter().find(|e| e["name"] == name.as_str()).and_then(|e| e["size"].as_u64()))).unwrap_or(0);
                    ssh_c(size, &name, &t)
                };
                if let Err(e) = c.download(&path, Path::new(&part), z, ev.arc()) { if e == "CANCELED" { l.remove(&part) } return Err(e) }
                let fin = l.free(&dir, &name)?;
                l.publish(&part, &fin)?;
                Ok(fin)
            }
        }
    })
}

/// Pede o cancelamento; o trabalho apaga o parcial e emite `canceled`. `false` = já terminou.
#[tauri::command]
pub fn xfer_cancel(job: String) -> bool {
    JOBS.lock().unwrap().get(&job).map(|c| c.store(true, Ordering::Relaxed)).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lc-xfer-t-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn s(p: &Path) -> String { p.to_string_lossy().into_owned() }
    fn yes(_: u64, _: u64) -> bool { true }

    #[test]
    fn nome_livre() {
        assert_eq!(numbered("a.txt", 0), "a.txt");
        assert_eq!(numbered("a.tar.gz", 2), "a.tar (2).gz");
        assert_eq!(numbered(".bashrc", 1), ".bashrc (1)");
        assert_eq!(numbered("pasta", 1), "pasta (1)");
        let d = tmp("free");
        fs::write(d.join("a.txt"), b"x").unwrap();
        fs::write(d.join("a (1).txt"), b"x").unwrap();
        assert_eq!(Fs::Local.free(&s(&d), "a.txt").unwrap(), s(&d.join("a (2).txt")));
        assert_eq!(Fs::Local.free(&s(&d), "b.txt").unwrap(), s(&d.join("b.txt")));
    }

    #[test]
    fn copia_publica_sem_sobrescrever() {
        let d = tmp("pub");
        fs::write(d.join("src.bin"), vec![7u8; 10_000]).unwrap();
        fs::create_dir(d.join("out")).unwrap();
        fs::write(d.join("out").join("src.bin"), b"antigo").unwrap();
        let (fin, sent) = copy(&mut Fs::Local, &s(&d.join("src.bin")), &mut Fs::Local, &s(&d.join("out")), "src.bin", Plan::of(4096), &yes).unwrap();
        assert_eq!((fin, sent), (s(&d.join("out").join("src (1).bin")), 10_000));
        assert_eq!(fs::read(d.join("out").join("src.bin")).unwrap(), b"antigo");
        assert!(!d.join("out").join(".src.bin.lcpart").exists());
    }

    #[test]
    fn retomada_so_reenvia_bloco_alterado() {
        let d = tmp("resume");
        let data: Vec<u8> = (0..3 * 4096 + 100).map(|i| (i * 31) as u8).collect();
        fs::write(d.join("f.bin"), &data).unwrap();
        fs::create_dir(d.join("out")).unwrap();
        // Parcial do mesmo tamanho com um byte trocado no bloco 1.
        let mut part = data.clone();
        part[4096 + 10] ^= 0xFF;
        fs::write(d.join("out").join(".f.bin.lcpart"), &part).unwrap();
        let (fin, sent) = copy(&mut Fs::Local, &s(&d.join("f.bin")), &mut Fs::Local, &s(&d.join("out")), "f.bin", Plan::of(4096), &yes).unwrap();
        assert_eq!(sent, 4096);
        assert_eq!(fs::read(fin).unwrap(), data);
    }

    #[test]
    fn faixas_seguem_os_limites() {
        let t = Tiers::default();
        assert_eq!((tier(10 << 20, &t), tier((10 << 20) + 1, &t), tier(1 << 30, &t), tier((1 << 30) + 1, &t)), (Tier::Small, Tier::Medium, Tier::Medium, Tier::Large));
        let t2 = Tiers { small_mb: 1, medium_mb: 2, rate_kbps: 5 };
        assert_eq!(tier(3 << 20, &t2), Tier::Large);
        assert_eq!(Plan::for_size(3 << 20, &t2), Plan { block: BIG_BLOCK, resume: true, rate: 5120 });
        assert!(!Plan::for_size(1, &t2).resume);
        assert!(ssh_c(3 << 20, "a.log", &t2) && !ssh_c(3 << 20, "a.mp4", &t2) && !ssh_c(1, "a.log", &t2));
    }

    #[test]
    fn compressao_por_extensao() {
        for n in ["a.txt", "b.RS", "c.exe", "d.dll", "e.json", "f.csv", "g.log", "h.xml", "i.html", "j.md", "k.svg", "l.sql", "Makefile"] { assert!(compressible(n), "{n}") }
        for n in ["a.jpg", "b.PNG", "c.gif", "d.webp", "e.mp4", "f.mkv", "g.mov", "h.mp3", "i.aac", "j.ogg", "k.zip", "l.7z", "m.tar.gz", "n.rar", "o.xz", "p.zst", "q.docx", "r.xlsx", "s.pptx", "t.pdf"] { assert!(!compressible(n), "{n}") }
    }

    #[test]
    fn limite_de_banda() {
        let d = tmp("rate");
        fs::write(d.join("f.bin"), vec![1u8; 40_000]).unwrap();
        let t0 = Instant::now();
        copy(&mut Fs::Local, &s(&d.join("f.bin")), &mut Fs::Local, &s(&d), "g.bin", Plan { block: 8192, resume: true, rate: 100_000 }, &yes).unwrap();
        let e = t0.elapsed();
        assert!(e >= Duration::from_millis(380) && e < Duration::from_millis(1500), "{e:?}");
    }

    #[test]
    fn download_sftp_so_rebaixa_bloco_alterado() {
        let d = tmp("sftpdown");
        let data: Vec<u8> = (0..200_000u32).map(|i| (i % 253) as u8).collect();
        let src = s(&d.join("f.bin"));
        fs::write(d.join("f.bin"), &data).unwrap();
        fs::create_dir(d.join("out")).unwrap();
        let mut part = data.clone();
        part[70_000] ^= 0xFF;
        fs::write(d.join("out").join(".f.bin.lcpart"), &part).unwrap();
        let mut sf = Fs::Sftp(sftp::fake::connect(), settings::SshServer { host: "127.0.0.1".into(), port: 1, ..Default::default() });
        let (fin, sent) = copy(&mut sf, &src, &mut Fs::Local, &s(&d.join("out")), "f.bin", Plan::of(65536), &yes).unwrap();
        assert_eq!(sent, 65536);
        assert_eq!(fs::read(fin).unwrap(), data);
    }

    #[test]
    fn retomada_por_sftp() {
        let d = tmp("sftp");
        let data: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        fs::write(d.join("f.bin"), &data).unwrap();
        fs::create_dir(d.join("out")).unwrap();
        fs::write(d.join("out").join(".f.bin.lcpart"), &data[..150_000]).unwrap();
        // `Fs::Sftp` com servidor falso; o SHA final cai na releitura (o servidor de teste não roda `ssh::exec`).
        let mut dst = Fs::Sftp(sftp::fake::connect(), settings::SshServer { host: "127.0.0.1".into(), port: 1, ..Default::default() });
        let out = s(&d.join("out")).replace('\\', "/");
        let (fin, sent) = copy(&mut Fs::Local, &s(&d.join("f.bin")), &mut dst, &out, "f.bin", Plan::of(65536), &yes).unwrap();
        assert_eq!(sent, 200_000 - 131_072, "dois blocos de 64 KiB já estavam no parcial");
        assert_eq!(fs::read(fin).unwrap(), data);
    }

    #[test]
    fn sha_divergente_e_erro() {
        let d = tmp("sha");
        fs::write(d.join("p"), b"abc").unwrap();
        assert_eq!(verify(&mut Fs::Local, &s(&d.join("p")), [0; 32]).unwrap_err(), "SHA_MISMATCH");
        assert!(!d.join("p").exists(), "parcial corrompido não fica para retomar");
        fs::write(d.join("p"), b"abc").unwrap();
        verify(&mut Fs::Local, &s(&d.join("p")), Sha256::digest(b"abc").into()).unwrap();
    }

    #[test]
    fn cancelar_apaga_parcial() {
        let d = tmp("cancel");
        fs::write(d.join("f.bin"), vec![1u8; 20_000]).unwrap();
        let r = copy(&mut Fs::Local, &s(&d.join("f.bin")), &mut Fs::Local, &s(&d), "g.bin", Plan::of(4096), &|done, _| done < 8192);
        assert_eq!(r.unwrap_err(), "CANCELED");
        assert!(!d.join(".g.bin.lcpart").exists());
        assert!(!d.join("g.bin").exists());
    }

    #[test]
    fn offsets_acima_de_64_gib() {
        let size = (70u64 << 30) + 5;
        assert_eq!(blocks(size, BLOCK), 70 * 1024 + 1);
        assert_eq!(span(70 * 1024, size, BLOCK), (70u64 << 30, 5));
        assert_eq!(span(65 * 1024, size, BLOCK), (65u64 << 30, BLOCK));
        assert_eq!(blocks(0, BLOCK), 0);
    }

    #[test]
    fn pasta_vai_como_zip_e_e_extraida() {
        let d = tmp("dir");
        let src = d.join("proj");
        fs::create_dir_all(src.join("sub")).unwrap();
        fs::write(src.join("a.txt"), b"a").unwrap();
        fs::write(src.join("sub").join("b.txt"), b"b").unwrap();
        fs::create_dir(d.join("out")).unwrap();
        fs::create_dir(d.join("out").join("proj")).unwrap();
        let fin = put(&src, &mut Fs::Local, &s(&d.join("out")), "t", &AtomicBool::new(false), &Tiers::default(), &yes).unwrap();
        assert_eq!(fin, s(&d.join("out").join("proj (1)")));
        assert_eq!(fs::read(d.join("out").join("proj (1)").join("sub").join("b.txt")).unwrap(), b"b");
        assert_eq!(fs::read_dir(d.join("out")).unwrap().count(), 2, "sem ZIP nem pasta temporária sobrando");
    }

    #[test]
    fn zip_rejeita_entrada_que_escapa() {
        let d = tmp("evil");
        let zp = d.join("e.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&zp).unwrap());
        z.start_file("ok.txt", zip::write::SimpleFileOptions::default()).unwrap();
        z.start_file("../fora.txt", zip::write::SimpleFileOptions::default()).unwrap();
        z.finish().unwrap();
        assert_eq!(unzip_safe(&zp, &d.join("x")).unwrap_err(), "UNSAFE_PATH");
        assert!(!d.join("x").exists() && !d.join("fora.txt").exists());
    }
}
