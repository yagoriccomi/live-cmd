// Ticket 046: link de pareamento (OTK) no "Sem servidor" vira convite lcm1 no diálogo Conectar sem servidor.
export default async (h) => {
  await h.until(`return document.getElementById("add-manual") !== null`);
  const k = "A".repeat(43);
  const link = `remoteterm://pair?v=1&session=0b0b0b0b-0b0b-4b0b-8b0b-0b0b0b0b0b0b&otk=${k}&host_pk=${k}&server=live-cmd-signaling.yago-riccomi-s.workers.dev`;
  await h.js(`openAdd(); document.getElementById("add-link").value = ${JSON.stringify(link)}; document.getElementById("add-manual").click();`);
  await h.until(`return !document.getElementById("man-scrim").hidden && document.getElementById("man-out").value.startsWith("lcm1.")`);
  // Fechar o Adicionar PC não pode desfazer o pareamento recém-criado: resposta ruim dá INVALID_CODE, não NOT_CONNECTED.
  await h.js(`document.getElementById("man-in").value = "lcm1.xyz"; document.getElementById("man-ok").click();`);
  await h.until(`return document.getElementById("man-err").textContent.includes("Código inválido")`);
  await h.js(`document.getElementById("man-cancel").click()`);
};
