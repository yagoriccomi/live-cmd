//! Cliente SFTP v3 mínimo (draft-ietf-secsh-filexfer-02) sobre stdin/stdout do `ssh.exe -s -- host sftp`.
//! Síncrono: um pedido por vez, exceto leitura e escrita de bloco, que mandam vários pedidos antes de esperar.
use std::collections::HashMap;
use std::io::{Read, Write};

type R<T> = Result<T, String>;
const INIT: u8 = 1; const VERSION: u8 = 2; const OPEN: u8 = 3; const CLOSE: u8 = 4; const READ: u8 = 5; const WRITE: u8 = 6;
const OPENDIR: u8 = 11; const READDIR: u8 = 12; const REMOVE: u8 = 13; const MKDIR: u8 = 14;
#[allow(dead_code)] const RMDIR: u8 = 15;
const REALPATH: u8 = 16; const STAT: u8 = 17; const RENAME: u8 = 18;
const STATUS: u8 = 101; const HANDLE: u8 = 102; const DATA: u8 = 103; const NAME: u8 = 104; const ATTRS: u8 = 105;
/// Flags de `open`.
pub const F_READ: u32 = 1; pub const F_WRITE: u32 = 2; pub const F_CREAT: u32 = 8;
/// Maior READ/WRITE que todo servidor aceita (OpenSSH aceita mais; 32 KiB é o mínimo do rascunho).
const IO: usize = 32 * 1024;

#[derive(Debug, Default, Clone)]
pub struct Attrs { pub size: Option<u64>, pub perm: Option<u32>, pub mtime: Option<u32> }
impl Attrs { pub fn is_dir(&self) -> bool { self.perm.is_some_and(|p| p & 0o170000 == 0o040000) } }

pub struct Sftp { r: Box<dyn Read + Send>, w: Box<dyn Write + Send>, id: u32, child: Option<std::process::Child> }
impl Drop for Sftp { fn drop(&mut self) { if let Some(c) = &mut self.child { let _ = c.kill(); let _ = c.wait(); } } }

/// Leitor de campos SFTP (big-endian, strings com tamanho u32).
struct Buf<'a>(&'a [u8]);
impl Buf<'_> {
    fn take(&mut self, n: usize) -> R<&[u8]> {
        if self.0.len() < n { return Err("INVALID_MESSAGE".into()) }
        let (a, b) = self.0.split_at(n); self.0 = b; Ok(a)
    }
    fn u32(&mut self) -> R<u32> { Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap())) }
    fn u64(&mut self) -> R<u64> { Ok(u64::from_be_bytes(self.take(8)?.try_into().unwrap())) }
    fn bytes(&mut self) -> R<Vec<u8>> { let n = self.u32()? as usize; Ok(self.take(n)?.to_vec()) }
    fn str(&mut self) -> R<String> { Ok(String::from_utf8_lossy(&self.bytes()?).into_owned()) }
    fn attrs(&mut self) -> R<Attrs> {
        let f = self.u32()?;
        let size = if f & 1 != 0 { Some(self.u64()?) } else { None };
        if f & 2 != 0 { self.u64()?; }
        let perm = if f & 4 != 0 { Some(self.u32()?) } else { None };
        let mtime = if f & 8 != 0 { self.u32()?; Some(self.u32()?) } else { None };
        if f & 0x8000_0000 != 0 { for _ in 0..self.u32()? { self.bytes()?; self.bytes()?; } }
        Ok(Attrs { size, perm, mtime })
    }
}
fn put_str(v: &mut Vec<u8>, s: &[u8]) { v.extend((s.len() as u32).to_be_bytes()); v.extend(s); }
fn code(p: &[u8]) -> String {
    match Buf(p).u32() { Ok(0) => "OK", Ok(1) => "EOF", Ok(2) => "NOT_FOUND", Ok(3) => "DENIED", _ => "IO_ERROR" }.into()
}

