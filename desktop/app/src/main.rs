//! live-cmd: app de bandeja do Windows (design `docs/design/desktop-app.md`).
//! Sobe só na bandeja; a janela (Parear | Aparelhos | Configurações) abre pelo menu.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod admin;
mod agents;
mod agente_app;
mod clip;
mod daemon;
mod hist;
mod host;

mod settings;
mod ssh;
mod sftp;
mod xfer;
mod xopen;
mod xhist;
mod sys;
mod term;

use std::sync::Mutex;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use windows::Win32::UI::WindowsAndMessaging::{IDOK, MB_DEFBUTTON2, MB_ICONQUESTION, MB_ICONWARNING, MB_OK, MB_OKCANCEL, MB_SETFOREGROUND, MessageBoxW};
use windows::core::HSTRING;

use host::State as HostState;
use live_cmd_echo::ipc::{self, ServiceClient};
use settings::autostart;

struct App {
    /// O host mora no daemon `live-cmd-termd`; isto é só o cliente do pipe.
    svc: ServiceClient,
    data_dir: std::path::PathBuf,
    settings: Mutex<settings::Settings>,
    /// URI da OTK ativa: só para o QR e o "Copiar link"; nunca vai para texto, log ou UI.
    link: Mutex<Option<String>>,
}

fn state_name(s: HostState) -> &'static str {
    match s { HostState::Running => "running", HostState::Connecting => "connecting", HostState::Error => "error" }
}

fn devices_text(n: usize) -> String {
    match n { 0 => "Nenhum aparelho conectado".into(), 1 => "1 aparelho conectado".into(), n => format!("{n} aparelhos conectados") }
}

/// QR do URI como SVG em data URL, para um `<img>`. O URI só existe nos módulos do desenho.
fn qr_data_url(uri: &str) -> Result<String, String> {
    // Sem o app, a câmera abre o release do APK; o leitor do app usa o que vem depois do `#`.
    qr_svg_data_url(&format!("https://github.com/yagoriccomi/live-cmd/releases/latest#{uri}"))
}

/// QR do texto tal como veio (o do autenticador precisa do `otpauth://` cru).
pub(crate) fn qr_svg_data_url(text: &str) -> Result<String, String> {
    let code = qrcode::QrCode::new(text.as_bytes()).map_err(|_| "QR")?;
    let w = code.width();
    let q = 4;
    let mut d = String::new();
    for (i, c) in code.to_colors().into_iter().enumerate() {
        if c == qrcode::Color::Dark { d += &format!("M{} {}h1v1h-1z", i % w + q, i / w + q); }
    }
    let n = w + 2 * q;
    let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {n} {n}" shape-rendering="crispEdges"><rect width="{n}" height="{n}" fill="#fff"/><path d="{d}" fill="#000"/></svg>"##);
    Ok(format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg)))
}

use tauri_plugin_updater::UpdaterExt;

/// Versão nova disponível no GitHub Releases, se houver.
#[tauri::command]
async fn check_update(app: AppHandle) -> Result<Option<String>, String> {
    let u = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    Ok(u.map(|u| u.version))
}

#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    let u = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?.ok_or("sem atualização")?;
    // No Windows o updater lança o instalador NSIS e sai com `exit(0)` dentro de `download_and_install`;
    // o instalador reabre o app (`restart_after_install` é true por padrão). Logo, nada roda depois daqui.
    u.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn status(app: State<App>) -> Value {
    let s = app.svc.status();
    json!({ "state": state_name(s.state), "connected": s.connected, "pairing_expires_ms": s.pairing_expires_ms, "now_ms": host::now_ms() })
}

/// Link ainda válido: há URI guardado e o host ainda tem a OTK pendente.
fn pending(link: Option<String>, expires_ms: Option<u64>) -> Option<(String, u64)> {
    Some((link?, expires_ms?))
}

/// QR da OTK pendente, sem gerar outra (P13: reabrir/restaurar a janela mostra a mesma OTK).
#[tauri::command]
fn qr(app: State<App>) -> Result<Value, String> {
    let exp = app.svc.status().pairing_expires_ms;
    let (uri, exp) = pending(app.link.lock().unwrap().clone(), exp).ok_or("EXPIRED")?;
    Ok(json!({ "qr": qr_data_url(&uri)?, "expires_ms": exp, "now_ms": host::now_ms() }))
}

