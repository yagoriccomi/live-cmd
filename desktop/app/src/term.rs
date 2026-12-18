//! Terminal Desktop (design §6): sessões deste PC (hub em processo, P5) e de outros PCs
//! (offerer C2/C3, pins em `remotes.json`). A tela de cada aba é um `vt100::Parser` aqui;
//! a WebView só desenha as linhas prontas. Nunca logar link, OTK, nomes nem conteúdo.
use std::collections::{HashMap, HashSet};
use std::num::NonZeroU16;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use crate::host::{Client, ClientEvent, RemotePin, parse_pair_link};
use crate::{App, agents, clip, settings};

pub(crate) const LOCAL: &str = "local";
const WIN: &str = "terminal";
const FILE: &str = "remotes.json";

/// PC remoto pareado. `id` = `host_pk` em base64url.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Remote { pub id: String, pub name: String, pub pin: RemotePin }

/// `osc`: o host já mandou `command_completed` (perfil com OSC 133); `busy`: Enter enviado sem `command_completed` depois.
/// `hint`: marca de wrap vinda do `screen_snapshot` (064), por linha visível: texto da linha quando o host a marcou.
/// Vale enquanto a linha tiver esse texto; saída nova que a reescreve derruba a marca.
/// Índice absoluto (scrollback mais antigo = 0): a marca segue a linha quando ela rola para o scrollback.
/// ponytail: `feed` apaga todas quando a rolagem não é exata (ver lá). Subir de nível exige bit por célula no vt100 (fork, recusado em 034).
struct View { vt: vt100::Parser, next: u64, osc: bool, busy: bool, hint: Vec<Option<String>> }

#[derive(Default)]
pub struct Term {
    local: Mutex<Option<Arc<Client>>>,
    remotes: Mutex<HashMap<String, Arc<Client>>>,
    /// Pareamentos em curso: o pin só é gravado no primeiro `Ready`.
    pending: Mutex<HashMap<String, Remote>>,
    /// Estado da conexão para a UI: `{state: connecting|ready|closed|off, attempt?, code?}`.
    states: Mutex<HashMap<String, Value>>,
    /// Chave `"<conn>/<session_id>"`.
    views: Mutex<HashMap<String, View>>,
    dirty: Mutex<HashSet<String>>,
}

fn nz(n: u16) -> NonZeroU16 { NonZeroU16::new(n).unwrap_or(NonZeroU16::MIN) }
fn key(conn: &str, sid: &str) -> String { format!("{conn}/{sid}") }
fn parser(app: &AppHandle, rows: u16, cols: u16) -> vt100::Parser {
    vt100::Parser::new(nz(rows), nz(cols), app.state::<App>().settings.lock().unwrap().scrollback())
}
fn view(vt: vt100::Parser) -> View { View { vt, next: 0, osc: false, busy: false, hint: vec![] } }

/// Histórico + tela em texto puro; linha quebrada pela largura (wrap) volta a ser uma só.
fn export(vt: &mut vt100::Parser, hint: &[Option<String>]) -> String { join(lines(vt, hint)) }

/// Trecho por linhas contadas a partir do fim do buffer (0 = última linha da tela), `hi >= lo`.
fn slice(vt: &mut vt100::Parser, hint: &[Option<String>], hi: usize, lo: usize) -> String {
    let l = lines(vt, hint);
    let n = l.len();
    join(l.into_iter().take(n.saturating_sub(lo)).skip(n.saturating_sub(hi + 1)).collect())
}

fn join(out: Vec<(String, bool)>) -> String {
    let mut s = String::new();
    for (l, wrap) in out { if wrap { s.push_str(&l) } else { s.push_str(l.trim_end()); s.push('\n') } }
    s.truncate(s.trim_end().len());
    s
}

/// Wrap da linha `r` da tela: o do parser ou a marca do snapshot, se a linha não mudou desde então.
/// `h`: índice absoluto da linha (scrollback mais antigo = 0), o mesmo de `View.hint`.
fn wrapped(s: &vt100::Screen, hint: &[Option<String>], r: u16, h: usize, text: &str) -> bool {
    s.row_wrapped(r) || hint.get(h).is_some_and(|m| m.as_deref() == Some(text))
}

fn lines(vt: &mut vt100::Parser, hint: &[Option<String>]) -> Vec<(String, bool)> {
    let (keep, cols) = (vt.screen().scrollback(), vt.screen().size().1.get());
    vt.screen_mut().set_scrollback(usize::MAX);
    // (texto, continua na linha seguinte)
    let mut out: Vec<(String, bool)> = (1..=vt.screen().scrollback()).rev()
        .map(|n| { vt.screen_mut().set_scrollback(n); let l = vt.screen().rows(0, cols).next().unwrap_or_default();
            let w = wrapped(vt.screen(), hint, 0, vt.screen().scrollback_len() - n, &l); (l, w) }).collect();
    vt.screen_mut().set_scrollback(0);
    let base = vt.screen().scrollback_len();
    let rows: Vec<String> = vt.screen().rows(0, cols).collect();
    out.extend(rows.into_iter().enumerate().map(|(i, l)| { let w = wrapped(vt.screen(), hint, i as u16, base + i, &l); (l, w) }));
    vt.screen_mut().set_scrollback(keep);
    out
}

/// Tela do `screen_snapshot` num parser limpo; `marks` = campo `wrapped` (ausente em host antigo: sem marca).
fn restore(v: &mut View, data: &[u8], marks: Option<&Value>, offset: u64) {
    v.vt.process(data);
    v.next = offset;
    let cols = v.vt.screen().size().1.get();
    let marks = marks.and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    // snapshot com margem DECSTBM ou tela alternativa: rolagem não passa pelo scrollback, marca não se acompanha
    if v.vt.screen().alternate_screen() || !seguro(data, RESTORE) { v.hint.clear(); return; }
    let base = v.vt.screen().scrollback_len();
    v.hint = std::iter::repeat_n(None, base).chain(v.vt.screen().rows(0, cols).zip(marks).map(|(l, m)| (m.as_bool() == Some(true)).then_some(l))).collect();
}

/// Saída a partir de `offset`; o que já foi desenhado (replay repetido) é pulado.
fn feed(v: &mut View, offset: u64, data: &[u8]) {
    let end = offset + data.len() as u64;
    if end <= v.next { return; }
    let new = &data[v.next.saturating_sub(offset) as usize..];
    // ponytail: marcas restauradas acompanham a rolagem por índice absoluto (scrollback mais antigo = 0); vt100
    // 0.18.1 não tem contador de rolagem, então o índice só é exato enquanto toda rolagem cai no scrollback sem
    // descartar linha. Cai tudo quando não é: sequência fora de `seguro` (margem, IL/DL, SU/SD, RI, RIS, tela alt,
    // escape partido), tela alternativa, ou scrollback encolhido/cheio. Subir de nível exige bit por célula no
    // vt100 (fork, recusado em 034). Apagar (ED/EL/ECH/DCH/ICH) e DECAWM off também derrubam: o terminal real
    // limpa o wrap e o texto igual reescrito enganaria a segunda trava (texto igual), que segue só como reforço.
    let before = v.vt.screen().scrollback_len();
    if !v.hint.is_empty() && (!seguro(new, FEED) || v.vt.screen().alternate_screen()) { v.hint.clear(); }
    v.vt.process(new);
    v.next = end;
    let s = v.vt.screen();
    if s.scrollback_len() < before || s.scrollback_len() >= s.scrollback_capacity() || s.alternate_screen() { v.hint.clear(); }
}

