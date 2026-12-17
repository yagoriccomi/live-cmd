// 064 (checklist): linha mais larga que o terminal copia como uma só (seleção por mouse real, área de transferência real),
// igual depois de reanexar (Ctrl+Shift+R, caminho do 081); separador ==== rolado não junta linhas.
import { execFileSync } from "node:child_process";
const clip = () => execFileSync("powershell", ["-NoProfile", "-Command", "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-Clipboard -Raw"], { encoding: "utf8" }).replace(/\r/g, "");

// Arrasta do início da linha visual `a` até o fim da `b` (índices em rowsEl), Ctrl+C e lê o clipboard.
async function copyRows(h, pick) {
  await h.js(`invoke("clip_copy", { text: "vazio" }); document.getElementById("banner-t").textContent = ""`);
  const [x0, y0, x1, y1] = await h.js(`const rs = rowsEl(), [a, b] = (${pick})(rs.map((r) => r.textContent)), s = document.getElementById("screen").getBoundingClientRect();
    const ra = rs[a].getBoundingClientRect(), rb = rs[b].getBoundingClientRect();
    return [Math.round(s.left + 1), Math.round(ra.top + ra.height / 2), Math.round(Math.min(s.right, innerWidth) - 6), Math.round(rb.top + rb.height / 2)]`);
  const mv = (x, y, duration = 80) => ({ type: "pointerMove", origin: "viewport", x, y, duration });
  await h.wd("POST", "/actions", { actions: [{ type: "pointer", id: "m", parameters: { pointerType: "mouse" }, actions: [
    mv(x0, y0, 0), { type: "pointerDown", button: 0 }, { type: "pause", duration: 150 }, mv(x0 + 10, y0), mv(x1, y1, 200), { type: "pause", duration: 200 }, { type: "pointerUp", button: 0 }] }] });
  await h.wd("DELETE", "/actions");
  // Seleção dentro da tela: o usuário copia com Ctrl+C (teclas reais).
  await h.wd("POST", "/actions", { actions: [{ type: "key", id: "k", actions: [
    { type: "keyDown", value: "" }, { type: "keyDown", value: "c" }, { type: "keyUp", value: "c" }, { type: "keyUp", value: "" }] }] });
  await h.wd("DELETE", "/actions");
  await new Promise((r) => setTimeout(r, 500));
  return clip();
}

const LONG = "A".repeat(90) + "B".repeat(90) + "C".repeat(90) + "FIM";
// Linhas visuais que contêm pedaços da linha longa: da primeira com "AAAA" até a que tem "FIM".
const pickLong = `(t) => { const b = t.findLastIndex((x) => x.includes("FIM") && !x.includes("'")); let a = b; while (a > 0 && /^[ABC]+/.test(t[a].trim()) && !/PS /.test(t[a])) a--; if (!/^A/.test(t[a].trim())) a++; return [a, b]; }`;

export default async (h) => {
  const n0 = await h.js(`return tabs.length`);
  await h.js(`newSession(LOCAL)`);
  await h.until(`return tabs.length > ${n0} && activeTab()?.sid && rowsEl().some((r) => />/.test(r.textContent))`, 15000);
  const cols = await h.js(`return screens[activeTab()?.key]?.rows?.[0]?.length ?? null`);
  await h.js(`invoke("term_input", { conn: LOCAL, sessionId: activeTab().sid, data: "cls; '${LONG}'\\r" })`);
  await h.until(`return rowsEl().some((r) => r.textContent.includes("FIM") && !r.textContent.includes("'"))`, 15000);
  const visual = await h.js(`const t = rowsEl().map((r) => r.textContent); return t.filter((x) => /^[ABC]{20,}/.test(x.trim())).length`);
  if (visual < 2) throw new Error(`linha não quebrou visualmente (${visual} linhas visuais; terminal estreito o bastante?)`);
  const c1 = (await copyRows(h, pickLong)).trim();
  const dif = [...c1].findIndex((ch, i) => ch !== LONG[i]);
  if (c1 !== LONG) throw new Error(`cópia difere na posição ${dif}: ${JSON.stringify(c1.slice(dif - 3, dif + 5))} códigos ${[...c1.slice(dif - 1, dif + 3)].map((c) => c.charCodeAt(0))}; tam ${c1.length}/${LONG.length}`);
  h.eq(c1, LONG, `linha longa copiada como uma (${visual} linhas visuais)`);

  // Reanexa (desconecta/reconecta a sessão) e copia de novo.
  await h.js(`document.getElementById("screen").focus()`);
  await h.wd("POST", "/actions", { actions: [{ type: "key", id: "k", actions: [
    { type: "keyDown", value: "\uE009" }, { type: "keyDown", value: "\uE008" }, { type: "keyDown", value: "R" },
    { type: "keyUp", value: "R" }, { type: "keyUp", value: "\uE008" }, { type: "keyUp", value: "\uE009" }] }] });
  await h.wd("DELETE", "/actions");
  await new Promise((r) => setTimeout(r, 2000));
  await h.until(`return rowsEl().some((r) => r.textContent.includes("FIM") && !r.textContent.includes("'"))`, 15000);
  h.eq((await copyRows(h, pickLong)).trim(), LONG, "linha longa igual depois de reanexar");

  // Separadores ==== do tamanho exato da largura, rolados para o histórico: cada um continua uma linha.
  const w = await h.js(`return (screens[activeTab()?.key]?.cols || conns[LOCAL].sessions.find((s) => s.session_id === activeTab().sid)?.cols)`);
  await h.js(`invoke("term_input", { conn: LOCAL, sessionId: activeTab().sid, data: "cls; 1..3 | % { '=' * $Host.UI.RawUI.WindowSize.Width }; 1..80 | % { 'x' + $_ }\\r" })`);
  await h.until(`return rowsEl().some((r) => r.textContent.trim() === "x80")`, 15000);
  await h.js(`invoke("term_scroll", { conn: LOCAL, sessionId: activeTab().sid, lines: 200 })`);
  await h.until(`return rowsEl().filter((r) => /^=+$/.test(r.textContent.trim())).length === 3`, 5000);
  const c3 = await copyRows(h, `(t) => { const i = t.map((x, k) => /^=+$/.test(x.trim()) ? k : -1).filter((k) => k >= 0); return [i[0], i[2]]; }`);
  const lines = c3.replace(/\n+$/, "").split("\n");
  h.eq(lines.length, 3, `3 separadores copiados como 3 linhas (cols ${w ?? cols}; obtido ${JSON.stringify(lines.map((l) => l.length))})`);
  await h.js(`invoke("term_scroll", { conn: LOCAL, sessionId: activeTab().sid, lines: -9999 })`);
};