/// Nova OTK (invalida a anterior, C2 §1) e o QR dela.
#[tauri::command]
fn pair(app: State<App>) -> Result<Value, String> {
    clip::clear_if_ours();
    *app.link.lock().unwrap() = Some(app.svc.pair()?);
    qr(app)
}

fn cancel(app: &App) {
    app.svc.cancel_pair();
    *app.link.lock().unwrap() = None;
    clip::clear_if_ours();
}

#[tauri::command]
fn cancel_pair(app: State<App>) { cancel(&app) }

/// Desvio de C2 §1 pendente de aprovação (P11); ver `clip.rs`.
#[tauri::command]
fn copy_link(app: State<App>, window: tauri::WebviewWindow) -> Result<(), String> {
    let link = app.link.lock().unwrap().clone().ok_or("EXPIRED")?;
    clip::copy_secret(window.hwnd().map_err(|_| "CLIPBOARD")?, &link)
}

/// Chave "aceitar agente" (070, spec 4.5): `on` liga por 12 h (renova) ou desliga; `None` só lê.
#[tauri::command]
fn agent_key(app: State<App>, on: Option<bool>) -> Result<Value, String> {
    app.svc.rpc("agent_key", match on { Some(b) => json!({"on": b}), None => json!({}) })
}

/// Resposta ao pedido de confirmação do agente (070, `agent-confirm`).
#[tauri::command]
fn agent_answer(app: State<App>, id: u64, ok: bool) -> Result<Value, String> { app.svc.rpc("agent_answer", json!({"id": id, "ok": ok})) }

/// Lista de agentes, registro do dia e corte (070): só leitura ou corte, sem argumentos do usuário.
#[tauri::command]
fn agent_rpc(app: State<App>, op: String) -> Result<Value, String> {
    if !matches!(op.as_str(), "agent_list" | "agent_log" | "agent_cut") { return Err("INVALID_MESSAGE".into()); }
    app.svc.rpc(&op, json!({}))
}

#[tauri::command]
fn devices(app: State<App>) -> Vec<Value> {
    let mut list = app.svc.devices();
    list.sort_by_key(|d| (!d.connected, std::cmp::Reverse(d.paired_at_ms)));
    list.into_iter().map(|d| json!({ "id": URL_SAFE_NO_PAD.encode(d.client_pk), "label": d.label, "paired_at_ms": d.paired_at_ms, "connected": d.connected })).collect()
}

#[tauri::command]
fn revoke(app: State<App>, id: String) -> Result<(), String> {
    let pk: [u8; 32] = URL_SAFE_NO_PAD.decode(id).ok().and_then(|b| b.try_into().ok()).ok_or("INVALID_MESSAGE")?;
    app.svc.revoke(pk)
}

#[tauri::command]
fn get_settings(app: State<App>) -> Value {
    let (profiles, profiles_error_line) = match settings::profiles(&app.data_dir) {
        Ok(p) => (p.map(|l| l.into_iter().map(|(n, c)| json!({ "name": n, "command": c })).collect::<Vec<_>>()), None),
        Err(line) => (None, Some(line)),
    };
    json!({
        "autostart": autostart::is_enabled(autostart::RUN_KEY),
        "server": app.settings.lock().unwrap().server,
        "scrollback": app.settings.lock().unwrap().scrollback(),
        "profiles": profiles, "profiles_error_line": profiles_error_line,
        "version": env!("CARGO_PKG_VERSION"),
    })
}

fn apply_autostart(app: &AppHandle, on: bool) -> Result<(), String> {
    let r = autostart::command().and_then(|c| autostart::set(autostart::RUN_KEY, on, &c));
    refresh_tray(app, true);
    r
}

#[tauri::command]
fn set_autostart(app: AppHandle, on: bool) -> Result<(), String> { apply_autostart(&app, on) }

