// Ticket 071: terminal de administrador (diálogo do código, marcador "Admin", aviso de bloqueio) e
// cadastro do autenticador em Configurações. Usa o que o terminal.js deixa no escopo global (conns, banner...).

const ADMIN_MSG = {
  CODE_INVALID: "Código inválido. Confira o autenticador e digite de novo.",
  CODE_REUSED: "Este código já foi usado. Espere o próximo aparecer no autenticador.",
  CODE_BLOCKED: "Bloqueado por muitos erros. Espere alguns minutos e tente de novo.",
  TOTP_NOT_SET: "O autenticador não está configurado. Cadastre-o em Configurações.",
  UNAUTHORIZED: "Autorização negada.",
  ADMIN_LOCAL_ONLY: "O terminal de administrador só abre neste PC.",
  OLD_CODE_REQUIRED: "Digite o código atual do autenticador para trocar.",
  UAC_DENIED: "A confirmação do Windows foi recusada. O autenticador não foi trocado.",
  UAC_FAILED: "Não foi possível pedir a confirmação do Windows.",
  RESET_FAILED: "Não foi possível apagar o autenticador antigo.",
};
const adminError = (code) => ADMIN_MSG[code] || (String(code).includes(" ") ? String(code) : null) || "Algo deu errado. Tente de novo.";
// Pede código se não há autorização valendo agora (`until` em segundos unix).
const adminNeedsCode = (st, nowS) => !(st && st.until && st.until > nowS);
const sixDigits = (v) => /^\d{6}$/.test(v);

