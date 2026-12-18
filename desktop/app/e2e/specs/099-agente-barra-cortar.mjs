// 070 fatia 4: com o conector MCP conectado, a barra "Agente conectado: <nome>" aparece; "Cortar" derruba o conector
// em menos de 1 s e desliga a chave; a ação aparece no registro do dia.
import { mcp } from "./098-agente-confirma-fechar.mjs";
const P = (h, body, ...a) => h.js(`return new Promise((done) => { (async () => { ${body} })().then((v) => done(JSON.stringify(v ?? null)), (e) => done("ERR " + e)); });`, ...a);

export default async (h) => {
  await P(h, `return invoke("agent_key", { on: true })`);
  const a = mcp("e2e-barra");
  await a.rpc("initialize", { protocolVersion: "2024-11-05" });
  h.eq((await a.tool("listar_alvos")).erro, false, "conector lê");
  await h.until(`return !document.getElementById("agb").hidden && document.getElementById("agb-t").textContent.includes("e2e-barra")`, 5000);
  await a.tool("enviar", { sessao: "00000000-0000-0000-0000-000000000000", texto: "x" });
  const t0 = Date.now();
  await h.click("#agb-cut");
  await h.until(`return document.getElementById("agb").hidden`, 1000);
  // O processo do conector continua (stdio é do cliente MCP); a conexão dele com o daemon caiu: a próxima chamada recebe "controle desligado".
  const depois = await a.tool("listar_sessoes");
  h.eq(depois.erro && depois.texto.startsWith("controle desligado"), true, "cortado: " + depois.texto);
  h.eq(Date.now() - t0 < 3000, true, "corte rápido");
  h.eq(await h.js(`return document.getElementById("agent-key").checked`), false, "chave desligada");
  const reg = JSON.parse(await P(h, `return invoke("agent_rpc", { op: "agent_log" })`));
  h.eq(reg.some((l) => l.agente === "e2e-barra" && l.ferramenta === "enviar" && l.resultado === "NOT_FOUND"), true, "registro tem a ação");
  await h.js(`window.openTab("settings"); document.getElementById("agl").open = true`);
  await h.until(`return [...document.querySelectorAll("#agl-l li")].some((li) => li.textContent.includes("e2e-barra enviar"))`, 5000);
  a.fim();
};
