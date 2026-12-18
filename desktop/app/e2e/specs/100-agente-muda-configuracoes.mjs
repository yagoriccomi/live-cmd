// 073 primeira parte: o agente muda configurações e mexe em conexões pelo conector MCP real;
// o app aplica, a tela aberta relê e cada ação entra no registro do 070.
import { mcp } from "./098-agente-confirma-fechar.mjs";

const P = (h, body, ...a) => h.js(`return new Promise((done) => { (async () => { ${body} })().then((v) => done(JSON.stringify(v ?? null)), (e) => done("ERR " + e)); });`, ...a);

export default async (h) => {
  const antes = JSON.parse(await P(h, `return invoke("get_settings")`));
  const aparencia = JSON.parse(await P(h, `return invoke("get_appearance")`));
  await P(h, `return invoke("agent_key", { on: true })`);
  const a = mcp("e2e-073");
  await a.rpc("initialize", { protocolVersion: "2024-11-05" });
  try {
    const nomes = (await a.rpc("tools/list", {})).result.tools.map((t) => t.name);
    for (const n of ["ver_configuracoes", "mudar_aparencia", "mudar_historico", "conectar_pc", "desconectar_pc"]) h.eq(nomes.includes(n), true, `anuncia ${n}`);
    h.eq(nomes.some((n) => /parear|ssh|aceitar/.test(n)), false, "pareamento, SSH e chave ficam de fora");

    // Histórico: o campo da tela aberta mostra o valor novo.
    await h.js(`document.getElementById("nav-settings").click()`);
    let r = await a.tool("mudar_historico", { linhas: 4321 });
    h.eq(r.erro, false, "mudar_historico");
    await h.until(`return document.getElementById("sb").value === "4321"`, 5000);
    r = await a.tool("mudar_historico", { linhas: 5 });
    h.eq(r.erro, true, "fora da faixa recusa");

    // Aparência: o tema muda na tela.
    r = await a.tool("mudar_aparencia", { theme: "cosmo" });
    h.eq(JSON.parse(r.texto).theme, "cosmo", "mudar_aparencia");
    h.eq(JSON.parse((await a.tool("ver_configuracoes")).texto).aparencia.theme, "cosmo", "ver_configuracoes");

    // Conexões: PC inexistente dá erro claro, sem derrubar nada.
    h.eq(Array.isArray(JSON.parse((await a.tool("listar_pcs")).texto)), true, "listar_pcs");
    h.eq((await a.tool("conectar_pc", { pc: "nao-existe" })).erro, true, "conectar_pc desconhecido");
    h.eq((await a.tool("desconectar_pc", { pc: "nao-existe" })).erro, true, "desconectar_pc desconhecido");

    const log = JSON.parse(await P(h, `return invoke("agent_rpc", { op: "agent_log" })`));
    const meus = log.filter((l) => l.agente === "e2e-073").map((l) => l.ferramenta);
    for (const n of ["mudar_historico", "mudar_aparencia", "conectar_pc"]) h.eq(meus.includes(n), true, `registro tem ${n}`);
  } finally {
    a.fim();
    await P(h, `return invoke("set_scrollback", { lines: ${antes.scrollback} })`);
    await P(h, `return invoke("set_appearance", { patch: { theme: ${JSON.stringify(aparencia.theme)} } })`);
    await P(h, `return invoke("agent_key", { on: false })`);
  }
};
