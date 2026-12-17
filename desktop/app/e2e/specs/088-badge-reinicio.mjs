// Badge manual sobrevive a "Reiniciar terminais" (daemon reinicia, sessões voltam de sessions.json).
export default async (h) => {
  // Sessão própria, do perfil atual: as herdadas de cenários anteriores podem ser de um perfil que o 063 apagou
  // de profiles.json, e essas o host não recria ao reiniciar.
  const before = await h.js(`return conns[LOCAL].sessions.map((s) => s.session_id)`);
  await h.js(`newSession(LOCAL)`);
  await h.until(`return conns[LOCAL].sessions.some((s) => !arguments[0].includes(s.session_id)) && document.querySelector("#local-ul .badge-slot")`, 15000, before);
  const sid = await h.js(`return conns[LOCAL].sessions.find((s) => !arguments[0].includes(s.session_id)).session_id`, before);
  await h.js(`layoutOf(LOCAL).badge[arguments[0]] = "lock"; saveSideOrder(LOCAL); renderSidebar()`, sid);
  await h.until(`return invoke("term_layout_get", { conn: LOCAL }).then((l) => l?.badge?.[arguments[0]] === "lock")`, 5000, sid);
  await h.js(`invoke("daemon_restart").then(() => location.reload())`);
  await new Promise((r) => setTimeout(r, 3000));
  await h.ready();
  await h.until(`return conns[LOCAL]?.sessions?.some((s) => s.session_id === arguments[0])`, 20000, sid);
  await h.until(`return layoutOf(LOCAL).badge[arguments[0]] === "lock"`, 10000, sid);
  await h.until(`return document.querySelector('#sidebar [data-key="' + LOCAL + '/' + arguments[0] + '"] .badge-slot')?.textContent === "🔒"`, 10000, sid);
  // Layout não lido (host subindo): salvar não pode sobrescrever o do host com um vazio.
  await h.js(`layoutFetched.delete(LOCAL); layouts[LOCAL] = {}; saveSideOrder(LOCAL)`);
  await new Promise((r) => setTimeout(r, 500));
  await h.until(`return invoke("term_layout_get", { conn: LOCAL }).then((l) => l?.badge?.[arguments[0]] === "lock")`, 5000, sid);
  await h.js(`refresh(LOCAL)`);
  await h.until(`return layoutOf(LOCAL).badge[arguments[0]] === "lock"`, 5000, sid);
};
