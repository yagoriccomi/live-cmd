import { measure } from './014-contraste.mjs';
// 015: contraste WCAG no WebView2 real, por tema, na janela principal (cards) e em Configurações.
// Cor do texto e fundo efetivo via getComputedStyle; fundo = camadas sólidas dos ancestrais compostas
// sobre o fundo do <html> (gradiente conta pela primeira cor). Par abaixo do mínimo é confirmado por pixel (measure do 014).
const RATIO = `
  const rgba = s => { const m = s.match(/[\\d.]+/g)?.map(Number) || [0,0,0,0]; return [m[0],m[1],m[2],m[3] ?? 1]; };
  const grad = s => { const m = s.match(/rgba?\\([^)]*\\)/); return m ? rgba(m[0]) : null; };
  const over = (f, b) => { const a = f[3]; return [0,1,2].map(k => f[k]*a + b[k]*(1-a)).concat(1); };
  const L = c => c.slice(0,3).reduce((s,v,i) => { v/=255; return s + [.2126,.7152,.0722][i]*(v<=.04045 ? v/12.92 : ((v+.055)/1.055)**2.4); }, 0);
  const root = rgba(getComputedStyle(document.documentElement).backgroundColor);
  const base = over(root[3] ? root : [0,0,0,0], [0,0,0,1]);
  const bgOf = e => { const layers = [];
    for (let p = e; p; p = p.parentElement) { const cs = getComputedStyle(p);
      const c = rgba(cs.backgroundColor); if (c[3]) layers.push(c);
      const g = cs.backgroundImage !== 'none' && grad(cs.backgroundImage); if (g && g[3]) layers.push(g);
      if (c[3] >= 1) break; }
    return layers.reverse().reduce((b, f) => over(f, b), base); };
  const pane = document.querySelector(arguments[0]);
  const out = [];
  for (const e of pane.querySelectorAll('*')) {
    if (!e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const own = [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim());
    if (!own) continue;
    const cs = getComputedStyle(e); let op = 1;
    for (let p = e; p; p = p.parentElement) op *= Number(getComputedStyle(p).opacity);
    const bg = bgOf(e), ink = rgba(cs.webkitTextFillColor || cs.color); ink[3] *= op;
    const f = over(ink, bg), a = L(f), b = L(bg);
    const r = (Math.max(a,b)+.05)/(Math.min(a,b)+.05);
    const big = parseFloat(cs.fontSize) >= 24 || (parseFloat(cs.fontSize) >= 18.66 && Number(cs.fontWeight) >= 700);
    out.push({ el: e, r: Math.round(r*1000)/1000, big, disabled: e.closest(':disabled') !== null,
      who: e.tagName.toLowerCase() + (e.id ? '#'+e.id : '') + (e.className && typeof e.className === 'string' ? '.'+e.className.trim().split(/\\s+/).join('.') : ''),
      txt: e.textContent.trim().slice(0, 30) });
  }
  return out;`;

export default async (h) => {
  const themes = await h.js(`return [...document.querySelectorAll('#theme option')].map(o => o.value)`);
  const orig = await h.js(`return document.documentElement.dataset.theme || 'dark'`);
  const rows = [], fails = [];
  try {
    for (const t of themes) {
      await h.js(`const s = document.getElementById('theme'); s.value = arguments[0]; s.dispatchEvent(new Event('change'))`, t);
      await h.until(`return document.documentElement.dataset.theme === arguments[0]`, 5000, t);
      for (const [nav, pane, tela] of [['nav-term', '#sidebar', 'principal/cards'], ['nav-settings', '#cfg-pane', 'Configurações']]) {
        // Principal: fecha o painel de Configurações aberto e garante a lista aberta (clicar no trilho ativo a fecharia).
        if (nav === 'nav-term') await h.js(`if (!document.getElementById('cfg-pane').hidden) document.getElementById('cfg-x').click();
          if (document.getElementById('layout').classList.contains('collapsed')) document.getElementById('nav-term').click()`);
        else if (!(await h.js(`return !!document.querySelector(arguments[0])?.checkVisibility()`, pane))) await h.click('#' + nav);
        await h.until(`return document.querySelector(arguments[0])?.checkVisibility()`, 5000, pane);
        await h.js('return new Promise(r => requestAnimationFrame(() => requestAnimationFrame(() => r(true))))');
        await h.until(`return [...document.querySelector(arguments[0]).querySelectorAll('*')].some(e => e.checkVisibility() && e.textContent.trim())`, 5000, pane);
        const all = (await h.js(RATIO, pane)).filter((x) => !x.disabled);
        if (!all.length) fails.push(`${t} ${tela}: nenhum texto coletado`);
        // Abaixo do mínimo pelo cálculo: confirma por pixel (vidro/translúcido); sem leitura, vale o cálculo.
        for (const x of all) if (x.r < (x.big ? 3 : 4.5)) {
          const px = await measure(h, x.el, false).catch((e) => (console.log('pixel falhou', x.who, e.message), null));
          if (px != null) { x.calc = x.r; x.r = Math.round(px * 1000) / 1000; }
        }
        const worst = all.reduce((m, x) => (x.r < m.r ? x : m), { r: Infinity });
        rows.push(`${t} | ${tela} | ${all.length} | ${worst.r} | ${worst.who} "${worst.txt}"`);
        for (const x of all) if (x.r < (x.big ? 3 : 4.5)) fails.push(`${t} ${tela} ${x.who} "${x.txt}" pixel=${x.r} calc=${x.calc ?? '-'}`);
      }
    }
  } finally {
    // Configurações aberta cobre o terminal: o arrasto dos cenários seguintes (092, 094) cairia nela.
    await h.js(`if (!document.getElementById('cfg-pane').hidden) document.getElementById('cfg-x').click()`);
    await h.js(`const s = document.getElementById('theme'); s.value = arguments[0]; s.dispatchEvent(new Event('change'))`, orig);
  }
  console.log('tema | tela | textos | pior | elemento\n' + rows.join('\n'));
  if (fails.length) console.log('abaixo do mínimo:\n' + fails.join('\n'));
  h.eq(fails, [], 'WCAG AA 4,5:1 (3:1 texto grande)');
};
