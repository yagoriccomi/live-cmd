const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');
const { runInNewContext } = require('node:vm');
const { join } = require('node:path');

async function test() {
  const elements = new Map();
  function element() {
    const children = new Map();
    return {
      insertAdjacentHTML() {}, setAttribute() {},
      replaceChildren(...items) { this.items = items; },
      querySelector(key) {
        if (!children.has(key)) children.set(key, element());
        return children.get(key);
      },
    };
  }
  const loads = [];
  const invoke = async (cmd, args) => {
    if (cmd !== 'xfer_list') return null;
    loads.push(args.path);
    return { path: args.path ?? '/exemplo', entries: [{ name: 'pasta', dir: true }] };
  };
  const document = {
    createElement: element,
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, element());
      return elements.get(id);
    },
  };
  runInNewContext(readFileSync(join(__dirname, 'files.js'), 'utf8'), {
    document, window: { XFER: { tab: { conn: 'synthetic' }, key: 'synthetic' },
      __TAURI__: { core: { invoke }, event: { listen() {} } } },
  });
  await new Promise(setImmediate);
  const column = elements.get('R');
  const input = column.querySelector('input');
  const [item] = column.querySelector('ul').items;
  loads.length = 0;
  for (const [name, target] of [['Caminho', input], ['Item', item]]) {
    for (const [key, shiftKey] of [['Tab', false], ['Tab', true], ['Escape', false]]) {
      assert.notStrictEqual(target.onkeydown({ key, shiftKey }), false,
        `${name}: ${shiftKey ? 'Shift+' : ''}${key} não deve cancelar a ação padrão`);
    }
  }
  assert.deepEqual(loads, []);
  await input.onkeydown({ key: 'Enter' });
  await item.onkeydown({ key: 'Enter' });
  assert.deepEqual(loads, ['/exemplo', '/exemplo/pasta']);
}

async function testWindowBar() {
  const read = (path) => readFileSync(join(__dirname, path), 'utf8');
  const html = read('terminal.html');
  const js = read('terminal.js');
  assert.match(html, /<header class="titlebar"[^>]*>[\s\S]*?id="tb-files"[\s\S]*?<\/header>/,
    'Arquivos deve estar na barra da janela');
  const button = {};
  const calls = [];
  const tabs = [{ key: 'a', conn: 'peer', sid: 'left', split: { conn: 'local', sid: 'right' } }];
  const ssh = { id: 'mock-ssh' };
  const context = {
    tabs, active: 'a', focusPane: 1, LOCAL: 'local',
    conns: { local: { sessions: [{ session_id: 'right', ssh }] }, peer: { sessions: [{ session_id: 'left', git: { root: 'P:/projeto' }, cwd: 'P:/projeto/sub' }] } },
    sshGit: { 'local/right': { root: '/srv/repo' } }, dropCwds: {},
    $: () => button, invoke: async (...args) => calls.push(args),
  };
  runInNewContext([
    js.match(/^const activeTab = .*$/m)?.[0],
    js.match(/^function target\(\) \{[\s\S]*?^\}/m)?.[0],
    js.match(/^const sshOf = .*$/m)?.[0],
    js.match(/^const xferTab = .*$/m)?.[0],
    js.match(/^function openFiles\(.*\) \{[\s\S]*?^\}/m)?.[0],
    js.match(/^\$\("tb-files"\)\.onclick = .*$/m)?.[0],
  ].join('\n'), context);
  assert.equal(typeof button.onclick, 'function', 'Botão Arquivos deve responder ao clique');
  await button.onclick();
  context.focusPane = 0;
  await button.onclick();
  context.active = null;
  await button.onclick();
  assert.deepEqual(JSON.parse(JSON.stringify(calls)), [
    ['xfer_window', { tab: { conn: 'local', sid: 'right', ssh }, start: '/srv/repo' }],
    ['xfer_window', { tab: { conn: 'peer', sid: 'left', ssh: null }, start: 'P:/projeto' }],
  ]);
  // Sem raiz git: pasta atual (OSC 7 vence o cwd do host); SSH só aceita a pasta remota do OSC 7.
  calls.length = 0;
  const peer = context.conns.peer.sessions[0], local = context.conns.local.sessions[0];
  delete peer.git;
  await context.openFiles({ conn: 'peer', sid: 'left' });
  context.dropCwds['peer/left'] = 'P:/osc7';
  await context.openFiles({ conn: 'peer', sid: 'left' });
  context.sshGit['local/right'] = null; local.cwd = 'C:/local-nao-usar';
  await context.openFiles({ conn: 'local', sid: 'right' });
  context.dropCwds['local/right'] = '/srv/atual';
  await context.openFiles({ conn: 'local', sid: 'right' });
  assert.deepEqual(calls.map(([, a]) => a.start), ['P:/projeto/sub', 'P:/osc7', null, '/srv/atual']);
  assert.match(js, /\["Arquivos…", \(\) => openFiles\(\{ conn, sid: s\.session_id \}\)/,
    'Menu Arquivos… do card deve usar openFiles');
  assert.match(read('../src/xhist.rs'), /\.min_inner_size\(560\.0, 360\.0\)/);
}

async function testStartPrecedence() {
  const src = readFileSync(join(__dirname, 'files.js'), 'utf8');
  for (const [last, want] of [[null, 'P:/projeto'], ['P:/salva', 'P:/salva']]) {
    const loads = [];
    const el = () => { const m = new Map(); return { insertAdjacentHTML() {}, setAttribute() {}, replaceChildren() {},
      querySelector(k) { if (!m.has(k)) m.set(k, el()); return m.get(k); } }; };
    const ids = new Map();
    const invoke = async (cmd, a) => cmd === 'xfer_last_dir' ? last
      : cmd === 'xfer_list' ? (a.tab.conn === 'peer' && loads.push(a.path), { path: a.path, entries: [] }) : null;
    runInNewContext(src, { document: { createElement: el, getElementById: (i) => ids.get(i) || ids.set(i, el()).get(i) },
      window: { XFER: { tab: { conn: 'peer' }, key: 'peer', start: 'P:/projeto' }, __TAURI__: { core: { invoke }, event: { listen() {} } } } });
    await new Promise(setImmediate); await new Promise(setImmediate);
    assert.deepEqual(loads, [want], `última salva=${last}`);
  }
}

test().then(testWindowBar).then(testStartPrecedence).catch(error => { console.error(error); process.exitCode = 1; });