impl Sftp {
    /// Abre a sessão (INIT/VERSION). Processo que sai ou responde outra coisa = servidor sem SFTP (`NO_SFTP`).
    pub fn new(r: Box<dyn Read + Send>, w: Box<dyn Write + Send>, child: Option<std::process::Child>) -> R<Self> {
        let mut s = Sftp { r, w, id: 0, child };
        s.send(INIT, &3u32.to_be_bytes()).map_err(|_| "NO_SFTP")?;
        match s.recv() { Ok((VERSION, _)) => Ok(s), _ => Err("NO_SFTP".into()) }
    }
    /// `ssh.exe` já com as opções do servidor: acrescenta `-s -- host sftp` (com `-s`, o último argumento é o subsistema).
    pub fn spawn(mut c: std::process::Command, host: &str) -> R<Self> {
        use std::process::Stdio;
        c.arg("-s").arg("--").arg(host).arg("sftp").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        let mut ch = c.spawn().map_err(|_| "IO_ERROR")?;
        let (w, r) = (ch.stdin.take().ok_or("IO_ERROR")?, ch.stdout.take().ok_or("IO_ERROR")?);
        Self::new(Box::new(r), Box::new(w), Some(ch))
    }
    fn send(&mut self, t: u8, body: &[u8]) -> std::io::Result<()> {
        let mut v = Vec::with_capacity(body.len() + 5);
        v.extend((body.len() as u32 + 1).to_be_bytes()); v.push(t); v.extend(body);
        self.w.write_all(&v)?; self.w.flush()
    }
    fn recv(&mut self) -> R<(u8, Vec<u8>)> {
        let e = |_| "NOT_CONNECTED".to_string();
        let mut n = [0; 4];
        self.r.read_exact(&mut n).map_err(e)?;
        let n = u32::from_be_bytes(n) as usize;
        if n == 0 || n > 4 << 20 { return Err("INVALID_MESSAGE".into()) }
        let mut v = vec![0; n];
        self.r.read_exact(&mut v).map_err(e)?;
        let t = v.remove(0);
        Ok((t, v))
    }
    /// Manda um pedido com id novo; devolve o id.
    fn ask(&mut self, t: u8, body: &[u8]) -> R<u32> {
        self.id = self.id.wrapping_add(1);
        let mut v = self.id.to_be_bytes().to_vec(); v.extend(body);
        self.send(t, &v).map_err(|_| "NOT_CONNECTED")?;
        Ok(self.id)
    }
    /// Respostas de `ids` (qualquer ordem): (tipo, corpo depois do id).
    fn answers(&mut self, ids: &[u32]) -> R<HashMap<u32, (u8, Vec<u8>)>> {
        let mut m = HashMap::new();
        while m.len() < ids.len() {
            let (t, p) = self.recv()?;
            let id = Buf(&p).u32()?;
            if ids.contains(&id) { m.insert(id, (t, p[4..].to_vec())); }
        }
        Ok(m)
    }
    fn call(&mut self, t: u8, body: &[u8]) -> R<(u8, Vec<u8>)> { let id = self.ask(t, body)?; Ok(self.answers(&[id])?.remove(&id).unwrap()) }
    fn ok(&mut self, t: u8, body: &[u8]) -> R<()> {
        match self.call(t, body)? { (STATUS, p) if code(&p) == "OK" => Ok(()), (STATUS, p) => Err(code(&p)), _ => Err("INVALID_MESSAGE".into()) }
    }
    fn path(p: &str) -> Vec<u8> { let mut v = vec![]; put_str(&mut v, p.as_bytes()); v }
    fn handle(&mut self, t: u8, body: &[u8]) -> R<Vec<u8>> {
        match self.call(t, body)? { (HANDLE, p) => Buf(&p).bytes(), (STATUS, p) => Err(code(&p)), _ => Err("INVALID_MESSAGE".into()) }
    }

