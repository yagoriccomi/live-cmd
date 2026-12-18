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
        // Temporário e renomeia: `carregar` roda a cada pedido e não pode ler o arquivo vazio no meio da gravação.
        let tmp = dir.join("agent.json.tmp");
        std::fs::write(&tmp, serde_json::to_vec(&c).unwrap()).map_err(|_| "IO_ERROR")?;
        std::fs::rename(&tmp, dir.join(ARQUIVO)).map_err(|_| "IO_ERROR")?;
        Ok(c)
    }
    pub fn aceita(&self, agora_ms: u64) -> bool { self.on && agora_ms < self.until_ms }
}

static DIR: Mutex<Option<PathBuf>> = Mutex::new(None);
/// Pasta de dados do daemon (o termd chama no início; testes apontam para uma pasta temporária).
pub fn init(dir: PathBuf) {
    limpar_registro(&dir.join("agente"), now_ms());
    *DIR.lock().unwrap() = Some(dir);
}
pub(crate) fn dir() -> PathBuf {
    DIR.lock().unwrap().clone().or_else(|| crate::default_data_dir().ok()).unwrap_or_else(std::env::temp_dir)
}
pub(crate) fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }

// --- Registro (spec §6): um arquivo JSON-por-linha por dia em `<dados>/agente/AAAA-MM-DD.jsonl`, 30 dias.
const RETENCAO_DIAS: u64 = 30;
fn dia(ms: u64) -> String {
    // Data civil local (algoritmo de Howard Hinnant, dias desde 1970-01-01).
    let z = ((ms as i64 + crate::local_offset_min() as i64 * 60_000).div_euclid(86_400_000)) + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + (m <= 2) as i64, m, d)
}
/// Apaga os dias além da retenção (chamado ao abrir o daemon).
fn limpar_registro(pasta: &Path, agora: u64) {
    let limite = dia(agora.saturating_sub(RETENCAO_DIAS * 86_400_000));
    for e in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if n.ends_with(".jsonl") && n[..n.len() - 6] < *limite { let _ = std::fs::remove_file(e.path()); }
    }
}
fn resumo(v: &Value) -> Value {
    match v.as_str() { Some(t) if t.chars().count() > 200 => json!(t.chars().take(200).collect::<String>() + "…"), _ => v.clone() }
}
/// Uma linha no registro do dia; também avisa o app (`agent-log`) para a lista ao vivo.
fn registrar(cx: &Ctx, ferramenta: &str, a: &Value, res: &Result<Value, String>) {
    use std::io::Write;
    let agora = now_ms();
    let mut l = json!({"hora":agora,"origem":"local","agente":cx.nome,"alvo":a["alvo"].as_str().unwrap_or("local"),"ferramenta":ferramenta,
        "sessao":a["sessao"],"resultado":match res { Ok(_) => "ok".into(), Err(e) => e.clone() }});
    for k in ["texto", "nome"] { if a[k].is_string() { l[k] = resumo(&a[k]); } }
    if NO_APP.contains(&ferramenta) && a.as_object().is_some_and(|o| !o.is_empty()) { l["detalhe"] = resumo(&json!(a.to_string())); }
    let pasta = dir().join("agente");
    let _ = std::fs::create_dir_all(&pasta);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(pasta.join(dia(agora) + ".jsonl")) { let _ = writeln!(f, "{l}"); }
    cx.ev.send("agent-log", l);
}
/// Últimas `n` linhas do registro de hoje (lista no app).
fn ler_registro(n: usize) -> Vec<Value> {
    let t = std::fs::read_to_string(dir().join("agente").join(dia(now_ms()) + ".jsonl")).unwrap_or_default();
    let v: Vec<Value> = t.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    v[v.len().saturating_sub(n)..].to_vec()
}

