// 070 fatia 1: a chave "Aceitar agente" nas configurações liga por 12 h (com "Renovar") e desliga; o daemon guarda.
export default async (h) => {
  const get = `return new Promise((d) => invoke("agent_key", {}).then(d, (e) => d("erro " + e)))`;
  await h.js(`const c = document.getElementById("agent-key"); if (c.checked) c.click(); c.click()`);
  await h.until(`return !document.getElementById("agent-key-renew").hidden`, 5000);
  const k = await h.js(get);
  h.eq(k.on && k.until_ms - Date.now() > 11.9 * 3600e3, true, "ligada por 12 h");
  await h.js(`document.getElementById("agent-key").click()`);
  await h.until(`return document.getElementById("agent-key-renew").hidden`, 5000);
  h.eq((await h.js(get)).on, false, "desligada no daemon");
};