/// Finais de CSI aceitos. `feed`: só cursor, cor e relatório (CUP/CUx/HVP/VPA/SGR/DSR/SCP/RCP). `restore`: também
/// apagar (ED/EL/ECH/DCH/ICH), porque no snapshot já foram aplicados antes de ler as marcas.
const FEED: &[u8] = b"mHfABCDEFGdnsu";
const RESTORE: &[u8] = b"mHfABCDEFGdJKXP@nsu";

/// Bytes que só movem linhas pelo scrollback (LF na margem de baixo) ou reescrevem no lugar.
/// Fora daqui (CSI final fora de `fins`, DECSTBM, IL/DL, SU/SD, RI, IND, RIS, tela alt, DECAWM off, DCS, escape
/// partido no fim do trecho): `false`. ESC 7/8, DECOM e DSR só mexem no cursor.
/// ponytail: lista fechada e conservadora; marca cai a mais com saída rara. Subir exige bit por célula (034).
fn seguro(b: &[u8], fins: &[u8]) -> bool {
    let mut i = 0;
    while i < b.len() {
        if b[i] != 0x1b { i += 1; continue; }
        match b.get(i + 1) {
            Some(b'[') => {
                let Some(f) = b[i + 2..].iter().position(|c| (0x40..=0x7e).contains(c)) else { return false };
                let (p, fin) = (&b[i + 2..i + 2 + f], b[i + 2 + f]);
                if !fins.contains(&fin) && !(matches!(fin, b'h' | b'l') && p.first() == Some(&b'?')) { return false; }
                if matches!(fin, b'h' | b'l') && p[1..].split(|&c| c == b';').any(|n| matches!(n, b"47" | b"1047" | b"1049") || n == b"7" && fin == b'l') { return false; }
                i += 3 + f;
            }
            Some(b']') => {
                let r = &b[i + 2..];
                let Some(f) = r.iter().position(|&c| c == 7 || c == 0x1b) else { return false };
                if r[f] == 0x1b && r.get(f + 1) != Some(&b'\\') { return false; }
                i += 3 + f + (r[f] == 0x1b) as usize;
            }
            Some(b'7' | b'8' | b'=' | b'>') => i += 2,
            Some(b'(' | b')') if b.len() > i + 2 => i += 3,
            _ => return false,
        }
    }
    true
}

/// Paleta xterm-256; as 16 primeiras são a "Campbell" do Windows Terminal (conteúdo do terminal, não tema).
fn idx_rgb(n: u8) -> (u8, u8, u8) {
    const BASE: [(u8, u8, u8); 16] = [
        (12, 12, 12), (197, 15, 31), (19, 161, 14), (193, 156, 0), (0, 55, 218), (136, 23, 152), (58, 150, 221), (204, 204, 204),
        (118, 118, 118), (231, 72, 86), (22, 198, 12), (249, 241, 165), (59, 120, 255), (180, 0, 158), (97, 214, 214), (242, 242, 242),
    ];
    let f = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
    match n {
        0..=15 => BASE[n as usize],
        16..=231 => { let i = n - 16; (f(i / 36), f(i / 6 % 6), f(i % 6)) }
        _ => { let g = 8 + (n - 232) * 10; (g, g, g) }
    }
}

fn color(c: vt100::Color) -> Value {
    let (r, g, b) = match c { vt100::Color::Default => return Value::Null, vt100::Color::Idx(n) => idx_rgb(n), vt100::Color::Rgb(r, g, b) => (r, g, b) };
    format!("#{r:02x}{g:02x}{b:02x}").into()
}

/// Tela pronta: linhas de trechos `[texto, fg, bg, flags]` (1 negrito, 2 itálico, 4 sublinhado, 8 inverso, 16 cursor).
fn render(vt: &vt100::Parser, hint: &[Option<String>]) -> Value {
    let s = vt.screen();
    let (rows, cols) = s.size();
    let text: Vec<String> = if hint.is_empty() || s.scrollback() > 0 { vec![] } else { s.rows(0, cols.get()).collect() };
    let wrap = |r: u16| text.get(r as usize).map_or(s.row_wrapped(r), |t| wrapped(s, hint, r, s.scrollback_len() + r as usize, t));
    let cursor = (!s.hide_cursor() && s.scrollback() == 0).then(|| s.cursor_position());
    let lines: Vec<Value> = (0..rows.get()).map(|r| {
        let mut runs: Vec<(String, Value, Value, u8)> = vec![];
        for c in 0..cols.get() {
            let Some(cell) = s.cell(r, c) else { break };
            if cell.is_wide_continuation() { continue; }
            let (fg, bg) = (color(cell.fgcolor()), color(cell.bgcolor()));
            let fl = cell.bold() as u8 | (cell.italic() as u8) << 1 | (cell.underline() as u8) << 2 | (cell.inverse() as u8) << 3 | ((cursor == Some((r, c))) as u8) << 4;
            let text = if cell.has_contents() { cell.contents() } else { " " };
            match runs.last_mut() {
                Some(l) if l.1 == fg && l.2 == bg && l.3 == fl => l.0.push_str(text),
                _ => runs.push((text.into(), fg, bg, fl)),
            }
        }
        // Espaços finais sem fundo nem inverso não desenham nada.
        if !wrap(r) && let Some(l) = runs.last_mut() && l.2.is_null() && l.3 & 28 == 0 { l.0.truncate(l.0.trim_end_matches(' ').len()); }
        if runs.last().is_some_and(|l| l.0.is_empty()) { runs.pop(); }
        Value::Array(runs.into_iter().map(|(t, f, b, fl)| json!([t, f, b, fl])).collect())
    }).collect();
    let wrapped: Vec<bool> = (0..rows.get()).map(wrap).collect();
    json!({ "rows": lines, "wrapped": wrapped, "app_cursor": s.application_cursor(), "alt": s.alternate_screen(), "off": s.scrollback() })
}

fn load(dir: &Path) -> Result<Vec<Remote>, String> {
    match std::fs::read(dir.join(FILE)) {
        Ok(b) => serde_json::from_slice(&b).map_err(|_| "IO_ERROR".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(_) => Err("IO_ERROR".into()),
    }
}

fn store(dir: &Path, list: &[Remote]) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|_| "IO_ERROR")?;
    let tmp = dir.join("remotes.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(list).unwrap()).map_err(|_| "IO_ERROR")?;
    std::fs::rename(&tmp, dir.join(FILE)).map_err(|_| "IO_ERROR".into())
}

fn upsert(dir: &Path, r: Remote) -> Result<(), String> {
    let mut l = load(dir)?;
    match l.iter_mut().find(|x| x.id == r.id) { Some(x) => *x = r, None => l.push(r) }
    store(dir, &l)
}

/// Servidor aceito no link: o configurado neste app e a sinalização local, como `host[:porta]` (C2 §1).
/// ponytail: allowlist = servidores conhecidos deste app; trocar pela lista embutida de C2 quando houver deploy.
fn allowlist(server: &str) -> Vec<String> {
    [server, settings::DEFAULT_SERVER].iter()
        .map(|s| s.split_once("://").map_or(*s, |(_, r)| r).split(['/', '?', '#']).next().unwrap_or("").to_owned())
        .collect()
}

fn default_name(list: &[Remote]) -> String {
    (1..).map(|n| if n == 1 { "Outro PC".to_string() } else { format!("Outro PC {n}") })
        .find(|n| !list.iter().any(|r| &r.name == n)).unwrap()
}

fn set_state(app: &AppHandle, conn: &str, v: Value) {
    app.state::<Term>().states.lock().unwrap().insert(conn.into(), v.clone());
    let mut p = v;
    p["conn"] = conn.into();
    let _ = app.emit_to(WIN, "term-conn", p);
}

