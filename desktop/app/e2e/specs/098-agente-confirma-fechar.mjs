// 070 fatia 3: o conector MCP real (`live-cmd-mcp`) pede para fechar uma sessão; o app mostra "Permitir/Recusar".
// Recusar mantém a sessão; Permitir fecha.
import { spawn } from "node:child_process";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { createInterface } from "node:readline";

const mcpExe = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "target", "debug", "live-cmd-mcp.exe");
const P = (h, body, ...a) => h.js(`return new Promise((done) => { (async () => { ${body} })().then((v) => done(JSON.stringify(v ?? null)), (e) => done("ERR " + e)); });`, ...a);

// Cliente MCP mínimo (JSON-RPC por linha) com a instância do E2E.
export function mcp(nome = "e2e") {
  const p = spawn(mcpExe, [], { env: { ...process.env, LIVE_CMD_INSTANCE: "e2e", LIVE_CMD_AGENT: nome }, stdio: ["pipe", "pipe", "ignore"] });
  const espera = new Map();
  createInterface({ input: p.stdout }).on("line", (l) => { const v = JSON.parse(l); espera.get(v.id)?.(v); espera.delete(v.id); });
  let id = 0;
  const rpc = (method, params) => new Promise((ok) => { espera.set(++id, ok); p.stdin.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n"); });
  const tool = async (name, args = {}) => { const r = (await rpc("tools/call", { name, arguments: args })).result; return { erro: !!r.isError, texto: r.content[0].text }; };
  return { p, rpc, tool, fim: () => p.kill() };
}

export default async (h) => {
  await P(h, `return invoke("agent_key", { on: true })`);
  const a = mcp();
  await a.rpc("initialize", { protocolVersion: "2024-11-05" });
  const sid = JSON.parse((await a.tool("criar_sessao", { nome: "e2e-agente-fechar" })).texto).sessao;
  h.eq(typeof sid, "string", "criar_sessao");
  // Recusar.
  let pedido = a.tool("fechar", { sessao: sid });
  await h.until(`return !document.getElementById("agc-scrim").hidden`, 10000);
  h.eq((await h.js(`return document.getElementById("agc-d").textContent`)).includes("e2e-agente-fechar"), true, "pedido mostra o nome");
  await h.click("#agc-no");
  h.eq((await pedido).erro, true, "recusado");
  h.eq(await h.js(`return document.getElementById("agc-scrim").hidden`), true, "diálogo some");
  // Permitir.
  pedido = a.tool("fechar", { sessao: sid });
  await h.until(`return !document.getElementById("agc-scrim").hidden`, 10000);
  await h.click("#agc-ok");
  h.eq((await pedido).erro, false, "permitido");
  a.fim();
  await P(h, `return invoke("agent_key", { on: false })`);
};