/// Valida, grava e reinicia o host com o novo servidor.
#[tauri::command]
fn set_server(app: State<App>, server: String) -> Result<(), String> {
    let server = server.trim().to_string();
    if !settings::valid_server(&server) { return Err("INVALID_SERVER".into()); }
    let mut s = app.settings.lock().unwrap();
    let new = settings::Settings { server, scrollback: s.scrollback };
    settings::save(&app.data_dir, &new)?;
    *app.link.lock().unwrap() = None;
    clip::clear_if_ours();
    // O daemon relê o servidor do disco; as sessões continuam abertas.
    app.svc.restart()?;
    *s = new;
    Ok(())
}

/// Editor de perfis: lista atual (ou `null` sem arquivo) e shells detectados.
#[tauri::command]
fn get_profiles(app: State<App>) -> Value {
    let list = settings::profiles_full(&app.data_dir).ok().flatten();
    let shells: Vec<Value> = settings::detect_shells().into_iter().map(|(l, c)| json!({ "label": l, "command": c })).collect();
    json!({ "profiles": list, "shells": shells })
}

/// Grava `profiles.json` e reinicia o host (no daemon) para relê-lo; sessões abertas continuam (ficam no hub).
/// ponytail: o reinício derruba por instantes os outros PCs (reconectam sozinhos); trocar por recarga só dos perfis no host.
#[tauri::command]
fn save_profiles(app: State<App>, profiles: Vec<settings::Profile>) -> Result<Vec<settings::Profile>, String> {
    let saved = settings::save_profiles(&app.data_dir, profiles)?;
    app.svc.restart()?;
    Ok(saved)
}

/// Editor de agentes: lista atual (ou `null` sem arquivo), padrão e linha de erro se JSON inválido.
#[tauri::command]
fn get_agent_profiles(app: State<App>) -> Value {
    let (agents, error_line) = match settings::agent_profiles_raw(&app.data_dir) {
        Ok(list) => (list, None),
        Err(line) => (None, Some(line)),
    };
    json!({ "agents": agents, "defaults": settings::default_agents(), "error_line": error_line })
}

/// Grava `agent-profiles.json`; o host relê sob demanda (sem precisar reiniciar o daemon).
#[tauri::command]
fn save_agent_profiles(app: State<App>, agents: Vec<settings::AgentProfile>) -> Result<Vec<settings::AgentProfile>, String> {
    settings::save_agent_profiles(&app.data_dir, agents)
}

/// Linhas de histórico por aba (100–100000); vale para abas novas.
#[tauri::command]
fn set_scrollback(app: State<App>, lines: usize) -> Result<(), String> {
    let mut s = app.settings.lock().unwrap();
    let new = settings::Settings { server: s.server.clone(), scrollback: Some(lines.clamp(100, 100_000)) };
    settings::save(&app.data_dir, &new)?;
    *s = new;
    Ok(())
}

/// TURN: caminho do `.env` (vazio = `<dados>/turn.env`). Vale na próxima conexão (lido a cada peer).
/// Nunca devolve o conteúdo do `.env`: só se ele existe.
#[tauri::command]
fn get_turn(app: State<App>) -> Value {
    let s = live_cmd_echo::turn_settings(&app.data_dir);
    let path = live_cmd_echo::turn_env_path(&app.data_dir, &s);
    json!({ "env_path": s.env_path, "effective": path.display().to_string(), "exists": path.is_file() })
}

#[tauri::command]
fn set_turn(app: State<App>, env_path: String) -> Result<Value, String> {
    live_cmd_echo::turn_settings_save(&app.data_dir, &live_cmd_echo::TurnSettings { env_path: env_path.trim().to_owned() })?;
    Ok(get_turn(app))
}

fn apply_opacity(app: &AppHandle, w: &tauri::WebviewWindow) {
    sys::window_opacity(w, settings::appearance(&app.state::<App>().data_dir).opacity);
}

/// Aparência (tema, fonte, vidro, brilho, animações): a mesma que o celular lê e grava por `settings_get`/`settings_set`.
#[tauri::command]
fn get_appearance(app: State<App>) -> Value { settings::appearance(&app.data_dir).json() }

/// Só os campos mandados mudam (lista branca e faixas de `Appearance::patch`); todas as janelas recebem `appearance`.
#[tauri::command]
fn set_appearance(handle: AppHandle, app: State<App>, patch: serde_json::Map<String, Value>) -> Result<Value, String> {
    let a = settings::appearance(&app.data_dir).patch(&patch).map_err(|e| e.code().to_owned())?;
    settings::save_appearance(&app.data_dir, &a)?;
    let _ = handle.emit("appearance", a.json());
    for w in handle.webview_windows().values() { sys::window_opacity(w, a.opacity); }
    Ok(a.json())
}

