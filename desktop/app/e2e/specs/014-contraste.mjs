export async function measure(h, el, ph) {
  const shot = () => h.wd('GET', `/element/${el['element-6066-11e4-a52e-4f735466cecf']}/screenshot`);
  const geometry = `const e=arguments[0], r=e.getBoundingClientRect(), scroll=[];
    for(let p=e.parentElement;p;p=p.parentElement) scroll.push([p.scrollLeft,p.scrollTop]);
    return JSON.stringify([e.id||e.className||e.tagName,r.x,r.y,r.width,r.height,innerWidth,innerHeight,devicePixelRatio,scroll])`;
  const frame = () => h.js('return new Promise(resolve=>requestAnimationFrame(()=>resolve(true)))');
  await h.js('return document.fonts.ready.then(()=>true)');
  await h.js(`arguments[0].scrollIntoView({behavior:'instant',block:'nearest',inline:'nearest'})`,el);
  await frame(); await frame();
  const baseline = await h.js(geometry,el);
  const check = async phase => h.eq(await h.js(geometry,el),baseline,'Geometria mudou '+phase);
  const capture = async () => {
    await frame(); await check('antes da captura');
    const image = await shot(); await check('após a captura'); return image;
  };
  const normal = await capture();
  const {ink, alpha} = await h.js(`const [e,ph]=arguments, cs=getComputedStyle(e,ph?'::placeholder':null);
    for(let p=e;p;p=p.parentElement) if(getComputedStyle(p).opacity!=='1') throw Error('Opacidade de grupo não suportada: '+p.tagName);
    const ink=cs.webkitTextFillColor.match(/[\\d.]+/g).map(Number);
    const alpha=(ink[3]??1)*Number(cs.opacity);
    return {ink,alpha}`,el,ph);
  const style = await h.js(`const [e,ph]=arguments, s=document.createElement('style');
    if(e.hasAttribute('data-contrast014')) throw Error('Marcador em uso');
    document.head.append(s); const sheet=new CSSStyleSheet();sheet.replaceSync('[data-contrast014]'+(ph?'::placeholder':'')+'{-webkit-text-fill-color:transparent!important;text-shadow:none!important}');
    s.measureSheet=sheet; document.adoptedStyleSheets.push(sheet); e.setAttribute('data-contrast014',''); return s`,el,ph);
  let clean;
  try { clean = await capture(); }
  finally { await h.js(`arguments[0].removeAttribute('data-contrast014');document.adoptedStyleSheets=document.adoptedStyleSheets.filter(s=>s!==arguments[1].measureSheet);arguments[1].remove()`,el,style); }
  return h.js(`return (async()=>{
    const read=async src=>{const im=new Image(); im.src='data:image/png;base64,'+src; await im.decode(); const g=new OffscreenCanvas(im.width,im.height).getContext('2d');g.drawImage(im,0,0);return g.getImageData(0,0,im.width,im.height)};
    const [a,b]=await Promise.all([read(arguments[0]),read(arguments[1])]);
    if(a.width!==b.width||a.height!==b.height)throw Error('Geometria mudou');
    const L=rgb=>rgb.reduce((s,v,i)=>s+[.2126,.7152,.0722][i]*(v<=10.31475?v/3294.6:((v/255+.055)/1.055)**2.4),0);
    let min=Infinity;
    for(let i=0;i<b.data.length;i+=4){const bg=Array.from(b.data.slice(i,i+3));const delta=bg.map((v,k)=>a.data[i+k]-v), target=bg.map((v,k)=>(arguments[2][k]-v)*arguments[3]);const coverage=delta.reduce((s,v,k)=>s+v*target[k],0)/target.reduce((s,v)=>s+v*v,0);if(!(coverage>.05 && coverage<=1.03)||delta.some((v,k)=>Math.abs(v-coverage*target[k])>2))continue;
      const l=L(bg), f=L(bg.map((v,k)=>v+(arguments[2][k]-v)*arguments[3]));min=Math.min(min,(Math.max(l,f)+.05)/(Math.min(l,f)+.05))}
    return Number.isFinite(min)?min:null})()`,normal,clean,ink,alpha);
}

