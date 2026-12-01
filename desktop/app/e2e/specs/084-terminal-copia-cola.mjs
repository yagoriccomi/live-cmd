export default async (h) => {
  h.eq(await h.js(`
    const screen = pane(), key = "e2e-inverso";
    const previous = document.activeElement;
    screens[key] = { rows: [[["Linha destacada", null, null, 8], ["X", null, null, 16]]] };
    try {
      screen.focus();
      draw(key, screen);
      return [...rowsEl(screen)[0].children].map(span => {
        const style = getComputedStyle(span);
        return style.color === "rgb(12, 12, 12)" && style.color !== style.backgroundColor;
      });
    } finally { delete screens[key]; draw(target()?.key, screen); previous?.focus(); }
  `), [true, true], "linha invertida e cursor focado têm texto opaco diferente do fundo");
  h.eq(await h.js(`
    const screen = pane(), key = "e2e-copia";
    screens[key] = { rows: ["texto ", "contínuo", "A | B", "C | D"].map(text => [[text, null, null, 0]]),
      wrapped: [true, false, false, false] };
    const selection = getSelection();
    try {
      draw(key, screen);
      const rows = rowsEl(screen);
      selection.setBaseAndExtent(rows[3].firstChild.firstChild, 4, rows[0].firstChild.firstChild, 2);
      return selectionText();
    } finally {
      selection.removeAllRanges();
      delete screens[key];
      draw(target()?.key, screen);
    }
  `), "xto contínuo\nA | B\nC | ", "cópia parcial une quebra visual e preserva linhas da tabela");

  h.eq(await h.js(`
    const screen = pane(), original = paste, originalSend = send;
    const calls = [];
    try {
      paste = () => calls.push("clipboard");
      send = (text) => calls.push(text);
      const event = new Event("paste", { cancelable: true });
      screen.dispatchEvent(event);
      screen.dispatchEvent(new InputEvent("beforeinput", { cancelable: true, inputType: "insertFromPaste", data: "x".repeat(2000) + "\\nsegunda linha" }));
      return [event.defaultPrevented, calls];
    } finally {
      paste = original;
      send = originalSend;
    }
  `), [true, ["clipboard"]], "colagem do WebView passa uma vez pelo clipboard e não pelo teclado");
};