/// Daemon no ar é de outra versão do app (sobreviveu à atualização): o host remoto ainda roda o código antigo.
/// Daemon antigo não manda `app` e conta como desatualizado. Em debug o daemon não fica em `daemon\<versão>`: nunca.
#[tauri::command(async)]
fn daemon_stale(app: State<App>) -> bool {
    if cfg!(debug_assertions) { return false; }
    ipc::probe(&app.svc.ep).is_ok_and(|h| h.app != env!("CARGO_PKG_VERSION"))
}

/// Troca o daemon pelo desta versão: encerra o atual (terminais e aparelhos caem; as sessões salvas reabrem) e sobe outro.
#[tauri::command(async)]
fn daemon_restart(handle: AppHandle) -> Result<(), String> {
    let app = handle.state::<App>();
    term::shutdown(&handle);
    app.svc.shutdown()?;
    if !(0..50).any(|_| { std::thread::sleep(std::time::Duration::from_millis(100)); matches!(ipc::probe(&app.svc.ep), Err(ipc::Fail::Absent)) }) {
        return Err("DAEMON_BUSY".into());
    }
    daemon::ensure(&app.svc.ep).map(drop)
}

/// Abre a pasta de dados (perfis, trust store e, no futuro, logs) no Explorer.
#[tauri::command]
fn open_data_dir(app: State<App>) -> Result<(), String> {
    std::process::Command::new("explorer").arg(&app.data_dir).spawn().map(drop).map_err(|_| "IO_ERROR".into())
}

/// Parear, Aparelhos e Configurações são painéis da janela do terminal (V1 Aurora): abre (ou traz
/// para frente) a janela e pede o painel. Janela nova recebe o painel pelo hash da URL.
fn open_window(app: &AppHandle, tab: &str) {
    if let Some(w) = app.get_webview_window("terminal") {
        let _ = w.emit("tab", tab);
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    build_terminal(app, &format!("terminal.html#{tab}"));
}

/// Terminal Desktop (design §6): janela própria, redimensionável.
fn open_terminal(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("terminal") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    build_terminal(app, "terminal.html");
}

fn build_terminal(app: &AppHandle, url: &str) {
    let w = WebviewWindowBuilder::new(app, "terminal", WebviewUrl::App(url.into()))
        .title("Terminal Desktop — live-cmd").decorations(false).inner_size(1280.0, 800.0).min_inner_size(560.0, 360.0).center().disable_drag_drop_handler().build();
    if let Ok(w) = w { apply_opacity(app, &w); fit_window(&w, true); }
}

mod window_fit;
static FIT_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Encaixa a janela na área útil (sem a barra de tarefas) do monitor onde está o centro dela:
/// encolhe se não couber e puxa para dentro o que ficou fora da tela. `grow`: ocupa a área útil toda.
fn fit_window(w: &tauri::WebviewWindow, grow: bool) {
    if w.is_maximized().unwrap_or(false) || w.is_minimized().unwrap_or(false) || w.is_fullscreen().unwrap_or(false) { return; }
    let (Ok(pos), Ok(size)) = (w.outer_position(), w.outer_size()) else { return };
    // Sem decoração, o retângulo externo inclui a borda invisível de redimensionamento: o encaixe
    // mede pelo cliente (o que se vê) para não "corrigir" estouro falso (tickets 051 e 052).
    let (ip, is) = (w.inner_position().unwrap_or(pos), w.inner_size().unwrap_or(size));
    let (cx, cy) = (pos.x as f64 + size.width as f64 / 2.0, pos.y as f64 + size.height as f64 / 2.0);
    let mon = w.monitor_from_point(cx, cy).ok().flatten().or_else(|| w.current_monitor().ok().flatten())
        .or_else(|| w.primary_monitor().ok().flatten());
    let Some(mon) = mon else { return };
    let a = mon.work_area();
    let (ax, ay, aw, ah) = (a.position.x, a.position.y, a.size.width as i32, a.size.height as i32);
    let outer = (pos.x, pos.y, size.width as i32, size.height as i32);
    let (x, y, ww, wh) = window_fit::fit_visible(outer, (ip.x, ip.y, is.width as i32, is.height as i32), (ax, ay, aw, ah), grow);
    if (ww, wh) != (outer.2, outer.3) {
        // set_size é do conteúdo: desconta a borda.
        let _ = w.set_size(tauri::PhysicalSize::new((ww - outer.2 + is.width as i32).max(1) as u32, (wh - outer.3 + is.height as i32).max(1) as u32));
    }
    if (x, y) != (pos.x, pos.y) { let _ = w.set_position(tauri::PhysicalPosition::new(x, y)); }
}

/// `Moved` chega a cada passo do arraste: encaixa só 400 ms depois do último, quando o usuário soltou.
fn fit_later(w: &tauri::Window) {
    use std::sync::atomic::Ordering;
    let g = FIT_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let app = w.app_handle().clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        if FIT_GEN.load(Ordering::SeqCst) != g { return; }
        // Botão do mouse ainda preso: arraste parado no meio, não solta ainda.
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
        if unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } as u16 & 0x8000 != 0 { return fit_later_retry(&app, g); }
        if let Some(w) = app.get_webview_window("terminal") { fit_window(&w, false); }
    });
}
fn fit_later_retry(app: &AppHandle, g: u64) {
    let app = app.clone();
    std::thread::spawn(move || {
        while unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(windows::Win32::UI::Input::KeyboardAndMouse::VK_LBUTTON.0 as i32) } as u16 & 0x8000 != 0 {
            std::thread::sleep(Duration::from_millis(100));
        }
        if !window_fit::retry_current(g, FIT_GEN.load(std::sync::atomic::Ordering::SeqCst)) { return; }
        if let Some(w) = app.get_webview_window("terminal") { fit_window(&w, false); }
    });
}

