// 031/035: explorador em terminal local. Abre a janela, lista as duas colunas, cria pasta, copia local→local
// arrastando entre colunas e confere o histórico relido do disco (xfer_history).
export default async (h) => {
  const { join } = await import("node:path");
  // Pasta gravável conhecida; a inicial do explorador pode ser a raiz.
  const dir = join((await import("node:os")).tmpdir(), `live-cmd-e2e-087-${Date.now()}`);
  const dst = join(dir, "destino");
  await h.js(`return window.__TAURI__.core.invoke("xfer_mkdir", { tab: { conn: "local" }, path: arguments[0] })`, dir); // pasta de teste
  const main = await h.wd("GET", "/window");
  await h.js(`window.__TAURI__.core.invoke("xfer_window", { tab: { conn: "local" }, start: arguments[0] })`, dir);
  let files;
  for (let i = 0; i < 40 && !files; i++) {
    files = (await h.wd("GET", "/window/handles")).find((x) => x !== main);
    if (!files) await new Promise((r) => setTimeout(r, 250));
  }
  if (!files) throw new Error("janela do explorador não abriu");
  await h.wd("POST", "/window", { handle: files });
  try {
    await h.until(`return document.readyState === "complete" && document.querySelector("#R input")?.value === arguments[0]`, 10000, dir);
    h.eq(await h.js(`return document.querySelector("#L ul").children.length > 0`), true, "coluna esquerda lista este PC");
    // Cria a pasta destino pela UI (prompt substituído).
    await h.js(`window.prompt = () => "destino"; document.querySelector('#R [data-a="mk"]').click()`);
    await h.until(`return [...document.querySelectorAll("#R li .n")].some((n) => n.textContent.endsWith("destino"))`, 5000);
    // Arquivo de origem escrito pelo robô (mesmo PC).
    (await import("node:fs")).writeFileSync(join(dir, "win.ini"), "087");
    // Esquerda em `dir`, direita em `destino`; arrasta win.ini da esquerda para a direita (DataTransfer sintético).
    await h.js(`document.querySelector("#L input").value = arguments[0]; document.querySelector("#L input").dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }))`, dir);
    await h.js(`document.querySelector("#R input").value = arguments[0]; document.querySelector("#R input").dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }))`, dst);
    await h.until(`return [...document.querySelectorAll("#L li .n")].some((n) => n.textContent === "win.ini") && document.querySelector("#R input").value === arguments[0]`, 5000, dst);
    await h.js(`const dt = new DataTransfer(), li = [...document.querySelectorAll("#L li")].find((l) => l.querySelector(".n").textContent === "win.ini");
      li.dispatchEvent(new DragEvent("dragstart", { dataTransfer: dt, bubbles: true }));
      document.querySelector("#R ul").dispatchEvent(new DragEvent("drop", { dataTransfer: dt, bubbles: true, cancelable: true }))`);
    await h.until(`return document.querySelector("#out .row .s")?.textContent === "concluída"`, 10000);
    await h.until(`return [...document.querySelectorAll("#R li .n")].some((n) => n.textContent === "win.ini")`, 5000);
    // Histórico: relido do arquivo jsonl, mais recente primeiro, com o nome final real.
    const hist = await h.js(`return window.__TAURI__.core.invoke("xfer_history", { hostKey: "local" })`);
    h.eq(hist[0].final_path, join(dst, "win.ini"), "histórico guarda o caminho final");
    await h.js(`document.getElementById("th").click()`);
    await h.until(`return document.querySelector("#out button.row .n")?.textContent.includes(arguments[0])`, 5000, join(dst, "win.ini"));
    // Foco: invocar de novo não abre segunda janela.
    await h.js(`window.__TAURI__.core.invoke("xfer_window", { tab: { conn: "local" } })`);
    await new Promise((r) => setTimeout(r, 500));
    h.eq((await h.wd("GET", "/window/handles")).length, 2, "mesma máquina reaproveita a janela");
  } finally {
    await h.wd("DELETE", "/window").catch(() => {});
    await h.wd("POST", "/window", { handle: main });
  }
};
