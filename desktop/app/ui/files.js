// Explorador em duas colunas (031) com fila e histórico (035). A aba chega em `window.XFER` (xhist::xfer_window).
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const X = window.XFER || { tab: { conn: "local" }, key: "local", start: null };
const PC = { conn: "local" };
const $ = (id) => document.getElementById(id);
const size = (n) => n < 1024 ? `${n} B` : n < 1048576 ? `${(n / 1024).toFixed(1)} KB` : n < 1073741824 ? `${(n / 1048576).toFixed(1)} MB` : `${(n / 1073741824).toFixed(2)} GB`;
const MSG = { NOT_FOUND: "Pasta não encontrada.", PERMISSION_DENIED: "Sem permissão.", UNSUPPORTED: "Esta máquina não aceita isso.", CANCELED: "Cancelada.", IO_ERROR: "Falha de leitura ou escrita.", SHA_MISMATCH: "o arquivo mudou durante o envio; enviando de novo", HASH_MISMATCH: "o arquivo mudou durante o envio; enviando de novo" };
const msg = (e) => MSG[e] || String(e);
$("who").textContent = X.key === "local" ? "Este PC · as duas colunas são deste PC" : X.key;

const NO_SFTP = `<div class="help"><strong>Este servidor SSH não tem SFTP.</strong><br>
Linux: no <code>/etc/ssh/sshd_config</code>, habilite <code>Subsystem sftp /usr/lib/openssh/sftp-server</code> (ou <code>internal-sftp</code>) e reinicie o <code>sshd</code>.<br>
Windows (OpenSSH): em <code>C:\\ProgramData\\ssh\\sshd_config</code>, habilite <code>Subsystem sftp sftp-server.exe</code> e reinicie o serviço <code>sshd</code> (<code>Restart-Service sshd</code>).</div>`;

/** Uma coluna: `tab` lista e recebe; `mem` é a chave da última pasta em xfer-dirs.json. */
function column(el, tab, mem, side) {
  el.insertAdjacentHTML("beforeend", `<div class="bar"><button data-a="up" title="Pasta acima" aria-label="Pasta acima">↑</button>
    <input aria-label="Caminho" spellcheck="false"><select aria-label="Unidades" hidden></select>
    <button data-a="mk">Nova pasta</button><button data-a="rf" title="Atualizar" aria-label="Atualizar">⟳</button></div>
    <ul class="list" role="listbox" aria-label="Arquivos"></ul><p class="err" role="alert"></p>`);
  const inp = el.querySelector("input"), ul = el.querySelector("ul"), err = el.querySelector(".err"), drives = el.querySelector("select");
  const c = { tab, path: null, side };
  const win = () => /^[A-Za-z]:/.test(c.path || "");
  const sep = () => win() ? "\\" : "/";
  c.join = (n) => c.path.replace(/[\\/]+$/, "") + sep() + n;
  c.load = async (p) => {
    err.textContent = "";
    try {
      const r = await invoke("xfer_list", { tab, path: p ?? null });
      c.path = r.path; inp.value = r.path;
      invoke("xfer_set_dir", { hostKey: mem, path: r.path }).catch(() => {});
      ul.replaceChildren(...r.entries.sort((a, b) => (b.dir - a.dir) || a.name.localeCompare(b.name)).map((e) => {
        const li = document.createElement("li");
        li.tabIndex = 0; li.draggable = true; li.setAttribute("role", "option");
        li.innerHTML = `<span class="n"></span><span class="s">${e.dir ? "pasta" : size(e.size)}</span>`;
        li.querySelector(".n").textContent = (e.dir ? "📁 " : "") + e.name;
        const open = () => e.dir && c.load(c.join(e.name));
        li.ondblclick = open; li.onkeydown = (k) => { if (k.key === "Enter") open(); };
        li.ondragstart = (d) => { d.dataTransfer.setData("text/x-xfer", JSON.stringify({ side, path: c.join(e.name) })); };
        return li;
      }));
    } catch (e) {
      if (e === "NO_SFTP") { el.querySelector(".bar").hidden = true; ul.outerHTML = NO_SFTP; return; }
      err.textContent = msg(e);
    }
  };
  c.up = () => {
    const p = c.path.replace(/[\\/]+$/, ""), i = Math.max(p.lastIndexOf("\\"), p.lastIndexOf("/"));
    if (i < 0) return;
    c.load(i < 3 && win() ? p.slice(0, 2) + "\\" : p.slice(0, i) || "/");
  };
  el.querySelector('[data-a="up"]').onclick = c.up;
  el.querySelector('[data-a="rf"]').onclick = () => c.load(c.path);
  el.querySelector('[data-a="mk"]').onclick = async () => {
    const n = prompt("Nome da nova pasta:");
    if (!n) return;
    try { await invoke("xfer_mkdir", { tab, path: c.join(n) }); c.load(c.path); } catch (e) { err.textContent = msg(e); }
  };
  inp.onkeydown = (k) => { if (k.key === "Enter") c.load(inp.value.trim()); };
  drives.onchange = () => c.load(drives.value);
  // Raízes de unidade: só nas colunas deste PC (Windows). ponytail: sonda C..Z com xfer_list; comando próprio se ficar lento.
  if (tab.conn === "local" && !tab.ssh) {
    Promise.all([..."CDEFGHIJKLMNOPQRSTUVWXYZ"].map((d) => invoke("xfer_list", { tab, path: `${d}:\\` }).then(() => `${d}:\\`, () => null)))
      .then((ds) => { ds = ds.filter(Boolean); drives.innerHTML = `<option value="">Unidade</option>` + ds.map((d) => `<option>${d}</option>`).join(""); drives.hidden = !ds.length; });
  }
  // Soltar vindo da outra coluna transfere para a pasta atual desta.
  ul.ondragover = (d) => { if (d.dataTransfer.types.includes("text/x-xfer")) { d.preventDefault(); ul.classList.add("drop"); } };
  ul.ondragleave = () => ul.classList.remove("drop");
  ul.ondrop = (d) => {
    ul.classList.remove("drop"); d.preventDefault();
    const it = JSON.parse(d.dataTransfer.getData("text/x-xfer") || "null");
    if (it && it.side !== side) transfer(it.side, it.path);
  };
  return c;
}

