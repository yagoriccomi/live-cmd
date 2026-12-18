// 071: cadastra o autenticador pela UI (TOTP calculado aqui, RFC 6238), abre terminal de administrador,
// confere o marcador no card e na aba e roda `net session` (funciona no admin, falha no comum).
// Precisa aceitar o UAC na tela ao criar o terminal de administrador.
import crypto from "node:crypto";

const b32 = (s) => { const A = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"; let bits = ""; for (const c of s.replace(/=+$/, "")) bits += A.indexOf(c).toString(2).padStart(5, "0");
  return Buffer.from(bits.match(/.{8}/g).map((b) => parseInt(b, 2))); };
export const totp = (secret, t = Date.now() / 1000) => {
  const c = Buffer.alloc(8); c.writeBigUInt64BE(BigInt(Math.floor(t / 30)));
  const h = crypto.createHmac("sha1", b32(secret)).update(c).digest(), o = h[19] & 15;
  return String((h.readUInt32BE(o) & 0x7fffffff) % 1e6).padStart(6, "0");
};
const P = (h, body, ...a) => h.js(`return new Promise((done) => { (async () => { ${body} })().then((v) => done(JSON.stringify(v ?? null)), (e) => done("ERR " + e)); });`, ...a);
const screen = (h, sid) => P(h, `return invoke("term_lines", { conn: "local", sessionId: arguments[0], hi: 60, lo: 0 })`, sid).then(JSON.parse);
const run = async (h, sid) => {
  await h.js(`invoke("term_input", { conn: "local", sessionId: arguments[0], data: arguments[1] })`, sid, "net session; echo FIM$LASTEXITCODE\r");
  for (let i = 0; i < 60; i++) { const s = await screen(h, sid); const m = /FIM(\d+)/.exec(s); if (m) return Number(m[1]); await new Promise((r) => setTimeout(r, 500)); }
  throw new Error("net session sem resposta: " + JSON.stringify(await screen(h, sid)).slice(-600));
};

export default async (h) => {
  await h.js(`window.openTab("settings")`);
  await h.until(`return !!document.getElementById("totp-state").textContent`, 5000);
  h.eq(await h.js(`return document.getElementById("totp-state").textContent`), "Não configurado.", "começa sem autenticador");
  await h.click("#totp-begin");
  await h.until(`return document.getElementById("totp-secret").textContent.length >= 16`, 5000);
  const secret = await h.js(`return document.getElementById("totp-secret").textContent`);
  h.eq(await h.js(`return document.getElementById("totp-qr").src.startsWith("data:image/svg")`), true, "QR exibido");
  await h.js(`document.getElementById("totp-code").value = arguments[0]; document.getElementById("totp-ok").click()`, totp(secret));
  await h.until(`return document.getElementById("totp-state").textContent === "Configurado."`, 5000);
  h.eq(await h.js(`return document.getElementById("totp-secret").textContent`), "", "segredo some da tela");

  // Código do passo seguinte: o do cadastro já foi usado.
  const before = JSON.parse(await P(h, `return (await invoke("term_list", { conn: "local" })).sessions.map((s) => s.session_id)`));
  await h.js(`window.newAdmin(conns.local.profiles[0])`);
  await h.until(`return !document.getElementById("adm-scrim").hidden && document.activeElement.id === "adm-code"`, 5000);
  await new Promise((r) => setTimeout(r, (30 - (Date.now() / 1000) % 30 + 1) * 1000));
  await h.js(`document.getElementById("adm-code").value = arguments[0]; document.getElementById("adm-ok").click()`, totp(secret));
  await h.until(`return document.getElementById("adm-scrim").hidden`, 60000);
  await h.until(`return conns.local.sessions.some((s) => s.admin)`, 30000);
  const adm = await h.js(`return conns.local.sessions.find((s) => s.admin).session_id`);
  h.eq(before.includes(adm), false, "sessão nova");
  h.eq(await h.js(`return !!document.querySelector('#tabs [data-key="local/' + arguments[0] + '"] .admin-mark[aria-label="Terminal de administrador"]')`, adm), true, "marcador na aba");
  h.eq(await h.js(`return !!document.querySelector('#sidebar [data-key="local/' + arguments[0] + '"] .admin-mark')`, adm), true, "marcador no card");
  h.eq(await run(h, adm), 0, "net session funciona no admin");

  const p = await h.js(`return conns.local.profiles[0]`);
  const comum = JSON.parse(await P(h, `return invoke("term_create", { conn: "local", profileId: arguments[0].profile_id, label: "comum", cols: 100, rows: 30 })`, p));
  await P(h, `await refresh(LOCAL); await openSession(LOCAL, conns[LOCAL].sessions.find((s) => s.session_id === arguments[0]))`, comum);
  h.eq((await run(h, comum)) !== 0, true, "net session falha no comum");
  h.eq(await h.js(`return !document.querySelector('#tabs [data-key="local/' + arguments[0] + '"] .admin-mark')`, comum), true, "comum sem marcador");
};
