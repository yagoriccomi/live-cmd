//! Migração de projeto (ticket 055): sessão do OpenClaude e pré-condição de quietude.
//! Funções puras ou só de leitura; quem chama decide o que fazer com o resultado.
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Pasta do OpenClaude para um caminho: todo caractere fora de `[A-Za-z0-9]` vira `-`.
/// `S:\Projetos\live-cmd` gera `S--Projetos-live-cmd`; `C:\Users\y\.openclaude` gera `C--Users-y--openclaude`.
/// Acima de 200 unidades UTF-16 corta e soma `-` + djb2 em base 36, como `sanitizePath` do `cli.mjs`.
pub fn encode_path(path: &str) -> String {
    let u: Vec<u16> = path.encode_utf16().collect();
    let s: String = u.iter().map(|&c| match char::from_u32(c as u32) { Some(x) if x.is_ascii_alphanumeric() => x, _ => '-' }).collect();
    if s.len() <= 200 { return s; }
    let h = u.iter().fold(0i32, |h, &c| (h << 5).wrapping_sub(h).wrapping_add(c as i32));
    let (mut n, mut b36) = (h.unsigned_abs(), Vec::new());
    loop { b36.push(char::from_digit(n % 36, 36).unwrap()); n /= 36; if n == 0 { break; } }
    format!("{}-{}", &s[..200], b36.iter().rev().collect::<String>())
}

/// Resultado da escolha da sessão atual numa pasta codificada.
#[derive(Debug, PartialEq)]
pub enum Pick {
    None,
    One(String),
    /// Mais de um `.jsonl` escrito na janela recente: a interface pede a escolha. Nomes sem `.jsonl`.
    Ambiguous(Vec<String>),
}

/// Escolhe o `.jsonl` de `mtime` maior; dois ou mais com `mtime` em `now - recent..` dão `Ambiguous`.
pub fn pick_session(dir: &Path, now: SystemTime, recent: Duration) -> Pick {
    let mut l: Vec<(SystemTime, String)> = jsonls(dir).into_iter().filter_map(|(id, p)| Some((p.metadata().ok()?.modified().ok()?, id))).collect();
    l.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut fresh: Vec<String> = l.iter().filter(|(t, _)| now.duration_since(*t).map_or(true, |d| d <= recent)).map(|(_, id)| id.clone()).collect();
    if fresh.len() > 1 { fresh.sort(); return Pick::Ambiguous(fresh); }
    l.into_iter().next().map_or(Pick::None, |(_, id)| Pick::One(id))
}

/// Ids (nome sem `.jsonl`) que existem em `dir` e não estavam em `before`: a conversa nova do agente (D3).
/// Só um novo devolve `Some`; zero ou vários devolvem `None` para não associar a conversa errada.
pub fn new_session(dir: &Path, before: &[String]) -> Option<String> {
    let mut n = list_sessions(dir).into_iter().filter(|id| !before.contains(id));
    match (n.next(), n.next()) { (Some(id), None) => Some(id), _ => None }
}

/// Ids dos `.jsonl` de uma pasta, para o `before` de [`new_session`].
pub fn list_sessions(dir: &Path) -> Vec<String> {
    let mut l: Vec<String> = jsonls(dir).into_iter().map(|(id, _)| id).collect();
    l.sort();
    l
}

/// Reescreve o `.jsonl` para um caminho novo (D4): em cada linha JSON, toda string igual a `old`
/// ou que começa com `old` seguido de separador passa a usar `new`. Troca só esses tokens no texto
/// original: números, ordem, espaços e escapes ficam. Linha que não é JSON fica igual.
// ponytail: só strings inteiras de caminho; menção em texto livre fica, pois mudar a fala do chat é arriscado.
pub fn rewrite_jsonl(text: &str, old: &str, new: &str) -> String {
    text.split_inclusive('\n').map(|line| {
        if serde_json::from_str::<serde::de::IgnoredAny>(line.trim_end_matches(['\r', '\n'])).is_err() { return line.to_owned(); }
        let (mut out, mut rest) = (String::with_capacity(line.len()), line);
        while let Some(i) = rest.find('"') {
            let b = rest.as_bytes();
            let mut j = i + 1;
            while b[j] != b'"' { j += if b[j] == b'\\' { 2 } else { 1 }; }
            out.push_str(&rest[..i]);
            let tok = &rest[i..=j];
            match serde_json::from_str::<String>(tok).ok().and_then(|s| swap(&s, old, new)) {
                Some(s) => out.push_str(&serde_json::to_string(&s).unwrap()),
                None => out.push_str(tok),
            }
            rest = &rest[j + 1..];
        }
        out + rest
    }).collect()
}

