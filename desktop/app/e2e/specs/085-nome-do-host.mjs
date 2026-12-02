// Nome do card é o rótulo salvo no host: não troca pela pasta do `cd` nem por marca local no layout.
export default async (h) => {
  if (!(await h.js(`return document.querySelectorAll("#local-ul button[data-key]").length`))) await h.js(`newSession(LOCAL)`);
  await h.until(`return document.querySelector("#local-ul button[data-key]")`, 15000);
  const key = await h.js(`return document.querySelector("#local-ul button[data-key]").dataset.key`);
  await h.js(`await invoke("term_rename", { conn: LOCAL, sessionId: ${JSON.stringify(key)}.split("/").pop(), label: "nome-host" })`);
  await h.js(`dropCwds[${JSON.stringify(key)}] = "C:\\\\outra\\\\pasta"; refresh(LOCAL)`);
  await h.until(`return document.querySelector(\`#local-ul button[data-key="${key}"] .card-t\`)?.textContent === "nome-host"`, 5000);
  // Rótulo sem o nome do agente: o tipo vem do campo `agent` (ícone e contagem não viram "?" nem shell).
  const ico = await h.js(`conns[LOCAL].sessions.push({ session_id: "fake085", label: "minha-pasta", agent: "codex" }); renderSidebar();
    const i = [...document.querySelectorAll("#local-ul .ag-ico")].map((x) => x.textContent || "logo");
    conns[LOCAL].sessions = conns[LOCAL].sessions.filter((s) => s.session_id !== "fake085"); renderSidebar(); return i`);
  h.eq(ico.length > 0 && !ico.includes("?"), true, "ícone do agente pelo campo agent: " + JSON.stringify(ico));
};
