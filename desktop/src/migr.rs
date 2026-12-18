//! Manifesto da migração de projeto (ticket 054, SPEC-migracao-projeto §Manifesto).
//!
//! Aprovação da raiz de destino (057): local, por pasta canônica e por chave do par; a interface é do 059.
use serde_json::{json, Value};
use std::{fs, io, path::{Path, PathBuf}};

fn approval(state: &Path, peer: &[u8; 32], root: &Path) -> io::Result<(PathBuf, PathBuf)> {
    use sha2::{Digest, Sha256};
    use std::os::windows::ffi::OsStrExt;

    let root = root.canonicalize()?;
    if !root.is_dir() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "a raiz de migração deve ser uma pasta"));
    }
    let mut key = Sha256::new();
    key.update(peer);
    for unit in root.as_os_str().encode_wide() {
        key.update(unit.to_le_bytes());
    }
    let record = state.join("migration-approvals").join(format!("{:x}", key.finalize()));
    Ok((root, record))
}

/// Apenas para a interface local. `state` é o diretório privado de estado do host.
pub fn approve_root_local(state: &Path, peer: &[u8; 32], root: &Path) -> io::Result<()> {
    let (_, record) = approval(state, peer, root)?;
    fs::create_dir_all(record)
}

pub fn approved_root(state: &Path, peer: &[u8; 32], root: &Path) -> io::Result<PathBuf> {
    let (root, record) = approval(state, peer, root)?;
    match fs::symlink_metadata(record) {
        Ok(m) if m.is_dir() && !is_link(&m) => Ok(root),
        Ok(_) => Err(io::Error::new(io::ErrorKind::PermissionDenied, "raiz não aprovada para este dispositivo")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Err(io::Error::new(io::ErrorKind::PermissionDenied, "raiz não aprovada para este dispositivo")),
        Err(e) => Err(e),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry { pub rel_path: String, pub size_bytes: u64, pub sha256: String, pub mtime_ms: u64 }

#[derive(Debug, Default)]
pub struct Manifest {
    pub entries: Vec<Entry>,
    /// Raízes extras (worktrees de subagentes ativos, D2), cada uma com suas entradas, links e exclusões.
    pub extras: Vec<(PathBuf, Manifest)>,
    /// Pastas de build excluídas: (rel_path, bytes).
    pub excluded: Vec<(String, u64)>,
    /// Links e reparse points registrados e não seguidos.
    pub links: Vec<String>,
    pub head: Option<String>,
    pub branch: Option<String>,
    /// Worktrees fora da raiz que não viajam.
    pub not_taken: Vec<PathBuf>,
    /// Worktrees dentro da raiz: (rel_path, head, branch).
    pub worktrees: Vec<(String, String, Option<String>)>,
}

/// Pastas de build excluídas em qualquer nível (D1). `dist` só se o git a ignora; `build` só em qualquer nível abaixo de `android/`.
const BUILD_DIRS: [&str; 7] = ["target", "node_modules", ".gradle", ".expo", ".next", "__pycache__", ".venv"];

fn git_out(root: &Path, args: &[&str]) -> Option<String> {
    let o = std::process::Command::new("git").args(args).current_dir(root).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_owned())
}

fn is_link(m: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    m.file_type().is_symlink() || m.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
}

fn excluded(root: &Path, rel: &str, name: &str) -> bool {
    BUILD_DIRS.contains(&name)
        || (name == "build" && rel.rsplit('/').skip(1).any(|s| s == "android"))
        || (name == "dist" && std::process::Command::new("git").args(["check-ignore", "-q", rel]).current_dir(root).status().is_ok_and(|s| s.success()))
}

fn dir_size(p: &Path) -> u64 {
    fs::read_dir(p).into_iter().flatten().flatten().map(|e| match e.metadata() {
        Ok(m) if is_link(&m) => 0,
        Ok(m) if m.is_dir() => dir_size(&e.path()),
        Ok(m) => m.len(),
        Err(_) => 0,
    }).sum()
}

fn file_entry(p: &Path, rel: String, m: &fs::Metadata) -> io::Result<Entry> {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    io::copy(&mut fs::File::open(p)?, &mut h)?;
    let mtime_ms = m.modified()?.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    Ok(Entry { rel_path: rel, size_bytes: m.len(), sha256: crate::files::hex(&h.finalize()), mtime_ms })
}

/// ponytail: recursivo e sequencial, sem limite de profundidade; trocar por pilha explícita se surgir árvore patológica.
fn walk(root: &Path, dir: &Path, prefix: &str, out: &mut Manifest, entries: &mut Vec<Entry>) -> io::Result<()> {
    let mut list: Vec<_> = fs::read_dir(dir)?.collect::<io::Result<_>>()?;
    list.sort_by_key(|e| e.file_name());
    for e in list {
        let name = e.file_name().to_string_lossy().into_owned();
        let rel = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
        let m = fs::symlink_metadata(e.path())?;
        if is_link(&m) { out.links.push(rel); }
        else if m.is_dir() {
            if excluded(root, &rel, &name) { out.excluded.push((rel, dir_size(&e.path()))); }
            else { walk(root, &e.path(), &rel, out, entries)?; }
        } else { entries.push(file_entry(&e.path(), rel, &m)?); }
    }
    Ok(())
}

/// Varre `root` e as `extra_roots` passadas pelo chamador (D2: worktrees de subagentes ativos; nunca descobertas aqui).
pub fn build(root: &Path, extra_roots: &[PathBuf]) -> io::Result<Manifest> {
    let mut m = Manifest::default();
    let mut entries = Vec::new();
    walk(root, root, "", &mut m, &mut entries)?;
    m.entries = entries;
    for x in extra_roots {
        let (mut xm, mut e) = (Manifest::default(), Vec::new());
        walk(x, x, "", &mut xm, &mut e)?;
        xm.entries = e;
        m.extras.push((x.clone(), xm));
    }
    m.head = git_out(root, &["rev-parse", "HEAD"]);
    m.branch = git_out(root, &["symbolic-ref", "--short", "-q", "HEAD"]);
    let croot = fs::canonicalize(root)?;
    let cextra: Vec<_> = extra_roots.iter().filter_map(|p| fs::canonicalize(p).ok()).collect();
    for block in git_out(root, &["worktree", "list", "--porcelain"]).unwrap_or_default().split("

") {
        let field = |k: &str| block.lines().find_map(|l| l.strip_prefix(k)).map(str::to_owned);
        let Some(p) = field("worktree ") else { continue };
        let Ok(c) = fs::canonicalize(&p) else { continue };
        if c == croot { continue }
        if let Ok(rel) = c.strip_prefix(&croot) {
            let rel = rel.components().map(|x| x.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
            m.worktrees.push((rel, field("HEAD ").unwrap_or_default(), field("branch refs/heads/")));
        } else if !cextra.contains(&c) { m.not_taken.push(PathBuf::from(p)); }
    }
    Ok(m)
}

fn entries_json(m: &Manifest) -> Vec<Value> {
    let mut es: Vec<Value> = m.entries.iter().map(|e| json!({"rel_path": e.rel_path, "kind": "file", "size_bytes": e.size_bytes, "sha256": e.sha256, "mtime_ms": e.mtime_ms})).collect();
    es.extend(m.links.iter().map(|l| json!({"rel_path": l, "kind": "link"})));
    es
}

impl Manifest {
    /// JSON da SPEC §Manifesto. `chat` é `None` quando o chat não viaja.
    pub fn to_json(&self, migration_id: &str, root: &Path, chat: Option<Value>) -> Value {
        let entries = entries_json(self);
        let excl = |m: &Manifest| m.excluded.iter().map(|e| e.0.clone()).collect::<Vec<_>>();
        json!({
            "migration_id": migration_id,
            "v": 1,
            "root_name": root.file_name().map(|n| n.to_string_lossy()),
            "src_root": root.to_string_lossy(),
            "git": {
                "head": self.head, "branch": self.branch,
                "worktrees": self.worktrees.iter().map(|(r, h, b)| json!({"rel_path": r, "head": h, "branch": b})).collect::<Vec<_>>(),
            },
            "excluded_dirs": excl(self),
            // ponytail: `agent` da spec fica para o chamador (D2); entradas de cada raiz extra vão aninhadas aqui.
            "extra_roots": self.extras.iter().map(|(p, x)| json!({"src_path": p.to_string_lossy(), "entries": entries_json(x), "excluded_dirs": excl(x)})).collect::<Vec<_>>(),
            "chat": chat,
            "entries": entries,
        })
    }
}

/// SHA-256 do manifesto inteiro (bytes do `serde_json::to_vec`).
pub fn sha256(manifest: &Value) -> String {
    use sha2::Digest;
    crate::files::hex(&sha2::Sha256::digest(serde_json::to_vec(manifest).unwrap_or_default()))
}

/// Quietude no fim da cópia (SPEC §Pré-condição): `rel_path` cujo tamanho ou `mtime` mudou desde o manifesto.
/// `mtime_ms == 0` (sem registro) compara só o tamanho.
pub fn changed(root: &Path, entries: &[Entry]) -> Vec<String> {
    entries.iter().filter(|e| {
        let Ok(m) = fs::symlink_metadata(root.join(&e.rel_path)) else { return true };
        let ms = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
        m.len() != e.size_bytes || (e.mtime_ms != 0 && ms != e.mtime_ms)
    }).map(|e| e.rel_path.clone()).collect()
}

/// Páginas de até 1000 itens ou 48 KiB (C4 §8A). Item maior que 48 KiB vai sozinho.
pub fn pages(items: &[Value]) -> Vec<Vec<Value>> {
    let mut out: Vec<Vec<Value>> = vec![];
    let mut bytes = 0;
    for v in items {
        let n = v.to_string().len() + 1;
        match out.last_mut() {
            Some(p) if p.len() < 1000 && bytes + n <= 48 * 1024 - 1 => { bytes += n; p.push(v.clone()); }
            _ => { bytes = n + 1; out.push(vec![v.clone()]); }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("migr-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }
    #[test]
    fn aprovacao_local_persiste_por_par_e_raiz_canonica() {
        let base = tmp("057-aprovacao");
        let state = base.join("state");
        let root = base.join("destino");
        let other = base.join("outra");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&other).unwrap();
        let peer = [7; 32];
        assert_eq!(approved_root(&state, &peer, &root).unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        approve_root_local(&state, &peer, &root).unwrap();
        approve_root_local(&state, &peer, &root).unwrap();
        assert_eq!(approved_root(&state, &peer, &root.join(".")).unwrap(), root.canonicalize().unwrap());
        assert_eq!(approved_root(&state, &peer, &other).unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(approved_root(&state, &[8; 32], &root).unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        fs::remove_dir_all(base).unwrap();
    }

    fn put(root: &Path, rel: &str, body: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, body).unwrap();
    }
    fn git(root: &Path, args: &[&str]) {
        assert!(Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]).args(args).current_dir(root).output().unwrap().status.success(), "{args:?}");
    }
    fn rels(m: &Manifest) -> Vec<String> { m.entries.iter().map(|e| e.rel_path.clone()).collect() }

    #[test]
    fn exclui_build_e_leva_ignorado_e_nao_versionado() {
        let r = tmp("u1");
        git(&r, &["init", "-q", "-b", "main"]);
        put(&r, ".gitignore", ".env\ndist/\n");
        put(&r, "src/x.rs", "fn main(){}");
        git(&r, &["add", "."]);
        git(&r, &["commit", "-qm", "i"]);
        put(&r, ".env", "SEGREDO=1");
        put(&r, "solto.txt", "nao versionado");
        for d in ["target/a", "a/node_modules/b", ".gradle/c", "android/build/d", ".expo/e", ".next/f", "p/__pycache__/g", ".venv/h", "dist/i"] { put(&r, d, "xx"); }
        put(&r, "build/fica", "1");
        put(&r, "src/build/fica", "1");
        put(&r, "android/app/build/sai", "1");
        let m = build(&r, &[]).unwrap();
        let v = rels(&m);
        for want in [".env", "src/x.rs", "solto.txt", "build/fica", "src/build/fica", ".git/HEAD"] { assert!(v.contains(&want.to_string()), "falta {want}: {v:?}"); }
        assert!(!v.iter().any(|p| p.starts_with("android/app/build")), "{v:?}");
        assert!(v.iter().all(|p| !p.starts_with("target") && !p.contains("node_modules") && !p.starts_with(".gradle") && !p.starts_with("android/build") && !p.starts_with(".expo") && !p.starts_with(".next") && !p.contains("__pycache__") && !p.starts_with(".venv") && !p.starts_with("dist/")), "{v:?}");
        let ex: Vec<_> = m.excluded.iter().map(|e| e.0.as_str()).collect();
        assert!(ex.contains(&"target") && ex.contains(&"a/node_modules") && ex.contains(&"android/build") && ex.contains(&"dist"), "{ex:?}");
        assert_eq!(m.excluded.iter().find(|e| e.0 == "target").unwrap().1, 2);
        assert_eq!(m.branch.as_deref(), Some("main"));
        assert_eq!(m.head.as_ref().map(|h| h.len()), Some(40));
        fs::remove_dir_all(&r).unwrap();
    }

    #[test]
    fn dist_nao_ignorado_viaja() {
        let r = tmp("dist");
        git(&r, &["init", "-q"]);
        put(&r, "dist/app.js", "x");
        let m = build(&r, &[]).unwrap();
        assert!(rels(&m).contains(&"dist/app.js".to_string()));
        assert!(m.excluded.is_empty());
        fs::remove_dir_all(&r).unwrap();
    }

    #[test]
    fn hash_tamanho_e_barra() {
        let r = tmp("hash");
        put(&r, "a/b/c.txt", "abc");
        let m = build(&r, &[]).unwrap();
        let e = m.entries.iter().find(|e| e.rel_path == "a/b/c.txt").expect("rel com /");
        assert_eq!(e.size_bytes, 3);
        assert_eq!(e.sha256, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert!(e.mtime_ms > 0);
        fs::remove_dir_all(&r).unwrap();
    }

    #[test]
    fn raizes_extras_e_worktree_de_fora() {
        let r = tmp("wt");
        let fora = tmp("wt-fora");
        let ativo = tmp("wt-ativo");
        fs::remove_dir_all(&fora).unwrap();
        fs::remove_dir_all(&ativo).unwrap();
        git(&r, &["init", "-q", "-b", "main"]);
        put(&r, "a.txt", "1");
        git(&r, &["add", "."]);
        git(&r, &["commit", "-qm", "i"]);
        git(&r, &["worktree", "add", "-q", fora.to_str().unwrap()]);
        git(&r, &["worktree", "add", "-q", ativo.to_str().unwrap()]);
        put(&ativo, "novo/z.txt", "z");
        let m = build(&r, &[ativo.clone()]).unwrap();
        assert_eq!(m.extras.len(), 1);
        assert!(m.extras[0].1.entries.iter().any(|e| e.rel_path == "novo/z.txt"));
        let nt: Vec<_> = m.not_taken.iter().map(|p| fs::canonicalize(p).unwrap()).collect();
        assert!(nt.contains(&fs::canonicalize(&fora).unwrap()), "{nt:?}");
        assert!(!nt.contains(&fs::canonicalize(&ativo).unwrap()));
        for p in [&r, &fora, &ativo] { let _ = fs::remove_dir_all(p); }
    }
    #[test]
    fn json_do_manifesto() {
        let r = tmp("json");
        git(&r, &["init", "-q", "-b", "main"]);
        put(&r, "a.txt", "abc");
        git(&r, &["add", "."]);
        git(&r, &["commit", "-qm", "i"]);
        git(&r, &["worktree", "add", "-q", "-b", "wt", r.join("wts/x").to_str().unwrap()]);
        let mut m = build(&r, &[]).unwrap();
        m.links.push("lnk".into());
        let chat = serde_json::json!({"folder": "f", "file": "u.jsonl", "size_bytes": 0, "sha256": "x"});
        let j = m.to_json("mid", &r, Some(chat.clone()));
        assert_eq!(j["migration_id"], "mid");
        assert_eq!(j["v"], 1);
        assert_eq!(j["root_name"], r.file_name().unwrap().to_str().unwrap());
        assert_eq!(j["src_root"], r.to_str().unwrap());
        assert_eq!(j["chat"], chat);
        assert_eq!(j["git"]["branch"], "main");
        let wt = &j["git"]["worktrees"][0];
        assert_eq!(wt["rel_path"], "wts/x");
        assert_eq!(wt["branch"], "wt");
        assert_eq!(wt["head"], j["git"]["head"]);
        let es = j["entries"].as_array().unwrap();
        assert!(es.iter().any(|e| e["rel_path"] == "a.txt" && e["kind"] == "file" && e["size_bytes"] == 3));
        assert!(es.iter().any(|e| e["rel_path"] == "lnk" && e["kind"] == "link"));
        assert_eq!(m.to_json("mid", &r, None)["chat"], serde_json::Value::Null);
        assert_eq!(sha256(&j).len(), 64);
        assert_ne!(sha256(&j), sha256(&m.to_json("outro", &r, None)));
        let _ = Command::new("git").args(["worktree", "remove", "--force", "wts/x"]).current_dir(&r).output();
        let _ = fs::remove_dir_all(&r);
    }

    #[test]
    fn raiz_extra_guarda_links_e_exclusoes() {
        let r = tmp("xr_main");
        let x = tmp("xr_extra");
        put(&r, "a.txt", "a");
        put(&x, "b.txt", "b");
        put(&x, "android/build/o.bin", "zz");
        let st = Command::new("cmd").args(["/C", "mklink", "/J", x.join("jx").to_str().unwrap(), x.join("android").to_str().unwrap()]).output().unwrap();
        assert!(st.status.success());
        let j = build(&r, &[x.clone()]).unwrap().to_json("m", &r, None);
        let es = j["entries"].as_array().unwrap();
        assert!(es.iter().all(|e| e["rel_path"] != "jx"), "{es:?}");
        assert_eq!(j["excluded_dirs"], serde_json::json!([]));
        let xr = &j["extra_roots"][0];
        assert!(xr["entries"].as_array().unwrap().iter().any(|e| e["rel_path"] == "jx" && e["kind"] == "link"), "{xr}");
        assert_eq!(xr["excluded_dirs"], serde_json::json!(["android/build"]));
        for p in [&r, &x] { let _ = fs::remove_dir_all(p); }
    }

    #[test]
    fn paginas_1000_ou_48k() {
        let v: Vec<_> = (0..2500).map(|i| serde_json::json!({"i": i})).collect();
        let p = pages(&v);
        assert_eq!(p.iter().map(Vec::len).collect::<Vec<_>>(), [1000, 1000, 500]);
        let big: Vec<_> = (0..10).map(|_| serde_json::json!("x".repeat(10_000))).collect();
        let p = pages(&big);
        assert!(p.len() > 2 && p.iter().all(|q| serde_json::to_vec(q).unwrap().len() <= 48 * 1024));
        assert_eq!(p.concat(), big);
    }
}