/// Menu ☰ do terminal: abre Parear/Aparelhos/Configurações ou sai.
#[tauri::command]
fn tray_action(app: AppHandle, id: String) {
    match id.as_str() {
        "pair" | "devices" | "settings" => open_window(&app, &id),
        "quit" => quit(&app),
        "stop_terminals" => stop_terminals(&app),
        _ => {}
    }
}

fn ask(text: &str, flags: windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE) -> bool {
    unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from("live-cmd"), flags | MB_SETFOREGROUND) == IDOK }
}

/// "Sair" fecha só o app: terminais, programas e aparelhos seguem no daemon; abrir o app reconecta.
fn quit(app: &AppHandle) {
    cancel(&app.state::<App>());
    term::shutdown(app);
    exit_closing(app);
}

/// 016: fecha as janelas antes de sair; sem isso o WebView2 não grava o localStorage (ex.: `fold-side`).
fn exit_closing(app: &AppHandle) {
    for w in app.webview_windows().values() { let _ = w.destroy(); }
    app.exit(0);
}

/// "Encerrar terminais": para o daemon (sessões, programas e aparelhos caem) e fecha o app.
fn stop_terminals(app: &AppHandle) {
    let a = app.state::<App>();
    let n = a.svc.status().connected;
    // ponytail: MessageBox nativa tem botões OK/Cancelar, não "Encerrar"/"Cancelar"; usar tauri-plugin-dialog se o rótulo importar.
    let who = match n { 0 => String::new(), 1 => " 1 aparelho será desconectado.".into(), n => format!(" {n} aparelhos serão desconectados.") };
    let msg = format!("Encerrar os terminais deste PC?\n\nOs programas em execução nos terminais são encerrados.{who} O live-cmd também fecha. Os terminais abertos serão reabertos na próxima vez.");
    if !ask(&msg, MB_OKCANCEL | MB_ICONQUESTION | MB_DEFBUTTON2) { return; }
    cancel(&a);
    term::shutdown(app);
    if let Err(e) = a.svc.shutdown() { live_cmd_echo::hlog(&format!("app: encerrar terminais falhou ({e})")); }
    exit_closing(app);
}

