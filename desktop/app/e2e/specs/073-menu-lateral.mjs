// 016 (v0.2.4): hover no trilho só expande o menu; clique abre a página sem mudar o menu; 2º clique no mesmo ícone inverte.
export default async (h) => {
  const col = `return $("layout").classList.contains("collapsed")`;
  h.eq(await h.js(`return !!document.getElementById("fold-side")`), false, "botão de alternar existe");
  if (!await h.js(col)) await h.click("#nav-term");
  const c0 = await h.js(col);
  const [hx, hy] = await h.at("#ssh-open");
  await h.hover([[hx, hy, 500]]);
  h.eq(await h.js(`return getComputedStyle($("sidebar")).visibility`), "hidden", "hover em SSH revelou a lista");
  h.eq(await h.js(`return $("ssh-panel").hidden`), true, "hover abriu página");
  await h.click("#ssh-open");
  await h.until(`return !$("ssh-panel").hidden`, 3000);
  h.eq(await h.js(col), c0, "clique mudou o menu");
  await h.click("#ssh-open");
  await h.until(`return ${col.slice(7)} === ${!c0}`, 3000);
  h.eq(await h.js(`return !$("ssh-panel").hidden`), true, "2º clique fechou a página");
  await h.click("#ssh-open");
  await h.until(`return ${col.slice(7)} === ${c0}`, 3000);
  await h.click("#nav-term");
  await h.until(`return !$("layout").classList.contains("collapsed")`);
  for (const key of ["\uE007", " "]) {
    await h.click("#nav-term");
    await h.js(`$("nav-term").focus()`);
    await h.key(key);
    await h.until(`return !$("layout").classList.contains("collapsed")`);
  }
  await h.js(`return newSession(LOCAL)`);
  await h.js(`return newSession(LOCAL)`);
  const id = await h.until(`return [...document.querySelectorAll('#local-ul [data-key]')].find(b => b.dataset.key !== active)?.dataset.key`);
  const card = `#local-ul [data-key="${id}"]`;
  const gap = await h.js(`return Math.floor((document.querySelector('.rail').getBoundingClientRect().right + $("sidebar").getBoundingClientRect().left)/2)`);
  const [x,y] = await h.at(card);
  await h.hover([[gap,y,600],[x,y,300]]);
  await h.click(card);
  await h.until(`return active === arguments[0]`, 3000, id);
};