fn on_event(app: &AppHandle, conn: &str, e: ClientEvent) {
    let t = app.state::<Term>();
    match e {
        ClientEvent::Output { session_id, offset, data } => {
            let k = key(conn, &session_id);
            if let Some(v) = t.views.lock().unwrap().get_mut(&k) { feed(v, offset, &data); t.dirty.lock().unwrap().insert(k); }
        }
        ClientEvent::Control(c) if c["type"] == "screen_snapshot" => {
            let k = key(conn, c["session_id"].as_str().unwrap_or_default());
            let data = c["data"].as_str().and_then(|d| URL_SAFE_NO_PAD.decode(d).ok());
            let offset = c["offset"].as_str().and_then(|o| o.parse().ok());
            if let (Some(v), Some(data), Some(offset)) = (t.views.lock().unwrap().get_mut(&k), data, offset) {
                let (rows, cols) = v.vt.screen().size();
                v.vt = parser(app, rows.get(), cols.get());
                restore(v, &data, c.get("wrapped"), offset);
                t.dirty.lock().unwrap().insert(k);
            }
        }
        // OSC 133;D lido pelo host (screen.rs, já trata sequência partida entre pacotes).
        ClientEvent::Control(c) if c["type"] == "command_completed" => {
            let k = key(conn, c["session_id"].as_str().unwrap_or_default());
            if let Some(v) = t.views.lock().unwrap().get_mut(&k) { v.osc = true; v.busy = false; }
            // Abas deste PC: o host já entrega o código ao histórico (`appdata::AppProvider`).
            if conn != LOCAL { crate::hist::record_done(app, &k, c["exit_code"].as_i64()); }
            let _ = app.emit_to(WIN, "term-cmd-done", json!({ "key": k, "code": c["exit_code"] }));
        }
        // F4: pasta atual (OSC 7 no host) para "Nova sessão aqui".
        ClientEvent::Control(c) if c["type"] == "cwd_changed" => {
            if conn != LOCAL { crate::hist::record_cwd(app, &key(conn, c["session_id"].as_str().unwrap_or_default()), c["cwd"].as_str()); }
            let _ = app.emit_to(WIN, "term-cwd", json!({ "key": key(conn, c["session_id"].as_str().unwrap_or_default()), "cwd": c["cwd"] }));
        }
        ClientEvent::Control(c) if conn == LOCAL && c["type"] == "agent_waiting" => {
            if let (Some(id), Some(waiting)) = (c["session_id"].as_str(), c["waiting"].as_bool()) {
                let _ = app.emit_to(WIN, "term-waiting", json!({ "session_id": id, "waiting": waiting }));
            }
        }
        // 071: entrada descartada porque a autorização de administrador venceu.
        ClientEvent::Control(c) if conn == LOCAL && c["type"] == "admin_locked" => {
            let _ = app.emit_to(WIN, "term-admin-locked", json!({ "key": key(conn, c["session_id"].as_str().unwrap_or_default()) }));
        }
        ClientEvent::Control(_) => {}
        ClientEvent::Exited { session_id, code } => { let _ = app.emit_to(WIN, "term-exited", json!({ "key": key(conn, &session_id), "code": code })); }
        ClientEvent::Connecting { attempt } => set_state(app, conn, json!({ "state": "connecting", "attempt": attempt })),
        ClientEvent::Ready => {
            let saved = t.pending.lock().unwrap().remove(conn).map(|r| upsert(&app.state::<App>().data_dir, r));
            match saved {
                Some(Err(e)) => set_state(app, conn, json!({ "state": "closed", "code": e })),
                _ => set_state(app, conn, json!({ "state": "ready" })),
            }
        }
        ClientEvent::Closed { code } => {
            t.pending.lock().unwrap().remove(conn);
            t.remotes.lock().unwrap().remove(conn);
            set_state(app, conn, json!({ "state": "closed", "code": code }));
        }
    }
}

/// Desenha as abas com saída nova, no máximo a cada 33 ms.
pub fn start(app: &AppHandle) {
    let h = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(33));
        let t = h.state::<Term>();
        let keys: Vec<String> = t.dirty.lock().unwrap().drain().collect();
        for k in keys {
            let Some(mut s) = t.views.lock().unwrap().get(&k).map(|v| render(&v.vt, &v.hint)) else { continue };
            s["key"] = k.into();
            let _ = h.emit_to(WIN, "term-screen", s);
        }
    });
}

/// Janela fechada: larga clientes e telas (desanexa tudo; as sessões continuam no host).
pub fn shutdown(app: &AppHandle) {
    let t = app.state::<Term>();
    *t.local.lock().unwrap() = None;
    t.remotes.lock().unwrap().clear();
    t.pending.lock().unwrap().clear();
    t.states.lock().unwrap().clear();
    t.views.lock().unwrap().clear();
}

pub(crate) fn client(app: &AppHandle, conn: &str) -> Result<Arc<Client>, String> {
    let t = app.state::<Term>();
    if conn == LOCAL {
        let mut l = t.local.lock().unwrap();
        if l.is_none() {
            let h = app.clone();
            // Sessões deste PC moram no daemon: se ele não estiver no ar, sobe e tenta de novo uma vez.
            let ep = app.state::<App>().svc.ep.clone();
            let open = || { let h = h.clone(); Client::pipe(ep.clone(), move |e| on_event(&h, LOCAL, e)) };
            let c = match open() { Ok(c) => c, Err(_) => { crate::daemon::ensure(&ep)?; open().map_err(|_| "NOT_CONNECTED")? } };
            *l = Some(Arc::new(c));
        }
        return Ok(l.clone().unwrap());
    }
    t.remotes.lock().unwrap().get(conn).cloned().ok_or_else(|| "NOT_CONNECTED".into())
}

fn connect(app: &AppHandle, id: &str, pin: RemotePin, otk: Option<[u8; 32]>) -> Result<(), String> {
    let (h, cid) = (app.clone(), id.to_owned());
    // Trava durante a criação: um `Closed` rápido só remove depois da inserção.
    let t = app.state::<Term>();
    let mut m = t.remotes.lock().unwrap();
    m.insert(id.into(), Arc::new(Client::remote(pin, otk, move |e| on_event(&h, &cid, e))?));
    Ok(())
}

fn with_view(app: &AppHandle, conn: &str, sid: &str, f: impl FnOnce(&mut View)) {
    let t = app.state::<Term>();
    let k = key(conn, sid);
    if let Some(v) = t.views.lock().unwrap().get_mut(&k) { f(v); t.dirty.lock().unwrap().insert(k); }
}

/// Snapshot local que também inscreve este pipe nas mudanças de espera, sem anexar sessões.
#[tauri::command(async)]
pub fn term_waiting(app: AppHandle) -> Result<Value, String> {
    let c = client(&app, LOCAL)?;
    waiting_ids(|body| c.request(body))
}

fn waiting_ids(mut request: impl FnMut(Value) -> Result<Value, String>) -> Result<Value, String> {
    let v = match request(json!({ "type": "local_waiting_snapshot" })) {
        Err(e) if e == "INVALID_MESSAGE" => {
            // v0.2.7: ext subscribes to agent_waiting; the capped list only confirms included IDs.
            let legacy = request(json!({ "type": "agent_list", "api": 1, "ext": true }))?;
            if legacy["type"] != "agent_list_ok" || legacy["api"] != 1 {
                return Err("INVALID_MESSAGE".into());
            }
            let ids = legacy["agents"].as_array().ok_or("INVALID_MESSAGE")?.iter()
                .filter(|a| a["state"] == "waiting")
                .map(|a| a["session_id"].as_str().ok_or("INVALID_MESSAGE"))
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(json!({ "complete": false, "ids": ids }));
        }
        result => result?,
    };
    if v["type"] != "local_waiting_snapshot_ok" {
        return Err("INVALID_MESSAGE".into());
    }
    let ids = v["sessions"].as_array().ok_or("INVALID_MESSAGE")?;
    if !ids.iter().all(Value::is_string) {
        return Err("INVALID_MESSAGE".into());
    }
    Ok(json!({ "complete": true, "ids": ids }))
}

