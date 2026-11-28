// 030: arquivo solto no terminal local chega em `<pasta atual>/archives` pela fila do xfer; repetido vira `nome (1).ext`.
import { mkdirSync, writeFileSync, existsSync, rmSync } from "node:fs";
import { join, basename } from "node:path";
import { tmpdir } from "node:os";

export default async (h) => {
  const dir = join(tmpdir(), `live-cmd-e2e-086-${Date.now()}`), src = join(tmpdir(), `live-cmd-e2e-086-${Date.now()}.txt`);
  mkdirSync(dir); writeFileSync(src, "086");
  const n0 = await h.js(`return tabs.length`);
  await h.js(`newSession(LOCAL)`);
  await h.until(`return tabs.length > ${n0} && activeTab()?.sid`, 15000);
  try {
    await h.js(`dropCwds[activeTab().key] = arguments[0]`, dir);
    const name = basename(src), dot = name.lastIndexOf(".");
    for (const want of [name, `${name.slice(0, dot)} (1)${name.slice(dot)}`]) {
      await h.js(`window.__ok = null; dropSend(activeTab(), [arguments[0]]).then(() => { window.__ok = $("banner")?.textContent || "fim"; })`, src);
      await h.until(`return window.__ok`, 15000);
      h.eq(existsSync(join(dir, "archives", want)), true, `chegou ${want}`);
    }
  } finally { rmSync(dir, { recursive: true, force: true }); rmSync(src, { force: true }); }
};
