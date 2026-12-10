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
}
