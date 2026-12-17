// 067 (checklist): agente parado num pedido de confirmação mostra o aviso no card local sem abrir a sessão; responder tira o aviso.
// Agente fictício (comando `powershell` aninhado, só no data dir do E2E) para não lançar um CLI de IA real; o texto de confirmação é escrito no shell.
const P = (h, body, ...a) => h.js(`return new Promise((done) => { (async () => { ${body} })().then((v) => done(JSON.stringify(v ?? null)), (e) => done("ERR " + e)); });`, ...a);
export default async (h) => {
  const saved = await P(h, `const r = await invoke("get_agent_profiles"), l = r.agents || r.defaults;
    return invoke("save_agent_profiles", { agents: [...l.filter((a) => a.id !== "e2e-espera"), { id: "e2e-espera", label: "E2E espera", command: "powershell -NoLogo -NoProfile", options: [] }] })`);
  if (saved.startsWith('"ERR')) throw new Error("save_agent_profiles: " + saved);
  const sid = JSON.parse(await P(h, `const p = conns[LOCAL].profiles[0];
    return invoke("term_create", { conn: LOCAL, profileId: p.profile_id, label: "e2e-espera", cols: 100, rows: 30, cwd: null, agent: "e2e-espera", args: "" })`));
  if (typeof sid !== "string") throw new Error("term_create: " + sid);
  await h.js(`refresh(LOCAL)`);
  // A sessão não está aberta em aba: o card existe e o aviso está escondido.
  await h.until(`return document.querySelector('#local-ul [data-waiting-sid="' + arguments[0] + '"]')`, 15000, sid);
  h.eq(await h.js(`return tabs.some((t) => t.sid === arguments[0])`, sid), false, "sessão não aberta");
  const notice = `const n = document.querySelector('#local-ul [data-waiting-sid="' + arguments[0] + '"]'); return n && !n.hidden && n.getClientRects().length > 0`;
  h.eq(await h.js(notice, sid), false, "aviso antes da pergunta");
  await new Promise((r) => setTimeout(r, 3000)); // shell interno do agente fictício termina de subir
  // Entrada só chega com a sessão anexada (como o celular faz); depois desanexa e o card segue sem aba.
  await P(h, `await invoke("term_attach", { conn: LOCAL, sessionId: arguments[0], cols: 100, rows: 30 })`, sid);
  await h.js(`invoke("term_input", { conn: LOCAL, sessionId: arguments[0], data: "Write-Host 'Do you want to proceed? (y/n)'\\r" })`, sid);
  await new Promise((r) => setTimeout(r, 1500));
  await P(h, `await invoke("term_detach", { conn: LOCAL, sessionId: arguments[0] })`, sid);
  try { await h.until(notice, 15000, sid); } catch (e) {
    const diag = await P(h, `await refresh(LOCAL); await invoke("term_attach", { conn: LOCAL, sessionId: arguments[0], cols: 100, rows: 30 }); await new Promise((r) => setTimeout(r, 1500)); return { s: conns[LOCAL].sessions.find((x) => x.session_id === arguments[0]), w: await invoke("term_waiting"), set: [...waiting], tela: (await invoke("term_lines", { conn: LOCAL, sessionId: arguments[0], hi: 2000, lo: 0 })).split("\\n").filter((l) => l.trim()).slice(-4) }`, sid);
    throw new Error("aviso não apareceu; diagnóstico: " + diag);
  }
  // Responder: a pergunta sai da tela (cls) e o aviso some.
  await P(h, `await invoke("term_attach", { conn: LOCAL, sessionId: arguments[0], cols: 100, rows: 30 })`, sid);
  await h.js(`invoke("term_input", { conn: LOCAL, sessionId: arguments[0], data: "cls\\r" })`, sid);
  await h.until(`const n = document.querySelector('#local-ul [data-waiting-sid="' + arguments[0] + '"]'); return n && n.hidden`, 15000, sid);
  await P(h, `return invoke("term_close", { conn: LOCAL, sessionId: arguments[0] })`, sid);
};
