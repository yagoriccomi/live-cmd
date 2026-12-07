// 020 (v0.2.4): Tab completa pasta com "\"; sugestão em sombra na caixa; seta para baixo entra na lista; args usa o mesmo componente.
export default async (h) => {
  await h.js(`newAi(LOCAL)`);
  await h.until(`return !document.getElementById("ai-scrim").hidden`, 5000);
  const type = (id, v) => h.js(`const c = document.getElementById(arguments[0]); c.focus(); c.value = arguments[1]; c.dispatchEvent(new Event("input"))`, id, v);
  await type("ai-cwd", String.raw`C:\Windows\Syste`);
  await h.until(`return document.querySelectorAll("#ai-ac .ac-item").length`, 8000);
  h.eq(await h.js(`return document.querySelector("#ai-cwd + .ac-ghost")?.textContent.slice(16) === document.querySelector("#ai-ac .ac-item")?.textContent.slice(16) && getComputedStyle(document.querySelector("#ai-cwd + .ac-ghost")).opacity < 0.6`), true, "sombra da sugestão");
  await h.key("\uE004"); // Tab real
  h.eq(await h.js(`return document.getElementById("ai-cwd").value`), "C:\\Windows\\System\\", "Tab completou com barra");
  await h.until(`return document.querySelectorAll("#ai-ac .ac-item").length`, 8000);
  await h.key("\uE015"); // seta para baixo
  h.eq(await h.js(`return document.querySelector("#ai-ac .ac-item.on")?.id === document.getElementById("ai-cwd").getAttribute("aria-activedescendant")`), true, "seta entrou na lista");
  await type("ai-args", "--mo");
  await h.until(`return document.querySelectorAll("#ai-ac2 .ac-item").length`, 5000);
  await h.key("\uE004");
  h.eq(await h.js(`return /^--model \\S+ $/.test(document.getElementById("ai-args").value)`), true, "args completou: " + await h.js(`return document.getElementById("ai-args").value`));
  await h.js(`document.getElementById("ai-cancel").click()`);
  await h.until(`return document.getElementById("ai-scrim").hidden`, 3000);

  await h.js(`newAi(LOCAL, undefined, "codex")`);
  await h.until(`return !$('ai-scrim').hidden && $('ai-agent').value === "codex"`);
  const aviso = await h.until(`
    const input = $('ai-args');
    if (input.value !== "--sandbox d") { input.focus(); input.value = "--sandbox d"; }
    input.dispatchEvent(new Event("input"));
    return [...$('ai-ac2').children].find(o => o.textContent.includes("danger-full-access"))?.textContent;
  `);
  h.eq(aviso, "--sandbox danger-full-access — Desativa a sandbox: acesso total ao sistema com as permissões do usuário", "Codex exibe aviso de acesso total");
  await h.key("\uE004");
  h.eq(await h.js(`return $('ai-args').value`), "--sandbox danger-full-access ", "Tab insere só o argumento");
  await h.js(`$('ai-cancel').click()`);

  // 044: no Codex, a opção sem sandbox aparece uma vez nos três caminhos (host novo, host antigo, extras configurados).
  const n = await h.js(`
    const c = (l, cfg) => aiSugList("codex", l, cfg).filter(o => o.value === CODEX_FULL_ACCESS.value).length;
    return [c({ options: [{ value: "--search" }] }, []), c({ options: [CODEX_FULL_ACCESS] }, []), c(["--search"], []), c(null, [{ value: "--search" }]), c(null, [])].join(",");
  `);
  h.eq(n, "1,1,1,1,1", "Codex sugere --sandbox danger-full-access uma vez em cada caminho");
};
