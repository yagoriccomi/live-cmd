// Ticket 042: diálogo "Conectar sem servidor" no lado host; código inválido é recusado com mensagem clara.
export default async (h) => {
  await h.until(`return document.getElementById("man-host") !== null`);
  await h.js(`openManual(); document.getElementById("man-in").value = "lcm1.lixo"; document.getElementById("man-ok").click();`);
  await h.until(`return !document.getElementById("man-err").hidden`);
  const t = await h.js(`return document.querySelector("#man-err p").textContent`);
  if (!t.includes("Código inválido")) throw new Error("mensagem inesperada: " + t);
  await h.js(`document.getElementById("man-cancel").click()`);
};
