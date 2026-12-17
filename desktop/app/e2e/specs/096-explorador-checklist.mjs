// 031 (checklist): botão "Arquivos…" da barra abre na raiz Git da sessão; pasta sem Git usa a pasta atual;
// Tab percorre campos e listas sem prender; janela em 560x360 sem nada cortado.
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "../../../..");
const NOGIT = process.env.SystemRoot || "C:\\Windows";
const norm = (p) => (p || "").replace(/\\/g, "/").replace(/\/+$/, "").toLowerCase();

// Sessão criada já na pasta (como "nova sessão aqui"): a pasta é conhecida na criação, sem depender de OSC 7 no perfil.
async function sessionAt(h, cwd) {
  const sid = await h.js(`return new Promise((d) => invoke("term_create", { conn: LOCAL, profileId: conns[LOCAL].profiles[0].profile_id, label: "e2e-096", cols: 100, rows: 30, cwd: arguments[0], agent: null, args: null }).then(d, (e) => d("ERR " + e)))`, cwd);
  if (!/^[0-9a-f-]{36}$/.test(sid)) throw new Error("term_create: " + sid);
  await h.until(`refresh(LOCAL); return conns[LOCAL].sessions.find((x) => x.session_id === arguments[0])?.cwd`, 15000, sid);
  await h.js(`openSession(LOCAL, conns[LOCAL].sessions.find((x) => x.session_id === arguments[0]))`, sid);
  await h.until(`return activeTab()?.sid === arguments[0]`, 10000, sid);
  return sid;
}

// Clica no botão da barra e entra na janela do explorador; devolve o handle da janela principal.
async function openByButton(h) {
  const main = await h.wd("GET", "/window");
  for (const x of await h.wd("GET", "/window/handles")) if (x !== main) { await h.wd("POST", "/window", { handle: x }); await h.wd("DELETE", "/window").catch(() => {}); }
  await h.wd("POST", "/window", { handle: main });
  await killFiles(h);
  const before = await h.wd("GET", "/window/handles");
  await h.js(`document.getElementById("banner-t").textContent = ""; document.getElementById("tb-files").click()`);
  let files;
  for (let i = 0; i < 40 && !files; i++) {
    files = (await h.wd("GET", "/window/handles")).find((x) => !before.includes(x));
    if (!files) await new Promise((r) => setTimeout(r, 250));
  }
  if (!files) {
    const direct = await h.js(`return new Promise((d) => { const p = openFiles(target()); if (!p) return d("openFiles devolveu " + p); p.then(() => d("ok"), (e) => d("erro " + e)); setTimeout(() => d("pendente após 8s"), 8000); })`);
    const hs = await h.wd("GET", "/window/handles");
    const labels = await h.js(`return new Promise((d) => window.__TAURI__.webviewWindow.getAllWebviewWindows().then(async (ws) => d(await Promise.all(ws.map(async (w) => w.label + (await w.isVisible() ? "" : "(oculta)")))), (e) => d("erro " + e)))`);
    throw new Error(`clique sem janela; chamada direta: ${direct}; janelas agora ${hs.length} (Tauri: ${labels}); ` +
    `botão Arquivos… não abriu a janela (janelas ${before.length}; banner "${await h.js('return document.getElementById("banner-t").textContent')}"; aba ${await h.js('return JSON.stringify({ sid: target()?.sid, conn: target()?.conn })')})`);
  }
  await h.wd("POST", "/window", { handle: files });
  await h.until(`return document.readyState === "complete" && document.querySelector("#R input")?.value`, 10000);
  return main;
}
// Fecha o explorador pelo Tauri a partir da janela principal: DELETE /window do WebDriver deixa o rótulo files-… vivo
// e o próximo clique só "foca" a janela fantasma (o clique não abre nada).
async function killFiles(h) {
  const all = `window.__TAURI__.webviewWindow.getAllWebviewWindows()`;
  const err = await h.js(`return new Promise((d) => ${all}.then((ws) => Promise.all(ws.filter((w) => w.label.startsWith("files-")).map((w) => w.close()))).then(() => d("ok"), (e) => d(String(e))))`);
  for (let i = 0; i < 20; i++) {
    const n = await h.js(`return new Promise((d) => ${all}.then((ws) => d(ws.filter((w) => w.label.startsWith("files-")).length), () => d(-1)))`);
    if (n === 0) return;
    await new Promise((r) => setTimeout(r, 250));
  }
  throw new Error("explorador anterior continua vivo no Tauri; close: " + err);
}
const closeFiles = async (h, main) => { await h.wd("POST", "/window", { handle: main }); await killFiles(h); };

