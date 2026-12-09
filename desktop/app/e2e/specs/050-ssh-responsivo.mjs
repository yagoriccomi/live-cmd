export default async function (h) {
  await h.click('#ssh-open');
  await h.click('#ssh-add');
  for (const [width,height] of [[1280,800],[640,480],[560,360]]) {
    await h.wd('POST','/window/rect',{width,height});
    const ids = await h.js(`return [...document.querySelectorAll('#ssh-dlg input, #ssh-dlg select, #ssh-dlg button')].filter(el=>el.getClientRects().length).map(el=>el.id)`);
    const visited = new Set();
    for (let i=0;i<ids.length+3;i++) {
      await h.key('\uE004');
      const id = await h.js(`const e=document.activeElement,r=e.getBoundingClientRect();return document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)===e ? e.id : null`);
      visited.add(id);
    }
    for (const id of [...ids,'ssh-ok','ssh-cancel']) {
      h.eq(visited.has(id),true,`Tab alcança ${id} em ${width}x${height}`);
      await h.js(`document.getElementById(arguments[0]).scrollIntoView({block:'center',behavior:'instant'})`,id);
      h.eq(await h.js(`const e=document.getElementById(arguments[0]),r=e.getBoundingClientRect();return document.elementFromPoint(r.x+r.width/2,r.y+r.height/2)===e`,id),true,`ponteiro alcança ${id}`);
    }
  }
  await h.click('#ssh-cancel');
}
