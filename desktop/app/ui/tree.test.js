const assert = require("assert"), { mention, joinPath } = require("./tree.js");
assert.strictEqual(mention("/home/me/p/a.txt", "/home/me/p"), "@a.txt");
assert.strictEqual(mention("/home/me/p/sub/a.txt", "/home/me/p/"), "@sub/a.txt");
assert.strictEqual(mention("/etc/hosts", "/home/me"), "@/etc/hosts");
assert.strictEqual(mention("/home/me/pasta/x", "/home/me/p"), "@/home/me/pasta/x"); // prefixo sem separador não é "dentro"
assert.strictEqual(mention("C:\\Users\\Me\\a b.txt", "c:\\users\\me"), '@"a b.txt"');
assert.strictEqual(mention("D:\\x\\y.md", "C:\\Users"), "@D:\\x\\y.md");
assert.strictEqual(mention("/tmp/a\nb", "/tmp"), null);
assert.strictEqual(mention("/tmp/a\x1bb", null), null);
assert.strictEqual(mention("/tmp/a b", null), '@"/tmp/a b"');
assert.strictEqual(joinPath("/home/me/", "a"), "/home/me/a");
assert.strictEqual(joinPath("C:\\Users", "a"), "C:\\Users\\a");
assert.strictEqual(joinPath("/", "etc"), "/etc");
console.log("ok");
