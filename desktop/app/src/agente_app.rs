//! 073: ações do agente que moram no app (configurações e conexões). O daemon manda `agent-app`
//! `{id, acao, args}`; aqui roda o mesmo comando da tela e a resposta volta por `agent_app_reply`.
//! A tela aberta recebe `agent-applied` e relê o que mudou. Pareamento e SSH ficam para a próxima fase.

use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use crate::{App, settings, term};

fn arg<T: serde::de::DeserializeOwned>(a: &Value, k: &str) -> Result<T, String> {
    serde_json::from_value(a[k].clone()).map_err(|_| "INVALID_MESSAGE".into())
}

/// Recebe o pedido, executa fora do laço de eventos (conectar e atualizar bloqueiam) e responde ao daemon.
pub fn on_event(h: &AppHandle, v: Value) {
    let h = h.clone();
    tauri::async_runtime::spawn(async move {
        let (id, acao, args) = (v["id"].clone(), v["acao"].as_str().unwrap_or("").to_owned(), v["args"].clone());
        let r = executar(&h, &acao, &args).await;
        if r.is_ok() { let _ = h.emit("agent-applied", json!({ "acao": acao })); }
        let resp = match r { Ok(ok) => json!({ "id": id, "ok": ok }), Err(e) => json!({ "id": id, "err": e }) };
        let h2 = h.clone();
        let _ = tauri::async_runtime::spawn_blocking(move || h2.state::<App>().svc.rpc("agent_app_reply", resp)).await;
    });
}

async fn executar(h: &AppHandle, acao: &str, a: &Value) -> Result<Value, String> {
    let st = || h.state::<App>();
    let blocking = |f: Box<dyn FnOnce(AppHandle) -> Result<Value, String> + Send>| {
        let h = h.clone();
        async move { tauri::async_runtime::spawn_blocking(move || f(h)).await.map_err(|_| "IO_ERROR".to_owned())? }
    };
    match acao {
        "ver_configuracoes" => Ok(json!({
            "geral": crate::get_settings(st()),
            "turn": crate::get_turn(st()),
            "aparencia": crate::get_appearance(st()),
            "perfis": settings::profiles_full(&st().data_dir).ok().flatten(),
            "agentes": crate::get_agent_profiles(st())["agents"],
            "transferencia": json!(crate::xfer::get_xfer_tiers(h.clone())),
        })),
        "mudar_aparencia" => {
            let mut p = a.as_object().cloned().unwrap_or_default();
            p.remove("alvo");
            crate::set_appearance(h.clone(), st(), p)
        }
        "mudar_servidor" => { let s: String = arg(a, "servidor")?; blocking(Box::new(move |h| crate::set_server(h.state(), s).map(|_| json!(true)))).await }
        "mudar_turn" => crate::set_turn(st(), arg(a, "caminho")?),
        "mudar_historico" => {
            let n: usize = arg(a, "linhas")?;
            if !(100..=100_000).contains(&n) { return Err("INVALID_MESSAGE".into()); }
            crate::set_scrollback(st(), n).map(|_| json!(true))
        }
        "iniciar_com_windows" => crate::set_autostart(h.clone(), arg(a, "ligado")?).map(|_| json!(true)),
        "mudar_perfis" => {
            let p: Vec<settings::Profile> = arg(a, "perfis")?;
            blocking(Box::new(move |h| crate::save_profiles(h.state(), p).map(|v| json!(v)))).await
        }
        "mudar_agentes" => crate::save_agent_profiles(st(), arg(a, "agentes")?).map(|v| json!(v)),
        "mudar_transferencia" => {
            let t = crate::xfer::get_xfer_tiers(h.clone());
            let n = |k: &str, d: u64| a[k].as_u64().unwrap_or(d);
            let t = crate::xfer::Tiers { small_mb: n("small_mb", t.small_mb), medium_mb: n("medium_mb", t.medium_mb), rate_kbps: n("rate_kbps", t.rate_kbps) };
            crate::xfer::set_xfer_tiers(h.clone(), t).map(|_| json!(t))
        }
        "verificar_atualizacao" => crate::check_update(h.clone()).await.map(|v| json!(v)),
        "instalar_atualizacao" => crate::install_update(h.clone()).await.map(|_| json!(true)),
        "listar_pcs" => term::term_connections(h.clone()).map(|v| v["remotes"].clone()),
        "conectar_pc" => { let id: String = arg(a, "pc")?; blocking(Box::new(move |h| term::remote_connect(h, id).map(|_| json!(true)))).await }
        "desconectar_pc" => {
            let id: String = arg(a, "pc")?;
            if !term::term_connections(h.clone())?["remotes"].as_array().is_some_and(|l| l.iter().any(|r| r["id"] == id.as_str())) { return Err("NOT_FOUND".into()); }
            term::remote_disconnect(h.clone(), id);
            Ok(json!(true))
        }
        _ => Err("UNKNOWN_TOOL".into()),
    }
}
