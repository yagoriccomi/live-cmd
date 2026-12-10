// Ticket 015: paddings e raios vêm das variáveis (--sp-*, --r-*, --radius), sem px soltos.
const assert = require("assert"), fs = require("fs"), path = require("path");
const bad = [];
for (const f of fs.readdirSync(__dirname).filter((f) => /\.(css|html)$/.test(f))) {
  fs.readFileSync(path.join(__dirname, f), "utf8").split("\n").forEach((l, i) => {
    if (/^\s*--/.test(l)) return; // definição da escala
    for (const m of l.matchAll(/(padding|border-radius)[a-z-]*\s*:([^;}]*)/g))
      if (/\b[1-9]\d*(\.\d+)?px/.test(m[2].replace(/var\([^)]*\)/g, ""))) bad.push(`${f}:${i + 1} ${m[0].trim()}`);
  });
}
assert.deepStrictEqual(bad, []);
console.log("spacing ok");
