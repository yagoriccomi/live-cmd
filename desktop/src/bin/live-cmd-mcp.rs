//! Conector MCP (stdio) do live-cmd (ticket 070): repassa as ferramentas ao daemon pelo pipe local do usuário.
//! Não guarda segredo: o token vem do arquivo do daemon a cada conexão. Nome do agente: `LIVE_CMD_AGENT` (padrão "agente").
use live_cmd_echo::{agente, ipc};
use std::io::{BufRead, Write};

fn main() {
    let nome = std::env::var("LIVE_CMD_AGENT").unwrap_or_else(|_| "agente".into());
    let mut conn: Option<ipc::AgentConn> = None;
    let mut call = |n: &str, a: &serde_json::Value| -> Result<serde_json::Value, String> {
        // Conecta na primeira chamada e de novo se o daemon caiu ou cortou o agente.
        if conn.is_none() {
            let ep = ipc::Endpoint::user()?;
            conn = Some(ipc::AgentConn::connect(&ep, &nome, || {}).map_err(|e| match e {
                ipc::Fail::Agent(e) => e,
                _ => "NOT_RUNNING".into(),
            })?);
        }
        let r = conn.as_mut().unwrap().call(n, a);
        if r.as_ref().is_err_and(|e| e == "NOT_CONNECTED") { conn = None; }
        r
    };
    let mut out = std::io::stdout().lock();
    for linha in std::io::stdin().lock().lines() {
        let Ok(linha) = linha else { break };
        if linha.trim().is_empty() { continue; }
        if let Some(r) = agente::mcp(&linha, &mut call) {
            let _ = writeln!(out, "{r}");
            let _ = out.flush();
        }
    }
}