    pub fn realpath(&mut self, p: &str) -> R<String> {
        match self.call(REALPATH, &Self::path(p))? { (NAME, b) => { let mut b = Buf(&b); b.u32()?; b.str() } (STATUS, b) => Err(code(&b)), _ => Err("INVALID_MESSAGE".into()) }
    }
    pub fn stat(&mut self, p: &str) -> R<Attrs> {
        match self.call(STAT, &Self::path(p))? { (ATTRS, b) => Buf(&b).attrs(), (STATUS, b) => Err(code(&b)), _ => Err("INVALID_MESSAGE".into()) }
    }
    pub fn open(&mut self, p: &str, flags: u32) -> R<Vec<u8>> {
        let mut b = Self::path(p); b.extend(flags.to_be_bytes()); b.extend(0u32.to_be_bytes());
        self.handle(OPEN, &b)
    }
    pub fn close(&mut self, h: &[u8]) -> R<()> { let mut b = vec![]; put_str(&mut b, h); self.ok(CLOSE, &b) }
    /// Lê até `len` bytes em `off` com vários READ em voo; menos bytes só no fim do arquivo.
    pub fn read_at(&mut self, h: &[u8], off: u64, len: usize) -> R<Vec<u8>> {
        let mut ids = vec![];
        for a in (0..len).step_by(IO) {
            let mut b = vec![]; put_str(&mut b, h); b.extend((off + a as u64).to_be_bytes()); b.extend(((len - a).min(IO) as u32).to_be_bytes());
            ids.push(self.ask(READ, &b)?);
        }
        let mut m = self.answers(&ids)?;
        let mut out = Vec::with_capacity(len);
        for id in ids {
            match m.remove(&id).unwrap() {
                (DATA, p) => { let d = Buf(&p).bytes()?; let short = d.len() < IO; out.extend(d); if short && out.len() < len { break } }
                (STATUS, p) if code(&p) == "EOF" => break,
                (STATUS, p) => return Err(code(&p)),
                _ => return Err("INVALID_MESSAGE".into()),
            }
        }
        Ok(out)
    }
    /// Grava `data` em `off` com vários WRITE em voo. Disco cheio chega como falha do servidor (`IO_ERROR`).
    pub fn write_at(&mut self, h: &[u8], off: u64, data: &[u8]) -> R<()> {
        let mut ids = vec![];
        for (i, c) in data.chunks(IO).enumerate() {
            let mut b = vec![]; put_str(&mut b, h); b.extend((off + (i * IO) as u64).to_be_bytes()); put_str(&mut b, c);
            ids.push(self.ask(WRITE, &b)?);
        }
        for (_, (t, p)) in self.answers(&ids)? {
            if t != STATUS { return Err("INVALID_MESSAGE".into()) }
            if code(&p) != "OK" { return Err(code(&p)) }
        }
        Ok(())
    }
    /// Entradas de `p` sem `.` e `..`.
    pub fn readdir(&mut self, p: &str) -> R<Vec<(String, Attrs)>> {
        let h = self.handle(OPENDIR, &Self::path(p))?;
        let mut b = vec![]; put_str(&mut b, &h);
        let mut out = vec![];
        let r = loop {
            match self.call(READDIR, &b)? {
                (NAME, p) => {
                    let mut q = Buf(&p);
                    for _ in 0..q.u32()? { let n = q.str()?; q.str()?; let a = q.attrs()?; if n != "." && n != ".." { out.push((n, a)); } }
                }
                (STATUS, p) if code(&p) == "EOF" => break Ok(out),
                (STATUS, p) => break Err(code(&p)),
                _ => break Err("INVALID_MESSAGE".into()),
            }
        };
        let _ = self.close(&h);
        r
    }
    pub fn mkdir(&mut self, p: &str) -> R<()> { let mut b = Self::path(p); b.extend(0u32.to_be_bytes()); self.ok(MKDIR, &b) }
    /// SFTP v3: falha se `to` existe (nunca sobrescreve).
    pub fn rename(&mut self, from: &str, to: &str) -> R<()> { let mut b = Self::path(from); put_str(&mut b, to.as_bytes()); self.ok(RENAME, &b) }
    pub fn remove(&mut self, p: &str) -> R<()> { self.ok(REMOVE, &Self::path(p)) }
    #[allow(dead_code)] // F5 (explorador) usa para apagar pasta.
    pub fn rmdir(&mut self, p: &str) -> R<()> { self.ok(RMDIR, &Self::path(p)) }
}