// --- Agentes conectados e corte (spec §6: barra "Agente conectado" com "Cortar").
static CONECTADOS: Mutex<Vec<(u64, String, Arc<tokio::sync::Notify>)>> = Mutex::new(Vec::new());
static CONEXAO: AtomicU64 = AtomicU64::new(0);
fn conectados() -> Value { json!(CONECTADOS.lock().unwrap().iter().map(|c| c.1.clone()).collect::<Vec<_>>()) }

/// Prazo para o usuário responder "Permitir/Recusar"; sem resposta, recusa (spec §6). Testes encurtam.
pub static PRAZO_CONFIRMA_MS: AtomicU64 = AtomicU64::new(120_000);
static PEDIDO: AtomicU64 = AtomicU64::new(0);
static PENDENTES: Mutex<Option<HashMap<u64, tokio::sync::oneshot::Sender<bool>>>> = Mutex::new(None);

/// Fecha o pedido no app mesmo quando o "Cortar" descarta a espera no meio.
struct Pedido<'a> { id: u64, ev: &'a ipc::Events }
impl Drop for Pedido<'_> {
    fn drop(&mut self) {
        PENDENTES.lock().unwrap().get_or_insert_default().remove(&self.id);
        self.ev.send("agent-confirm-end", json!({"id": self.id}));
    }
}

/// Pede confirmação ao app (`agent-confirm`) e espera "Permitir", "Recusar" ou o prazo.
async fn confirmar(ev: &ipc::Events, dados: Value) -> bool {
    let p = Pedido { id: PEDIDO.fetch_add(1, Relaxed) + 1, ev };
    let (tx, rx) = tokio::sync::oneshot::channel();
    PENDENTES.lock().unwrap().get_or_insert_default().insert(p.id, tx);
    let mut d = dados;
    d["id"] = p.id.into();
    ev.send("agent-confirm", d);
    matches!(tokio::time::timeout(std::time::Duration::from_millis(PRAZO_CONFIRMA_MS.load(Relaxed)), rx).await, Ok(Ok(true)))
}

fn derrubar_agentes() { for c in CONECTADOS.lock().unwrap().iter() { c.2.notify_one(); } }

/// Prazo para o app executar uma ação do 073 (instalar atualização baixa o instalador). Testes encurtam.
pub static PRAZO_APP_MS: AtomicU64 = AtomicU64::new(120_000);
static ACOES: Mutex<Option<HashMap<u64, tokio::sync::oneshot::Sender<Result<Value, String>>>>> = Mutex::new(None);

/// 073: a ação roda no app (o dono das configurações e das conexões) pelo evento `agent-app`;
/// o app devolve por `agent_app_reply`. Sem app ouvindo: `NOT_RUNNING`.
async fn no_app(ev: &ipc::Events, acao: &str, args: &Value) -> Result<Value, String> {
    if ev.ouvintes() == 0 { return Err("NOT_RUNNING".into()); }
    let id = PEDIDO.fetch_add(1, Relaxed) + 1;
    let (tx, rx) = tokio::sync::oneshot::channel();
    ACOES.lock().unwrap().get_or_insert_default().insert(id, tx);
    ev.send("agent-app", json!({"id":id,"acao":acao,"args":args}));
    let r = tokio::time::timeout(std::time::Duration::from_millis(PRAZO_APP_MS.load(Relaxed)), rx).await;
    ACOES.lock().unwrap().get_or_insert_default().remove(&id);
    match r { Ok(Ok(x)) => x, _ => Err("NOT_RUNNING".into()) }
}

