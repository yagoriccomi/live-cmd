// 070: pedidos do agente externo que precisam de "Permitir/Recusar" no app (spec §6). Um por vez, em fila.
(() => {
  const $ = (id) => document.getElementById(id);
  const fila = [];
  const mostra = () => {
    const p = fila[0];
    $("agc-scrim").hidden = !p;
    if (!p) return;
    $("agc-d").textContent = `"${p.agente}" pediu para fechar o terminal "${p.rotulo || p.sessao}". O processo dele será encerrado.`;
    $("agc-no").focus();
  };
  const responde = (ok) => {
    const p = fila.shift();
    if (p) window.__TAURI__.core.invoke("agent_answer", { id: p.id, ok }).catch(() => {});
    mostra();
  };
  $("agc-ok").onclick = () => responde(true);
  $("agc-no").onclick = () => responde(false);
  $("agc").addEventListener("keydown", (e) => { if (e.key === "Escape") responde(false); });
  window.__TAURI__.event.listen("agent-confirm", (e) => { fila.push(e.payload); if (fila.length === 1) mostra(); });
  // Barra "Agente conectado: <nome>" com "Cortar" (derruba todos e desliga a chave).
  const barra = (l) => {
    $("agb").hidden = !l.length;
    $("agb-t").textContent = l.length ? `Agente conectado: ${[...new Set(l)].join(", ")}` : "";
  };
  window.__TAURI__.event.listen("agent-conn", (e) => barra(e.payload || []));
  window.__TAURI__.core.invoke("agent_rpc", { op: "agent_list" }).then(barra, () => {});
  $("agb-cut").onclick = () => window.__TAURI__.core.invoke("agent_rpc", { op: "agent_cut" }).then((k) => { barra([]); window.agentKeyShow?.(k); }, () => {});
  // Registro do dia: "hora agente ferramenta sessão resultado".
  const linha = (l) => {
    const li = document.createElement("li");
    li.textContent = `${new Date(l.hora).toLocaleTimeString("pt-BR")} ${l.agente} ${l.ferramenta}${l.sessao ? " " + String(l.sessao).slice(0, 8) : ""}${l.texto ? " \"" + l.texto + "\"" : ""} → ${l.resultado}`;
    return li;
  };
  const lista = () => window.__TAURI__.core.invoke("agent_rpc", { op: "agent_log" }).then((r) => $("agl-l").replaceChildren(...r.reverse().map(linha)), () => {});
  $("agl").addEventListener("toggle", () => { if ($("agl").open) lista(); });
  $("agb-log").onclick = () => { window.openTab?.("settings"); $("agl").open = true; lista(); $("agl").scrollIntoView({ block: "nearest" }); };
  window.__TAURI__.event.listen("agent-log", (e) => { if ($("agl").open) $("agl-l").prepend(linha(e.payload)); });
  // Prazo vencido no daemon: some da fila sem resposta.
  window.__TAURI__.event.listen("agent-confirm-end", (e) => {
    const i = fila.findIndex((p) => p.id === e.payload.id);
    if (i < 0) return;
    fila.splice(i, 1);
    if (i === 0) mostra();
  });
})();