/// Instala o chat recebido (I5) em `<home>/.openclaude/projects/<encode_path(new)>/<id>.jsonl`, com o
/// caminho reescrito de `old` para `new`. Arquivo idêntico: nada muda. Diferente: renomeia o antigo para
/// `<id>.jsonl.bak-<ms>` antes. Grava em temporário na mesma pasta e troca por rename: falha não deixa parcial.
/// Recusa `id` que não é UUID e pasta de destino que resolve fora de `home` (link ou junção).
pub fn install_chat(home: &Path, old: &str, new: &str, id: &str, text: &str) -> std::io::Result<PathBuf> {
    use std::io::{Error, ErrorKind::InvalidInput};
    // O id é o nome `<uuid>.jsonl` do OpenClaude: só UUID; barra fuga, `CON`, `NUL`, ponto ou espaço no fim.
    let b = id.as_bytes();
    if b.len() != 36 || !b.iter().enumerate().all(|(i, &c)| if matches!(i, 8 | 13 | 18 | 23) { c == b'-' } else { c.is_ascii_hexdigit() }) {
        return Err(Error::new(InvalidInput, "id de sessão inválido"));
    }
    let dir = home.join(".openclaude").join("projects").join(encode_path(new));
    std::fs::create_dir_all(&dir)?;
    if !dir.canonicalize()?.starts_with(home.canonicalize()?) {
        return Err(Error::new(InvalidInput, "pasta do chat fora do HOME"));
    }
    // Mesmo caminho pelo critério de `swap` (maiúsculas e barras): bytes intactos, mesmo SHA (I5).
    let same = swap(new, old, "").is_some_and(|t| t.trim_matches(['\\', '/']).is_empty());
    let body = if same { text.to_owned() } else { rewrite_jsonl(text, old, new) };
    let dst = dir.join(format!("{id}.jsonl"));
    if std::fs::read(&dst).is_ok_and(|cur| cur == body.as_bytes()) { return Ok(dst); }
    // Temporário único por chamada (PID + contador do processo); `create_new` nunca reaproveita um existente.
    static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let (tmp, mut f) = fresh(|| format!(".{id}.jsonl.tmp-{}-{}", std::process::id(), SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)), &dir)?;
    let res = (|| {
        std::io::Write::write_all(&mut f, body.as_bytes())?;
        drop(f);
        use std::io::ErrorKind::{AlreadyExists, NotFound, PermissionDenied};
        // Nunca substitui `dst`: a versão anterior vai para um `bak-*` e o novo entra por `hard_link`, que
        // falha com `AlreadyExists` se outra chamada chegou antes; aí repete. Nenhuma escrita some sem backup.
        // ponytail: `hard_link` exige NTFS/ext4 (FAT falha com erro, sem perda); `PermissionDenied` do Windows
        // e `NotFound` em disputa pelo mesmo arquivo são transitórios: até 100 tentativas de 10 ms, depois devolve o erro.
        let (mut tries, mut spins) = (0, 0);
        loop {
            let step = (|| -> std::io::Result<bool> {
                if dst.is_dir() { return Err(Error::other("destino é pasta")); }
                match std::fs::read(&dst) {
                    Ok(cur) if cur == body.as_bytes() => return Ok(true),
                    Ok(_) => {
                        // Backup nunca sobrescreve outro: reserva o nome com `create_new` e sufixo `-n` se o ms já existe.
                        let ms = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_millis();
                        let mut n = 0u32;
                        let (bak, _) = fresh(|| { n += 1; if n == 1 { format!("{id}.jsonl.bak-{ms}") } else { format!("{id}.jsonl.bak-{ms}-{n}") } }, &dir)?;
                        if let Err(e) = std::fs::rename(&dst, &bak) {
                            let _ = std::fs::remove_file(&bak);
                            // Outra chamada já moveu o destino para o backup dela: repete.
                            return if e.kind() == NotFound { Ok(false) } else { Err(e) };
                        }
                    }
                    Err(e) if e.kind() == NotFound => {}
                    Err(e) => return Err(e),
                }
                match std::fs::hard_link(&tmp, &dst) {
                    Err(e) if e.kind() == AlreadyExists => Ok(false),
                    // `NotFound`/`PermissionDenied` com `tmp` vivo: Windows em disputa por `dst`; o laço abaixo repete.
                    r => r.map(|_| true),
                }
            })();
            match step {
                Ok(true) => break Ok(()),
                // Disputa real resolve em poucas voltas; `dst` quebrado (link pendente) daria `AlreadyExists` para sempre.
                Ok(false) if spins < 1000 => spins += 1,
                Ok(false) => break Err(Error::new(AlreadyExists, "destino em disputa ou link quebrado")),
                Err(e) if matches!(e.kind(), PermissionDenied | NotFound) && tmp.exists() && tries < 100 => { tries += 1; std::thread::sleep(Duration::from_millis(10)); }
                Err(e) => break Err(e),
            }
        }
    })();
    let _ = std::fs::remove_file(&tmp);
    res.map(|_| dst)
}