const L = column($("L"), PC, "pc", "L");
const R = column($("R"), X.tab, X.key, "R");
L.load(null);
invoke("xfer_last_dir", { hostKey: X.key }).catch(() => null).then((last) => R.load(last || X.start || null));

// ---------- Fila e histórico ----------
const jobs = new Map(); // job -> {name, state, done, total, error, col}
let tabSel = "q";

async function transfer(from, path) {
  try {
    const job = from === "L"
      ? await invoke("xfer_upload", { tab: X.tab, src: path, dir: R.path })
      : await invoke("xfer_download", { tab: X.tab, path, dir: L.path });
    jobs.set(job, { name: path.split(/[\\/]/).pop(), state: "running", done: 0, total: 0, col: from === "L" ? R : L });
    // Arquivo pequeno: o evento pode chegar antes do invoke voltar.
    if (early.has(job)) { onEv(early.get(job)); early.delete(job); }
    render();
  } catch (e) { alert(msg(e)); }
}

const early = new Map();
function onEv(p) {
  const j = jobs.get(p.job);
  if (!j) { early.set(p.job, p); return; }
  if (j.state === "done" || j.state === "error" || j.state === "canceled") return;
  Object.assign(j, p);
  if (p.state === "done") j.col.load(j.col.path);
  render();
}
listen("xfer", ({ payload }) => onEv(payload));

async function render() {
  const out = $("out");
  if (tabSel === "q") {
    if (!jobs.size) { out.textContent = "Nenhuma transferência em andamento. Arraste um item de uma coluna para a outra."; return; }
    out.replaceChildren(...[...jobs].reverse().map(([id, j]) => {
      const row = document.createElement("div"); row.className = "row";
      const st = j.state === "done" ? "concluída" : j.state === "error" ? msg(j.error) : j.state === "canceled" ? "cancelada" : j.status || `${size(j.done)} de ${size(j.total)}`;
      row.innerHTML = `<span class="n"></span><progress max="${j.total || 1}" value="${j.state === "done" ? j.total || 1 : j.done}"></progress><span class="s"></span>`;
      row.querySelector(".n").textContent = j.name;
      row.querySelector(".s").textContent = st;
      if (j.state === "running" || j.state === "queued") {
        const b = document.createElement("button"); b.textContent = "Cancelar"; b.onclick = () => invoke("xfer_cancel", { job: id });
        row.append(b);
      }
      return row;
    }));
    return;
  }
  const h = await invoke("xfer_history", { hostKey: X.key }).catch(() => []);
  if (!h.length) { out.textContent = "Nenhuma transferência concluída com esta máquina."; return; }
  out.replaceChildren(...h.map((e) => {
    const b = document.createElement("button"); b.className = "row"; b.style.width = "100%";
    const down = e.dir === "down" || X.key === "local";
    b.innerHTML = `<span class="n"></span><span class="s"></span>`;
    b.querySelector(".n").textContent = `${e.dir === "up" ? "↑" : "↓"} ${e.final_path}`;
    b.querySelector(".s").textContent = `${size(e.size)} · ${new Date(e.ts).toLocaleString("pt-BR")}`;
    b.title = down ? "Abrir o arquivo" : "Mencionar o caminho no terminal";
    b.onclick = async () => {
      if (!(await invoke("xfer_open", { hostKey: X.key, path: e.final_path, local: down }))) {
        navigator.clipboard?.writeText(e.final_path).catch(() => {});
        $("who").textContent = `Caminho copiado: ${e.final_path}`;
      }
    };
    return b;
  }));
}
for (const [id, k] of [["tq", "q"], ["th", "h"]]) $(id).onclick = () => { tabSel = k; $("tq").setAttribute("aria-selected", k === "q"); $("th").setAttribute("aria-selected", k === "h"); render(); };
render();
