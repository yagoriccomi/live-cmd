// 033: Ctrl+Shift+E abre/fecha a árvore, estado lembrado por aba, clique em arquivo escreve @caminho sem Enter (terminal local).
export default async (h) => {
  const key = (o) => h.js(`document.dispatchEvent(new KeyboardEvent("keydown", Object.assign({ bubbles: true, cancelable: true, ctrlKey: true, shiftKey: true }, arguments[0])))`, o);
  const n0 = await h.js(`return tabs.length`);
  await h.js(`newSession(LOCAL)`);
  await h.until(`return tabs.length > ${n0} && activeTab()?.sid`, 15000);
  const a = await h.js(`return activeTab().key`);
  // Pasta conhecida e estável: o OSC 7 pode não ter chegado ainda.
  await h.js(`dropCwds[activeTab().key] = "C:\\\\Windows"; syncTree()`);
  await key({ key: "E" });
  h.eq(await h.js(`return $("tree").hidden`), false, "abre com Ctrl+Shift+E");
  await h.until(`return $("tree").querySelector(".tree-item:not(.dir)")`, 10000);
  // Espia term_input (mesmo truque do 081).
  await h.js(`const w = window.chrome.webview, p = w.postMessage; window.__inp = [];
    w.postMessage = function (m) { const o = typeof m === "string" ? JSON.parse(m) : m; if (o?.cmd === "term_input") __inp.push(o.payload.data); return p.apply(this, arguments); };
    window.__restore = () => { w.postMessage = p; }`);
  try {
    const name = await h.js(`const li = $("tree").querySelector(".tree-item:not(.dir)"); li.click(); return li.textContent`);
    const d = await h.until(`return __inp.find((s) => s.startsWith("@"))`, 5000);
    h.eq(d, "@" + (/\s/.test(name) ? `"${name}"` : name), "clique escreve @caminho relativo");
    h.eq(d.includes("\r"), false, "sem Enter");
  } finally { await h.js(`__restore()`); }
  // Estado por aba: nova aba começa fechada; voltar à primeira reabre.
  await h.js(`newSession(LOCAL)`);
  await h.until(`return activeTab()?.key !== ${JSON.stringify(a)} && activeTab()?.sid`, 15000);
  h.eq(await h.js(`return $("tree").hidden`), true, "outra aba sem árvore");
  await h.js(`activate(arguments[0])`, a);
  h.eq(await h.js(`return $("tree").hidden`), false, "aba original lembra a árvore");
  h.eq(await h.js(`return !!layoutOf(LOCAL).tree?.[activeTab().sid]`), true, "estado no layout persistido");
  await key({ key: "E" });
  h.eq(await h.js(`return $("tree").hidden`), true, "fecha com Ctrl+Shift+E");
};