#[test]
fn waiting_ids_uses_only_positive_legacy_signals() {
    let mut replies = [
        (json!({ "type": "local_waiting_snapshot" }), Err("INVALID_MESSAGE".into())),
        (json!({ "type": "agent_list", "api": 1, "ext": true }), Ok(json!({
            "type": "agent_list_ok", "api": 1, "agents": [
                { "session_id": "00000000-0000-4000-8000-000000000001", "state": "waiting" },
                { "session_id": "00000000-0000-4000-8000-000000000002", "state": "running" }
            ]
        }))),
    ].into_iter();
    let result = waiting_ids(|body| {
        let (expected, reply) = replies.next().unwrap();
        assert_eq!(body, expected);
        reply
    });
    assert_eq!(result, Ok(json!({ "complete": false, "ids": ["00000000-0000-4000-8000-000000000001"] })));
    assert!(replies.next().is_none());
}

#[tauri::command(async)]
pub fn term_list(app: AppHandle, conn: String) -> Result<Value, String> {
    client(&app, &conn)?.request(json!({ "type": "session_list", "info": true }))
}

#[tauri::command(async)]
pub fn term_create(app: AppHandle, conn: String, profile_id: String, label: String, cols: u16, rows: u16, cwd: Option<String>, agent: Option<String>, args: Option<String>, resume_id: Option<String>, admin: Option<bool>, code: Option<String>) -> Result<String, String> {
    if admin == Some(true) { crate::admin::so_local(&conn)?; }
    let label: String = label.chars().take(64).collect();
    let mut req = json!({ "type": "session_create", "profile_id": profile_id, "label": label, "cols": cols, "rows": rows });
    if let Some(d) = &cwd { req["cwd"] = d.clone().into(); }
    if let Some(a) = &agent { req["agent"] = a.clone().into(); req["args"] = args.clone().unwrap_or_default().into(); }
    if let Some(r) = resume_id { req["resume_id"] = r.into(); }
    if admin == Some(true) { req["admin"] = true.into(); }
    if let Some(c) = code { req["code"] = c.into(); }
    let v = client(&app, &conn)?.request(req)?;
    let sid = v["session_id"].as_str().unwrap_or_default().to_owned();
    // Tela Agentes: lembra a sessão para retomar depois do close. Falha ao gravar não desfaz a sessão criada.
    // Neste PC quem grava é o host (`appdata::AppProvider::agent_started`), para valer também para o celular;
    // aqui só as sessões em PC remoto, que o host de lá não registra neste app.
    if let (Some(agent), Ok(dir), false) = (agent, settings::data_dir(), conn == LOCAL) {
        let _ = agents::record(&dir, agents::Agent { conn, session_id: sid.clone(), profile_id, agent, args: args.unwrap_or_default(), cwd, label, used_ms: 0, chat_id: None });
    }
    Ok(sid)
}

/// Anexa do começo do buffer numa tela nova (também ao reconectar).
#[tauri::command(async)]
pub fn term_attach(app: AppHandle, conn: String, session_id: String, cols: u16, rows: u16) -> Result<Value, String> {
    let c = client(&app, &conn)?;
    let t = app.state::<Term>();
    let (k, views) = (key(&conn, &session_id), &t.views);
    views.lock().unwrap().insert(k.clone(), view(parser(&app, rows, cols)));
    let r = c.request(json!({ "type": "session_attach", "session_id": session_id, "from_offset": null, "cols": cols, "rows": rows }));
    if r.is_err() { views.lock().unwrap().remove(&k); }
    r
}

#[tauri::command(async)]
pub fn term_detach(app: AppHandle, conn: String, session_id: String) -> Result<(), String> {
    app.state::<Term>().views.lock().unwrap().remove(&key(&conn, &session_id));
    client(&app, &conn)?.request(json!({ "type": "session_detach", "session_id": session_id })).map(drop)
}

#[tauri::command(async)]
pub fn term_close(app: AppHandle, conn: String, session_id: String) -> Result<(), String> {
    client(&app, &conn)?.request(json!({ "type": "session_close", "session_id": session_id })).map(drop)
}

#[tauri::command(async)]
pub fn term_input(app: AppHandle, conn: String, session_id: String, data: String) -> Result<(), String> {
    // Histórico: linha do cursor antes do envio (tela alternativa, como vim, não grava).
    // Neste PC quem grava é o host (ponto comum com o celular); aqui só as abas de outro PC.
    let mut line = None;
    with_view(&app, &conn, &session_id, |v| {
        v.vt.screen_mut().set_scrollback(0);
        v.busy |= data.contains('\r');
        if data.contains('\r') && !v.vt.screen().alternate_screen() { line = Some(crate::hist::cursor_line(&v.vt)); }
    });
    if conn != LOCAL { crate::hist::record_input(&app, &key(&conn, &session_id), &conn, &data, line); }
    client(&app, &conn)?.input(&session_id, data.as_bytes())
}

/// `Ctrl+Shift+V`: texto do clipboard, com bracketed paste se o programa pediu.
#[tauri::command(async)]
/// Remoto com print no clipboard: envia o PNG para `target_dir` do outro PC e devolve o nome do arquivo.
pub fn term_paste(app: AppHandle, conn: String, session_id: String, target_dir: Option<String>, ssh: Option<Value>) -> Result<Option<String>, String> {
    let text = clip::read_text()?.replace("\r\n", "\r").replace('\n', "\r");
    // Sem texto (print/imagem): manda Ctrl+V cru; o programa (claude, codex…) lê a imagem do clipboard.
    if text.is_empty() {
        if conn == LOCAL && let Some(png) = clip::read_png()? {
            let name = format!("print-{}.png", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_| "IO_ERROR")?.as_millis());
            // Aba SSH: grava no servidor (`<pasta>/screenshots` ou `~/Pictures/Screenshots`) e cola o caminho absoluto.
            if let Some(t) = ssh {
                let srv = crate::ssh::server_for(&app, &t)?;
                return crate::ssh::put(&srv, target_dir.as_deref(), "screenshots", "Pictures/Screenshots", &name, png).map(Some);
            }
            // Print local: `<projeto>\screenshots`; sem pasta conhecida, `~\Pictures\Screenshots`. Cola o caminho absoluto.
            let d = match target_dir.as_deref() { Some(dir) => Path::new(dir).join("screenshots"), None => Path::new(&std::env::var_os("USERPROFILE").ok_or("NOT_FOUND")?).join("Pictures").join("Screenshots") };
            std::fs::create_dir_all(&d).and_then(|()| std::fs::write(d.join(&name), png)).map_err(|_| "IO_ERROR")?;
            return Ok(Some(d.join(&name).to_string_lossy().into_owned()));
        }
        if conn != LOCAL && let Some(png) = clip::read_png()? {
            let name = format!("print-{}.png", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_| "IO_ERROR")?.as_millis());
            let tmp = std::env::temp_dir().join(&name);
            std::fs::write(&tmp, png).map_err(|_| "IO_ERROR")?;
            let r = client(&app, &conn)?.upload(&tmp, None, Some(&session_id), Some("print"));
            let _ = std::fs::remove_file(&tmp);
            // Host novo devolve o caminho absoluto; antigo, só o nome.
            return r.map(|p| Some(p.unwrap_or(name)));
        }
        return client(&app, &conn)?.input(&session_id, b"").map(|()| None);
    }
    let mut bracketed = false;
    with_view(&app, &conn, &session_id, |v| { bracketed = v.vt.screen().bracketed_paste(); v.vt.screen_mut().set_scrollback(0); });
    let data = if bracketed { format!("\x1b[200~{text}\x1b[201~") } else { text };
    client(&app, &conn)?.input(&session_id, data.as_bytes()).map(|()| None)
}

