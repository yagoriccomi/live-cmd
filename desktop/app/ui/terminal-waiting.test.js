const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const { readFileSync, mkdtempSync, writeFileSync, rmSync } = require('node:fs');
const { join } = require('node:path');
const { pathToFileURL } = require('node:url');
const vm = require('node:vm');
const src = readFileSync(`${__dirname}/terminal.js`, 'utf8').replace(/\r\n/g, '\n');
const listeners = new Map(), pending = [];
const session = { session_id: 'fixture', label: 'Codex', agent: 'codex', state: 'running' };
function el(tag, cls, text) {
  return { cls, text, children: [], dataset: {}, classList: { add() {} }, setAttribute() {},
    append(...children) { this.children.push(...children); }, get firstChild() { return this.children[0]; } };
}
let mounted;
const ctx = vm.createContext({ LOCAL: 'local', active: null, dropCwds: {}, conns: { local: { profiles: [] } },
  $: id => { assert.equal(id, 'local-ul'); return { querySelectorAll: () => mounted.children.filter(x => x.dataset.waitingSid) }; },
  el, layoutOf: () => ({ badge: { fixture: 'manual' } }), BADGES: { manual: ['★', 'Manual'] },
  busy: new Set(['local/fixture']), actDot: () => el('span', 'new-output'), sessionKind: () => 'agent',
  agentIcon: () => el('span'), dropTarget() {}, sshGit: {},
  renderSidebar() { assert.fail('waiting não deve substituir o card remoto focado'); },
  listen: async (event, fn) => { listeners.set(event, fn); },
  invoke(cmd) { assert.equal(cmd, 'term_waiting'); return new Promise((resolve, reject) => pending.push({ resolve, reject })); },
});
function section(start, end) { return src.split(start)[1]?.split(end)[0] ?? ''; }
const card = 'function sessionItem(';
vm.runInContext(card + section(card, '// Menu do card') , ctx);
vm.runInContext(section('// Estado local de confirmação.\n', 'async function refresh(conn)'), ctx);
const render = () => vm.runInContext('sessionItem', ctx)('local', session);
function check(waiting) {
  const [b] = mounted.children;
  assert.equal(mounted.children.some(x => x.text === 'Possível pedido de confirmação' && !x.hidden), waiting);
  assert.equal(b.children[2].text, '★');
  assert.equal(b.children[3].cls, 'new-output');
}
const ids = ['fixture'];
const emit = (event, payload) => listeners.get(event)?.({ payload });
async function test() {
  mounted = render();
  await vm.runInContext('watchWaiting()', ctx);
  check(false);
  const event = waiting => emit('term-waiting', { session_id: 'fixture', waiting });
  const flush = () => new Promise(setImmediate);
  event(true);
  check(true);
  pending.shift().resolve({ complete: false, ids: [] });
  await flush();
  check(true);
  emit('term-conn', { conn: 'remote', state: 'connecting' });
  emit('term-waiting', { session_id: 'other', waiting: false });
  event('false');
  check(true);

  const ready = () => emit('term-conn', { conn: 'local', state: 'ready' });
  ready();
  pending.shift().reject(Error('EXPIRED'));
  await flush();
  check(true);
  ready();
  event(false);
  check(false);
  pending.shift().resolve({ complete: false, ids });
  await flush();
  check(false);
  ready();
  event(true);
  pending.shift().resolve({ complete: true, ids: [] });
  await flush();
  check(true);
  ready();
  pending.shift().resolve({ complete: true, ids: [] });
  await flush();
  check(false);

  ready();
  pending.shift().resolve({ complete: false, ids });
  await flush();
  check(true);
  ready();
  const old = pending.shift();
  emit('term-conn', { conn: 'local', state: 'connecting' });
  event(true);
  check(false);
  ready();
  pending.shift().resolve({ complete: false, ids: [] });
  old.resolve({ complete: true, ids });
  await flush();
  check(false);
  // Lista legada truncada (complete: false) não apaga aviso positivo omitido; só snapshot completo substitui.
  ready(); pending.shift().resolve({ complete: false, ids }); await flush(); check(true);
  ready(); pending.shift().resolve({ complete: false, ids: [] }); await flush(); check(true);
  ready(); pending.shift().resolve({ complete: true, ids: [] }); await flush(); check(false);
}
function browserTest(browser) {
  const dir = mkdtempSync(join(__dirname, '.waiting-browser-'));
  try {
    const page = join(dir, 'fixture.html');
    writeFileSync(page, `<!doctype html><meta charset=utf-8>
<link rel=stylesheet href=../style.css><link rel=stylesheet href=../aurora.css>
<body class=term-body><div class=term-layout><aside class=sidebar>
<ul id=local-ul></ul><ul id=remote-ul><li><button id=remote>Remoto</button></li></ul>
</aside><main></main></div><output id=result>incomplete</output>
<script>
const LOCAL = 'local', active = null, dropCwds = {}, sshGit = {}, busy = new Set();
const conns = { local: { profiles: [] } }, BADGES = { manual: ['★', 'Manual'] };
const $ = id => document.getElementById(id);
function el(tag, cls, text) { const n = document.createElement(tag); if (cls) n.className = cls; if (text != null) n.textContent = text; return n; }
const layoutOf = () => ({ badge: { fixture: 'manual' } });
const sessionKind = () => 'agent', agentIcon = () => el('span'), dropTarget = () => {};
const listeners = {};
const listen = async (name, fn) => { listeners[name] = fn; };
const invoke = async cmd => { if (cmd !== 'term_waiting') throw Error(cmd); return { complete: true, ids: [] }; };
function renderSidebar() { $('remote-ul').innerHTML = ''; }
${card + section(card, '// Menu do card')}
${section('// Estado local de confirmação.\n', 'async function refresh(conn)')}
(async () => {
  $('local-ul').append(sessionItem(LOCAL, { session_id: 'fixture', agent: 'codex', label: 'N'.repeat(128), cwd: 'C:/' + 'p'.repeat(160), state: 'running' }));
  const remote = $('remote'); remote.focus();
  await watchWaiting();
  listeners['term-waiting']({ payload: { session_id: 'fixture', waiting: true } });
  if (document.activeElement !== remote || !remote.isConnected) throw Error('foco remoto perdido');
  const notice = [...$('local-ul').querySelectorAll('span')].find(n => n.textContent === 'Possível pedido de confirmação');
  const badge = $('local-ul').querySelector('.badge-slot');
  const range = document.createRange(); if (notice) range.selectNodeContents(notice);
  const rect = notice?.getBoundingClientRect();
  const sidebar = document.querySelector('.sidebar').getBoundingClientRect();
  if (innerWidth !== 560 || innerHeight !== 360) throw Error('viewport ' + innerWidth + '×' + innerHeight);
  if (!rect?.height || rect.width < 65 || [...range.getClientRects()].some(r => r.left < sidebar.left || r.right > sidebar.right)) throw Error('aviso cortado');
  if (!badge?.getBoundingClientRect().width || badge.textContent !== '★') throw Error('badge invisível');
  $('result').textContent = 'PASS';
  parent.document.title = 'PASS';
})().catch(e => { parent.document.title = e.message; });
</script>`);
    const wrapper = join(dir, 'viewport.html');
    writeFileSync(wrapper, '<!doctype html><title>incomplete</title><iframe style="width:560px;height:360px;border:0" src="fixture.html"></iframe>');
    const run = spawnSync(browser, ['--headless', '--no-first-run', '--no-default-browser-check', '--disable-background-networking', '--disable-gpu', '--allow-file-access-from-files', `--user-data-dir=${join(dir, 'profile')}`, '--window-size=800,600', '--dump-dom', pathToFileURL(wrapper).href], { encoding: 'utf8', timeout: 30000 });
    if (run.error) throw run.error;
    assert.equal(run.status, 0, run.stderr);
    assert.equal(run.stdout.match(/<title>(.*?)<\/title>/)?.[1], 'PASS');
    console.log('067: navegador 560×360, aviso, badge e foco remoto OK');
  } finally { rmSync(dir, { recursive: true, force: true, maxRetries: 4 }); }
}
test().then(() => {
  console.log('067: card local sem attach, snapshot, eventos e reconexão OK');
  if (process.argv[2]) browserTest(process.argv[2]);
}).catch(err => { console.error(err); process.exitCode = 1; });
