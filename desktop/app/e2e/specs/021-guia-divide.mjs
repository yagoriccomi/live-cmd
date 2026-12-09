// 021: arrastar uma guia para a área do terminal divide a guia ativa em dois painéis.
export default async (h) => {
  while ((await h.js(`return tabs.length`)) < 2) { await h.js(`newSession(LOCAL)`); await h.until(`return true`); }
  await h.until(`return tabs.length >= 2 && document.querySelectorAll("#tabs [role=tab]").length >= 2`, 15000);
  const [a, b] = await h.js(`return [tabs[0].key, tabs[1].key]`);
  await h.js(`document.querySelector('#tabs [data-key="' + arguments[0] + '"]').click()`, a);
  await h.until(`return active === arguments[0]`, 5000, a);
  const n = await h.js(`return tabs.length`);
  await h.drag(`#tabs [data-key="${b}"]`, `#screen`, 0, 0);
  await h.until(`return tabs.find((t) => t.key === arguments[0])?.split?.key === arguments[1]`, 5000, a, b);
  h.eq(await h.js(`return tabs.length`), n - 1, "guias após dividir");
  h.eq(await h.js(`return document.getElementById("screen2").hidden`), false, "segundo painel visível");
  const rect = await h.wd("GET", "/window/rect");
  try {
    await h.wd("POST", "/window/rect", {width:640,height:720});
    for (const zoom of [1, 1.25]) {
      await h.js(`document.documentElement.style.zoom = arguments[0]`, zoom);
      for (const pane of ["#screen", "#screen2"]) {
        const width = await h.js(`return document.querySelector(arguments[0]).getBoundingClientRect().width`, pane);
        h.eq(width >= 160, true, `${pane} a ${zoom * 100}%: largura ${width}px`);
        await h.click(pane);
        await h.key("x");
      }
    }
  } finally {
    await h.js(`document.documentElement.style.zoom = ''`);
    await h.wd("POST", "/window/rect", rect);
  }
};