/// RPCs `agent_*` do app (conexão comum, nunca a do agente).
pub(crate) fn rpc(op: &str, args: &Value) -> Result<Value, String> {
    match op {
        "agent_key" => match args["on"].as_bool() {
            Some(on) => {
                // Desligar nas Configurações derruba quem já está conectado, como o "Cortar".
                if !on { derrubar_agentes(); }
                Chave::gravar(&dir(), on, now_ms())
            }
            None => Ok(Chave::carregar(&dir())),
        }.map(|c| json!(c)),
        "agent_answer" => {
            let tx = args["id"].as_u64().and_then(|id| PENDENTES.lock().unwrap().get_or_insert_default().remove(&id));
            Ok(json!(tx.is_some_and(|t| t.send(args["ok"].as_bool() == Some(true)).is_ok())))
        }
        "agent_app_reply" => {
            let tx = args["id"].as_u64().and_then(|id| ACOES.lock().unwrap().get_or_insert_default().remove(&id));
            let r = match args["err"].as_str() { Some(e) => Err(e.to_owned()), None => Ok(args["ok"].clone()) };
            Ok(json!(tx.is_some_and(|t| t.send(r).is_ok())))
        }
        "agent_list" => Ok(conectados()),
        "agent_log" => Ok(json!(ler_registro(args["n"].as_u64().unwrap_or(200) as usize))),
        // Cortar: derruba todos os agentes já e desliga a chave (o conector não reconecta sozinho).
        "agent_cut" => {
            derrubar_agentes();
            Chave::gravar(&dir(), false, now_ms()).map(|c| json!(c))
        }
        _ => Err("INVALID_MESSAGE".into()),
    }
}

/// Conexão de agente no pipe: pedidos `{"t":"tool","id","name","args"}`, respostas `{"t":"tool","id","ok"|"err"}`.
pub(crate) async fn serve<R: AsyncRead + Unpin + Send + 'static, W: AsyncWrite + Unpin>(mut r: R, mut w: W, d: Arc<dyn ipc::Daemon>, nome: String, ev: ipc::Events) {
    // Leitura em tarefa própria: o agente que sai no meio de um "fechar" à espera é notado (`saiu`) sem perder pedidos.
    let (ptx, mut pedidos) = tokio::sync::mpsc::unbounded_channel::<Value>();
    let saiu = Arc::new(tokio::sync::Notify::new());
    let leitor = { let saiu = saiu.clone(); tokio::spawn(async move {
        loop { match ipc::read_msg(&mut r).await { Ok(Msg::Json(v)) => if ptx.send(v).is_err() { break }, Ok(_) => {}, Err(_) => break } }
        saiu.notify_one();
    }) };
    let c = d.local(Box::new(|_| {})).ok().map(Arc::new);
    let cx = Ctx { nome, ev };
    let (id, corte) = (CONEXAO.fetch_add(1, Relaxed), Arc::new(tokio::sync::Notify::new()));
    CONECTADOS.lock().unwrap().push((id, cx.nome.clone(), corte.clone()));
    cx.ev.send("agent-conn", conectados());
    loop {
        // O corte interrompe até um "fechar" à espera de resposta.
        let v = tokio::select! { v = pedidos.recv() => match v { Some(v) => v, None => break }, _ = corte.notified() => break };
        if v["t"] != "tool" { continue; }
        let name = v["name"].as_str().unwrap_or("");
        // A chave vence (12 h) com o agente conectado: recusa o pedido e derruba a conexão.
        if !Chave::carregar(&dir()).aceita(now_ms()) {
            let res = Err("CONTROL_OFF".to_owned());
            registrar(&cx, name, &v["args"], &res);
            let _ = w.write_all(&ipc::pack_json(&json!({"t":"tool","id":v["id"],"err":"CONTROL_OFF"}))).await;
            break;
        }
        let res = tokio::select! {
            x = ferramenta(name, &v["args"], c.clone(), &cx) => x,
            _ = corte.notified() => { registrar(&cx, name, &v["args"], &Err("CUT".into())); break }
            _ = saiu.notified() => { registrar(&cx, name, &v["args"], &Err("GONE".into())); break }
        };
        registrar(&cx, name, &v["args"], &res);
        let m = match res { Ok(ok) => json!({"t":"tool","id":v["id"],"ok":ok}), Err(e) => json!({"t":"tool","id":v["id"],"err":e}) };
        if w.write_all(&ipc::pack_json(&m)).await.is_err() { break; }
    }
    leitor.abort();
    CONECTADOS.lock().unwrap().retain(|x| x.0 != id);
    cx.ev.send("agent-conn", conectados());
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
        // 073: configurações e conexões são do app; o daemon só repassa (uma ferramenta por ação).
        n if NO_APP.contains(&n) => no_app(&cx.ev, n, a).await,
        _ => Err("UNKNOWN_TOOL".into()),
    }
}