/// Bandeja: troca o daemon pelo desta versão sem fechar o app (o aviso de versão só aparece quando o daemon é antigo).
fn restart_terminals(app: &AppHandle) {
    let msg = "Reiniciar o serviço de terminais?\n\nOs programas em execução nos terminais deste PC são encerrados e aparelhos conectados caem. Os terminais salvos reabrem em seguida.";
    if !ask(msg, MB_OKCANCEL | MB_ICONQUESTION | MB_DEFBUTTON2) { return; }
    let app = app.clone();
    std::thread::spawn(move || match daemon_restart(app.clone()) {
        Ok(()) => if let Some(w) = app.get_webview_window("terminal") { let _ = w.eval("location.reload()"); },
        Err(e) => live_cmd_echo::hlog(&format!("app: reiniciar terminais falhou ({e})")),
    });
}

fn build_menu(app: &AppHandle, state: HostState, connected: usize) -> tauri::Result<Menu<tauri::Wry>> {
    let sep = || PredefinedMenuItem::separator(app);
    let menu = Menu::new(app)?;
    if state == HostState::Error {
        menu.append(&MenuItem::with_id(app, "status", "⚠ Sem conexão com o servidor — tentando de novo", false, None::<&str>)?)?;
        menu.append(&MenuItem::with_id(app, "settings", "Ver detalhes", true, None::<&str>)?)?;
    } else if state == HostState::Connecting {
        menu.append(&MenuItem::with_id(app, "status", "Conectando ao servidor…", false, None::<&str>)?)?;
    } else {
        menu.append(&MenuItem::with_id(app, "status", format!("● Pronto · {}", devices_text(connected)), false, None::<&str>)?)?;
    }
    menu.append(&sep()?)?;
    menu.append(&MenuItem::with_id(app, "terminal", "Abrir Terminal Desktop", true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "pair", "Novo Pareamento (Exibir QR Code)", true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "devices", "Dispositivos Conectados", true, None::<&str>)?)?;
    menu.append(&sep()?)?;
    menu.append(&CheckMenuItem::with_id(app, "autostart", "Iniciar com o Windows", true, autostart::is_enabled(autostart::RUN_KEY), None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "settings", "Configurações", true, None::<&str>)?)?;
    menu.append(&sep()?)?;
    menu.append(&MenuItem::with_id(app, "restart_terminals", "Reiniciar terminais…", true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "stop_terminals", "Encerrar terminais…", true, None::<&str>)?)?;
    menu.append(&MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?)?;
    Ok(menu)
}

/// Último (estado, conectados) desenhado na bandeja.
static TRAY_SHOWN: Mutex<Option<(HostState, usize)>> = Mutex::new(None);

/// Atualiza ícone, tooltip e menu quando o estado muda (ou `force`).
fn refresh_tray(app: &AppHandle, force: bool) {
    let s = app.state::<App>().svc.status();
    let key = (s.state, s.connected);
    {
        let mut shown = TRAY_SHOWN.lock().unwrap();
        if !force && *shown == Some(key) { return; }
        *shown = Some(key);
    }
    let Some(tray) = app.tray_by_id("main") else { return };
    let (icon, tip): (&[u8], String) = match s.state {
        HostState::Running => (include_bytes!("../icons/tray-running.png"), format!("live-cmd — pronto · {}", devices_text(s.connected))),
        HostState::Connecting => (include_bytes!("../icons/tray-connecting.png"), "live-cmd — conectando ao servidor…".into()),
        HostState::Error => (include_bytes!("../icons/tray-error.png"), "live-cmd — sem conexão com o servidor. Clique para ver.".into()),
    };
    let _ = tray.set_icon(Image::from_bytes(icon).ok());
    let _ = tray.set_tooltip(Some(tip));
    if let Ok(m) = build_menu(app, s.state, s.connected) { let _ = tray.set_menu(Some(m)); }
}