export default async (h) => {
  const sids = [];
  try {
    // Pasta sem Git: inicial = pasta atual da sessão.
    sids.push(await sessionAt(h, NOGIT));
    h.eq(await h.js(`refresh(LOCAL); return conns[LOCAL].sessions.find((x) => x.session_id === arguments[0])?.git ?? null`, sids[0]), null, "sessão sem Git");
    console.log("     abre 1 (sem Git)"); let main = await openByButton(h);
    h.eq(norm(await h.js(`return XFER.start`)), norm(NOGIT), "sem Git: inicial = pasta atual");
    await closeFiles(h, main);

    // Pasta com Git (subpasta do repo): inicial = raiz Git.
    sids.push(await sessionAt(h, resolve(ROOT, "desktop", "app")));
    await h.until(`refresh(LOCAL); return conns[LOCAL].sessions.find((x) => x.session_id === arguments[0])?.git?.root`, 15000, sids[1]);
    console.log("     abre 2 (com Git)"); main = await openByButton(h);
    try {
      h.eq(norm(await h.js(`return XFER.start`)), norm(ROOT), "com Git: inicial = raiz Git");
      const shown = await h.js(`return document.querySelector("#R input").value`);
      console.log(`     coluna da sessão mostra: ${shown} (a última pasta salva vence o start)`);

      // Tab real: percorre vários alvos e não prende.
      const seen = [], nL = await h.js(`return document.querySelectorAll("#L li").length`);
      for (let i = 0; i < 400 && !seen.at(-1)?.startsWith("R"); i++) {
        await h.wd("POST", "/actions", { actions: [{ type: "key", id: "k", actions: [{ type: "keyDown", value: "" }, { type: "keyUp", value: "" }] }] });
        await h.wd("DELETE", "/actions");
        seen.push(await h.js(`const a = document.activeElement; return a ? (a.closest("#L") ? "L" : a.closest("#R") ? "R" : "-") + ":" + a.tagName + ":" + (a.getAttribute("aria-label") || a.title || a.textContent || "").trim().slice(0, 18) : null`));
      }
      const distinct = new Set(seen);
      console.log(`     Tab: ${seen.length} Tabs para chegar à coluna direita (${nL} itens na esquerda, cada um é parada de Tab); ${distinct.size} alvos distintos`);
      if (seen.slice(-6).every((x) => x === seen.at(-1))) throw new Error(`foco preso no Tab: ${seen.slice(-8).join(" → ")}`);
      h.eq(seen.at(-1)?.startsWith("R"), true, "Tab chega à coluna direita");
      // 560x360 (mínimo da janela): sem rolagem horizontal e controles dentro da janela.
      await h.wd("POST", "/window/rect", { width: 560, height: 360 });
      await new Promise((r) => setTimeout(r, 800));
      const cut = await h.js(`const W = innerWidth, H = innerHeight, bad = [];
        for (const e of document.querySelectorAll("button, input, select, h1, h2, label")) {
          const r = e.getBoundingClientRect(); if (!r.width || !r.height || e.closest("li")) continue;
          if (r.left < -1 || r.right > W + 1 || r.top < -1 || r.bottom > H + 1) bad.push((e.id || e.getAttribute("aria-label") || e.tagName) + " " + [r.left, r.top, r.right, r.bottom].map(Math.round));
        }
        return { W, H, sx: document.documentElement.scrollWidth > W + 1, bad: bad.slice(0, 8) }`);
      console.log(`     560x360: viewport ${cut.W}x${cut.H}`);
      h.eq({ sx: cut.sx, bad: cut.bad }, { sx: false, bad: [] }, "nada cortado em 560x360");
    } finally { await closeFiles(h, main); }
  } finally {
    for (const sid of sids) await h.js(`invoke("term_close", { conn: LOCAL, sessionId: arguments[0] }).catch(() => {})`, sid);
  }
};
