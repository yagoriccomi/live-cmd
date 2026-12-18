//! Controle externo por agente (ticket 070; SPEC-controle-externo-app-ativo).
//! Chave "aceitar agente" (§4.5): persistida em `agent.json` na pasta de dados; ligada vale 12 h, renovadas ao ligar de novo.

use crate::Client;
use crate::ipc::{self, Msg};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};

const ARQUIVO: &str = "agent.json";
/// Prazo da chave ligada no próprio PC.
pub const PRAZO_MS: u64 = 12 * 3600 * 1000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Chave { pub on: bool, pub until_ms: u64 }
impl Chave {
    /// Arquivo ausente ou ilegível: desligada.
    pub fn carregar(dir: &Path) -> Chave {
        std::fs::read(dir.join(ARQUIVO)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    pub fn gravar(dir: &Path, on: bool, agora_ms: u64) -> Result<Chave, String> {
        let c = Chave { on, until_ms: if on { agora_ms + PRAZO_MS } else { 0 } };
        std::fs::create_dir_all(dir).map_err(|_| "IO_ERROR")?;
        std::fs::write(dir.join(ARQUIVO), serde_json::to_vec(&c).unwrap()).map_err(|_| "IO_ERROR")?;
        Ok(c)
    }
    pub fn aceita(&self, agora_ms: u64) -> bool { self.on && agora_ms < self.until_ms }
}

static DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
/// Pasta de dados do daemon (o termd chama no início; testes apontam para uma pasta temporária).
pub fn init(dir: PathBuf) { *DIR.lock().unwrap() = Some(dir); }
pub(crate) fn dir() -> PathBuf {
    DIR.lock().unwrap().clone().or_else(|| crate::default_data_dir().ok()).unwrap_or_else(std::env::temp_dir)
}
pub(crate) fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }

/// Prazo para o usuário responder "Permitir/Recusar"; sem resposta, recusa (spec §6). Testes encurtam.
pub static PRAZO_CONFIRMA_MS: AtomicU64 = AtomicU64::new(120_000);
static PEDIDO: AtomicU64 = AtomicU64::new(0);
static PENDENTES: Mutex<Option<HashMap<u64, tokio::sync::oneshot::Sender<bool>>>> = Mutex::new(None);

/// Pede confirmação ao app (`agent-confirm`) e espera "Permitir", "Recusar" ou o prazo.
async fn confirmar(ev: &ipc::Events, dados: Value) -> bool {
    let id = PEDIDO.fetch_add(1, Relaxed) + 1;
    let (tx, rx) = tokio::sync::oneshot::channel();
    PENDENTES.lock().unwrap().get_or_insert_default().insert(id, tx);
    let mut d = dados;
    d["id"] = id.into();
    ev.send("agent-confirm", d);
    let ok = matches!(tokio::time::timeout(std::time::Duration::from_millis(PRAZO_CONFIRMA_MS.load(Relaxed)), rx).await, Ok(Ok(true)));
    PENDENTES.lock().unwrap().get_or_insert_default().remove(&id);
    ev.send("agent-confirm-end", json!({"id": id}));
    ok
}

/// RPCs `agent_*` do app (conexão comum, nunca a do agente).
pub(crate) fn rpc(op: &str, args: &Value) -> Result<Value, String> {
    match op {
        "agent_key" => match args["on"].as_bool() {
            Some(on) => Chave::gravar(&dir(), on, now_ms()),
            None => Ok(Chave::carregar(&dir())),
        }.map(|c| json!(c)),
        "agent_answer" => {
            let tx = args["id"].as_u64().and_then(|id| PENDENTES.lock().unwrap().get_or_insert_default().remove(&id));
            Ok(json!(tx.is_some_and(|t| t.send(args["ok"].as_bool() == Some(true)).is_ok())))
        }
        _ => Err("INVALID_MESSAGE".into()),
    }
}

/// Conexão de agente no pipe: pedidos `{"t":"tool","id","name","args"}`, respostas `{"t":"tool","id","ok"|"err"}`.
pub(crate) async fn serve<R: AsyncRead + Unpin, W: AsyncWrite + Unpin>(mut r: R, mut w: W, d: Arc<dyn ipc::Daemon>, nome: String, ev: ipc::Events) {
    let c = d.local(Box::new(|_| {})).ok().map(Arc::new);
    let cx = Ctx { nome, ev };
    while let Ok(m) = ipc::read_msg(&mut r).await {
        let Msg::Json(v) = m else { continue };
        if v["t"] != "tool" { continue; }
        let res = ferramenta(v["name"].as_str().unwrap_or(""), &v["args"], c.clone(), &cx).await;
        let m = match res { Ok(ok) => json!({"t":"tool","id":v["id"],"ok":ok}), Err(e) => json!({"t":"tool","id":v["id"],"err":e}) };
        if w.write_all(&ipc::pack_json(&m)).await.is_err() { break; }
    }
}

struct Ctx { nome: String, ev: ipc::Events }

async fn ferramenta(name: &str, a: &Value, c: Option<Arc<Client>>, cx: &Ctx) -> Result<Value, String> {
    // Só "local" nesta versão (spec §9): outros PCs entram com a autorização entre PCs.
    if a["alvo"].as_str().is_some_and(|t| t != "local") { return Err("TARGET_UNKNOWN".into()); }
    let sid = || a["sessao"].as_str().map(str::to_owned).ok_or("INVALID_MESSAGE".to_owned());
    let txt = |k: &str| a[k].as_str().map(str::to_owned).ok_or("INVALID_MESSAGE".to_owned());
    let req = |body: Value| {
        let c = c.clone();
        async move {
            let c = c.ok_or("NOT_CONNECTED")?;
            tokio::task::spawn_blocking(move || c.request(body)).await.map_err(|_| "IO_ERROR".to_owned())?
        }
    };
    match name {
        "listar_alvos" => Ok(json!([{"alvo":"local","nome":"Este PC"}])),
        "listar_sessoes" => req(json!({"type":"session_list"})).await.map(|v| v["sessions"].clone()),
        "ler_sessao" => crate::agent_read(&sid()?).ok_or("NOT_FOUND".into()),
        "enviar" => crate::agent_type(&sid()?, txt("texto")?.as_bytes()).then(|| json!(true)).ok_or("NOT_FOUND".into()),
        "criar_sessao" => {
            let perfil = match a["perfil"].as_str() { Some(p) => p.to_owned(), None => crate::agent_profile().ok_or("NOT_FOUND")? };
            let mut b = json!({"type":"session_create","profile_id":perfil,"cols":120,"rows":30});
            if let Some(n) = a["nome"].as_str() { b["label"] = n.into(); }
            req(b).await.map(|v| json!({"sessao": v["session_id"]}))
        }
        "renomear" => req(json!({"type":"session_rename","session_id":sid()?,"label":txt("nome")?})).await.map(|_| json!(true)),
        // Fechar apaga o processo do terminal: só com "Permitir" no app (spec §6).
        "fechar" => {
            let s = sid()?;
            if !confirmar(&cx.ev, json!({"agente":cx.nome,"acao":"fechar","sessao":s,"rotulo":crate::agent_label(&s)})).await { return Err("DENIED".into()); }
            req(json!({"type":"session_close","session_id":s})).await.map(|_| json!(true))
        }
        _ => Err("UNKNOWN_TOOL".into()),
    }
}

/// Ferramentas anunciadas no `tools/list`: (nome, descrição, argumentos obrigatórios além de `alvo`).
const FERRAMENTAS: &[(&str, &str, &[&str])] = &[
    ("listar_alvos", "Lista os PCs que o agente pode controlar (nesta versão, só \"local\").", &[]),
    ("listar_sessoes", "Lista as sessões de terminal abertas no live-cmd do alvo.", &[]),
    ("ler_sessao", "Lê a tela atual e o histórico recente (texto) de uma sessão.", &["sessao"]),
    ("enviar", "Digita texto na sessão (use \"\\r\" para Enter).", &["sessao", "texto"]),
    ("criar_sessao", "Abre uma sessão nova; \"perfil\" e \"nome\" são opcionais.", &[]),
    ("renomear", "Troca o nome de uma sessão.", &["sessao", "nome"]),
    ("fechar", "Fecha uma sessão. Pede \"Permitir\" ao usuário no app; sem resposta em 2 min, recusa.", &["sessao"]),
];
fn esquema(req: &[&str]) -> Value {
    let mut props = json!({"alvo":{"type":"string","description":"PC alvo; padrão \"local\""}});
    for k in req { props[*k] = json!({"type":"string"}); }
    json!({"type":"object","properties":props,"required":req})
}
fn erro_texto(e: &str) -> String {
    match e {
        "CONTROL_OFF" => "controle desligado: ligue \"Aceitar agente\" nas configurações do app live-cmd".into(),
        "NOT_RUNNING" => "o live-cmd não está aberto neste PC".into(),
        "DENIED" => "recusado pelo usuário (ou sem resposta no prazo)".into(),
        _ => e.into(),
    }
}

/// Uma linha JSON-RPC do MCP (stdio). `call`: ferramenta no daemon. `None`: notificação, sem resposta.
pub fn mcp(linha: &str, call: &mut dyn FnMut(&str, &Value) -> Result<Value, String>) -> Option<Value> {
    let Ok(v) = serde_json::from_str::<Value>(linha) else {
        return Some(json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"parse error"}}));
    };
    let id = v.get("id")?.clone();
    let r = match v["method"].as_str().unwrap_or("") {
        "initialize" => Ok(json!({"protocolVersion": v["params"]["protocolVersion"].as_str().unwrap_or("2024-11-05"),
            "capabilities":{"tools":{}}, "serverInfo":{"name":"live-cmd","version":env!("CARGO_PKG_VERSION")}})),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": FERRAMENTAS.iter().map(|(n, d, r)| json!({"name":n,"description":d,"inputSchema":esquema(r)})).collect::<Vec<_>>()})),
        "tools/call" => Ok(match call(v["params"]["name"].as_str().unwrap_or(""), &v["params"]["arguments"]) {
            Ok(ok) => json!({"content":[{"type":"text","text":ok.to_string()}]}),
            Err(e) => json!({"content":[{"type":"text","text":erro_texto(&e)}],"isError":true}),
        }),
        _ => Err(json!({"code":-32601,"message":"method not found"})),
    };
    Some(match r { Ok(x) => json!({"jsonrpc":"2.0","id":id,"result":x}), Err(e) => json!({"jsonrpc":"2.0","id":id,"error":e}) })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcp_lista_ferramentas_e_traduz_erro() {
        let mut nada = |_: &str, _: &Value| -> Result<Value, String> { Err("CONTROL_OFF".into()) };
        assert!(mcp(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, &mut nada).is_none());
        let l = mcp(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#, &mut nada).unwrap();
        assert!(l["result"]["tools"].as_array().unwrap().iter().any(|t| t["name"] == "ler_sessao"));
        let r = mcp(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"listar_sessoes","arguments":{}}}"#, &mut nada).unwrap();
        assert_eq!(r["result"]["isError"], true);
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().starts_with("controle desligado"));
        assert_eq!(mcp("{", &mut nada).unwrap()["error"]["code"], -32700);
    }
    #[test]
    fn chave_desligada_por_padrao_e_expira_em_12h() {
        let dir = std::env::temp_dir().join(format!("live-cmd-agente-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!Chave::carregar(&dir).aceita(0));
        Chave::gravar(&dir, true, 1000).unwrap();
        let c = Chave::carregar(&dir);
        assert!(c.aceita(1000 + PRAZO_MS - 1));
        assert!(!c.aceita(1000 + PRAZO_MS));
        Chave::gravar(&dir, false, 2000).unwrap();
        assert!(!Chave::carregar(&dir).aceita(2000));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