fn tray(app: &AppHandle) -> tauri::Result<TrayIcon> {
    TrayIconBuilder::with_id("main")
        .icon(Image::from_bytes(include_bytes!("../icons/tray-connecting.png"))?)
        // Clique simples não abre o menu (engolia o duplo clique); menu fica no botão direito.
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|t, e| if let tauri::tray::TrayIconEvent::DoubleClick { .. } = e { open_terminal(t.app_handle()) })
        .on_menu_event(|app, e| match e.id().as_ref() {
            "terminal" => open_terminal(app),
            "pair" => open_window(app, "pair"),
            "devices" => open_window(app, "devices"),
            "settings" => open_window(app, "settings"),
            "autostart" => {
                let on = !autostart::is_enabled(autostart::RUN_KEY);
                if apply_autostart(app, on).is_err() {
                    // ponytail: MessageBox no lugar da notificação do Windows; trocar por tauri-plugin-notification se incomodar.
                    ask("Não foi possível ativar o início com o Windows.", MB_OK | MB_ICONWARNING);
                }
            }
            "quit" => quit(app),
            "stop_terminals" => stop_terminals(app),
            "restart_terminals" => restart_terminals(app),
            _ => {}
        })
        .build(app)
}

fn main() {
    // 071: processo elevado do "Perdi o celular"; nada de janela.
    if std::env::args().any(|a| a == "--totp-reset") { std::process::exit(admin::reset_mode()); }
    // E2E (app/e2e): `LIVE_CMD_INSTANCE` isola o pipe do daemon, dispensa a instância única e abre o terminal.
    let e2e = std::env::var_os("LIVE_CMD_INSTANCE").is_some();
    let mut b = tauri::Builder::default();
    if !e2e { b = b.plugin(tauri_plugin_single_instance::init(|app, _, _| open_terminal(app))); }
    b
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![tray_action, status, qr, pair, cancel_pair, copy_link, devices, revoke, agent_key, agent_answer, agent_rpc, get_settings, set_autostart, set_server, open_data_dir, get_profiles, save_profiles, get_agent_profiles, save_agent_profiles, set_scrollback, get_turn, set_turn, check_update, install_update,
            term::term_list, term::term_waiting, term::term_create, term::term_attach, term::term_detach, term::term_close, term::term_input, term::term_paste,
            term::term_resize, term::term_scroll, term::clip_copy, term::term_connections, term::remote_add, term::remote_connect, term::remote_manual, term::remote_manual_pair, term::remote_manual_answer, term::manual_host_answer,
            term::remote_disconnect, term::remote_remove,
            term::term_export, term::term_export_file, term::term_lines, term::term_clear, term::term_conn_stats, term::term_busy, term::term_rename, term::term_dirs, term::term_layout_get, term::term_layout_set, term::remote_rename,
            agents::agent_list, agents::agent_resume, agents::agent_remove, agents::agent_default_get, agents::agent_default_set, agents::agent_args, agents::agent_icon_get, agents::agent_icon_set,
            xfer::xfer_list, xfer::xfer_mkdir, xfer::get_xfer_tiers, xfer::set_xfer_tiers, xfer::xfer_upload, xfer::xfer_download, xfer::xfer_cancel, xopen::xfer_open_remote, xopen::xfer_open_cleanup, xhist::xfer_history, xhist::xfer_last_dir, xhist::xfer_set_dir, xhist::xfer_open, xhist::xfer_window,
            ssh::ssh_list, ssh::ssh_save, ssh::ssh_import, ssh::ssh_remove, ssh::ssh_probe, ssh::ssh_connect, ssh::ssh_sessions, ssh::ssh_reconnect, ssh::ssh_git, ssh::ssh_stats,
            hist::hist_meta, hist::hist_list, hist::hist_clear, hist::hist_sessions, sys::sys_stats, get_appearance, set_appearance, daemon_stale, daemon_restart,
            admin::term_admin_unlock, admin::term_admin_status, admin::totp_status, admin::totp_begin, admin::totp_confirm, admin::totp_reset, admin::uac_silent])
        .setup(move |a| {
            let dir = settings::data_dir()?;
            let s = settings::load(&dir)?;
            // Host, sessões deste PC e telas do celular (Agentes, SSH, Histórico) moram no daemon, que lê os
            // mesmos arquivos; o histórico das abas de outros PCs é gravado aqui, no mesmo `history.jsonl`.
            let history = hist::History::default();
            let ep = ipc::Endpoint::user()?;
            if let Err(e) = daemon::ensure(&ep) { live_cmd_echo::hlog(&format!("app: daemon indisponível ({e})")); }
            let svc = ServiceClient::new(ep);
            // 071: reiniciar o app fecha os terminais de administrador e invalida a autorização. Falha não impede subir.
            if let Err(e) = svc.rpc("admin_reset", json!({})) { live_cmd_echo::hlog(&format!("app: admin_reset falhou ({e})")); }
            // Celular mudou a aparência ou um agente passou a esperar confirmação: as janelas desktop recebem o evento.
            let h = a.handle().clone();
            svc.watch(move |ev: &str, v: Value| {
                if ev == "appearance" && let Some(o) = v["opacity"].as_u64() { for w in h.webview_windows().values() { sys::window_opacity(w, o as u8); } }
                // 073: ação do agente roda aqui, com ou sem janela aberta.
                if ev == "agent-app" { return agente_app::on_event(&h, v); }
                let _ = h.emit(ev, v);
            });
            a.manage(App { svc, data_dir: dir, settings: Mutex::new(s), link: Mutex::new(None) });
            a.manage(term::Term::default());
            a.manage(admin::Totp::default());
            a.manage(history);
            term::start(a.handle());
            tray(a.handle())?;
            refresh_tray(a.handle(), true);
            if e2e { open_terminal(a.handle()); }
            // Laço de 1 s: bandeja segue o host; link sai do clipboard quando a OTK expira ou é usada.
            // A cada 5 s confere o daemon e sobe outro se ele saiu (travou, foi encerrado por fora).
            let h = a.handle().clone();
            std::thread::spawn(move || for tick in 1u64.. {
                std::thread::sleep(Duration::from_secs(1));
                let app = h.state::<App>();
                if tick % 5 == 0 && matches!(ipc::probe(&app.svc.ep), Err(ipc::Fail::Absent | ipc::Fail::Version(_)))
                    && let Err(e) = daemon::ensure(&app.svc.ep) { live_cmd_echo::hlog(&format!("app: daemon indisponível ({e})")); }
                if app.svc.status().pairing_expires_ms.is_none() && app.link.lock().unwrap().take().is_some() {
                    clip::clear_if_ours();
                }
                refresh_tray(&h, false);
            });
            Ok(())
        })
        .on_window_event(|w, e| {
            // P13: fechar/minimizar não invalida a OTK (vale até 300 s ou o uso). Fechar destrói a
            // janela e o QR com ela; minimizar avisa a UI para tirar o QR da tela até restaurar.
            match (w.label(), e) {
                ("terminal", WindowEvent::Moved(_)) => fit_later(w),
                ("terminal", WindowEvent::ScaleFactorChanged { .. }) => fit_later(w),
                ("terminal", WindowEvent::Resized(_)) => { let _ = w.emit("visible", !w.is_minimized().unwrap_or(false)); }
                ("terminal", WindowEvent::Destroyed) => term::shutdown(w.app_handle()),
                _ => {}
            }
        })
        .build(tauri::generate_context!())
        .expect("tauri")
        .run(|_, e| {
            // Sem janela o app continua na bandeja; só "Sair" encerra.
            if let RunEvent::ExitRequested { code: None, api, .. } = e { api.prevent_exit(); }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qr_nao_carrega_uri_em_texto() {
        let uri = "remoteterm://pair?v=1&session=s&otk=SEGREDO&host_pk=p&server=wss://x.dev";
        let url = qr_data_url(uri).unwrap();
        let svg = String::from_utf8(STANDARD.decode(url.strip_prefix("data:image/svg+xml;base64,").unwrap()).unwrap()).unwrap();
        assert!(svg.starts_with("<svg") && svg.contains("<path d=\"M"));
        assert!(!svg.contains("SEGREDO") && !svg.contains("remoteterm") && !url.contains("SEGREDO"));
    }
    #[test]
    fn qr_so_com_otk_pendente() {
        assert_eq!(pending(Some("u".into()), Some(5)), Some(("u".into(), 5)));
        assert_eq!(pending(Some("u".into()), None), None); // usada ou expirada no host
        assert_eq!(pending(None, Some(5)), None); // host reiniciado sem link nosso
    }
    #[test]
    fn texto_de_aparelhos() {
        assert_eq!(devices_text(0), "Nenhum aparelho conectado");
        assert_eq!(devices_text(1), "1 aparelho conectado");
        assert_eq!(devices_text(2), "2 aparelhos conectados");
    }
}