#[tauri::command(async)]
pub fn term_resize(app: AppHandle, conn: String, session_id: String, cols: u16, rows: u16) -> Result<(), String> {
    with_view(&app, &conn, &session_id, |v| { resize(&mut v.vt, rows, cols); v.hint.clear(); });
    client(&app, &conn)?.resize(&session_id, cols, rows)
}

/// vt100 leva a tela ao fim no `set_size`; o banner encolhe o painel e não pode tirar o usuário do histórico.
/// Ao crescer, o vt100 puxa linhas do histórico para o topo (xterm); o ConPTY não puxa e repinta a tela a partir
/// da mesma linha, sobrescrevendo a puxada. Devolve-se ao histórico o que foi puxado (SU) e o cursor sobe junto.
fn resize(vt: &mut vt100::Parser, rows: u16, cols: u16) {
    let off = vt.screen().scrollback();
    let before = vt.screen().scrollback_len();
    vt.screen_mut().set_size(nz(rows), nz(cols));
    let pulled = before.saturating_sub(vt.screen().scrollback_len());
    if pulled > 0 && !vt.screen().alternate_screen() { vt.process(format!("\x1b[{pulled}S\x1b[{pulled}A").as_bytes()); }
    vt.screen_mut().set_scrollback(off);
}

/// Roda do mouse: `lines > 0` sobe no histórico.
#[tauri::command]
pub fn term_scroll(app: AppHandle, conn: String, session_id: String, lines: i32) {
    with_view(&app, &conn, &session_id, |v| { let n = v.vt.screen().scrollback() as i64 + lines as i64; v.vt.screen_mut().set_scrollback(n.max(0) as usize); });
}

#[tauri::command]
pub fn clip_copy(text: String) -> Result<(), String> { clip::write_text(&text) }

#[tauri::command]
pub fn term_connections(app: AppHandle) -> Result<Value, String> {
    let list = load(&app.state::<App>().data_dir)?;
    let t = app.state::<Term>();
    let states = t.states.lock().unwrap();
    let remotes: Vec<Value> = list.into_iter().map(|r| json!({
        "id": r.id, "name": r.name, "status": states.get(&r.id).cloned().unwrap_or(json!({ "state": "off" })),
    })).collect();
    Ok(json!({ "remotes": remotes }))
}

/// "Adicionar PC": valida o link, tira do clipboard se ainda estiver lá e pareia.
/// O pin só é gravado quando o pareamento conclui (evento `term-conn` `ready`).
#[tauri::command(async)]
pub fn remote_add(app: AppHandle, link: String, name: String) -> Result<Value, String> {
    let allow = allowlist(&app.state::<App>().settings.lock().unwrap().server);
    let parsed = parse_pair_link(&link, &allow.iter().map(String::as_str).collect::<Vec<_>>());
    clip::clear_if_text(link.trim());
    drop(link);
    let (pin, otk) = parsed?;
    let id = URL_SAFE_NO_PAD.encode(pin.host_pk);
    let name = match name.trim() { "" => default_name(&load(&app.state::<App>().data_dir)?), n => n.chars().take(40).collect() };
    let t = app.state::<Term>();
    t.remotes.lock().unwrap().remove(&id);
    t.pending.lock().unwrap().insert(id.clone(), Remote { id: id.clone(), name: name.clone(), pin: pin.clone() });
    set_state(&app, &id, json!({ "state": "connecting", "attempt": 0 }));
    if let Err(e) = connect(&app, &id, pin, Some(otk)) { t.pending.lock().unwrap().remove(&id); return Err(e); }
    Ok(json!({ "id": id, "name": name }))
}

#[tauri::command(async)]
pub fn remote_connect(app: AppHandle, id: String) -> Result<(), String> {
    if app.state::<Term>().remotes.lock().unwrap().contains_key(&id) { return Ok(()); }
    let r = load(&app.state::<App>().data_dir)?.into_iter().find(|r| r.id == id).ok_or("NOT_FOUND")?;
    connect(&app, &id, r.pin, None)
}

/// Conexão manual, lado de quem conecta: devolve o código de convite; a guia fica "conectando" até a resposta.
#[tauri::command(async)]
pub fn remote_manual(app: AppHandle, id: String) -> Result<String, String> {
    let r = load(&app.state::<App>().data_dir)?.into_iter().find(|r| r.id == id).ok_or("NOT_FOUND")?;
    let t = app.state::<Term>();
    t.remotes.lock().unwrap().remove(&id);
    let (h, cid) = (app.clone(), id.clone());
    let (c, code) = Client::manual(r.pin, None, move |e| on_event(&h, &cid, e))?;
    t.remotes.lock().unwrap().insert(id, Arc::new(c));
    Ok(code)
}

/// Primeiro pareamento sem servidor (046): link do QR (OTK + `host_pk`) vira convite `lcm1.`; pin gravado no `ready`.
#[tauri::command(async)]
pub fn remote_manual_pair(app: AppHandle, link: String, name: String) -> Result<Value, String> {
    let allow = allowlist(&app.state::<App>().settings.lock().unwrap().server);
    let parsed = parse_pair_link(&link, &allow.iter().map(String::as_str).collect::<Vec<_>>());
    clip::clear_if_text(link.trim());
    drop(link);
    let (pin, otk) = parsed?;
    let id = URL_SAFE_NO_PAD.encode(pin.host_pk);
    let name = match name.trim() { "" => default_name(&load(&app.state::<App>().data_dir)?), n => n.chars().take(40).collect() };
    let t = app.state::<Term>();
    t.remotes.lock().unwrap().remove(&id);
    t.pending.lock().unwrap().insert(id.clone(), Remote { id: id.clone(), name: name.clone(), pin: pin.clone() });
    let (h, cid) = (app.clone(), id.clone());
    let (c, code) = Client::manual(pin, Some(otk), move |e| on_event(&h, &cid, e)).inspect_err(|_| { t.pending.lock().unwrap().remove(&id); })?;
    t.remotes.lock().unwrap().insert(id.clone(), Arc::new(c));
    Ok(json!({ "id": id, "name": name, "code": code }))
}

#[tauri::command(async)]
pub fn remote_manual_answer(app: AppHandle, id: String, code: String) -> Result<(), String> {
    client(&app, &id)?.manual_answer(&code)
}

/// Conexão manual, lado host: cola o convite e devolve o código de resposta.
#[tauri::command(async)]
pub fn manual_host_answer(app: AppHandle, invite: String) -> Result<String, String> {
    app.state::<App>().svc.manual_answer(invite.trim())
}

#[tauri::command]
pub fn remote_disconnect(app: AppHandle, id: String) {
    let t = app.state::<Term>();
    t.remotes.lock().unwrap().remove(&id);
    t.pending.lock().unwrap().remove(&id);
    set_state(&app, &id, json!({ "state": "off" }));
}

/// "Remover este PC": apaga só o pin local; o outro PC continua listando este até revogar lá.
#[tauri::command]
pub fn remote_remove(app: AppHandle, id: String) -> Result<(), String> {
    remote_disconnect(app.clone(), id.clone());
    let t = app.state::<Term>();
    t.states.lock().unwrap().remove(&id);
    t.views.lock().unwrap().retain(|k, _| !k.starts_with(&format!("{id}/")));
    let dir = &app.state::<App>().data_dir;
    let mut l = load(dir)?;
    l.retain(|r| r.id != id);
    store(dir, &l)
}

