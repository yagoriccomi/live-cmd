//! Troca atômica no destino (ticket 056): plano, diário com fsync, backup e retomada para a frente.
use crate::migr::Entry;
use serde_json::{json, Value};
use std::{fs, io, io::Write, path::{Path, PathBuf}, time::SystemTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step { Skip, BackupPlace, Place, Backup }

/// Pasta irmã da raiz: `<raiz><suffix>` (mesmo volume, para `rename`).
pub fn sibling(root: &Path, suffix: &str) -> PathBuf {
    let mut s = root.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}
pub fn migr_dir(root: &Path, id: &str) -> PathBuf { sibling(root, ".live-cmd-migr").join(id) }
pub fn staging(root: &Path, id: &str) -> PathBuf { migr_dir(root, id).join("staging") }

/// U4. `dest` vem de `migr::build` no destino (já sem pastas de build e links).
pub fn plan(manifest: &[Entry], dest: &[Entry]) -> Vec<(String, Step)> {
    use std::collections::BTreeMap;
    let d: BTreeMap<_, _> = dest.iter().map(|e| (e.rel_path.as_str(), e.sha256.as_str())).collect();
    let m: BTreeMap<_, _> = manifest.iter().map(|e| (e.rel_path.as_str(), e.sha256.as_str())).collect();
    let mut out: Vec<_> = m.iter().map(|(r, sha)| (r.to_string(), match d.get(r) {
        Some(x) if x == sha => Step::Skip,
        Some(_) => Step::BackupPlace,
        None => Step::Place,
    })).collect();
    out.extend(d.keys().filter(|r| !m.contains_key(*r)).map(|r| (r.to_string(), Step::Backup)));
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// `AAAA-MM-DD_HHMMSS` em UTC.
pub fn stamp(t: SystemTime) -> String {
    let s = t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (y, mo, d) = civil(s / 86_400);
    format!("{y:04}-{mo:02}-{d:02}_{:02}{:02}{:02}", s / 3600 % 24, s / 60 % 60, s % 60)
}

/// Dias desde 1970 para (ano, mês, dia) — algoritmo de Howard Hinnant.
fn civil(z: u64) -> (u64, u64, u64) {
    let z = z + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (era * 400 + yoe + (m <= 2) as u64, m, d)
}

/// Grava o plano no diário e executa a troca até o fim.
pub fn apply(root: &Path, id: &str, steps: &[(String, Step)], stamp: &str) -> io::Result<PathBuf> {
    run(root, id, Some((steps, stamp)), None)
}

/// Núcleo: `new` grava o plano; `stop_after` simula queda após k passos executados.
fn run(root: &Path, id: &str, new: Option<(&[(String, Step)], &str)>, stop_after: Option<usize>) -> io::Result<PathBuf> {
    let dir = migr_dir(root, id);
    let jp = dir.join("journal.jsonl");
    fs::create_dir_all(&dir)?;
    let mut j = fs::OpenOptions::new().create(true).append(true).open(&jp)?;
    let mut log = |v: Value| -> io::Result<()> { writeln!(j, "{v}")?; j.sync_all() };
    if let Some((steps, stamp)) = new {
        // Duas migrações no mesmo segundo: sufixo `-2`, `-3`... para não misturar backups.
        let base = sibling(root, ".live-cmd-backup");
        let mut stamp = stamp.to_string();
        // A pasta é criada (reservada) antes de gravar o plano: queda entre os dois não deixa outro diário pegar o mesmo stamp.
        fs::create_dir_all(&base)?;
        for i in 2.. {
            match fs::create_dir(base.join(&stamp)) {
                Ok(()) => break,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => stamp = format!("{}-{i}", &stamp[..stamp.len().min(17)]),
                Err(e) => return Err(e),
            }
        }
        let s: Vec<_> = steps.iter().map(|(r, st)| json!([r, format!("{st:?}")])).collect();
        log(json!({"op": "plan", "stamp": stamp, "steps": s}))?;
    }
    let plan: Value = fs::read_to_string(&jp)?.lines().next().and_then(|l| serde_json::from_str(l).ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "diário sem plano"))?;
    let bk = sibling(root, ".live-cmd-backup").join(plan["stamp"].as_str().unwrap_or("sem-data"));
    let st = staging(root, id);
    let mv = |from: &Path, to: &Path| -> io::Result<()> {
        if let Some(p) = to.parent() { fs::create_dir_all(p)?; }
        fs::rename(from, to)
    };
    let mut n = 0;
    // Cada operação é idempotente pelo estado do disco; reexecutar o plano inteiro conclui para a frente.
    for s in plan["steps"].as_array().into_iter().flatten() {
        let (rel, step) = (s[0].as_str().unwrap_or_default(), s[1].as_str().unwrap_or_default());
        let (dst, b, from) = (root.join(rel), bk.join(rel), st.join(rel));
        // `Place` com o arquivo ainda no staging: o que está no destino é do usuário, não nosso; vai para o backup.
        // Regra: nada do destino é sobrescrito sem ir antes ao backup. Arquivo recriado após um backup vai para `rel.1`, `rel.2`...
        let backup = step == "Backup" || (matches!(step, "BackupPlace" | "Place") && from.exists());
        if backup && dst.exists() {
            let mut free = Some(b.clone());
            for i in 0.. {
                let c = if i == 0 { b.clone() } else { sibling(&b, &format!(".{i}")) };
                if !c.exists() { free = Some(c); break }
                if same(&c, &dst) { free = None; break } // cópia idêntica já guardada
            }
            // `Backup` sempre tira do destino; com cópia idêntica guardada, remover não perde nada.
            if free.is_none() && step == "Backup" {
                if stop_after == Some(n) { return Ok(bk) }
                fs::remove_file(&dst)?;
                n += 1;
            }
            if let Some(to) = free {
                if stop_after == Some(n) { return Ok(bk) }
                log(json!({"op": "backup", "rel": rel}))?;
                mv(&dst, &to)?;
                n += 1;
            }
        }
        if matches!(step, "BackupPlace" | "Place") && from.exists() {
            if stop_after == Some(n) { return Ok(bk) }
            log(json!({"op": "place", "rel": rel}))?;
            mv(&from, &dst)?;
            n += 1;
        }
    }
    if stop_after == Some(n) { return Ok(bk) }
    log(json!({"op": "done"}))?;
    if st.exists() { fs::remove_dir_all(&st)?; }
    Ok(bk)
}

/// Compara tamanho e depois blocos de 64 KiB: não carrega o arquivo inteiro.
fn same(a: &Path, b: &Path) -> bool {
    use std::io::Read;
    let (Ok(ma), Ok(mb)) = (fs::metadata(a), fs::metadata(b)) else { return false };
    if ma.len() != mb.len() { return false }
    let (Ok(mut fa), Ok(mut fb)) = (fs::File::open(a), fs::File::open(b)) else { return false };
    let (mut ba, mut bb) = (vec![0u8; 65_536], vec![0u8; 65_536]);
    loop {
        let Ok(n) = fa.read(&mut ba) else { return false };
        if n == 0 { return true }
        if fb.read_exact(&mut bb[..n]).is_err() || ba[..n] != bb[..n] { return false }
    }
}

/// Ao abrir: conclui para a frente toda migração com diário sem `done`.
pub fn resume_all(root: &Path) -> io::Result<()> {
    let Ok(rd) = fs::read_dir(sibling(root, ".live-cmd-migr")) else { return Ok(()) };
    // Uma migração com diário ilegível não trava as outras; nada dela é apagado (diário, staging e backup ficam).
    let mut errs = Vec::new();
    for e in rd.flatten() {
        let id = e.file_name().to_string_lossy().into_owned();
        let j = fs::read_to_string(e.path().join("journal.jsonl")).unwrap_or_default();
        if !j.is_empty() && !j.lines().last().unwrap_or_default().contains("\"done\"") {
            if let Err(err) = run(root, &id, None, None) { errs.push(format!("{id}: {err}")); }
        }
    }
    if errs.is_empty() { Ok(()) } else { Err(io::Error::other(errs.join("; "))) }
}

/// U6. Caminho diferente: reescreve `.git/worktrees/*/gitdir` e o arquivo `.git` de cada worktree.
pub fn rewrite_worktrees(root: &Path, old_root: &Path) -> io::Result<()> {
    let (old, new) = (old_root.to_string_lossy().replace('\\', "/"), root.to_string_lossy().replace('\\', "/"));
    let Ok(rd) = fs::read_dir(root.join(".git/worktrees")) else { return Ok(()) };
    for e in rd.flatten() {
        let g = e.path().join("gitdir");
        let Ok(t) = fs::read_to_string(&g) else { continue };
        let t = t.replace('\\', "/");
        let Some(rest) = t.strip_prefix(&old) else { continue };
        fs::write(&g, format!("{new}{rest}"))?;
        // `rest` = `/<rel>/.git\n`: o arquivo `.git` da worktree aponta de volta para esta pasta.
        let wt = root.join(rest.trim().trim_start_matches('/'));
        let back = format!("{new}/.git/worktrees/{}", e.file_name().to_string_lossy());
        if wt.is_file() { fs::write(&wt, format!("gitdir: {back}\n"))?; }
    }
    Ok(())
}

/// U10 (D5). Apaga só pastas de `<raiz>.live-cmd-backup/` com nome de data mais velho que `days`.
pub fn prune_backups(root: &Path, days: u64, now: SystemTime) -> io::Result<()> {
    let limit = stamp(now - std::time::Duration::from_secs(days * 86_400));
    let Ok(rd) = fs::read_dir(sibling(root, ".live-cmd-backup")) else { return Ok(()) };
    let mut errs = Vec::new();
    for e in rd.flatten() {
        if !e.file_type().is_ok_and(|t| t.is_dir()) { continue }
        let n = e.file_name().to_string_lossy().into_owned();
        // Corte no meio de um caractere (nome acentuado): não é stamp.
        if !n.is_char_boundary(n.len().min(17)) { continue }
        let (head, tail) = n.split_at(n.len().min(17));
        let is_stamp = head.len() == 17
            && head.bytes().enumerate().all(|(i, b)| match i { 4 | 7 => b == b'-', 10 => b == b'_', _ => b.is_ascii_digit() })
            && (tail.is_empty() || tail.strip_prefix('-').is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())));
        // Prefixo em formato fixo ordena como data: comparação de texto basta.
        if is_stamp && head < limit.as_str() {
            if let Err(err) = fs::remove_dir_all(e.path()) { errs.push(format!("{n}: {err}")); }
        }
    }
    if errs.is_empty() { Ok(()) } else { Err(io::Error::other(errs.join("; "))) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("migrap-{name}-{}", std::process::id()));
        for s in ["", ".live-cmd-migr", ".live-cmd-backup"] { let _ = fs::remove_dir_all(sibling(&p, s)); }
        fs::create_dir_all(&p).unwrap();
        p
    }
    fn put(root: &Path, rel: &str, body: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, body).unwrap();
    }
    fn e(rel: &str, sha: &str) -> Entry { Entry { rel_path: rel.into(), size_bytes: 0, sha256: sha.into(), mtime_ms: 0 } }

    #[test]
    fn u4_plano_de_troca() {
        let m = [e("a", "1"), e("b", "2"), e("c", "3")];
        let d = [e("a", "1"), e("b", "X"), e("z", "9")];
        let p = plan(&m, &d);
        assert_eq!(p, vec![
            ("a".into(), Step::Skip), ("b".into(), Step::BackupPlace),
            ("c".into(), Step::Place), ("z".into(), Step::Backup),
        ]);
    }

    /// Cenário: destino com `a` igual, `b` alterado, `z` removido, `target/` de build; staging com `b` e `c`.
    fn cenario(name: &str) -> (PathBuf, Vec<(String, Step)>) {
        let root = tmp(name);
        put(&root, "a", "A"); put(&root, "sub/b", "velho"); put(&root, "z", "Z"); put(&root, "target/x", "build");
        let st = staging(&root, "m1");
        put(&st, "sub/b", "novo"); put(&st, "c/d", "C");
        let steps = vec![
            ("a".into(), Step::Skip), ("sub/b".into(), Step::BackupPlace),
            ("c/d".into(), Step::Place), ("z".into(), Step::Backup),
        ];
        (root, steps)
    }
    fn confere(root: &Path, bk: &Path) {
        assert_eq!(fs::read_to_string(root.join("a")).unwrap(), "A");
        assert_eq!(fs::read_to_string(root.join("sub/b")).unwrap(), "novo");
        assert_eq!(fs::read_to_string(root.join("c/d")).unwrap(), "C");
        assert!(!root.join("z").exists());
        assert_eq!(fs::read_to_string(root.join("target/x")).unwrap(), "build");
        assert_eq!(fs::read_to_string(bk.join("sub/b")).unwrap(), "velho");
        assert_eq!(fs::read_to_string(bk.join("z")).unwrap(), "Z");
        assert!(!bk.join("a").exists());
        assert!(!staging(root, "m1").exists());
        let j = fs::read_to_string(migr_dir(root, "m1").join("journal.jsonl")).unwrap();
        assert!(j.lines().last().unwrap().contains("\"done\""));
    }

    #[test]
    fn troca_completa_move_e_nao_apaga() {
        let (root, steps) = cenario("full");
        let bk = apply(&root, "m1", &steps, "2026-12-09_120000").unwrap();
        assert_eq!(bk, sibling(&root, ".live-cmd-backup").join("2026-12-09_120000"));
        confere(&root, &bk);
    }

    #[test]
    fn u5_interrompe_apos_cada_passo_e_retoma() {
        for k in 0..=4 {
            let (root, steps) = cenario(&format!("int{k}"));
            run(&root, "m1", Some((&steps, "2026-12-09_120000")), Some(k)).unwrap();
            assert!(!fs::read_to_string(migr_dir(&root, "m1").join("journal.jsonl")).unwrap().contains("\"done\""));
            resume_all(&root).unwrap();
            confere(&root, &sibling(&root, ".live-cmd-backup").join("2026-12-09_120000"));
            resume_all(&root).unwrap(); // idempotente
        }
    }

    #[test]
    fn u6_reescreve_ponteiros_de_worktree() {
        let root = tmp("wt");
        let old = Path::new("S:/Velho/proj");
        put(&root, ".git/worktrees/x/gitdir", "S:/Velho/proj/.openclaude/worktrees/x/.git\n");
        put(&root, ".openclaude/worktrees/x/.git", "gitdir: S:/Velho/proj/.git/worktrees/x\n");
        rewrite_worktrees(&root, old).unwrap();
        let r = root.to_string_lossy().replace('\\', "/");
        assert_eq!(fs::read_to_string(root.join(".git/worktrees/x/gitdir")).unwrap(), format!("{r}/.openclaude/worktrees/x/.git\n"));
        assert_eq!(fs::read_to_string(root.join(".openclaude/worktrees/x/.git")).unwrap(), format!("gitdir: {r}/.git/worktrees/x\n"));
    }

    #[test]
    fn u10_limpa_backup_mais_velho_que_30_dias() {
        let root = tmp("prune");
        let now = UNIX_EPOCH + Duration::from_secs(1_796_774_400); // 2026-12-09 00:00 UTC
        let day = Duration::from_secs(86_400);
        let bk = sibling(&root, ".live-cmd-backup");
        for d in [31, 29] { put(&bk.join(stamp(now - day * d)), "f", "x"); }
        put(&bk, "outra-coisa/f", "x");
        prune_backups(&root, 30, now).unwrap();
        assert!(!bk.join(stamp(now - day * 31)).exists());
        assert!(bk.join(stamp(now - day * 29)).exists());
        assert!(bk.join("outra-coisa").exists());
        assert_eq!(stamp(now), "2026-12-09_000000");
    }

    #[test]
    fn place_sobre_arquivo_existente_faz_backup_e_retoma() {
        for k in [None, Some(0), Some(1)] {
            let root = tmp(&format!("placeex{k:?}"));
            put(&root, "c", "do usuario");
            put(&staging(&root, "m1"), "c", "novo");
            let steps = vec![("c".to_string(), Step::Place)];
            run(&root, "m1", Some((&steps, "2026-12-09_120000")), k).unwrap();
            resume_all(&root).unwrap();
            resume_all(&root).unwrap();
            let bk = sibling(&root, ".live-cmd-backup").join("2026-12-09_120000");
            assert_eq!(fs::read_to_string(root.join("c")).unwrap(), "novo");
            assert_eq!(fs::read_to_string(bk.join("c")).unwrap(), "do usuario");
        }
    }

    #[test]
    fn duas_migracoes_no_mesmo_segundo_nao_se_sobrescrevem() {
        let root = tmp("mesmoseg");
        put(&root, "z", "primeiro");
        let s = vec![("z".to_string(), Step::Backup)];
        let b1 = apply(&root, "m1", &s, "2026-12-09_120000").unwrap();
        put(&root, "z", "segundo");
        let b2 = apply(&root, "m2", &s, "2026-12-09_120000").unwrap();
        assert_ne!(b1, b2);
        assert_eq!(fs::read_to_string(b1.join("z")).unwrap(), "primeiro");
        assert_eq!(fs::read_to_string(b2.join("z")).unwrap(), "segundo");
        // Sufixo continua reconhecido pela limpeza.
        let now = UNIX_EPOCH + Duration::from_secs(1_796_774_400 + 40 * 86_400);
        prune_backups(&root, 30, now).unwrap();
        assert!(!b1.exists() && !b2.exists());
    }

    #[test]
    fn r3_arquivo_recriado_apos_backup_tambem_vai_para_o_backup() {
        let root = tmp("r3");
        put(&root, "c", "do usuario");
        put(&staging(&root, "m1"), "c", "novo");
        let steps = vec![("c".to_string(), Step::Place)];
        let bk = run(&root, "m1", Some((&steps, "2026-12-09_120000")), Some(1)).unwrap();
        put(&root, "c", "USER2");
        resume_all(&root).unwrap();
        assert_eq!(fs::read_to_string(root.join("c")).unwrap(), "novo");
        assert_eq!(fs::read_to_string(bk.join("c")).unwrap(), "do usuario");
        assert_eq!(fs::read_to_string(bk.join("c.1")).unwrap(), "USER2");
    }

    #[test]
    fn r7_stamp_reservado_ao_gravar_o_plano() {
        let root = tmp("r7");
        put(&root, "c", "orig");
        put(&staging(&root, "a"), "c", "A_NEW");
        let sa = vec![("c".to_string(), Step::Place)];
        let bka = run(&root, "a", Some((&sa, "2026-12-09_120000")), Some(0)).unwrap();
        put(&staging(&root, "b"), "c", "B_NEW");
        let sb = vec![("c".to_string(), Step::BackupPlace)];
        let bkb = apply(&root, "b", &sb, "2026-12-09_120000").unwrap();
        assert_ne!(bka, bkb);
        resume_all(&root).unwrap();
        assert_eq!(fs::read_to_string(root.join("c")).unwrap(), "A_NEW");
        assert_eq!(fs::read_to_string(bkb.join("c")).unwrap(), "orig");
        assert_eq!(fs::read_to_string(bka.join("c")).unwrap(), "B_NEW");
    }

    #[test]
    fn d1_prune_nao_entra_em_panico_com_nome_acentuado() {
        let root = tmp("acento");
        let bk = sibling(&root, ".live-cmd-backup");
        put(&bk.join("aaaaaaaaaaaaaaaaé"), "f", "x");
        prune_backups(&root, 30, UNIX_EPOCH + Duration::from_secs(1_796_774_400)).unwrap();
        assert!(bk.join("aaaaaaaaaaaaaaaaé").exists());
    }

    #[test]
    fn d2_compara_em_blocos() {
        let root = tmp("blocos");
        let big = "x".repeat(200_000);
        put(&root, "a", &big); put(&root, "b", &big);
        put(&root, "c", &format!("{}y", &big[1..]));
        put(&root, "d", "x");
        assert!(same(&root.join("a"), &root.join("b")));
        assert!(!same(&root.join("a"), &root.join("c")));
        assert!(!same(&root.join("a"), &root.join("d")));
        assert!(!same(&root.join("a"), &root.join("nao-existe")));
    }

    #[test]
    fn d3_diario_cortado_nao_impede_as_outras() {
        let (root, steps) = cenario("cortado");
        run(&root, "m1", Some((&steps, "2026-12-09_120000")), Some(1)).unwrap();
        put(&migr_dir(&root, "m0"), "journal.jsonl", "{\"op\":\"pla");
        put(&staging(&root, "m0"), "f", "guardado");
        let err = resume_all(&root).unwrap_err().to_string();
        assert!(err.contains("m0"), "{err}");
        confere(&root, &sibling(&root, ".live-cmd-backup").join("2026-12-09_120000"));
        assert_eq!(fs::read_to_string(migr_dir(&root, "m0").join("journal.jsonl")).unwrap(), "{\"op\":\"pla");
        assert_eq!(fs::read_to_string(staging(&root, "m0").join("f")).unwrap(), "guardado");
    }

    #[test]
    fn d4_backup_tira_do_destino_arquivo_identico_recriado() {
        let root = tmp("ident");
        put(&root, "z", "Z");
        let s = vec![("z".to_string(), Step::Backup)];
        let bk = run(&root, "m1", Some((&s, "2026-12-09_120000")), Some(1)).unwrap();
        put(&root, "z", "Z");
        resume_all(&root).unwrap();
        assert!(!root.join("z").exists());
        assert_eq!(fs::read_to_string(bk.join("z")).unwrap(), "Z");
    }

    #[test]
    fn prune_ignora_arquivo_solto_e_continua() {
        let root = tmp("solto");
        let now = UNIX_EPOCH + Duration::from_secs(1_796_774_400);
        let bk = sibling(&root, ".live-cmd-backup");
        put(&bk, "2020-01-01_000000", "arquivo solto");
        put(&bk.join("2020-01-02_000000"), "f", "x");
        prune_backups(&root, 30, now).unwrap();
        assert!(bk.join("2020-01-01_000000").is_file());
        assert!(!bk.join("2020-01-02_000000").exists());
    }
}