/// Cria em `dir` um arquivo novo com o primeiro nome de `name` que ainda não existe.
fn fresh(mut name: impl FnMut() -> String, dir: &Path) -> std::io::Result<(PathBuf, std::fs::File)> {
    loop {
        let p = dir.join(name());
        match std::fs::File::options().write(true).create_new(true).open(&p) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            r => return r.map(|f| (p, f)),
        }
    }
}

fn jsonls(dir: &Path) -> Vec<(String, PathBuf)> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "jsonl"))
        .filter_map(|p| Some((p.file_stem()?.to_str()?.to_owned(), p))).collect()
}

/// `s` com o prefixo `old` trocado por `new`, se `s` é o caminho ou está abaixo dele (sem diferenciar
/// maiúsculas nem `/` e `\`, como em [`inside`]).
fn swap(s: &str, old: &str, new: &str) -> Option<String> {
    let n = |x: &str| x.replace('\\', "/").to_lowercase();
    let o = old.trim_end_matches(['\\', '/']);
    let t = s.get(o.len()..).filter(|t| t.is_empty() || t.starts_with(['\\', '/']))?;
    (n(&s[..o.len()]) == n(o)).then(|| format!("{new}{t}"))
}

/// Motivo da pré-condição de quietude reprovar.
#[derive(Debug, PartialEq)]
pub enum NotQuiet {
    IndexLock(PathBuf),
    ChatChanging,
    AgentActive(String),
}

/// `.git/index.lock` ou `.git/worktrees/*/index.lock` presentes.
pub fn index_lock(root: &Path) -> Option<PathBuf> {
    let git = root.join(".git");
    let main = git.join("index.lock");
    if main.exists() { return Some(main); }
    std::fs::read_dir(git.join("worktrees")).ok()?.flatten().map(|e| e.path().join("index.lock")).find(|p| p.exists())
}

/// O `.jsonl` não muda (tamanho e `mtime`) durante `wait`.
pub fn chat_stable(file: &Path, wait: Duration) -> bool {
    let stamp = |p: &Path| p.metadata().ok().map(|m| (m.len(), m.modified().ok()));
    let a = stamp(file);
    std::thread::sleep(wait);
    a == stamp(file)
}

