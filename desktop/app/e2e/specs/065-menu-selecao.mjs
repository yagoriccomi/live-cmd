// #65/#66 (023): Shift+clique direito abre o menu sem mexer na seleção; com seleção, o menu exporta só o trecho.
export default async (h) => {
  await h.js(`if (!activeTab()) newSession(LOCAL)`);
  await h.until(`return rowsEl().some((r) => r.textContent.trim())`, 15000);
  // Redesenho das linhas entre selectAll() e a leitura derruba a seleção: tenta até ela ficar.
  const before = await h.until(`pane().focus(); selectAll(); const s = getSelection().toString(); return s.trim() && s`, 5000)
    .catch(() => { throw new Error("sem seleção para testar"); });
  const r = await h.js(`const s = pane(), b = s.getBoundingClientRect(), o = { bubbles: true, cancelable: true, shiftKey: true, button: 2, clientX: b.left + 30, clientY: b.top + 30 };
    const d = s.dispatchEvent(new MouseEvent("mousedown", o)); s.dispatchEvent(new MouseEvent("contextmenu", o));
    return { blocked: !d, menu: !$("menu").hidden, exp: [...$("menu").querySelectorAll("button")].some((x) => /Exportar seleção/.test(x.textContent + (x.title || "") + (x.getAttribute("aria-label") || ""))) }`);
  h.eq([r.blocked, r.menu, r.exp], [true, true, true], "menu com seleção");
  h.eq(await h.js(`const item = [...$("menu").querySelectorAll("button")].find(b => b.querySelector(".m-t")?.textContent === "Renomear"); return item?.querySelector(".m-k")?.textContent ?? ""`), "F2 (guia ou card em foco)", "atalho de Guia > Renomear");
  h.eq(await h.js(`return getSelection().toString()`), before, "seleção depois do menu");
  await h.js(`closeMenu(false); getSelection().removeAllRanges()`);
};
