const assert = require("assert"), { linkAt } = require("./links.js");
const t = "veja https://a.com/x?y=1. e C:\\Users\\me\\a.txt, fim";
assert.strictEqual(linkAt(t, 6), "https://a.com/x?y=1");
assert.strictEqual(linkAt(t, 24), null);
assert.strictEqual(linkAt(t, 30), "C:\\Users\\me\\a.txt");
assert.strictEqual(linkAt("nada aqui", 2), null);
console.log("ok");
// 033: caminho POSIX absoluto
assert.strictEqual(linkAt("abra /tmp/x.html.", 7), "/tmp/x.html");
assert.strictEqual(linkAt("em /home/me/a b", 4), "/home/me/a");
assert.strictEqual(linkAt("veja a/b/c", 6), null);
assert.strictEqual(linkAt("https://a.com/b/c", 14), "https://a.com/b/c");
assert.strictEqual(linkAt("1/2 e /tmp", 7), null);
console.log("ok posix");