/// `cwd` dentro de `root` (sem diferenciar maiúsculas nem `/` e `\`, como no Windows).
pub fn inside(cwd: &str, root: &str) -> bool {
    let n = |s: &str| s.replace('\\', "/").trim_end_matches('/').to_lowercase();
    let (c, r) = (n(cwd), n(root));
    c == r || c.strip_prefix(&r).is_some_and(|t| t.starts_with('/'))
}

/// Pré-condição completa. `active` são as sessões (id, cwd) ainda vivas no host: agentes não parados
/// e PTYs com processo filho além do shell; quem chama monta a lista.
pub fn check_quiet(root: &Path, chat: Option<&Path>, active: &[(String, String)], wait: Duration) -> Result<(), NotQuiet> {
    let r = root.to_string_lossy();
    if let Some((id, _)) = active.iter().find(|(_, c)| inside(c, &r)) { return Err(NotQuiet::AgentActive(id.clone())); }
    if let Some(p) = index_lock(root) { return Err(NotQuiet::IndexLock(p)); }
    if chat.is_some_and(|c| !chat_stable(c, wait)) { return Err(NotQuiet::ChatChanging); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::fs;

    const U: &str = "0f0f0f0f-1a2b-4c3d-9e8f-abcdefABCDEF";

    #[test]
    fn i5_tmp_threads() {
        let home = tmp("threads");
        // Temporário com o nome antigo (só PID) já ocupado: a chamada escolhe outro nome.
        let dir = home.join(".openclaude/projects").join(encode_path(r"C:\q"));
        fs::create_dir_all(dir.join(format!(".{U}.jsonl.tmp-{}", std::process::id()))).unwrap();
        let hs: Vec<_> = (0..16).map(|_| { let h = home.clone(); std::thread::spawn(move || install_chat(&h, r"C:\p", r"C:\q", U, "{\"a\":1}
")) }).collect();
        for h in hs { h.join().unwrap().expect("instalação concorrente"); }
        assert_eq!(fs::read_to_string(dir.join(format!("{U}.jsonl"))).unwrap(), "{\"a\":1}
");
        assert_eq!(fs::read_dir(&dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains(".tmp")).count(), 1, "sobrou temporário");
    }

    #[test]
    fn i5_corrida_sem_perda() {
        // Mesmo id, conteúdos diferentes em paralelo: final + backups guardam todos e o original.
        for r in 0..50 {
            let home = tmp(&format!("corrida-{r}"));
            let dir = home.join(".openclaude/projects").join(encode_path(r"C:\q"));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(format!("{U}.jsonl")), "orig\n").unwrap();
            let hs: Vec<_> = (0..8).map(|n| { let h = home.clone(); std::thread::spawn(move || install_chat(&h, r"C:\p", r"C:\q", U, &format!("{{\"n\":{n}}}\n"))) }).collect();
            for h in hs { h.join().unwrap().expect("instalação concorrente"); }
            let names: Vec<String> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            assert!(!names.iter().any(|n| n.contains(".tmp")), "sobrou temporário: {names:?}");
            let got: Vec<String> = names.iter().map(|n| fs::read_to_string(dir.join(n)).unwrap()).collect();
            assert!(!got.iter().any(|t| t.is_empty()), "reserva vazia: {names:?}");
            for want in (0..8).map(|n| format!("{{\"n\":{n}}}\n")).chain(["orig\n".to_string()]) {
                assert!(got.contains(&want), "rodada {r}: perdeu {want:?}");
            }
            let _ = fs::remove_dir_all(&home);
        }
    }

    #[test]
    fn i5_backups_sem_perda() {
        let home = tmp("baks");
        // Backups alheios com os próximos milissegundos já existem: nenhum pode ser sobrescrito.
        let dir = home.join(".openclaude/projects").join(encode_path(r"C:\q"));
        fs::create_dir_all(&dir).unwrap();
        let t0 = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis();
        for ms in t0..t0 + 3000 { fs::write(dir.join(format!("{U}.jsonl.bak-{ms}")), "alheio").unwrap(); }
        for n in 0..60 { install_chat(&home, r"C:\p", r"C:\q", U, &format!("{{\"n\":{n}}}
")).unwrap(); }
        let mut baks: Vec<String> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().contains(".bak-")).map(|p| fs::read_to_string(p).unwrap()).filter(|t| t != "alheio").collect();
        assert_eq!(fs::read_dir(&dir).unwrap().flatten().filter(|e| fs::read_to_string(e.path()).is_ok_and(|t| t == "alheio")).count(), 3000);
        baks.sort_by_key(|b| b[5..b.len() - 2].parse::<u32>().unwrap());
        assert_eq!(baks, (0..59).map(|n| format!("{{\"n\":{n}}}
")).collect::<Vec<_>>());
    }

    #[test]
    fn i5_id_so_uuid() {
        let home = tmp("ids");
        for id in ["CON", "nul", "Prn.txt", "aux", "COM1", "lpt9.jsonl", "abc-1", "s", "x.", "x ", "0f0f0f0f-1a2b-4c3d-9e8f-abcdefabcdeg", "0f0f0f0f-1a2b-4c3d-9e8fabcdefabcdef0", "0f0f0f0f-1a2b-4c3d-9e8f-abcdefabcde"] {
            assert!(install_chat(&home, r"C:\p", r"C:\q", id, "{}
").is_err(), "{id}");
        }
        assert!(install_chat(&home, r"C:\p", r"C:\q", U, "{}
").is_ok());
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("lc-migr-chat-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn touch(p: &Path, age: Duration) {
        fs::write(p, b"{}\n").unwrap();
        fs::File::options().write(true).open(p).unwrap().set_modified(SystemTime::now() - age).unwrap();
    }

    #[test]
    fn u2_encode() {
        assert_eq!(encode_path(r"S:\Projetos\live-cmd"), "S--Projetos-live-cmd");
        assert_eq!(encode_path(r"S:\Projetos\live-cmd\.openclaude\worktrees\a"), "S--Projetos-live-cmd--openclaude-worktrees-a");
        // Fixture: nomes reais lidos em ~/.openclaude/projects em 2026-12-09.
        assert_eq!(encode_path(r"C:\Users\yagor\.openclaude"), "C--Users-yagor--openclaude");
        assert_eq!(encode_path(r"C:\Program Files\Hydra"), "C--Program-Files-Hydra");
        assert_eq!(encode_path(r"C:\Users\yagor\Downloads"), "C--Users-yagor-Downloads");
    }

    #[test]
    fn u3_pick() {
        let d = tmp("pick");
        let h = Duration::from_secs(3600);
        touch(&d.join("a.jsonl"), 3 * h);
        touch(&d.join("b.jsonl"), h);
        touch(&d.join("c.jsonl"), 2 * h);
        fs::create_dir(d.join("b")).unwrap();
        let now = SystemTime::now();
        let ten = Duration::from_secs(600);
        assert_eq!(pick_session(&d, now, ten), Pick::One("b".into()));
        touch(&d.join("x.jsonl"), Duration::from_secs(10));
        touch(&d.join("y.jsonl"), Duration::from_secs(20));
        assert_eq!(pick_session(&d, SystemTime::now(), ten), Pick::Ambiguous(vec!["x".into(), "y".into()]));
        assert_eq!(pick_session(&d.join("nada"), now, ten), Pick::None);
    }

    #[test]
    fn d3_new_session() {
        let d = tmp("new");
        touch(&d.join("old.jsonl"), Duration::ZERO);
        let before = list_sessions(&d);
        assert_eq!(before, vec!["old".to_string()]);
        assert_eq!(new_session(&d, &before), None);
        touch(&d.join("novo.jsonl"), Duration::ZERO);
        assert_eq!(new_session(&d, &before), Some("novo".into()));
        touch(&d.join("outro.jsonl"), Duration::ZERO);
        assert_eq!(new_session(&d, &before), None);
    }

    #[test]
    fn d4_rewrite() {
        let old = r"C:\p\app";
        let new = r"D:\w\app";
        let text = concat!(
            r#"{"cwd":"C:\\p\\app","sessionId":"s","message":{"content":[{"text":"leia C:\\p\\app\\src\\x.rs"},{"file_path":"C:\\p\\app\\src\\x.rs"}]}}"#, "\n",
            r#"{"cwd":"C:\\p\\apple","n":1}"#, "\n",
            "nao json\n",
        );
        let out = rewrite_jsonl(text, old, new);
        let l: Vec<&str> = out.split('\n').collect();
        let v: Value = serde_json::from_str(l[0]).unwrap();
        assert_eq!(v["cwd"], r"D:\w\app");
        assert_eq!(v["message"]["content"][1]["file_path"], r"D:\w\app\src\x.rs");
        assert_eq!(v["message"]["content"][0]["text"], r"leia C:\p\app\src\x.rs", "texto livre não é caminho");
        assert_eq!(serde_json::from_str::<Value>(l[1]).unwrap()["cwd"], r"C:\p\apple", "prefixo sem separador fica");
        assert_eq!(l[2], "nao json");
        assert!(out.ends_with('\n'));
    }

    #[test]
    fn d4_rewrite_preserva_texto() {
        let line = concat!(r#"{"z":12345678901234567890123,"a" : "C:\\P\\APP\\x.rs","t":"\u00e9 C:\\p\\app","c":"c:/p/app"}"#, "\r\n");
        let want = concat!(r#"{"z":12345678901234567890123,"a" : "D:\\w\\app\\x.rs","t":"\u00e9 C:\\p\\app","c":"D:\\w\\app"}"#, "\r\n");
        assert_eq!(rewrite_jsonl(line, r"C:\p\app", r"D:\w\app"), want);
        assert_eq!(rewrite_jsonl("{quebrado \"C:\\\\p\\\\app\"\n", r"C:\p\app", "D:"), "{quebrado \"C:\\\\p\\\\app\"\n");
    }

    #[test]
    fn u2_encode_longo() {
        // Valor medido no bundle: sanitizePath corta em 200 e soma Math.abs(djb2Hash(name)).toString(36).
        let p = format!(r"C:\{}", "a".repeat(250));
        let e = encode_path(&p);
        assert_eq!(e, format!("C--{}-hltyrp", "a".repeat(197)));
    }

    #[test]
    fn u7_quiet() {
        let d = tmp("quiet");
        fs::create_dir_all(d.join(".git/worktrees/a")).unwrap();
        let chat = d.join("c.jsonl");
        touch(&chat, Duration::from_secs(60));
        let w = Duration::from_millis(200);
        assert_eq!(check_quiet(&d, Some(&chat), &[], w), Ok(()));
        fs::write(d.join(".git/worktrees/a/index.lock"), b"").unwrap();
        assert_eq!(index_lock(&d), Some(d.join(".git/worktrees/a/index.lock")));
        assert!(matches!(check_quiet(&d, Some(&chat), &[], w), Err(NotQuiet::IndexLock(_))));
        fs::remove_file(d.join(".git/worktrees/a/index.lock")).unwrap();
        fs::write(d.join(".git/index.lock"), b"").unwrap();
        assert!(matches!(check_quiet(&d, None, &[], w), Err(NotQuiet::IndexLock(_))));
        fs::remove_file(d.join(".git/index.lock")).unwrap();

        let c2 = chat.clone();
        let t = std::thread::spawn(move || { std::thread::sleep(Duration::from_millis(80)); fs::write(&c2, b"{}\n{}\n").unwrap(); });
        assert_eq!(check_quiet(&d, Some(&chat), &[], w), Err(NotQuiet::ChatChanging));
        t.join().unwrap();

        let root = d.to_string_lossy().to_string();
        let act = vec![("s1".to_string(), format!("{}/sub", root.replace('\\', "/").to_uppercase()))];
        assert_eq!(check_quiet(&d, None, &act, w), Err(NotQuiet::AgentActive("s1".into())));
        assert!(!inside(r"C:\p\apple", r"C:\p\app"));
        assert!(inside(r"c:/p/app", r"C:\p\app\"));
    }

    #[test]
    fn i5_install() {
        let home = tmp("i5 ção");
        let new = r"D:\Área de trabalho\meu app";
        let text = concat!(r#"{"cwd":"C:\\p\\app","n":1}"#, "\n");
        let dst = install_chat(&home, r"C:\p\app", new, "11111111-2222-4333-8444-555555555555", text).unwrap();
        let dir = home.join(".openclaude/projects").join(encode_path(new));
        assert_eq!(dst, dir.join("11111111-2222-4333-8444-555555555555.jsonl"));
        let got = fs::read_to_string(&dst).unwrap();
        assert_eq!(got, rewrite_jsonl(text, r"C:\p\app", new));
        assert!(got.contains("meu app"));
        // Idêntico: nada muda, sem backup.
        install_chat(&home, r"C:\p\app", new, "11111111-2222-4333-8444-555555555555", text).unwrap();
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        // Diferente: backup antes.
        install_chat(&home, r"C:\p\app", new, "11111111-2222-4333-8444-555555555555", "{\"x\":2}\n").unwrap();
        let names: Vec<String> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names.len(), 2);
        let bak = names.iter().find(|n| n.starts_with("11111111-2222-4333-8444-555555555555.jsonl.bak-")).expect("backup");
        assert_eq!(fs::read_to_string(dir.join(bak)).unwrap(), got);
        assert_eq!(fs::read_to_string(&dst).unwrap(), "{\"x\":2}\n");
        // Caminho igual: mesmo conteúdo byte a byte.
        let same = install_chat(&home, r"C:\p\app", r"C:\p\app", "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee", text).unwrap();
        assert_eq!(fs::read(same).unwrap(), text.as_bytes());
        // Caminho igual (inclusive só maiúsculas/barras): bytes intactos, mesmo com variações no texto.
        let mix = concat!(r#"{"f":"C:/p/app/src/x.rs"}"#, "\n", r#"{"cwd":"c:\\P\\App"}"#, "\n");
        for new in [r"C:\p\app", "c:/P/App"] {
            let p = install_chat(&home, r"C:\p\app", new, "01234567-89ab-4cde-8f01-23456789abcd", mix).unwrap();
            assert_eq!(fs::read(p).unwrap(), mix.as_bytes(), "new={new}");
        }
    }

    #[test]
    fn i5_recusa_fuga() {
        let home = tmp("fuga");
        for id in ["..", "../x", r"..\x", "a/b", r"C:\x", "/x", ""] {
            assert!(install_chat(&home, r"C:\p", r"C:\q", id, "{}\n").is_err(), "{id}");
        }
        // Pasta codificada já existe como link para fora do HOME.
        let fora = tmp("fora");
        let proj = home.join(".openclaude").join("projects");
        fs::create_dir_all(&proj).unwrap();
        let link = proj.join(encode_path(r"C:\q"));
        let ok = std::os::windows::fs::symlink_dir(&fora, &link).is_ok()
            || std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&link).arg(&fora).output().is_ok_and(|o| o.status.success());
        assert!(ok, "não criou link nem junção");
        assert!(install_chat(&home, r"C:\p", r"C:\q", U, "{}\n").is_err());
        assert_eq!(fs::read_dir(&fora).unwrap().count(), 0);
    }

    #[test]
    fn i5_falha_sem_parcial() {
        let home = tmp("falha");
        let dir = home.join(".openclaude/projects").join(encode_path(r"C:\q"));
        fs::create_dir_all(dir.join(format!("{U}.jsonl"))).unwrap(); // destino ocupado por pasta: a troca falha.
        assert!(install_chat(&home, r"C:\p", r"C:\q", U, "{}\n").is_err());
        let names: Vec<String> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec![format!("{U}.jsonl")], "sobrou arquivo parcial");
    }
}
