//! Controles de migração no `file-channel` (ticket 057, SPEC-migracao-projeto §Protocolo).
//!
//! `migration_open` exige aprovação local por (raiz canônica, chave do par); o caminho pedido é só sugestão.
//! Os arquivos chegam pelo upload da C4 dentro de `<raiz>.live-cmd-migr/<id>/staging/`; `migration_commit`
//! confere o SHA de cada um e só então faz a troca atômica (056). Nada do par vira caminho sem `rel_ok`.
use super::*;
use crate::migr_apply as ap;

pub(super) struct Mig { owner: Pk, root: PathBuf, entries: Vec<(String, u64, [u8; 32])>, fids: HashMap<String, Fid> }

/// Existe e não é link nenhum componente de `root` até `p`; componentes ainda inexistentes são aceitos.
fn no_links_existing(root: &Path, p: &Path) -> bool {
    let Ok(rest) = p.strip_prefix(root) else { return false };
    let mut q = root.to_path_buf();
    for c in rest.components() {
        q.push(c);
        match fs::symlink_metadata(&q) { Ok(m) if is_link(&m) => return false, Ok(_) => {}, Err(_) => return true }
    }
    true
}

fn file_sha(p: &Path) -> Option<[u8; 32]> {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    io::copy(&mut fs::File::open(p).ok()?, &mut h).ok()?;
    Some(h.finalize().into())
}

impl Files {
    fn mig(&mut self, pk: &Pk, mid: &Fid) -> R<&mut Mig> { self.m.get_mut(mid).filter(|m| m.owner == *pk).ok_or(NotFound) }

    /// Arquivo já em staging com tamanho e SHA do manifesto.
    fn staged(root: &Path, id: &str, rel: &str, size: u64, sha: &[u8; 32]) -> bool {
        let p = rel_dir(&ap::staging(root, id), rel);
        fs::symlink_metadata(&p).is_ok_and(|m| m.is_file() && !is_link(&m) && m.len() == size) && file_sha(&p).as_ref() == Some(sha)
    }

    pub(super) fn migr_open(&mut self, pk: &Pk, mid: Fid, root: &str) -> R<Value> {
        // Sem aprovação local para este par e esta pasta: nega (inclusive na retomada, que reabre por aqui).
        let root = crate::migr::approved_root(&self.data_dir, pk, Path::new(root)).map_err(|_| Unauthorized)?;
        let keep = self.m.remove(&mid).filter(|m| m.owner == *pk && m.root == root);
        let (entries, fids) = keep.map(|m| (m.entries, m.fids)).unwrap_or_default();
        self.m.insert(mid, Mig { owner: *pk, root: root.clone(), entries, fids });
        Ok(json!({"type":"migration_open_ok","migration_id":uuid_str(&mid),"root":root.to_string_lossy()}))
    }

    /// Página do manifesto; devolve o que ainda falta em staging (com o `file_id` parcial, para `file_resume`).
    pub(super) fn migr_entries(&mut self, pk: &Pk, mid: Fid, es: Vec<(String, u64, [u8; 32])>) -> R<Value> {
        let live: Vec<Fid> = self.t.keys().copied().collect();
        let m = self.mig(pk, &mid)?;
        for e in es {
            if m.entries.iter().any(|x| key(&x.0) == key(&e.0)) { return Err(InvalidMessage); }
            m.entries.push(e);
        }
        if m.entries.len() > 1_000_000 { return Err(LimitExceeded); }
        let (root, id) = (m.root.clone(), uuid_str(&mid));
        let missing: Vec<Value> = m.entries.iter().filter(|(r, n, s)| !Self::staged(&root, &id, r, *n, s)).map(|(r, ..)| {
            let fid = m.fids.get(r).filter(|f| live.contains(f)).map(uuid_str);
            json!({"rel_path": r, "file_id": fid})
        }).collect();
        Ok(json!({"type":"migration_entries_ok","migration_id":id,"missing":missing}))
    }

