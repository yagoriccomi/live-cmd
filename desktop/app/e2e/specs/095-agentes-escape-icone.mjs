// 068 (checklist): ícone trocado continua depois de recarregar a conexão; Escape (tecla real) fecha o painel Agentes
// e devolve o foco a quem o abriu.
const key = async (h, v) => { await h.wd("POST", "/actions", { actions: [{ type: "key", id: "k", actions: [{ type: "keyDown", value: v }, { type: "keyUp", value: v }] }] }); await h.wd("DELETE", "/actions"); };
export default async (h) => {
  // Escape: abre o painel pelo botão da barra (foco nele), Escape real fecha e o foco volta ao botão.
  await h.js(`const n = document.getElementById("nav-agents"); n.focus(); n.click()`);
  await h.until(`return !document.getElementById("agents-panel").hidden && document.activeElement?.id === "ag-new"`, 5000);
  await key(h, "\uE00C");
  await h.until(`return document.getElementById("agents-panel").hidden`, 3000);
  h.eq(await h.js(`return document.activeElement?.id`), "nav-agents", "foco volta a quem abriu o painel");

  // Ícone: troca a imagem (mesmo caminho do 080), recarrega a conexão e o card segue com a imagem nova.
  const ensure = `if (!conns[LOCAL].sessions.some((s) => s.session_id === "fake095")) { conns[LOCAL].sessions.push({ session_id: "fake095", label: "claude", agent: "claude" }); renderSidebar(); }`;
  await h.js(`
    const c = Object.assign(document.createElement("canvas"), { width: 64, height: 64 });
    c.getContext("2d").fillRect(0, 0, 64, 64);
    const bin = atob(c.toDataURL("image/png").split(",")[1]);
    const dt = new DataTransfer(); dt.items.add(new File([Uint8Array.from(bin, (x) => x.charCodeAt(0))], "a.png", { type: "image/png" }));
    const click = HTMLInputElement.prototype.click;
    HTMLInputElement.prototype.click = function () { if (this.type !== "file") return click.call(this); HTMLInputElement.prototype.click = click; this.files = dt.files; this.dispatchEvent(new Event("change")); };
    ${ensure}
    document.querySelector('#ag-prof-body button[aria-label="Trocar imagem de Claude Code"]').click()`);
  const custom = `${ensure}; return [...document.querySelectorAll("#local-ul .ag-ico")].some((i) => i.style.backgroundImage.startsWith('url("data:image'))`;
  await h.until(custom, 10000);
  await h.js(`refresh(LOCAL)`); // reconectar: lista de sessões e ícones vêm de novo do host
  await new Promise((r) => setTimeout(r, 1500));
  await h.until(custom, 10000);
  h.eq(await h.js(`return new Promise((d) => invoke("agent_icon_get", { conn: LOCAL, agent: "claude" }).then((x) => d(!!x), () => d("erro")))`), true, "host guarda o ícone novo");
  await h.js(`document.querySelector('#ag-prof-body button[aria-label="Remover imagem de Claude Code"]').click()`);
  await h.until(`${ensure}; return [...document.querySelectorAll("#local-ul .ag-ico")].every((i) => !i.style.backgroundImage.includes("data:image"))`);
  await h.js(`conns[LOCAL].sessions = conns[LOCAL].sessions.filter((s) => s.session_id !== "fake095"); renderSidebar()`);
};
