//! Histórico de transferências (035) e última pasta por máquina (031): `<data_dir>/xfer-history.jsonl`
//! (uma linha por transferência concluída) e `<data_dir>/xfer-dirs.json`.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use tauri::{AppHandle, Manager};

use crate::App;
use crate::xfer::Tab;

/// Mais recentes primeiro, no máximo isto. ponytail: lê o arquivo inteiro; rotacionar quando passar de alguns MB.
const LIMIT: usize = 200;
static LOCK: Mutex<()> = Mutex::new(());

/// Chave da máquina: `local`, `ssh:user@host:port` ou `lc:<conn>`.
pub fn host_key(t: &Tab) -> String {
    if let Some(s) = t.ssh.as_ref().filter(|v| !v.is_null()) {
        return format!("ssh:{}@{}:{}", s["user"].as_str().unwrap_or_default(), s["host"].as_str().unwrap_or_default(), s["port"].as_u64().unwrap_or(22));
    }
    if t.conn == crate::term::LOCAL { "local".into() } else { format!("lc:{}", t.conn) }
}

fn dir(app: &AppHandle) -> std::path::PathBuf { app.state::<App>().data_dir.clone() }

pub fn append(dd: &Path, key: &str, up: bool, src: &str, final_path: &str, size: u64) -> std::io::Result<()> {
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    let line = json!({"ts":ts,"host_key":key,"dir":if up {"up"} else {"down"},"src":src,"final_path":final_path,"size":size});
    let _g = LOCK.lock().unwrap();
    let mut f = OpenOptions::new().create(true).append(true).open(dd.join("xfer-history.jsonl"))?;
    writeln!(f, "{line}")
}

pub fn read(dd: &Path, key: &str) -> Vec<Value> {
    let s = fs::read_to_string(dd.join("xfer-history.jsonl")).unwrap_or_default();
    s.lines().rev().filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter(|v| v["host_key"] == key).take(LIMIT).collect()
}

/// Chamado por `xfer.rs` no `done`. Erro de gravação não derruba a transferência.
pub fn record(app: &AppHandle, key: &str, up: bool, src: &str, final_path: &str, size: u64) {
    let _ = append(&dir(app), key, up, src, final_path, size);
}

#[tauri::command]
pub fn xfer_history(app: AppHandle, host_key: String) -> Vec<Value> { read(&dir(&app), &host_key) }

fn dirs(dd: &Path) -> Map<String, Value> {
    fs::read_to_string(dd.join("xfer-dirs.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}
#[tauri::command]
pub fn xfer_last_dir(app: AppHandle, host_key: String) -> Option<String> { dirs(&dir(&app)).get(&host_key)?.as_str().map(Into::into) }
#[tauri::command]
pub fn xfer_set_dir(app: AppHandle, host_key: String, path: String) -> Result<(), String> {
    let dd = dir(&app);
    let _g = LOCK.lock().unwrap();
    let mut m = dirs(&dd);
    m.insert(host_key, path.into());
    fs::write(dd.join("xfer-dirs.json"), Value::Object(m).to_string()).map_err(|_| "IO_ERROR".into())
}

/// Abre o arquivo deste PC se existir; senão emite `xfer-mention` `{key, text}` (o terminal ouvirá: follow-up) e devolve `false`.
#[tauri::command]
pub fn xfer_open(app: AppHandle, host_key: String, path: String, local: bool) -> bool {
    use tauri::Emitter;
    use tauri_plugin_opener::OpenerExt;
    if local && Path::new(&path).exists() && app.opener().open_path(&path, None::<&str>).is_ok() { return true }
    let _ = app.emit("xfer-mention", json!({"key":host_key,"text":path}));
    false
}

/// Abre (ou foca) a janela do explorador da máquina da aba. `start`: pasta inicial da coluna remota (raiz git).
/// A aba chega à página por `window.XFER = {tab, key, start}`.
// async: criar janela num comando síncrono trava o WebView2 no Windows.
#[tauri::command(async)]
pub fn xfer_window(app: AppHandle, tab: Value, start: Option<String>) -> Result<(), String> {
    use std::hash::{Hash, Hasher};
    let t: Tab = serde_json::from_value(tab.clone()).map_err(|_| "INVALID_MESSAGE")?;
    let key = host_key(&t);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    key.hash(&mut h);
    let label = format!("files-{:x}", h.finish());
    if let Some(w) = app.get_webview_window(&label) { let _ = w.unminimize(); let _ = w.show(); return w.set_focus().map_err(|_| "IO_ERROR".into()) }
    let init = format!("window.XFER={};", json!({"tab":tab,"key":key,"start":start}));
    tauri::WebviewWindowBuilder::new(&app, label, tauri::WebviewUrl::App("files.html".into()))
        .title(format!("Arquivos… — {key}")).inner_size(1100.0, 720.0).min_inner_size(640.0, 420.0).center()
        .disable_drag_drop_handler().initialization_script(&init).build().map(drop).map_err(|_| "IO_ERROR".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(v: Value) -> Tab { serde_json::from_value(v).unwrap() }

    #[test]
    fn chave_do_host() {
        assert_eq!(host_key(&tab(json!({"conn":"local"}))), "local");
        assert_eq!(host_key(&tab(json!({"conn":"abc","sid":"1"}))), "lc:abc");
        assert_eq!(host_key(&tab(json!({"conn":"local","ssh":{"user":"u","host":"h","port":2222}}))), "ssh:u@h:2222");
        assert_eq!(host_key(&tab(json!({"conn":"local","ssh":null}))), "local");
    }

    #[test]
    fn historico_por_host_e_reaberto() {
        let dd = std::env::temp_dir().join(format!("xhist-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dd);
        fs::create_dir_all(&dd).unwrap();
        append(&dd, "local", true, r"C:\a.txt", r"C:\d\a (1).txt", 3).unwrap();
        append(&dd, "ssh:u@h:22", false, "/x/b", r"C:\D\b", 5).unwrap();
        append(&dd, "local", false, r"C:\c", r"C:\d\c", 7).unwrap();
        // `read` reabre o arquivo a cada chamada: é o mesmo caminho de depois de reiniciar o app.
        let l = read(&dd, "local");
        assert_eq!(l.len(), 2);
        assert_eq!(l[0]["src"], r"C:\c");
        assert_eq!(l[1]["final_path"], r"C:\d\a (1).txt");
        assert_eq!(l[1]["dir"], "up");
        assert_eq!(read(&dd, "ssh:u@h:22")[0]["size"], 5);
        assert!(read(&dd, "lc:x").is_empty());
        let _ = fs::remove_dir_all(&dd);
    }
}