export default async h => {
  for(const [color,expected] of [['black',21],['#777',4.478],['rgba(0,0,0,.5)',3.977]]){
    const e=await h.js(`const e=document.createElement('span');e.style.cssText='position:fixed;inset:0 auto auto 0;z-index:2147483647;background:white;font:32px monospace;color:'+arguments[0];e.textContent='MMMM';document.body.append(e);return e`,color);
    try {const value=await measure(h,e,false);if(Math.abs(value-expected)>.02)throw Error('Calibração '+color+': '+value+' esperado '+expected)}finally{await h.js('arguments[0].remove()',e)}
  }
  const handle = await h.wd('GET', '/window');
  const state = await h.js(`const b=document.querySelector('#hist-open'), p=document.querySelector('#hist'); return {url:location.href, focused:document.hasFocus(), linked:!!p && b?.getAttribute('aria-controls')===p.id, hidden:p?.hidden, visible:!!p?.checkVisibility(), button:!!b?.checkVisibility()}`);
  console.log('hist antes',handle,state);
  if (!state.linked || !state.focused || !state.button) throw Error('Histórico fora da janela ativa');
  const failures=[];
  for (const [nav,panel] of [['hist-open','#hist'],['nav-term','#sidebar'],['nav-agents','#agents-panel'],['ssh-open','#ssh-panel'],['nav-pair','#pair-pane'],['nav-devices','#pair-pane'],['nav-settings','#cfg-pane']]) {
    if(nav!=='hist-open'||!state.visible) await h.click('#'+nav);
    await h.until(`return document.querySelector(arguments[0])?.checkVisibility()`,5000,panel);
    if(nav==='hist-open') {
      await h.click('#hist-n');
      await h.until(`const q=document.querySelector('#hist-q'); return q.checkVisibility() && q.value==='' && q.matches(':placeholder-shown')`);
    }
    if(nav==='nav-term') {
      await h.until(`return conns[LOCAL]?.profiles.length`);
      await h.js(`return newSession(LOCAL)`);
      await h.js(`dropCwds[active] ||= 'C:/Projetos'; return refresh(LOCAL)`);
      await h.until(`return [...document.querySelectorAll('#local-ul button[data-key]')].some(e=>e.dataset.key === active && e.querySelector('.card-s')?.textContent.trim())`);
    }
    // "Carregando…" some quando a lista chega vazia: mede o estado final, não o transitório.
    if(nav==='nav-agents') await h.until(`return !document.querySelector('#ag-state').textContent.startsWith('Carregando')`);
    // O refresh periódico substitui os nós entre as duas capturas do mesmo texto.
    if(nav==='nav-term') await h.js(`window.__render014=renderSidebar; renderSidebar=()=>{}`);
    try {
    const items=await h.js(`const p=document.querySelector(arguments[0]);
      const nodes=[...p.querySelectorAll('h2,.side-sub,.side-head button,[placeholder]')].filter(e=>e.checkVisibility() && (e.textContent.trim() || e.matches(':placeholder-shown')));
      if(arguments[0]==='#hist' && !nodes.includes(p.querySelector('#hist-q'))) throw Error('Placeholder ausente');
      if(arguments[0]==='#sidebar') {
        const card=[...p.querySelectorAll('button[data-key]')].find(e=>e.dataset.key === active);
        for(const selector of ['.card-t','.card-s']) {const e=card?.querySelector(selector);if(!e?.checkVisibility() || !e.textContent.trim()) throw Error('Sessão ativa sem '+selector);nodes.push(e)}
      }
      return nodes.map(e=>({el:e,name:e.id||e.className,ph:e.matches(':placeholder-shown')}))`,panel);
    for(const {el,name,ph} of items){
      // Contraste vem da cor do texto, não de tarja opaca atrás do texto.
      const bg=await h.js(`const e=arguments[0];return e.matches('.btn-primary,.btn-danger,input')?null:getComputedStyle(e).backgroundColor`,el);
      if(bg && !bg.startsWith('rgba')) failures.push(`${name}: tarja ${bg}`);
      const ratio=await measure(h,el,ph);
      console.log(nav,name,ph?'placeholder':'texto',ratio);if(!(ratio>=4.5)) failures.push(`${name}: ${ratio}`);
    }
    } finally { if(nav==='nav-term') await h.js(`renderSidebar=window.__render014; delete window.__render014; renderSidebar()`); }
  }
  // Devolve a tela de terminais: os specs seguintes partem da barra lateral visível.
  await h.click('#nav-term');
  await h.until(`return document.querySelector('#sidebar')?.checkVisibility()`,5000);
  h.eq(failures,[],'WCAG AA');
};
