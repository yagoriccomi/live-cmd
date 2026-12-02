// 033: árvore de arquivos lateral (Ctrl+Shift+E). Parte pura no topo (testada em tree.test.js), DOM embaixo.
const BAD_NAME = /[\x00-\x1f\x7f-\x9f]/; // quebra de linha e controle (C0, DEL, C1 como CSI U+009B): nunca vão para o terminal
const sepOf = (p) => (/^[A-Za-z]:/.test(p) || p.includes("\\") ? "\\" : "/");
const joinPath = (dir, name) => { const s = sepOf(dir); return dir.replace(/[\\/]+$/, "") + s + name; };
/** `@caminho` para o arquivo `file`: relativo à `cwd` quando dentro dela, senão absoluto; aspas com espaço. null se o nome for inválido. */
function mention(file, cwd) {
  if (!file || BAD_NAME.test(file)) return null;
  let p = file;
  if (cwd) {
    const s = sepOf(cwd), base = cwd.replace(/[\\/]+$/, "") + s, win = s === "\\";
    if ((win ? file.toLowerCase().startsWith(base.toLowerCase()) : file.startsWith(base)) && file.length > base.length) p = file.slice(base.length);
  }
  return "@" + (/\s/.test(p) ? `"${p}"` : p);
}
if (typeof module !== "undefined") module.exports = { mention, joinPath, sepOf };

// ---- DOM (usa globais de terminal.js: activeTab, sshOf, layoutOf, saveSideOrder, dropCwds, send, invoke, el, $) ----
const NO_SFTP_HELP = "Esta máquina não tem SFTP. Linux: ative a linha \"Subsystem sftp\" em /etc/ssh/sshd_config e reinicie o sshd. Windows (OpenSSH): adicione \"Subsystem sftp sftp-server.exe\" em C:\\ProgramData\\ssh\\sshd_config e reinicie o serviço sshd (Restart-Service sshd).";
const treeTarget = (t) => ({ conn: t.conn, sid: t.sid, ssh: sshOf(t) });
const treeOpen = (t) => !!(t && layoutOf(t.conn).tree?.[t.sid]);
function toggleTree() {
  const t = activeTab(); if (!t) return;
  const L = layoutOf(t.conn); L.tree ||= {};
  if (L.tree[t.sid]) delete L.tree[t.sid]; else L.tree[t.sid] = true;
  saveSideOrder(t.conn); syncTree();
  if (treeOpen(t)) $("tree").querySelector("[role=treeitem]")?.focus();
}
let treeKey = null, treeCwd = null; // evita recarregar a mesma pasta a cada troca de aba
function syncTree() {
  const t = activeTab(), box = $("tree"), open = treeOpen(t);
  box.hidden = !open;
  if (!open) { treeKey = null; return; }
  const cwd = dropCwds[t.key] || null;
  if (treeKey === t.key && treeCwd === cwd) return;
  treeKey = t.key; treeCwd = cwd;
  const ul = el("ul"); ul.setAttribute("role", "tree"); ul.setAttribute("aria-label", "Arquivos");
  box.replaceChildren(el("div", "tree-head mono", cwd || "Pasta atual"), ul);
  if (!cwd) { box.append(el("p", "muted small tree-msg", "Pasta atual desconhecida: o terminal ainda não informou a pasta (OSC 7).")); return; }
  loadDir(t, cwd, ul, 0);
}
async function loadDir(t, dir, ul, depth) {
  let r;
  try { r = await invoke("xfer_list", { tab: treeTarget(t), path: dir }); }
  catch (e) { ul.replaceChildren(el("li", "muted small tree-msg", String(e).includes("NO_SFTP") ? NO_SFTP_HELP : "Erro: " + (e?.message || e))); return; }
  const items = [...r.entries].sort((a, b) => b.dir - a.dir || a.name.localeCompare(b.name)).map((x) => treeItem(t, joinPath(r.path || dir, x.name), x, depth));
  ul.replaceChildren(...(items.length ? items : [el("li", "muted small tree-msg", "Pasta vazia")]));
}
function treeItem(t, path, x, depth) {
  const li = el("li", "tree-item mono" + (x.dir ? " dir" : ""), (x.dir ? "▸ " : "") + x.name);
  li.setAttribute("role", "treeitem"); li.tabIndex = -1; li.title = path; li.style.paddingLeft = `calc(var(--sp-8) + ${depth}em)`;
  if (x.dir) li.setAttribute("aria-expanded", "false");
  li.onclick = (e) => { e.stopPropagation(); li.focus(); act(); };
  li.onkeydown = (e) => {
    const all = [...$("tree").querySelectorAll("[role=treeitem]")], i = all.indexOf(li), exp = li.getAttribute("aria-expanded");
    const go = (n) => { e.preventDefault(); all[n]?.focus(); };
    if (e.key === "ArrowDown") go(i + 1); else if (e.key === "ArrowUp") go(i - 1);
    else if (e.key === "ArrowRight" && exp === "false") { e.preventDefault(); act(); }
    else if (e.key === "ArrowLeft" && exp === "true") { e.preventDefault(); act(); }
    else if (e.key === "Enter" || e.key === " ") { e.preventDefault(); act(); }
    if (!e.ctrlKey && !e.altKey) e.stopPropagation(); // setas ficam na árvore; Ctrl/Alt (ex.: Ctrl+Shift+E) seguem para os atalhos
  };
  const act = () => {
    if (!x.dir) {
      const m = mention(path, dropCwds[t.key]);
      if (m == null) { banner("Nome com quebra de linha ou caractere de controle: não inserido.", "err"); return; }
      send(m, t); return; // sem Enter: a menção fica para revisão
    }
    const open = li.getAttribute("aria-expanded") === "true";
    li.setAttribute("aria-expanded", String(!open)); li.firstChild.textContent = (open ? "▸ " : "▾ ") + x.name;
    if (open) { li.querySelector("ul")?.remove(); return; }
    const sub = el("ul"); sub.setAttribute("role", "group"); li.append(sub);
    loadDir(t, path, sub, depth + 1);
  };
  return li;
}