/// Ferramentas executadas pelo app (073). A chave "Aceitar agente" fica de fora: o agente não liga a própria permissão.
const NO_APP: &[&str] = &["ver_configuracoes", "mudar_aparencia", "mudar_servidor", "mudar_turn", "mudar_historico", "iniciar_com_windows",
    "mudar_perfis", "mudar_agentes", "mudar_transferencia", "verificar_atualizacao", "instalar_atualizacao", "listar_pcs", "conectar_pc", "desconectar_pc"];

/// Ferramentas anunciadas no `tools/list`: (nome, descrição, obrigatórios (texto), tipos de argumentos não texto ou opcionais).
type Ferramenta = (&'static str, &'static str, &'static [&'static str], &'static [(&'static str, &'static str)]);
const FERRAMENTAS: &[Ferramenta] = &[
    ("listar_alvos", "Lista os PCs que o agente pode controlar (nesta versão, só \"local\").", &[], &[]),
    ("listar_sessoes", "Lista as sessões de terminal abertas no live-cmd do alvo.", &[], &[]),
    ("ler_sessao", "Lê a tela atual e o histórico recente (texto) de uma sessão.", &["sessao"], &[]),
    ("enviar", "Digita texto na sessão (use \"\\r\" para Enter).", &["sessao", "texto"], &[]),
    ("criar_sessao", "Abre uma sessão nova; \"perfil\" e \"nome\" são opcionais.", &[], &[("perfil", "string"), ("nome", "string")]),
    ("renomear", "Troca o nome de uma sessão.", &["sessao", "nome"], &[]),
    ("fechar", "Fecha uma sessão. Pede \"Permitir\" ao usuário no app; sem resposta em 2 min, recusa.", &["sessao"], &[]),
    ("ver_configuracoes", "Mostra as configurações do app: servidor, TURN, histórico, iniciar com o Windows, aparência, perfis de shell, agentes, transferência e versão.", &[], &[]),
    ("mudar_aparencia", "Muda a aparência; mande só os campos a trocar. theme: dark|ametista|magenta|cosmo; font_family: Fira Code|Cascadia Mono|Consolas|Courier New; font_size 10-24; opacity 60-100; blur 0-60.", &[],
        &[("theme", "string"), ("font_family", "string"), ("font_size", "integer"), ("opacity", "integer"), ("blur", "integer"), ("glow", "boolean"), ("animations", "boolean")]),
    ("mudar_servidor", "Troca o servidor de sinalização (wss://...). Reinicia a conexão do PC; as sessões continuam abertas.", &["servidor"], &[]),
    ("mudar_turn", "Troca o caminho do arquivo .env do TURN; vazio volta ao padrão. Vale na próxima conexão.", &["caminho"], &[]),
    ("mudar_historico", "Linhas de histórico por aba (100 a 100000); vale para abas novas.", &[], &[("linhas", "integer")]),
    ("iniciar_com_windows", "Liga ou desliga o live-cmd ao iniciar o Windows.", &[], &[("ligado", "boolean")]),
    ("mudar_perfis", "Substitui a lista de perfis de shell: [{label, command}] (mantenha profile_id dos que já existem). Reinicia a conexão do PC.", &[], &[("perfis", "array")]),
    ("mudar_agentes", "Substitui a lista de agentes de IA do menu: [{id, label, command, options:[{value,label}]}].", &[], &[("agentes", "array")]),
    ("mudar_transferencia", "Faixas de transferência de arquivos: small_mb (>=1), medium_mb (>= small_mb), rate_kbps (0 = sem limite).", &[],
        &[("small_mb", "integer"), ("medium_mb", "integer"), ("rate_kbps", "integer")]),
    ("verificar_atualizacao", "Diz se há versão nova do app (null = em dia).", &[], &[]),
    ("instalar_atualizacao", "Baixa e instala a versão nova. O app reinicia e o conector cai até ele voltar.", &[], &[]),
    ("listar_pcs", "Lista os PCs pareados e o estado da conexão de cada um.", &[], &[]),
    ("conectar_pc", "Abre a conexão com um PC pareado (id de listar_pcs).", &["pc"], &[]),
    ("desconectar_pc", "Fecha a conexão com um PC pareado; não remove o pareamento.", &["pc"], &[]),
];
fn esquema(req: &[&str], tipos: &[(&str, &str)]) -> Value {
    let mut props = json!({"alvo":{"type":"string","description":"PC alvo; padrão \"local\""}});
    for k in req { props[*k] = json!({"type":"string"}); }
    for (k, t) in tipos { props[*k] = json!({"type":t}); }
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
        "tools/list" => Ok(json!({"tools": FERRAMENTAS.iter().map(|(n, d, r, t)| json!({"name":n,"description":d,"inputSchema":esquema(r, t)})).collect::<Vec<_>>()})),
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
    fn dia_civil_e_retencao() {
        let off = crate::local_offset_min() as i64 * 60_000;
        assert_eq!(dia((1_766_016_000_000i64 - off) as u64), "2025-12-18");
        assert_eq!(dia((951_782_400_000i64 - off) as u64), "2000-02-29");
        let p = std::env::temp_dir().join(format!("live-cmd-agente-reg-{}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        let agora = 1_766_016_000_000u64;
        let (velho, novo) = (dia(agora - 31 * 86_400_000), dia(agora - 29 * 86_400_000));
        for n in [&velho, &novo] { std::fs::write(p.join(format!("{n}.jsonl")), "{}").unwrap(); }
        limpar_registro(&p, agora);
        assert!(!p.join(format!("{velho}.jsonl")).exists());
        assert!(p.join(format!("{novo}.jsonl")).exists());
        let _ = std::fs::remove_dir_all(&p);
        assert_eq!(resumo(&json!("a".repeat(250))).as_str().unwrap().chars().count(), 201);
    }
    /// 073: sem app ouvindo devolve NOT_RUNNING; com app, a resposta de `agent_app_reply` volta ao agente.
    #[tokio::test]
    async fn acao_do_app_vai_e_volta() {
        let ev = ipc::Events::default();
        assert_eq!(no_app(&ev, "listar_pcs", &json!({})).await, Err("NOT_RUNNING".into()));
        let mut rx = ev.ouvir();
        let app = tokio::spawn(async move {
            let b = rx.recv().await.unwrap();
            let Ok(Msg::Json(v)) = ipc::read_msg(&mut &b[..]).await else { panic!() };
            assert_eq!((v["ev"].as_str(), v["data"]["acao"].as_str(), v["data"]["args"]["pc"].as_str()), (Some("agent-app"), Some("conectar_pc"), Some("x")));
            rpc("agent_app_reply", &json!({"id": v["data"]["id"], "err": "NOT_FOUND"})).unwrap()
        });
        assert_eq!(no_app(&ev, "conectar_pc", &json!({"pc":"x"})).await, Err("NOT_FOUND".into()));
        assert_eq!(app.await.unwrap(), json!(true));
        assert!(FERRAMENTAS.iter().filter(|f| NO_APP.contains(&f.0)).count() == NO_APP.len(), "toda ação do app está anunciada");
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
