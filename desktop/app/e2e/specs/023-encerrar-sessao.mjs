// 023: somente a confirmação encerra a sessão descartável criada pelo cenário.
export default async (h) => {
  await h.js(`return newSession(LOCAL)`);
  const key = await h.until(`return activeTab()?.key`);
  const card = `#local-ul button[data-key=${JSON.stringify(key)}]`;
  const open = async () => {
    await h.js(`document.querySelector(arguments[0]).dispatchEvent(new MouseEvent('contextmenu', { bubbles: true }))`, card);
    const end = await h.js(`const e = [...$('menu').querySelectorAll('button')].find(b => b.querySelector('.m-t')?.textContent === 'Encerrar sessão');
      const label = e?.previousElementSibling?.textContent, key = e?.querySelector('.m-k')?.textContent; e?.click(); return [label, key]`);
    h.eq(end, ['Perigo', 'Del'], 'seção e atalho de Encerrar sessão');
    await h.until(`return !$('ask-scrim').hidden`);
  };
  await open();
  await h.click('#ask-cancel');
  await h.until(`return $('ask-scrim').hidden && !!document.querySelector(arguments[0])`, 3000, card);
  await open();
  await h.click('#ask-ok');
  await h.until(`return !document.querySelector(arguments[0])`, 10000, card);
};