if (typeof module !== "undefined") module.exports = { adminError, adminNeedsCode, sixDigits };
else {
  const lockedKeys = new Set(); // "local/<sid>" bloqueadas por `admin_locked`, até a lista dizer o contrário
  const sessOf = (conn, sid) => conns[conn]?.sessions?.find((s) => s.session_id === sid);
  const isLocked = (conn, sid) => lockedKeys.has(conn + "/" + sid) || !!sessOf(conn, sid)?.admin?.locked;

  // Diálogo de 6 dígitos. Resolve com o código ou null (Esc/Cancelar). `tryCode` devolve erro em texto ou null.
  function askCode(title, tryCode) {
    const sc = $("adm-scrim"), inp = $("adm-code"), err = $("adm-err"), opener = document.activeElement;
    $("adm-t").textContent = title;
    inp.value = ""; err.hidden = true; $("adm-cfg").hidden = true;
    sc.hidden = false; inp.focus();
    return new Promise((done) => {
      const end = (v) => { sc.hidden = true; opener?.focus?.(); done(v); };
      const go = async () => {
        if (!sixDigits(inp.value)) { err.firstChild.textContent = "Digite os 6 dígitos."; err.hidden = false; return; }
        const e = await tryCode(inp.value);
        if (!e) return end(inp.value);
        err.firstChild.textContent = adminError(e); err.hidden = false;
        $("adm-cfg").hidden = e !== "TOTP_NOT_SET";
        inp.select();
      };
      $("adm-ok").onclick = go;
      $("adm-cancel").onclick = () => end(null);
      $("adm-cfg").onclick = () => { end(null); window.openTab?.("settings"); $("cfg-totp")?.scrollIntoView({ block: "nearest" }); };
      inp.onkeydown = (e) => { if (e.key === "Enter") { e.preventDefault(); go(); } };
      trap($("adm"), () => end(null));
    });
  }

  window.newAdmin = async (p) => {
    const { cols, rows } = size();
    const create = async (code) => {
      const sid = await invoke("term_create", { conn: LOCAL, profileId: p.profile_id, label: p.label, cols, rows, admin: true, code });
      await openSession(LOCAL, { session_id: sid, label: p.label, state: "running", admin: { locked: false } });
      refresh(LOCAL);
    };
    try {
      const st = await invoke("term_admin_status", { conn: LOCAL });
      if (!adminNeedsCode(st, Date.now() / 1000)) return await create();
    } catch (e) { return banner(adminError(e), "err"); }
    await askCode("Novo terminal como administrador", (code) => create(code).then(() => null, (e) => String(e)));
  };

  // Marcador visível sem depender de cor: texto "Admin" (+ "bloqueado").
  window.adminMark = (into, conn, sid) => {
    const s = sessOf(conn, sid);
    if (!s?.admin) return;
    const locked = isLocked(conn, sid);
    const m = el("span", "admin-mark" + (locked ? " locked" : ""), "🛡 Admin" + (locked ? " · bloqueado" : ""));
    m.title = "Terminal de administrador" + (locked ? " (bloqueado)" : "");
    m.setAttribute("aria-label", m.title);
    into.append(m);
  };

  window.adminBanner = (t) => {
    if (!isLocked(t.conn, t.sid)) return false;
    banner("Terminal de administrador bloqueado: a autorização venceu.", "warn", [["Digitar código", () =>
      askCode("Desbloquear terminal de administrador", (code) => invoke("term_admin_unlock", { conn: LOCAL, code }).then(() => {
        for (const k of [...lockedKeys]) if (k.startsWith(LOCAL + "/")) lockedKeys.delete(k);
        for (const s of conns[LOCAL].sessions || []) if (s.admin) s.admin.locked = false;
        renderTabs(); renderSidebar(); updateBanner(); refresh(LOCAL);
        return null;
      }, (e) => String(e)))]]);
    return true;
  };

  listen("term-admin-locked", ({ payload }) => {
    lockedKeys.add(payload.key);
    const s = sessOf(LOCAL, payload.key.slice(LOCAL.length + 1));
    if (s?.admin) s.admin.locked = true;
    renderTabs(); renderSidebar(); updateBanner();
  });

  // ---------- Configurações: autenticador ----------
  const T = (id) => $(id);
  async function totpLoad() {
    const [st, mudo] = await Promise.all([invoke("totp_status").catch(() => ({})), invoke("uac_silent").catch(() => false)]);
    T("totp-state").textContent = st.configured ? "Configurado." : "Não configurado.";
    T("totp-begin").textContent = st.configured ? "Trocar" : "Cadastrar";
    T("totp-lost").hidden = !st.configured;
    T("totp-uac").hidden = !mudo;
    T("totp-new").hidden = true;
    T("totp-new").dataset.change = st.configured ? "1" : "";
  }
  async function totpBegin(change) {
    T("totp-err").hidden = true;
    try {
      const r = await invoke("totp_begin");
      T("totp-qr").src = r.qr_svg;
      T("totp-secret").textContent = r.secret;
      T("totp-code").value = ""; T("totp-old").value = "";
      T("totp-old-row").hidden = !change;
      T("totp-new").hidden = false;
      T("totp-code").focus();
    } catch (e) { totpErr(e); }
  }
  function totpErr(e) { T("totp-err").firstChild.textContent = adminError(String(e)); T("totp-err").hidden = false; }
  T("totp-begin").onclick = () => totpBegin(T("totp-new").dataset.change === "1");
  T("totp-lost").onclick = async () => {
    T("totp-err").hidden = true;
    try { await invoke("totp_reset"); T("totp-new").dataset.change = ""; await totpBegin(false); } catch (e) { totpErr(e); }
  };
  T("totp-ok").onclick = async () => {
    const code = T("totp-code").value, change = !T("totp-old-row").hidden;
    if (!sixDigits(code) || (change && !sixDigits(T("totp-old").value))) return totpErr("Digite os 6 dígitos.");
    try {
      await invoke("totp_confirm", { code, oldCode: change ? T("totp-old").value : null });
      // QR e segredo saem da tela: aparecem uma vez só.
      T("totp-qr").removeAttribute("src"); T("totp-secret").textContent = "";
      await totpLoad();
    } catch (e) { totpErr(e); }
  };
  for (const id of ["totp-code", "totp-old"]) T(id).onkeydown = (e) => { if (e.key === "Enter") { e.preventDefault(); T("totp-ok").click(); } };
  $("nav-settings")?.addEventListener("click", totpLoad);
  totpLoad();
}