/// Servidor SFTP falso sobre um TCP local, servindo o disco deste PC: testa o cliente sem OpenSSH.
#[cfg(test)]
pub mod fake {
    use super::*;
    use std::{fs, net::{TcpListener, TcpStream}};

    pub fn connect() -> Sftp {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let a = l.local_addr().unwrap();
        std::thread::spawn(move || { let (s, _) = l.accept().unwrap(); serve(s) });
        let c = TcpStream::connect(a).unwrap();
        Sftp::new(Box::new(c.try_clone().unwrap()), Box::new(c), None).unwrap()
    }
    fn reply(w: &mut TcpStream, t: u8, id: u32, body: &[u8]) {
        let mut v = ((body.len() + 5) as u32).to_be_bytes().to_vec(); v.push(t); v.extend(id.to_be_bytes()); v.extend(body);
        let _ = w.write_all(&v);
    }
    fn st(e: Option<std::io::Error>) -> Vec<u8> {
        let c: u32 = match e { None => 0, Some(e) if e.kind() == std::io::ErrorKind::NotFound => 2, _ => 4 };
        let mut v = c.to_be_bytes().to_vec(); put_str(&mut v, b""); put_str(&mut v, b""); v
    }
    fn attrs(m: &fs::Metadata) -> Vec<u8> {
        let mut v = 5u32.to_be_bytes().to_vec(); v.extend(m.len().to_be_bytes());
        v.extend((if m.is_dir() { 0o040755u32 } else { 0o100644 }).to_be_bytes()); v
    }
    fn serve(mut s: TcpStream) {
        use std::os::windows::fs::FileExt;
        let mut files: HashMap<Vec<u8>, fs::File> = HashMap::new();
        let mut dirs: HashMap<Vec<u8>, Option<Vec<(String, fs::Metadata)>>> = HashMap::new();
        let mut n = 0u32;
        loop {
            let mut h = [0; 4];
            if s.read_exact(&mut h).is_err() { return }
            let mut v = vec![0; u32::from_be_bytes(h) as usize];
            s.read_exact(&mut v).unwrap();
            let t = v[0];
            if t == INIT { let mut b = 5u32.to_be_bytes().to_vec(); b.push(VERSION); b.extend(3u32.to_be_bytes()); s.write_all(&b).unwrap(); continue }
            let mut b = Buf(&v[1..]);
            let id = b.u32().unwrap();
            let (rt, body) = match t {
                OPEN => {
                    let (p, f) = (b.str().unwrap(), b.u32().unwrap());
                    match fs::OpenOptions::new().read(true).write(f & F_WRITE != 0).create(f & F_CREAT != 0).truncate(false).open(p) {
                        Ok(file) => { n += 1; files.insert(n.to_be_bytes().to_vec(), file); let mut r = vec![]; put_str(&mut r, &n.to_be_bytes()); (HANDLE, r) }
                        Err(e) => (STATUS, st(Some(e))),
                    }
                }
                OPENDIR => match fs::read_dir(b.str().unwrap()) {
                    Ok(d) => { n += 1; dirs.insert(n.to_be_bytes().to_vec(), Some(d.flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), e.metadata().unwrap())).collect())); let mut r = vec![]; put_str(&mut r, &n.to_be_bytes()); (HANDLE, r) }
                    Err(e) => (STATUS, st(Some(e))),
                },
                READDIR => match dirs.get_mut(&b.bytes().unwrap()).and_then(Option::take) {
                    Some(es) => { let mut r = (es.len() as u32).to_be_bytes().to_vec(); for (name, m) in es { put_str(&mut r, name.as_bytes()); put_str(&mut r, name.as_bytes()); r.extend(attrs(&m)); } (NAME, r) }
                    None => (STATUS, 1u32.to_be_bytes().iter().copied().chain(st(None)[4..].iter().copied()).collect()),
                },
                CLOSE => { let h = b.bytes().unwrap(); files.remove(&h); dirs.remove(&h); (STATUS, st(None)) }
                READ => {
                    let (h, off, len) = (b.bytes().unwrap(), b.u64().unwrap(), b.u32().unwrap());
                    let mut d = vec![0; len as usize];
                    let k = files[&h].seek_read(&mut d, off).unwrap();
                    if k == 0 { (STATUS, 1u32.to_be_bytes().iter().copied().chain(st(None)[4..].iter().copied()).collect()) } else { let mut r = vec![]; put_str(&mut r, &d[..k]); (DATA, r) }
                }
                WRITE => { let (h, off, d) = (b.bytes().unwrap(), b.u64().unwrap(), b.bytes().unwrap()); (STATUS, st(files[&h].seek_write(&d, off).err())) }
                STAT => match fs::metadata(b.str().unwrap()) { Ok(m) => (ATTRS, attrs(&m)), Err(e) => (STATUS, st(Some(e))) },
                REALPATH => { let p = b.str().unwrap(); let mut r = 1u32.to_be_bytes().to_vec(); put_str(&mut r, p.as_bytes()); put_str(&mut r, b""); r.extend(0u32.to_be_bytes()); (NAME, r) }
                MKDIR => (STATUS, st(fs::create_dir(b.str().unwrap()).err())),
                REMOVE => (STATUS, st(fs::remove_file(b.str().unwrap()).err())),
                RMDIR => (STATUS, st(fs::remove_dir(b.str().unwrap()).err())),
                RENAME => {
                    let (a, z) = (b.str().unwrap(), b.str().unwrap());
                    (STATUS, st(if fs::metadata(&z).is_ok() { Some(std::io::Error::other("existe")) } else { fs::rename(a, z).err() }))
                }
                _ => (STATUS, st(Some(std::io::Error::other("op")))),
            };
            reply(&mut s, rt, id, &body);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cliente_contra_servidor_falso() {
        let d = std::env::temp_dir().join(format!("lc-sftp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir(&d).unwrap();
        let p = |n: &str| d.join(n).to_string_lossy().into_owned();
        let mut s = fake::connect();
        s.mkdir(&p("sub")).unwrap();
        let h = s.open(&p("a.bin"), F_READ | F_WRITE | F_CREAT).unwrap();
        let data: Vec<u8> = (0..100_000u32).map(|i| i as u8).collect();
        s.write_at(&h, 0, &data).unwrap();
        assert_eq!(s.read_at(&h, 0, 200_000).unwrap(), data);
        assert_eq!(s.read_at(&h, 99_990, 10).unwrap(), &data[99_990..]);
        s.close(&h).unwrap();
        assert_eq!(s.stat(&p("a.bin")).unwrap().size, Some(100_000));
        assert!(s.stat(&p("sub")).unwrap().is_dir());
        assert_eq!(s.stat(&p("nada")).unwrap_err(), "NOT_FOUND");
        let mut names: Vec<_> = s.readdir(&d.to_string_lossy()).unwrap().into_iter().map(|e| e.0).collect();
        names.sort();
        assert_eq!(names, ["a.bin", "sub"]);
        assert!(s.rename(&p("a.bin"), &p("sub")).is_err(), "rename não sobrescreve");
        s.rename(&p("a.bin"), &p("b.bin")).unwrap();
        s.remove(&p("b.bin")).unwrap();
        s.rmdir(&p("sub")).unwrap();
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn sem_subsistema_vira_no_sftp() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let a = l.local_addr().unwrap();
        std::thread::spawn(move || drop(l.accept()));
        let c = std::net::TcpStream::connect(a).unwrap();
        assert_eq!(Sftp::new(Box::new(c.try_clone().unwrap()), Box::new(c), None).err().unwrap(), "NO_SFTP");
    }
}
