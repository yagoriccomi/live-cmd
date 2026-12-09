// 021: arrastar uma guia para a área do terminal divide a guia ativa em dois painéis.
export default async (h) => {
  const keys = [];
  for (let i = 0; i < 2; i++) {
    const before = await h.js(`return tabs.map(t => t.key)`);
    await h.js(`return newSession(LOCAL)`);
    keys.push(await h.until(`return tabs.find(t => t.conn === LOCAL && !arguments[0].includes(t.key) && conns[LOCAL].sessions.some(s => s.session_id === t.sid))?.key`, 15000, before));
  }
  const [a, b] = keys;
  await h.js(`document.querySelector('#tabs [data-key="' + arguments[0] + '"]').click()`, a);
  await h.until(`return active === arguments[0]`, 5000, a);
  const n = await h.js(`return tabs.length`);
  await h.drag(`#tabs [data-key="${b}"]`, `#screen`, 0, 0);
  await h.until(`return tabs.find((t) => t.key === arguments[0])?.split?.key === arguments[1]`, 5000, a, b);
  h.eq(await h.js(`return tabs.length`), n - 1, "guias após dividir");
  h.eq(await h.js(`return document.getElementById("screen2").hidden`), false, "segundo painel visível");
  const rect = await h.wd("GET", "/window/rect");
  try {
    for (const [width, dx, dy] of [[1200, 60, 0], [640, 0, 60]]) {
      await h.wd("POST", "/window/rect", {width, height:720});
      await h.js(`$("term-area").style.width = arguments[0]`, dy ? "320px" : "800px");
      await h.until(`return !splitLayout().stack && $("sash").getAttribute("aria-orientation") === arguments[0]`, 5000, dy ? "horizontal" : "vertical");
      await h.js(`setPct(50); $("sash").scrollIntoView({block:'center'})`);
      const [x, y] = await h.at("#sash");
      await h.wd("POST", "/actions", {actions:[{type:"pointer", id:"m", parameters:{pointerType:"mouse"}, actions:[
        {type:"pointerMove", x, y}, {type:"pointerDown", button:0}, {type:"pointerMove", x:x+dx, y:y+dy, duration:200}, {type:"pointerUp", button:0}
      ]}]});
      const [endX, endY] = await h.at("#sash");
      h.eq((dy ? endY-y : endX-x) > 10, true, `arraste ${dx},${dy}: (${x},${y}) até (${endX},${endY}); ${await h.js(`return [document.elementFromPoint(arguments[0],arguments[1])?.id, $('term-area').clientHeight, splitLayout().pct]`,x,y)}`);
    }
    await h.js(`$("term-area").style.width = ''`);
    for (const zoom of [1, 1.25]) {
      await h.js(`document.documentElement.style.zoom = arguments[0]`, zoom);
      for (const pane of ["#screen", "#screen2"]) {
        const width = await h.js(`return document.querySelector(arguments[0]).getBoundingClientRect().width`, pane);
        h.eq(width >= 160, true, `${pane} a ${zoom * 100}%: largura ${width}px`);
        await h.click(pane);
        const marker = `p${pane.endsWith("2") ? 2 : 1}z${zoom * 100}`;
        for (const ch of marker) await h.key(ch);
        await h.until(`const pane = document.querySelector(arguments[0]), marker = arguments[1];
          const text = document.createTreeWalker(pane, NodeFilter.SHOW_TEXT), nodes = [];
          while (text.nextNode()) nodes.push(text.currentNode);
          const pos = nodes.map(n => n.data).join('').lastIndexOf(marker);
          if (pos < 0) return false;
          let offset = pos + marker.length - 1;
          for (const node of nodes) {
            if (offset >= node.length) { offset -= node.length; continue; }
            const range = document.createRange(); range.setStart(node, offset); range.setEnd(node, offset+1);
            const c = range.getBoundingClientRect(), p = pane.getBoundingClientRect(), s = $('sash').getBoundingClientRect();
            return c.width > 0 && c.height > 0 && c.left >= p.left && c.right <= p.right && c.top >= p.top && c.bottom <= p.bottom &&
              (c.right <= s.left || c.left >= s.right || c.bottom <= s.top || c.top >= s.bottom);
          }`, 5000, pane, marker);
      }
    }
    await h.click("#screen2");
    const pct = await h.js(`return splitLayout().pct`);
    await h.click('#head1 [data-act="swap"]');
    h.eq(await h.js(`return activeTab().key`), b, "B no primeiro painel");
    h.eq(await h.js(`return activeTab().split.key`), a, "A no segundo painel");
    h.eq(await h.js(`return splitLayout().pct`), 100 - pct, "proporção acompanha os painéis");
    const marker = "focob021";
    for (const ch of marker) await h.key(ch);
    await h.until(`return $("screen").textContent.includes(arguments[0]) || $("screen2").textContent.includes(arguments[0])`, 5000, marker);
    h.eq(await h.js(`return $("screen").textContent.includes(arguments[0])`, marker), true, "digitação continua em B");
    h.eq(await h.js(`return $("screen2").textContent.includes(arguments[0])`, marker), false, "A não recebe digitação");
  } finally {
    await h.js(`document.documentElement.style.zoom = ''`);
    await h.wd("POST", "/window/rect", rect);
  }
};