    /// `file_upload_init` com `migration_id`: destino é o staging da migração, nunca a raiz.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn migr_up(&mut self, conn: ConnId, pk: &Pk, fid: Fid, mid: Fid, rel: &str, size: u64, sha: [u8; 32], zstd: bool, now: u64) -> R<(Value, Vec<Value>)> {
        let m = self.mig(pk, &mid)?;
        if !m.entries.iter().any(|e| e.0 == rel && e.1 == size && e.2 == sha) { return Err(InvalidMessage); }
        let (base, st) = (ap::sibling(&m.root, ".live-cmd-migr"), ap::staging(&m.root, &uuid_str(&mid)));
        let p = rel_dir(&st, rel);
        let (dir, name) = (p.parent().ok_or(InvalidMessage)?.to_path_buf(), p.file_name().ok_or(InvalidMessage)?.to_string_lossy().into_owned());
        if !no_links_existing(&base, &dir) { return Err(Unauthorized); }
        fs::create_dir_all(&dir).map_err(|e| io_code(&e))?;
        if !no_links(&base, &dir) { return Err(Unauthorized); }
        m.fids.insert(rel.to_owned(), fid);
        let r = self.upload_init(conn, pk, fid, name, Some(dir), size, true, sha, now)?;
        if let Some(t) = self.t.get_mut(&fid) { t.zstd = zstd; }
        Ok(r)
    }

    /// Confere todo o staging e aplica a troca. Qualquer falta ou SHA divergente: nada muda na raiz.
    pub(super) fn migr_commit(&mut self, pk: &Pk, mid: Fid) -> R<Value> {
        let m = self.mig(pk, &mid)?;
        let (root, id) = (m.root.clone(), uuid_str(&mid));
        for (r, n, s) in &m.entries {
            if !Self::staged(&root, &id, r, *n, s) { return Err(HashMismatch); }
            if !no_links_existing(&root, &rel_dir(&root, r)) { return Err(Unauthorized); }
        }
        let man: Vec<crate::migr::Entry> = m.entries.iter().map(|(r, n, s)| crate::migr::Entry { rel_path: r.clone(), size_bytes: *n, sha256: hex(s), mtime_ms: 0 }).collect();
        let dest = crate::migr::build(&root, &[]).map_err(|e| io_code(&e))?;
        let steps = ap::plan(&man, &dest.entries);
        let backed = steps.iter().any(|s| matches!(s.1, ap::Step::Backup | ap::Step::BackupPlace));
        let bk = ap::apply(&root, &id, &steps, &ap::stamp(std::time::SystemTime::now())).map_err(|e| io_code(&e))?;
        self.m.remove(&mid);
        let bk = backed.then(|| bk.to_string_lossy().into_owned());
        Ok(json!({"type":"migration_commit_ok","migration_id":id,"backup_path":bk}))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::*;
    use super::*;
    use std::process::Command;

    const OTHER: Pk = [9; 32];
    fn r(f: &mut Files, pk: &Pk, v: Value) -> R<(Value, Vec<Value>)> {
        let Control::Request { req, .. } = parse(v).map_err(|_| InvalidMessage)? else { panic!() };
        // Erro não fatal volta como `{"type":"error"}`; no teste vira `Err`.
        let v = f.request(1, pk, req, None, NOW)?;
        if v.0["type"] == "error" { return Err(Error::from_code(v.0["code"].as_str().unwrap()).unwrap()) }
        Ok(v)
    }
    fn git(d: &Path, a: &[&str]) -> String {
        let o = Command::new("git").arg("-C").arg(d).args(a).output().unwrap();
        String::from_utf8(o.stdout).unwrap()
    }
    fn ents(src: &Path) -> Vec<Value> {
        crate::migr::build(src, &[]).unwrap().entries.iter().map(|e| json!({"rel_path":e.rel_path,"size_bytes":e.size_bytes.to_string(),"sha256":e.sha256})).collect()
    }
    fn open(f: &mut Files, pk: &Pk, mid: &Fid, dst: &Path) -> R<(Value, Vec<Value>)> {
        r(f, pk, json!({"type":"migration_open","migration_id":uuid_str(mid),"root":dst.to_str()}))
    }
    fn page(f: &mut Files, mid: &Fid, es: Vec<Value>) -> Vec<Value> {
        let v = r(f, &PK, json!({"type":"migration_entries","migration_id":uuid_str(mid),"entries":es})).unwrap().0;
        v["missing"].as_array().unwrap().clone()
    }
    /// Envia `rel` de `src` pelo upload de migração; `upto` corta depois de k chunks. Devolve chunks enviados.
    fn up(f: &mut Files, mid: &Fid, src: &Path, rel: &str, resume: Option<Fid>, upto: Option<u32>) -> (Fid, u32) {
        let data = fs::read(rel_dir(src, rel)).unwrap();
        let (fid, ok) = match resume {
            Some(fid) => (fid, r(f, &PK, json!({"type":"file_resume","file_id":uuid_str(&fid)})).unwrap().0),
            None => { let fid = new_fid(); (fid, r(f, &PK, json!({"type":"file_upload_init","file_id":uuid_str(&fid),"migration_id":uuid_str(mid),"rel_path":rel,
                "size_bytes":data.len().to_string(),"chunk_size":65536,"total_chunks":total_chunks(data.len() as u64),"sha256":hex(&sha(&data))})).unwrap().0) }
        };
        let mut n = 0;
        for rg in ok["missing"]["ranges"].as_array().unwrap() {
            for i in rg[0].as_u64().unwrap() as u32..rg[1].as_u64().unwrap() as u32 {
                if upto == Some(n) { f.tick(NOW + 100); f.disconnect(1, NOW + 200); return (fid, n) }
                send(f, fid, i, piece(&data, i), NOW).unwrap();
                n += 1;
            }
        }
        f.tick(NOW + 100);
        (fid, n)
    }
    fn all(f: &mut Files, mid: &Fid, src: &Path) {
        for m in page(f, mid, ents(src)) { up(f, mid, src, m["rel_path"].as_str().unwrap(), None, None); }
    }
    fn repo(d: &Path) {
        fs::create_dir_all(d.join("src")).unwrap();
        fs::write(d.join("a.txt"), b"um").unwrap();
        fs::write(d.join("src/b.rs"), vec![7u8; 200_000]).unwrap();
        git(d, &["init", "-q"]);
        git(d, &["-c", "user.email=t@t", "-c", "user.name=t", "add", "."]);
        git(d, &["-c", "user.email=t@t", "-c", "user.name=t", "commit", "-qm", "x"]);
    }

    /// Sem aprovação: nega; aprovação de outro par ou de outra pasta não vale.
    #[test] fn sem_aprovacao_nega() {
        let d = tmp();
        let mut f = files(&d);
        let (dst, outra) = (d.0.join("dst"), d.0.join("outra"));
        fs::create_dir_all(&dst).unwrap();
        fs::create_dir_all(&outra).unwrap();
        let mid = new_fid();
        assert_eq!(open(&mut f, &PK, &mid, &dst).unwrap_err(), Unauthorized);
        crate::migr::approve_root_local(f.data_dir(), &OTHER, &dst).unwrap();
        crate::migr::approve_root_local(f.data_dir(), &PK, &outra).unwrap();
        assert_eq!(open(&mut f, &PK, &mid, &dst).unwrap_err(), Unauthorized);
        // `..` no caminho do par: recusado no parse, mesmo com a pasta aprovada.
        crate::migr::approve_root_local(f.data_dir(), &PK, &dst).unwrap();
        assert!(open(&mut f, &PK, &mid, &outra.join("..").join("dst")).is_err());
        assert!(open(&mut f, &PK, &mid, &dst).is_ok());
        assert_eq!(r(&mut f, &OTHER, json!({"type":"migration_commit","migration_id":uuid_str(&mid)})).unwrap_err(), NotFound);
    }

    /// `rel_path` com `..` ou link no staging/raiz: recusado, nada escrito fora.
    #[test] fn caminho_do_par_nao_escapa() {
        let _heavy = crate::tests::HEAVY.blocking_lock(); // lança git/cmd: não disputar com os testes de pipe
        let d = tmp();
        let mut f = files(&d);
        let dst = d.0.join("dst");
        fs::create_dir_all(&dst).unwrap();
        crate::migr::approve_root_local(f.data_dir(), &PK, &dst).unwrap();
        let mid = new_fid();
        open(&mut f, &PK, &mid, &dst).unwrap();
        let bad = json!({"type":"migration_entries","migration_id":uuid_str(&mid),"entries":[{"rel_path":"../fora.txt","size_bytes":"1","sha256":hex(&sha(b"x"))}]});
        assert!(r(&mut f, &PK, bad).is_err());
        // Junção na raiz de destino apontando para fora: o commit recusa.
        let fora = d.0.join("fora");
        fs::create_dir_all(&fora).unwrap();
        Command::new("cmd").args(["/C", "mklink", "/J"]).arg(dst.join("j")).arg(&fora).output().unwrap();
        let src = d.0.join("src");
        fs::create_dir_all(src.join("j")).unwrap();
        fs::write(src.join("j/x.txt"), b"x").unwrap();
        all(&mut f, &mid, &src);
        assert_eq!(r(&mut f, &PK, json!({"type":"migration_commit","migration_id":uuid_str(&mid)})).unwrap_err(), Unauthorized);
        assert!(fs::read_dir(&fora).unwrap().next().is_none(), "nada escrito fora da raiz");
    }

    /// Host antigo: `migration_*` é tipo desconhecido (`INVALID_MESSAGE`); este host aceita o parse.
    #[test] fn controle_desconhecido_em_host_antigo() {
        let v = json!({"type":"migration_open","migration_id":uuid_str(&new_fid()),"root":"C:/x"});
        assert!(parse(v.clone()).is_ok());
        let mut old = v; old["type"] = "migration_x".into();
        assert_eq!(parse(old).unwrap_err(), InvalidMessage);
    }

    /// I1. Ida completa: mesmos arquivos e SHAs; `git status` e HEAD iguais.
    #[test] fn i1_ida_completa() {
        let _heavy = crate::tests::HEAVY.blocking_lock(); // lança git/cmd: não disputar com os testes de pipe
        let d = tmp();
        let mut f = files(&d);
        let (src, dst) = (d.0.join("a"), d.0.join("b"));
        repo(&src);
        fs::create_dir_all(&dst).unwrap();
        crate::migr::approve_root_local(f.data_dir(), &PK, &dst).unwrap();
        let mid = new_fid();
        open(&mut f, &PK, &mid, &dst).unwrap();
        all(&mut f, &mid, &src);
        let v = r(&mut f, &PK, json!({"type":"migration_commit","migration_id":uuid_str(&mid)})).unwrap().0;
        assert_eq!(v["backup_path"], Value::Null);
        assert_eq!(ents(&dst), ents(&src));
        assert_eq!(git(&dst, &["status", "--porcelain"]), git(&src, &["status", "--porcelain"]));
        assert_eq!(git(&dst, &["rev-parse", "HEAD"]), git(&src, &["rev-parse", "HEAD"]));
    }

    /// I2. Volta com destino alterado: o arquivo do destino vai ao backup e o relatório traz o caminho.
    #[test] fn i2_volta_com_backup() {
        let _heavy = crate::tests::HEAVY.blocking_lock(); // lança git/cmd: não disputar com os testes de pipe
        let d = tmp();
        let mut f = files(&d);
        let (src, dst) = (d.0.join("a"), d.0.join("b"));
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dst).unwrap();
        fs::write(src.join("x.txt"), b"versao de B").unwrap();
        fs::write(dst.join("x.txt"), b"alterado em A").unwrap();
        crate::migr::approve_root_local(f.data_dir(), &PK, &dst).unwrap();
        let mid = new_fid();
        open(&mut f, &PK, &mid, &dst).unwrap();
        all(&mut f, &mid, &src);
        let v = r(&mut f, &PK, json!({"type":"migration_commit","migration_id":uuid_str(&mid)})).unwrap().0;
        let bk = PathBuf::from(v["backup_path"].as_str().expect("relatório traz o backup"));
        assert_eq!(fs::read(bk.join("x.txt")).unwrap(), b"alterado em A");
        assert_eq!(fs::read(dst.join("x.txt")).unwrap(), b"versao de B");
    }

    /// I3. Queda no meio: a nova tentativa envia só os chunks que faltam; sem aprovação, a retomada é negada.
    #[test] fn i3_retomada_envia_so_o_que_falta() {
        let _heavy = crate::tests::HEAVY.blocking_lock(); // lança git/cmd: não disputar com os testes de pipe
        let d = tmp();
        let mut f = files(&d);
        let (src, dst) = (d.0.join("a"), d.0.join("b"));
        repo(&src);
        fs::create_dir_all(&dst).unwrap();
        crate::migr::approve_root_local(f.data_dir(), &PK, &dst).unwrap();
        let mid = new_fid();
        open(&mut f, &PK, &mid, &dst).unwrap();
        let miss = page(&mut f, &mid, ents(&src));
        let total: u32 = miss.iter().map(|m| total_chunks(fs::metadata(rel_dir(&src, m["rel_path"].as_str().unwrap())).unwrap().len()) as u32).sum();
        // `src/b.rs` tem 4 chunks: cai depois de 2.
        let (fid, sent1) = up(&mut f, &mid, &src, "src/b.rs", None, Some(2));
        assert_eq!(sent1, 2);
        // Retomada: reabre (aprovação conferida de novo) e o manifesto devolve o file_id parcial.
        open(&mut f, &PK, &mid, &dst).unwrap();
        let miss = page(&mut f, &mid, vec![]);
        let b = miss.iter().find(|m| m["rel_path"] == "src/b.rs").unwrap();
        assert_eq!(b["file_id"].as_str(), Some(uuid_str(&fid).as_str()));
        let mut sent2 = 0;
        for m in &miss {
            let rel = m["rel_path"].as_str().unwrap();
            let resume = m["file_id"].as_str().and_then(uuid_v4_lower);
            sent2 += up(&mut f, &mid, &src, rel, resume, None).1;
        }
        assert_eq!(sent1 + sent2, total, "nenhum chunk reenviado");
        r(&mut f, &PK, json!({"type":"migration_commit","migration_id":uuid_str(&mid)})).unwrap();
        assert_eq!(ents(&dst), ents(&src));
        // Aprovação revogada: a próxima retomada é negada.
        fs::remove_dir_all(f.data_dir().join("migration-approvals")).unwrap();
        assert_eq!(open(&mut f, &PK, &mid, &dst).unwrap_err(), Unauthorized);
    }

    /// I4. Arquivo mudou na origem durante a cópia: o commit falha e a raiz do destino fica intacta.
    #[test] fn i4_origem_mudou_raiz_intacta() {
        let _heavy = crate::tests::HEAVY.blocking_lock(); // lança git/cmd: não disputar com os testes de pipe
        let d = tmp();
        let mut f = files(&d);
        let (src, dst) = (d.0.join("a"), d.0.join("b"));
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dst).unwrap();
        fs::write(src.join("x.txt"), b"antes").unwrap();
        fs::write(dst.join("x.txt"), b"de B").unwrap();
        crate::migr::approve_root_local(f.data_dir(), &PK, &dst).unwrap();
        let mid = new_fid();
        open(&mut f, &PK, &mid, &dst).unwrap();
        let es = ents(&src);
        page(&mut f, &mid, es.clone());
        // Origem muda entre o manifesto e o envio: o upload não casa com o manifesto.
        fs::write(src.join("x.txt"), b"depois!").unwrap();
        let data = fs::read(src.join("x.txt")).unwrap();
        let fid = new_fid();
        let init = json!({"type":"file_upload_init","file_id":uuid_str(&fid),"migration_id":uuid_str(&mid),"rel_path":"x.txt",
            "size_bytes":data.len().to_string(),"chunk_size":65536,"total_chunks":1,"sha256":hex(&sha(&data))});
        assert_eq!(r(&mut f, &PK, init).unwrap_err(), InvalidMessage);
        // A origem detecta pelo mtime/tamanho e não pede commit; se pedir, o host recusa.
        let before = crate::migr::build(&src, &[]).unwrap();
        assert_eq!(crate::migr::changed(&src, &before.entries[..0]), Vec::<String>::new());
        let man: Vec<crate::migr::Entry> = vec![crate::migr::Entry { rel_path: "x.txt".into(), size_bytes: 5, sha256: es[0]["sha256"].as_str().unwrap().into(), mtime_ms: 0 }];
        assert_eq!(crate::migr::changed(&src, &man), vec!["x.txt".to_string()]);
        assert_eq!(r(&mut f, &PK, json!({"type":"migration_commit","migration_id":uuid_str(&mid)})).unwrap_err(), HashMismatch);
        assert_eq!(fs::read(dst.join("x.txt")).unwrap(), b"de B");
        assert_eq!(fs::read_dir(&dst).unwrap().count(), 1);
    }
}
