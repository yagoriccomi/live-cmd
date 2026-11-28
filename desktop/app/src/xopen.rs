//! Ctrl+clique remoto (034): baixa o arquivo da aba para `%TEMP%\live-cmd\<host>\<aba>\` e abre no programa padrão.
//! Executável, script ou atalho não abre: só mostra a pasta. As cópias da aba somem quando o terminal encerra.
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};
use tauri::{AppHandle, Listener};
use tauri_plugin_opener::OpenerExt;

/// Só estes tipos (documento, mídia, texto) passam por `open_path`; o resto só mostra a pasta.
/// Lista de permitidos, não de bloqueados: tipo perigoso esquecido (msc, chm, xll…) nunca é aberto.
const OPENABLE: &[&str] = &[
    "txt", "log", "md", "csv", "tsv", "json", "xml", "yaml", "yml", "toml", "ini", "html", "htm", "css", "pdf",
    "png", "jpg", "jpeg", "gif", "bmp", "webp", "svg", "ico", "tif", "tiff", "mp3", "wav", "ogg", "flac", "m4a",
    "mp4", "mkv", "webm", "mov", "avi", "zip", "7z", "gz", "tar", "rar", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "rtf",
    "rs", "ts", "tsx", "jsx", "c", "h", "cpp", "hpp", "go", "java", "kt", "cs", "rb", "php", "sql", "diff", "patch",
];

/// `true` = não abrir. O Windows descarta `.` e espaço no fim e `:` abre stream alternativo: normaliza antes de olhar a extensão.
pub fn blocked(name: &str) -> bool {
    let n = name.trim_end_matches(['.', ' ']);
    n.contains(':') || !n.rsplit_once('.').is_some_and(|(_, e)| OPENABLE.contains(&e.to_ascii_lowercase().as_str()))
}

/// Só letras, dígitos, `-`, `_` e `.` sem começar por `.`: nunca `..`, separador ou nome reservado vazio.
fn clean(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.".contains(c) { c } else { '_' }).collect();
    let mut s = s;
    while s.contains("..") { s = s.replace("..", "_"); }
    let s = s.trim_start_matches('.');
    if s.is_empty() { "_".into() } else { s.chars().take(64).collect() }
}

fn host_of(tab: &Value) -> String {
    match tab.get("ssh").filter(|v| !v.is_null()) {
        Some(s) => format!("ssh-{}@{}", s["user"].as_str().unwrap_or_default(), s["host"].as_str().unwrap_or_default()),
        None => tab["conn"].as_str().unwrap_or_default().to_owned(),
    }
}

/// `%TEMP%\live-cmd\<host>\<aba>` (aba = sessão, ou a conexão quando não há).
pub fn tab_dir(tab: &Value) -> PathBuf {
    let id = tab["sid"].as_str().or(tab["conn"].as_str()).unwrap_or_default();
    std::env::temp_dir().join("live-cmd").join(clean(&host_of(tab))).join(clean(id))
}

/// Baixa e abre. `{path, opened}`: `opened = false` = bloqueado (o front mostra a pasta).
#[tauri::command(async)]
pub fn xfer_open_remote(app: AppHandle, tab: Value, path: String) -> Result<Value, String> {
    let name = path.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().filter(|n| !n.is_empty()).ok_or("INVALID_MESSAGE")?.to_owned();
    let dir = tab_dir(&tab);
    std::fs::create_dir_all(&dir).map_err(|_| "IO_ERROR")?;
    // Cópia antiga ou parcial de mesmo nome sai antes: falha nunca abre arquivo velho.
    let _ = std::fs::remove_file(dir.join(&name));
    let _ = std::fs::remove_file(dir.join(format!(".{name}.lcpart")));
    // Escuta antes de pedir: o fim pode chegar antes do `job` voltar.
    let (tx, rx) = mpsc::channel::<Value>();
    let id = app.listen_any("xfer", move |e| { if let Ok(v) = serde_json::from_str::<Value>(e.payload()) { let _ = tx.send(v); } });
    let r = serde_json::from_value(tab).map_err(|_| "INVALID_MESSAGE".to_owned())
        .and_then(|t| crate::xfer::xfer_download(app.clone(), t, path, Some(dir.to_string_lossy().into_owned())))
        .and_then(|job| loop {
            // ponytail: espera sem prazo total; arquivo enorme segura a chamada até acabar (o front não bloqueia).
            let v = rx.recv_timeout(Duration::from_secs(600)).map_err(|_| "TIMEOUT".to_owned())?;
            if v["job"] != job.as_str() { continue }
            match v["state"].as_str() {
                Some("done") => break Ok(v["final_path"].as_str().unwrap_or_default().to_owned()),
                Some("error") => break Err(v["error"].as_str().unwrap_or("IO_ERROR").to_owned()),
                Some("canceled") => break Err("CANCELED".to_owned()),
                _ => {}
            }
        });
    app.unlisten(id);
    let p = r?;
    // Confere também o nome gravado de fato (free_name e normalização do Windows podem mudá-lo).
    let disk = std::path::Path::new(&p).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    let opened = !blocked(&name) && !blocked(&disk);
    if opened { app.opener().open_path(&p, None::<&str>).map_err(|_| "OPEN_FAILED")?; }
    Ok(json!({ "path": p, "opened": opened }))
}

/// Apaga as cópias temporárias da aba (terminal encerrado). Erro ignorado: pasta pode não existir.
#[tauri::command]
pub fn xfer_open_cleanup(tab: Value) { let _ = std::fs::remove_dir_all(tab_dir(&tab)); }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloqueia_executaveis() {
        for n in ["a.exe", "B.BAT", "x.cmd", "s.ps1", "v.vbs", "j.js", "m.msi", "l.lnk", "h.hta", "r.reg", "u.url", "run.sh", "a.tar.SCR"] { assert!(blocked(n), "{n}"); }
        for n in ["evil.bat.", "evil.bat ", "evil.cmd::$DATA", "x.msc", "x.chm", "x.settingcontent-ms", "x.xll", "x.png.exe", "sem_ext", "js", "x.png:y.exe"] { assert!(blocked(n), "{n}"); }
        for n in ["index.html", "a.png", "notas.md", "x.json", "A.PDF"] { assert!(!blocked(n), "{n}"); }
    }

    #[test]
    fn pasta_temporaria_sem_fuga() {
        let d = tab_dir(&json!({"conn":"local","sid":"../../etc","ssh":{"user":"r/o\\ot","host":"..\\h:o st","port":22}}));
        let rel = d.strip_prefix(std::env::temp_dir().join("live-cmd")).unwrap();
        assert_eq!(rel.components().count(), 2);
        assert!(rel.components().all(|c| matches!(c, std::path::Component::Normal(_))));
        assert!(!d.to_string_lossy().contains(".."));
        assert_eq!(clean(".."), "_");
        assert_eq!(clean("pc-1"), "pc-1");
    }
}
