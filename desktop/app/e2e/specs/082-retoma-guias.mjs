export default async (h) => {
  await h.until(`return !restoring && conns[LOCAL].profiles.length`);
  for (let i = 0; i < 3; i++) {
    const n = await h.js(`return tabs.length`);
    await h.js(`newSession(LOCAL)`);
    await h.until(`return tabs.length > ${n}`);
  }
  const want = await h.js(`
    const [a, b, c] = tabs.slice(-3);
    tabs.splice(tabs.indexOf(b), 1);
    Object.assign(a, { split: b, layout: { stack: true, pct: 61 }, max: 1 });
    activate(a.key, false);
    setFocusPane(1, false);
    pendingTabs.push({ index: tabs.indexOf(a), tab: { key: "e2e-offline/remote", label: "Remoto" } });
    saveTabs();
    window.__antesDaRetomada = true;
    return { a: a.key, b: b.key, c: c.key, remote: "e2e-offline/remote" };
  `);
  await h.js(`location.reload()`);
  await h.until(`return typeof restoring !== "undefined" && !window.__antesDaRetomada && !restoring`, 15000);
  h.eq(await h.js(`return active`), want.a, "guia ativa após recarregar");
  const got = await h.js(`
    const t = activeTab(), saved = JSON.parse(localStorage.getItem("tabs-state"));
    return { keys: saved.tabs.slice(-3).map(t => t.key), split: t.split?.key,
      layout: t.layout, max: t.max, focus: focusPane, stacked: $("term-area").classList.contains("stack") };
  `);
  h.eq(got, { focus: 1, keys: [want.remote, want.a, want.c],
    layout: { pct: 61, stack: true }, max: 1, split: want.b, stacked: true }, "retomada de guias, divisão e host indisponível");

  const late = await h.js(`
    const [a] = tabs.slice(-2);
    const b = a.split;
    const index = JSON.parse(localStorage.getItem("tabs-state")).tabs.findIndex(t => t.key === a.key);
    delete a.split;
    delete a.layout;
    delete a.max;
    tabs.push(b);
    activate(b.key, false);
    pendingTabs.push({ index, tab: { key: a.key, split: { key: b.key }, layout: { stack: true, pct: 61 }, max: 1 } });
    return resumeTabs().then(() => ({ keys: tabs.slice(-2).map(t => t.key), split: a.split?.key, active, focus: focusPane }));
  `);
  h.eq(late, { active: want.a, focus: 1, keys: [want.a, want.c], split: want.b }, "retoma divisão sem duplicar painéis já abertos");
};