/// Texto do histórico + tela, para a UI salvar em arquivo.
#[tauri::command]
pub fn term_export(app: AppHandle, conn: String, session_id: String) -> String {
    let mut s = String::new();
    with_view(&app, &conn, &session_id, |v| s = export(&mut v.vt, &v.hint));
    s
}

/// Seleção que rolou além da tela (027): texto das linhas `hi..=lo`, contadas do fim do buffer.
#[tauri::command]
pub fn term_lines(app: AppHandle, conn: String, session_id: String, hi: usize, lo: usize) -> String {
    let mut s = String::new();
    with_view(&app, &conn, &session_id, |v| s = slice(&mut v.vt, &v.hint, hi.max(lo), hi.min(lo)));
    s
}

/// "Salvar como": grava a exportação no caminho escolhido no diálogo do sistema.
#[tauri::command(async)]
/// `text` (trecho selecionado) vai como está; sem ele, o buffer inteiro da sessão.
pub fn term_export_file(app: AppHandle, conn: String, session_id: String, path: String, text: Option<String>) -> Result<(), String> {
    std::fs::write(path, text.unwrap_or_else(|| term_export(app, conn, session_id))).map_err(|_| "IO_ERROR".into())
}

/// "Limpar": apaga tela e histórico da aba (vale também em cmd, que ignora Ctrl+L).
#[tauri::command]
pub fn term_clear(app: AppHandle, conn: String, session_id: String) {
    with_view(&app, &conn, &session_id, |v| { v.vt.process(b"\x1b[H\x1b[2J"); v.vt.screen_mut().clear_scrollback(); v.hint.clear(); });
}

/// Qualidade da conexão: tempo de ida e volta de um pedido leve ao host; `relay` só se sabe no local (false).
/// ponytail: rtt inclui o processamento do host e relay remoto é null; expor stats ICE no `Client` se precisar.
#[tauri::command(async)]
pub fn term_conn_stats(app: AppHandle, conn: String) -> Value {
    let Ok(c) = client(&app, &conn) else { return json!({ "rtt_ms": null, "relay": null }) };
    let t = std::time::Instant::now();
    let ok = c.request(json!({ "type": "session_list" })).is_ok();
    json!({ "rtt_ms": ok.then(|| t.elapsed().as_millis() as u64), "relay": if conn == LOCAL { json!(false) } else { Value::Null } })
}

/// Fechar pede confirmação: comando rodando (só em perfil com OSC 133).
#[tauri::command]
pub fn term_busy(app: AppHandle, conn: String, session_id: String) -> bool {
    let mut b = false;
    with_view(&app, &conn, &session_id, |v| b = v.osc && v.busy);
    b
}

/// Rótulo no host: aparece em `session_list` de todos os clientes.
#[tauri::command(async)]
pub fn term_rename(app: AppHandle, conn: String, session_id: String, label: String) -> Result<(), String> {
    let label: String = label.chars().take(64).collect();
    client(&app, &conn)?.request(json!({ "type": "session_rename", "session_id": session_id, "label": label })).map(drop)
}

/// Ordem e grupos da lista de sessões, salvos no host da conexão (vale para todo cliente).
#[tauri::command(async)]
pub fn term_layout_get(app: AppHandle, conn: String) -> Result<Value, String> {
    client(&app, &conn)?.request(json!({ "type": "layout_get" })).map(|v| v["layout"].clone())
}

#[tauri::command(async)]
pub fn term_layout_set(app: AppHandle, conn: String, layout: Value) -> Result<(), String> {
    client(&app, &conn)?.request(json!({ "type": "layout_set", "layout": layout })).map(drop)
}

/// Subpastas no PC da conexão (vazio: unidades).
#[tauri::command(async)]
pub fn term_dirs(app: AppHandle, conn: String, path: String) -> Result<Value, String> {
    client(&app, &conn)?.request(json!({ "type": "dir_list", "path": path })).map(|v| v["dirs"].clone())
}

