// 027 (checklist): seleção com rolagem por ponteiro real (WebDriver Actions), mouse parado fora do terminal.
// Para cima, para baixo e no painel dividido; confere a área de transferência real (Get-Clipboard).
import { execFileSync } from "node:child_process";
const clip = () => execFileSync("powershell", ["-NoProfile", "-Command", "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-Clipboard -Raw"], { encoding: "utf8" }).replace(/\r/g, "").trim();

async function gen(h, paneSel, id) {
  const t = await h.js(`const t = ${paneSel}; return { conn: t.conn, sid: t.sid, key: t.key }`);
  await h.js(`invoke("term_input", { conn: arguments[0].conn, sessionId: arguments[0].sid, data: "cls; 1..300 | % { 'L' + $_ }\\r" })`, t);
  await h.until(`return rowsEl(document.getElementById(arguments[0])).some((r) => r.textContent.trim() === "L300")`, 15000, id);
  await new Promise((r) => setTimeout(r, 800));
  return t;
}

async function drag(h, screenId, up) {
  const [x, y0, top, bottom] = await h.js(`const s = document.getElementById(arguments[0]), r = s.getBoundingClientRect(), rs = rowsEl(s);
    const row = arguments[1] ? rs[rs.length - 3] : rs[1], b = row.getBoundingClientRect();
    return [Math.round(r.left + 20), Math.round(b.top + b.height / 2), Math.round(r.top), Math.round(r.bottom)]`, screenId, up);
  const vh = await h.js(`return innerHeight`);
  const yOut = up ? Math.max(1, top - 40) : Math.min(vh - 2, bottom + 40);
  const mv = (x, y, duration = 100) => ({ type: "pointerMove", origin: "viewport", x, y, duration });
  await h.wd("POST", "/actions", { actions: [{ type: "pointer", id: "m", parameters: { pointerType: "mouse" }, actions: [
    mv(x, y0, 0), { type: "pointerDown", button: 0 }, { type: "pause", duration: 150 }, mv(x, y0 + (up ? -10 : 10)),
    mv(x, yOut, 200), { type: "pause", duration: 2500 }, { type: "pointerUp", button: 0 }] }] });
  await h.wd("DELETE", "/actions");
  return yOut;
}

async function check(h, t, screenId, up, what) {
  await h.js(`document.getElementById("banner-t").textContent = ""`);
  await h.js(`invoke("clip_copy", { text: "vazio" })`);
  if (!up) { // começa do topo do histórico para arrastar para baixo
    // a rolagem ao topo às vezes volta a 0 logo após o check anterior (1 em ~6, causa não isolada): confirma que ficou
    for (let i = 0; ; i++) {
      await h.js(`document.getElementById(arguments[0]).focus(); invoke("term_scroll", { conn: arguments[1].conn, sessionId: arguments[1].sid, lines: 400 })`, screenId, t);
      await h.until(`return (screens[arguments[0]]?.off || 0) > 100`, 5000, t.key);
      await new Promise((r) => setTimeout(r, 400));
      if ((await h.js(`return screens[arguments[0]]?.off || 0`, t.key)) > 100) break;
      if (i === 4) throw new Error(`${what}: rolagem ao topo não se manteve`);
    }
  }
  const off0 = await h.js(`return screens[arguments[0]]?.off || 0`, t.key);
  await drag(h, screenId, up);
  await h.until(`return /copiada/.test(document.getElementById("banner-t").textContent)`, 5000);
  const off1 = await h.js(`return screens[arguments[0]]?.off || 0`, t.key);
  if (up ? off1 <= off0 : off1 >= off0) throw new Error(`${what}: não rolou (off ${off0} -> ${off1})`);
  const lines = clip().split("\n").map((l) => l.trim()).filter((l) => l && !/^PS .*>$/.test(l)); // prompt ao fim é legítimo
  const nums = lines.map((l) => +(/^L(\d+)$/.exec(l)?.[1] ?? NaN));
  if (lines.length < 10 || nums.some(isNaN)) throw new Error(`${what}: clipboard inesperado: ${JSON.stringify(lines.slice(0, 3))}…${JSON.stringify(lines.slice(-3))} (${lines.length})`);
  const full = await h.js(`return new Promise((d) => invoke("term_lines", { conn: arguments[0].conn, sessionId: arguments[0].sid, hi: 400, lo: 0 }).then((x) => d(/^L260\s*$/m.test(x))))`, t);
  for (let i = 1; i < nums.length; i++) if (nums[i] !== nums[i - 1] + 1) throw new Error(`L260 no buffer do host: ${full}; ` + `${what}: buraco/salto entre ${nums[i - 1]} e ${nums[i]}; vizinhas: ${JSON.stringify(lines.slice(Math.max(0, i - 2), i + 2))}; total ${lines.length}, L${nums[0]}..L${nums.at(-1)}`);
  await h.js(`invoke("term_scroll", { conn: arguments[0].conn, sessionId: arguments[0].sid, lines: -9999 })`, t);
  return `${what}: ${lines.length} linhas L${nums[0]}..L${nums.at(-1)}`;
}

export default async (h) => {
  const n0 = await h.js(`return tabs.length`);
  await h.js(`newSession(LOCAL)`);
  await h.until(`return tabs.length > ${n0} && activeTab()?.sid && rowsEl().some((r) => />/.test(r.textContent))`, 15000);
  const t = await gen(h, "activeTab()", "screen");
  const out = [await check(h, t, "screen", true, "cima"), await check(h, t, "screen", false, "baixo")];
  await h.js(`splitNew()`);
  await h.until(`return activeTab()?.split?.sid && rowsEl(document.getElementById("screen2")).some((r) => />/.test(r.textContent))`, 15000);
  const t2 = await gen(h, "activeTab().split", "screen2");
  out.push(await check(h, t2, "screen2", true, "dividido cima"), await check(h, t2, "screen2", false, "dividido baixo"));
  console.log("     " + out.join(" | "));
};
