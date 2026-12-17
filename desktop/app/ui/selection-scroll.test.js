// 027: roda o bloco real de arrastar/rolar de terminal.js com backend falso (300 linhas, tela de 20) e mouse parado.
// node desktop/app/ui/selection-scroll.test.js
const fs = require("fs"), path = require("path"), assert = require("assert");
const src = fs.readFileSync(path.join(__dirname, "terminal.js"), "utf8").replace(/\r/g, "");
const a = src.indexOf('for (const s of [$("screen"), $("screen2")]) {\n  // Arrastar');
const b = src.indexOf('document.addEventListener("mouseup"', a);
assert(a > 0 && b > a, "bloco de arrastar não encontrado");
const block = src.slice(a, src.indexOf("\n", b) + 1);

const TOTAL = 300, ROWS = 20, H = 10; // linha L (1..300) visível se off <= 300-L <= off+19

function run(scenario) {
  const calls = [], winL = {}, docL = {}, raf = [];
  const screens = { A: { off: 0 }, B: { off: 0 } };
  const mkScreen = (key) => {
    const l = {}, rows = Array.from({ length: ROWS }, (_, i) => ({
      getBoundingClientRect: () => ({ top: i * H, bottom: (i + 1) * H }),
      classList: { toggle() {} },
    }));
    return { key, rows, dataset: {}, classList: { add() {}, remove() {} }, l,
      addEventListener: (ev, f) => (l[ev] = f), getBoundingClientRect: () => ({ top: 0, bottom: ROWS * H }) };
  };
  const els = { screen: mkScreen("A"), screen2: mkScreen("B") };
  const tab = { key: "A", conn: "c", sid: "A", split: { key: "B", conn: "c", sid: "B" } };
  const env = {
    $: (id) => els[id], rowsEl: (s) => s.rows, screens, activeTab: () => tab, selecting: new Set(), drags: {},
    selIn: () => false, getSelection: () => ({ removeAllRanges() {} }), banner() {}, msg: String, draw() {},
    setFocusPane() {}, flushDraw() {}, setTimeout: (f) => f(),
    requestAnimationFrame: (f) => raf.push(f),
    addEventListener: (ev, f) => (winL[ev] = f), removeEventListener: (ev) => delete winL[ev],
    document: { addEventListener: (ev, f) => (docL[ev] = f) },
    invoke: (cmd, p) => {
      calls.push([cmd, p]);
      if (cmd === "term_scroll") { const sc = screens[p.sessionId]; sc.off = Math.min(TOTAL - ROWS, Math.max(0, sc.off + p.lines)); }
      if (cmd === "term_lines") return Promise.resolve([Math.max(p.hi, p.lo), Math.min(p.hi, p.lo)].map((k) => TOTAL - k));
      return Promise.resolve();
    },
  };
  new Function(...Object.keys(env), block)(...Object.values(env));
  const tick = (n = 1) => { while (n-- > 0 && raf.length) raf.shift()(); };
  const down = (id, y) => els[id].l.mousedown({ button: 0, clientY: y });
  const move = (y, buttons = 1) => winL.mousemove?.({ clientY: y, buttons });
  const up = () => { docL.mouseup(); tick(); };
  return scenario({ screens, calls, tick, down, move, up, scrolls: () => calls.filter((c) => c[0] === "term_scroll") });
}
const copied = (c) => c.calls.find((x) => x[0] === "term_lines")[1];
const lines = (p) => [TOTAL - Math.max(p.hi, p.lo), TOTAL - Math.min(p.hi, p.lo)];

// Para cima, mouse parado: copia do topo visível (181) até a âncora (300).
run((c) => {
  c.down("screen", 195); c.move(-50);
  while (c.screens.A.off < 100) c.tick();
  c.up();
  assert.deepStrictEqual(lines(copied(c)), [181, 300], "cima sem jitter");
});

// Para baixo, mouse parado: começa com o topo em 81 e copia até a base visível (200).
run((c) => {
  c.screens.A.off = 200;
  c.down("screen", 5); c.move(250);
  while (c.screens.A.off > 100) c.tick();
  c.up();
  assert.deepStrictEqual(lines(copied(c)), [81, 200], "baixo sem jitter");
});

// Soltar o botão para a rolagem; a cópia sai depois de soltar.
run((c) => {
  c.down("screen", 195); c.move(-50); c.tick(9);
  const n = c.scrolls().length; assert(n > 0);
  assert(!c.calls.some((x) => x[0] === "term_lines"), "não copia antes de soltar");
  c.up(); c.tick(30);
  assert.strictEqual(c.scrolls().length, n, "rolagem parou");
  assert(c.calls.some((x) => x[0] === "term_lines"), "copiou após soltar");
});

// Velocidade: 1 a 5 px da borda = passo 1; 140 px = passo 10.
for (const [d, k] of [[1, 1], [5, 1], [140, 10]]) run((c) => {
  c.down("screen", 195); c.move(-d); c.tick(3);
  assert.strictEqual(c.scrolls()[0][1].lines, k, `distância ${d}`);
});

// Sobe e volta para a linha 5 da tela: o foco segue o mouse.
run((c) => {
  c.down("screen", 195); c.move(-50); c.tick(30);
  c.move(45); // linha 5 (índice 4)
  const off = c.screens.A.off; c.up();
  assert.deepStrictEqual(lines(copied(c)), [TOTAL - (off + ROWS - 1 - 4), 300], "cima e volta");
});

// Painel dividido: arrastar no screen2 rola só a sessão B.
run((c) => {
  c.down("screen2", 195); c.move(-50); c.tick(9);
  assert(c.scrolls().length && c.scrolls().every((x) => x[1].sessionId === "B"));
  assert.strictEqual(c.screens.A.off, 0);
  c.up();
});

console.log("selection-scroll ok");