#[tauri::command]
pub fn remote_rename(app: AppHandle, id: String, name: String) -> Result<(), String> {
    let name: String = name.trim().chars().take(40).collect();
    if name.is_empty() { return Err("INVALID_NAME".into()); }
    let dir = &app.state::<App>().data_dir;
    let mut l = load(dir)?;
    l.iter_mut().find(|r| r.id == id).ok_or("NOT_FOUND")?.name = name;
    store(dir, &l)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parser(rows: u16, cols: u16) -> vt100::Parser { vt100::Parser::new(nz(rows), nz(cols), 100) }

    #[test]
    fn tela_em_trechos_com_cor_e_cursor() {
        let mut vt = parser(2, 10);
        vt.process(b"\x1b[31mab\x1b[0m c\x1b[1;7mX");
        let s = render(&vt, &[]);
        assert_eq!(s["rows"][0], json!([["ab", "#c50f1f", null, 0], [" c", null, null, 0], ["X", null, null, 9], [" ", null, null, 16]]));
        assert_eq!(s["rows"][1], json!([]));
        vt.process(b"\x1b[?25l\x1b[?1h");
        let s = render(&vt, &[]);
        assert_eq!(s["rows"][0].as_array().unwrap().len(), 3);
        assert!(s["app_cursor"] == true);
        assert_eq!(color(vt100::Color::Idx(196)), "#ff0000");
        assert_eq!(color(vt100::Color::Idx(232)), "#080808");
    }

    #[test]
    fn render_distingue_quebra_visual_e_preserva_espaco() {
        let mut vt = parser(4, 6);
        vt.process(b"abcde fgh\r\nA | B\r\nC | D");
        let s = render(&vt, &[]);
        assert_eq!(s["wrapped"], json!([true, false, false, false]));
        assert_eq!(s["rows"][0][0][0], "abcde ");
    }

    #[test]
    fn export_une_linha_quebrada_e_limpar_apaga() {
        let mut vt = parser(3, 5);
        vt.process(b"abcdefgh\r\nxy\r\n1\r\n2\r\n3");
        assert_eq!(export(&mut vt, &[]), "abcdefgh\nxy\n1\n2\n3");
        vt.process(b"\x1b[H\x1b[2J");
        vt.screen_mut().clear_scrollback();
        assert_eq!(export(&mut vt, &[]), "");
    }

    #[test]
    fn slice_conta_linhas_do_fim() {
        let mut vt = parser(3, 5);
        vt.process(b"a\r\nb\r\nc\r\nd\r\ne");
        assert_eq!(slice(&mut vt, &[], 3, 1), "b\nc\nd");
        assert_eq!(slice(&mut vt, &[], 99, 0), "a\nb\nc\nd\ne");
    }

    #[test]
    fn snapshot_restaura_marca_de_wrap_ate_a_linha_mudar() {
        // 064: o host manda a tela por posição (sem a marca, como `Screen::snapshot`) e `wrapped` por linha
        const SNAP: &[u8] = b"\x1b[1Hhttps://ex\x1b[2H.com/a/b\x1b[4H  x y";
        let mut v = view(parser(4, 10));
        restore(&mut v, SNAP, Some(&json!([true, false, false, false])), 5);
        assert_eq!(join(lines(&mut v.vt, &v.hint)), "https://ex.com/a/b\n\n  x y");
        assert_eq!(render(&v.vt, &v.hint)["wrapped"], json!([true, false, false, false]));
        // saída nova reescreve a linha 0: a marca dela cai
        feed(&mut v, 5, b"\x1b[1;1Hzzzzzzzzzz\x1b[4;1H");
        assert_eq!(render(&v.vt, &v.hint)["wrapped"], json!([false, false, false, false]));
        // host antigo: sem `wrapped`, comportamento de antes
        let mut v = view(parser(4, 10));
        restore(&mut v, SNAP, None, 0);
        assert_eq!(join(lines(&mut v.vt, &v.hint)), "https://ex\n.com/a/b\n\n  x y");
        // DECSTBM + DECOM: bytes do host restauram a região e o cursor; os bits não mexem neles
        let mut v = view(parser(5, 6));
        restore(&mut v, b"\x1b[2;4r\x1b[?6h\x1b[3;3H", Some(&json!([false, true, false, false, false])), 0);
        let mut w = parser(5, 6);
        w.process(b"\x1b[2;4r\x1b[?6h\x1b[3;3H");
        assert_eq!(v.vt.screen().cursor_position(), w.screen().cursor_position());
        feed(&mut v, 0, b"X");
        w.process(b"X");
        assert_eq!(v.vt.screen().contents(), w.screen().contents(), "DECOM/margem seguem valendo");
    }

    #[test]
    fn marca_restaurada_nao_migra_para_outra_linha_ao_rolar() {
        // 064 sep30: host 10x5 com `$ x\r\n` + 30 `=` + `\r\nend`; depois chega `\r\n$ `
        let (v, w) = caso(b"$ x\r\n==============================\r\nend", &[b"\r\n$ "]);
        assert_eq!(v, w);
        assert_eq!(v, "$ x\n==============================\nend\n$");
    }

    /// Host 10x5 gera o snapshot de `pre` (sem marca no parser, como `Screen::snapshot`, e `wrapped` por linha);
    /// o app restaura e recebe `rest`. Devolve (cópia do app, cópia de um parser que recebeu tudo).
    fn caso(pre: &[u8], rest: &[&[u8]]) -> (String, String) {
        let mut h = parser(5, 10);
        h.process(pre);
        let s = h.screen();
        let snap: String = s.rows(0, 10).enumerate().map(|(i, l)| format!("\x1b[{}H{l}", i + 1)).collect();
        let (y, x) = s.cursor_position();
        let marks: Vec<bool> = (0..5).map(|r| s.row_wrapped(r)).collect();
        let mut v = view(parser(5, 10));
        restore(&mut v, format!("{snap}\x1b[{};{}H", y + 1, x + 1).as_bytes(), Some(&json!(marks)), 0);
        let mut w = parser(5, 10);
        w.process(pre);
        w.screen_mut().clear_scrollback();
        for r in rest { let o = v.next; feed(&mut v, o, r); w.process(r); }
        (export(&mut v.vt, &v.hint), export(&mut w, &[]))
    }

    #[test]
    fn marca_restaurada_sobrevive_a_saidas_comuns() {
        let (v, w) = caso(b"$ x\r\n==============================\r\nend", &[b"\r\n$ ls\r\na\r\n", b"b\r\n$ "]);
        assert_eq!(v, w);
        assert!(v.contains("=============================="), "{v}");
    }

    #[test]
    fn marca_cai_quando_rolagem_nao_e_exata() {
        const PRE: &[u8] = b"$ x\r\n==============================\r\nend";
        let casos: [&[&[u8]]; 8] = [
            &[b"\x1b[1;3r\x1b[3H\r\n\r\n$ "],          // DECSTBM
            &[b"\x1b[1H\x1b[2L\x1b[5H$ "],             // IL
            &[b"\x1b[1H\x1b[M\x1b[5H$ "],              // DL
            &[b"\x1b[1H\x1bM\x1b[5H$ "],               // RI
            &[b"\x1b[2S$ "],                           // SU
            &[b"\x1b[?1049h\r\n\r\n\x1b[?1049l$ "],    // tela alternativa
            &[b"\x1b[1H\x1b[", b"2L\x1b[5H$ "],         // escape partido entre dois feed
            &[b"\x1bc\r\nz"],                          // RIS
        ];
        for (i, r) in casos.iter().enumerate() {
            let (v, w) = caso(PRE, r);
            // mesmo texto; toda quebra real da referência também é quebra na cópia (nunca junta a mais)
            assert_eq!(v.replace('\n', ""), w.replace('\n', ""), "caso {i}");
            let cortes = |t: &str| t.split('\n').scan(0, |n, l| { *n += l.len(); Some(*n) }).collect::<Vec<_>>();
            let cv = cortes(&v);
            assert!(cortes(&w).iter().all(|c| cv.contains(c)), "caso {i}: {v:?} junta mais que {w:?}");
        }
    }

    /// Como `caso`, com tamanho e scrollback livres; `rest` em trechos (escape pode partir entre eles).
    /// Terceiro: a mesma restauração sem `wrapped` (host antigo), para separar o que é da marca.
    fn caso_em(rows: u16, cols: u16, sb: usize, pre: &[u8], rest: &[&[u8]]) -> (String, String, String) {
        let mut h = vt100::Parser::new(nz(rows), nz(cols), sb);
        h.process(pre);
        let s = h.screen();
        let snap: String = s.rows(0, cols).enumerate().map(|(i, l)| format!("\x1b[{}H{l}", i + 1)).collect();
        let (y, x) = s.cursor_position();
        let marks: Vec<bool> = (0..rows).map(|r| s.row_wrapped(r)).collect();
        let snap = format!("{snap}\x1b[{};{}H", y + 1, x + 1);
        let mut v = view(vt100::Parser::new(nz(rows), nz(cols), sb));
        restore(&mut v, snap.as_bytes(), Some(&json!(marks)), 0);
        let mut z = vt100::Parser::new(nz(rows), nz(cols), sb);
        z.process(snap.as_bytes());
        let mut w = vt100::Parser::new(nz(rows), nz(cols), sb);
        w.process(pre);
        w.screen_mut().clear_scrollback();
        for r in rest { let o = v.next; feed(&mut v, o, r); w.process(r); z.process(r); }
        (export(&mut v.vt, &v.hint), export(&mut w, &[]), export(&mut z, &[]))
    }

    /// Toda quebra real da referência `w` aparece na cópia `v` (quebra a mais é aceitável). Espaços não contam.
    fn sem_juncao(v: &str, w: &str) -> bool {
        let cortes = |t: &str| t.split('\n').scan(0, |n, l| { *n += l.chars().filter(|c| *c != ' ').count(); Some(*n) }).collect::<Vec<_>>();
        let cv = cortes(v);
        cortes(w).iter().all(|c| cv.contains(c))
    }

    #[test]
    fn apagar_e_reescrever_linha_marcada_nao_junta() {
        // verificação do 064: o terminal real limpa o wrap ao apagar; texto igual depois não pode reviver a marca
        for (rows, cols) in [(3u16, 10u16), (60, 200)] {
            let long = "a".repeat(cols as usize) + "bc";
            let pre = format!("$ x\r\n{long}\r\nend");
            let first = &long[..cols as usize];
            for apaga in ["\x1b[K", "\x1b[2K", "\x1b[J", "\x1b[X", "\x1b[P", "\x1b[@"] {
                let x = if apaga == "\x1b[X" { format!("\x1b[{cols}X") } else { apaga.to_string() };
                let l = if rows == 3 { 1 } else { 2 }; // em 10x3 "$ x" já rolou: a linha longa está na 1
                let rest = format!("\x1b[{l};1H{x}\x1b[{l};1H{first}\x1b[{};1Hbc", l + 1);
                let (v, w, _) = caso_em(rows, cols, 100, pre.as_bytes(), &[rest.as_bytes()]);
                assert!(sem_juncao(&v, &w), "{rows}x{cols} {apaga:?}: {v:?} junta mais que {w:?}");
            }
        }
    }

    #[test]
    fn diferencial_contra_parser_de_referencia() {
        let mut x: u64 = 0x064_0036;
        let mut rnd = |n: usize| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x % n as u64) as usize };
        const ESC: [&str; 34] = ["\r\n", "\r\n", "\r", "\n", "\x1b[K", "\x1b[1K", "\x1b[2K", "\x1b[J", "\x1b[1J", "\x1b[2J",
            "\x1b[X", "\x1b[3X", "\x1b[P", "\x1b[2P", "\x1b[@", "\x1b[2@", "\x1b[A", "\x1b[B", "\x1b[C", "\x1b[3D", "\x1b[31m",
            "\x1b[?7l", "\x1b[?7h", "\x1b[?6h", "\x1b[?6l", "\x1b[s", "\x1b[u", "\x1b7", "\x1b8", "\x1b[6n", "\x1b[2;3r",
            "\x1b[L", "\x1b[M", "\x1bM"];
        const RARO: [&str; 6] = ["\x1b[S", "\x1b[T", "\x1b[?1049h", "\x1b[?1049l", "\x1bc", "\x1bD"];
        let mut iguais = 0;
        for i in 0..6000 {
            let (rows, cols, sb) = (2 + rnd(4) as u16, 4 + rnd(8) as u16, 2 + rnd(6));
            let txt = |rnd: &mut dyn FnMut(usize) -> usize| { let k = 1 + rnd(3) / 2; (0..1 + rnd(2 * cols as usize)).map(|_| (b'a' + rnd(k) as u8) as char).collect::<String>() };
            let pre: String = (0..1 + rnd(6)).map(|_| if rnd(2) == 0 { "\r\n".to_string() } else { txt(&mut rnd) }).collect();
            let mut rest = String::new();
            for _ in 0..rnd(8) {
                rest += &match rnd(10) {
                    0..=3 => txt(&mut rnd),
                    4..=7 => ESC[rnd(ESC.len())].to_string(),
                    8 => format!("\x1b[{};1H", 1 + rnd(rows as usize)),
                    _ => if rnd(4) == 0 { RARO[rnd(RARO.len())].to_string() } else {
                        // apaga e reescreve a mesma linha com o texto de antes
                        let r = 1 + rnd(rows as usize);
                        format!("\x1b[{r};1H{}\x1b[{r};1H{}", ESC[4 + rnd(16)], "a".repeat(cols as usize))
                    },
                };
            }
            let b = rest.as_bytes();
            let cut = if b.is_empty() { 0 } else { rnd(b.len() + 1) };
            let (v, w, z) = caso_em(rows, cols, sb, pre.as_bytes(), &[&b[..cut], &b[cut..]]);
            // `z`: mesma restauração sem marcas. O snapshot por posição não leva wrap pendente nem DECAWM;
            // diferença que já existe sem marca não é da marca. Só conta junção que a marca criou.
            let t = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
            if t(&z) != t(&w) { continue; } // o próprio snapshot já divergiu no texto (wrap pendente): nada a comparar
            iguais += 1;
            assert!(sem_juncao(&v, &w) || !sem_juncao(&z, &w) && sem_juncao(&v, &z), "caso {i} {rows}x{cols} sb={sb} pre={pre:?} rest={rest:?}: {v:?} junta mais que {w:?}");
        }
        assert!(iguais > 5000, "só {iguais} casos comparáveis");
    }

    #[test]
    fn marca_cai_com_scrollback_cheio() {
        let mut v = view(vt100::Parser::new(nz(5), nz(10), 2));
        restore(&mut v, b"\x1b[1H$ x\x1b[2H==========\x1b[3H==========\x1b[4H==========\x1b[5Hend", Some(&json!([false, true, true, false, false])), 0);
        feed(&mut v, 0, b"\r\n1\r\n2\r\n3\r\n4");
        assert!(v.hint.is_empty());
        assert!(!export(&mut v.vt, &v.hint).contains("end1"));
    }

    #[test]
    fn restore_processa_bytes_com_margem() {
        // `contents_diff` não leva DECSTBM: a rolagem abaixo sairia fora da região
        const SNAP: &[u8] = b"\x1b[2;4r\x1b[1H1\x1b[2H2\x1b[3H3\x1b[4H4\x1b[5H5\x1b[4;1H";
        let mut v = view(parser(5, 6));
        restore(&mut v, SNAP, None, 0);
        feed(&mut v, 0, b"\r\nX");
        let mut w = parser(5, 6);
        w.process(SNAP);
        w.process(b"\r\nX");
        assert_eq!(v.vt.screen().contents(), w.screen().contents());
    }

    #[test]
    fn replay_repetido_nao_desenha_duas_vezes() {
        let mut v = view(parser(2, 20));
        feed(&mut v, 0, b"abc");
        feed(&mut v, 0, b"abc");
        feed(&mut v, 2, b"cde");
        assert_eq!(v.vt.screen().contents(), "abcde");
    }

    /// ConPTY cresce a tela para baixo e a repinta inteira (`ESC[H` + linhas); o vt100 puxava
    /// linhas do histórico para o topo e a repintura as sobrescrevia: sumia uma linha da saída.
    #[test]
    fn crescer_e_repintar_nao_perde_linha() {
        let mut vt = parser(5, 10);
        for i in 1..=12 { vt.process(format!("L{i}\r\n").as_bytes()); }
        vt.process(b"P>");
        resize(&mut vt, 4, 10);
        resize(&mut vt, 5, 10);
        vt.process(b"\x1b[HL10\x1b[K\r\nL11\x1b[K\r\nL12\x1b[K\r\nP>\x1b[K\r\n\x1b[K\x1b[4;3H");
        let s = export(&mut vt, &[]);
        assert!((1..=12).all(|i| s.lines().any(|l| l == format!("L{i}"))), "{s}");
    }

    #[test]
    fn redimensionar_mantem_rolagem() {
        let mut vt = parser(4, 10);
        vt.process(b"1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7\r\n8");
        vt.screen_mut().set_scrollback(3);
        resize(&mut vt, 3, 10);
        assert_eq!(vt.screen().scrollback(), 3, "banner encolhe a tela sem levar ao fim");
    }

    #[test]
    fn exporta_historico_e_tela() {
        let mut vt = parser(2, 10);
        vt.process(b"a\r\nb\r\nc\r\nd");
        vt.screen_mut().set_scrollback(1);
        assert_eq!(export(&mut vt, &[]), "a\nb\nc\nd");
        assert_eq!(vt.screen().scrollback(), 1, "rolagem da aba preservada");
    }

    #[test]
    fn pins_gravam_trocam_e_removem() {
        let dir = std::env::temp_dir().join(format!("live-cmd-term-{}", std::process::id()));
        let pin = RemotePin { host_pk: [1; 32], room: "r".into(), server: "127.0.0.1:8787".into() };
        let r = Remote { id: "a".into(), name: "Notebook".into(), pin };
        assert_eq!(load(&dir).unwrap(), vec![]);
        upsert(&dir, r.clone()).unwrap();
        upsert(&dir, Remote { name: "Sala".into(), ..r.clone() }).unwrap();
        let l = load(&dir).unwrap();
        assert_eq!((l.len(), l[0].name.as_str()), (1, "Sala"));
        assert_eq!(default_name(&l), "Outro PC");
        assert_eq!(default_name(&[Remote { name: "Outro PC".into(), ..r }]), "Outro PC 2");
        store(&dir, &[]).unwrap();
        assert_eq!(load(&dir).unwrap(), vec![]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn allowlist_sem_esquema() {
        assert_eq!(allowlist("wss://sig.example.com/x"), vec!["sig.example.com", "live-cmd-signaling.yago-riccomi-s.workers.dev"]);
    }
}

