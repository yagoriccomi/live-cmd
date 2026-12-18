const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');
const path = require('node:path');
const source = fs.readFileSync(path.join(__dirname, 'terminal.js'), 'utf8');
const iconCode = source.slice(source.indexOf('const KIND_ICON'), source.indexOf('// Menu do card'));
const connCode = source.slice(source.indexOf('listen("term-conn", async'), source.indexOf('// ---------- Teclado ----------'));
const document = { activeElement: null, contains: node => [...elements.values()].includes(node) };
const el = (_, className, textContent) => ({
  className, textContent, style: {}, dataset: {}, classList: { add() {} }, children: [], setAttribute() {}, removeAttribute() {}, addEventListener() {},
  focus() { document.activeElement = this; },
  keydown(event) { this.onkeydown?.(event); this.parentElement?.keydown(event); },
  querySelectorAll(selector) {
    return this.children.flatMap(node => [
      ...(node.className === selector.slice(1) ? [node] : []), ...node.querySelectorAll(selector),
    ]);
  },
  replaceChildren(...nodes) {
    for (let node = document.activeElement; node; node = node.parentElement) {
      if (node.parentElement === this) { document.activeElement = null; break; }
    }
    for (const node of this.children) node.parentElement = null;
    this.children = []; this.append(...nodes);
  },
  append(...nodes) {
    for (const node of nodes) node.parentElement = this;
    this.children.push(...nodes); this.firstChild = this.children[0];
  },
});
const agentsCode = fs.readFileSync(path.join(__dirname, 'autosave.js'), 'utf8')
  + fs.readFileSync(path.join(__dirname, 'agents.js'), 'utf8').split('// Formulário "Novo agente"')[0];
const elements = new Map();
const $ = id => {
  if (id.startsWith('ag-prof-')) return null;
  if (!elements.has(id)) {
    const node = Object.assign(el(), { hidden: true });
    elements.set(id, node);
    if (id.startsWith('ag-')) $('agents-panel').append(node);
  }
  return elements.get(id);
};
const requests = [];
const conns = Object.fromEntries(['a', 'b', 'c'].map(id => [id, {status: {state: 'ready'}}]));
const ctx = vm.createContext({
  el, conns, LOCAL: 'local', remoteOrder: ['a', 'b', 'c', 'd'], active: null, adding: null,
  dropCwds: {}, layoutOf: () => ({badge: {}}), BADGES: {}, busy: new Set(), dropTarget() {},
  $, document, window: { __TAURI__: { event: { listen() {} } } }, setTimeout() {},
  invoke(cmd, args) {
    if (cmd === 'agent_list') return Promise.resolve({ online: true, groups: [{ sessions: [
      { agent: 'codex', session_id: 'history-only', status: 'encerrada' },
    ] }] });
    assert.equal(cmd, 'agent_icon_get');
    return new Promise((resolve, reject) => requests.push({...args, resolve, reject}));
  },
  listen(_, cb) { ctx.connection = (conn, state) => cb({payload: {conn, state}}); },
  refresh() {}, size: () => ({}), allRecs: () => [], localStartup: null, resumeTabs() {},
  renderSidebar() {}, updateBanner() {},
});
vm.runInContext(`${iconCode}\n${connCode}\nthis.card = sessionItem;`, ctx);
const icon = (conn, agent = 'codex') => ctx.card(conn, {session_id: 'same', label: 'Codex', agent}).firstChild.firstChild.firstChild;
const display = node => node.style.backgroundImage;
const tick = () => new Promise(resolve => setImmediate(resolve));
const take = conn => {
  const req = requests.shift();
  assert.equal(req?.conn, conn, `consulta de ícone esperada para ${conn}`);
  assert.equal(req.agent, 'codex');
  return req;
};
const reconnect = async conn => {
  await ctx.connection(conn, 'closed');
  await ctx.connection(conn, 'ready');
};
const image = n => `data:image/webp;base64,YQ${n}=`;
const url = value => `url("${value}")`;

(async () => {
  const a = icon('a'), b = icon('b');
  take('a').resolve(image(1));
  take('b').resolve(image(2));
  await tick();
  assert.equal(display(a), url(image(1)));
  assert.equal(display(b), url(image(2)));

  await reconnect('a');
  const changed = icon('a');
  take('a').resolve(image(3));
  await tick();
  assert.equal(display(changed), url(image(3)));
  assert.equal(display(icon('b')), url(image(2)));

  await reconnect('a');
  const failed = icon('a');
  take('a').reject(new Error('offline'));
  await tick();
  assert.equal(display(failed), url(image(3)));

  await reconnect('a');
  const stale = icon('a'), delayed = take('a');
  await reconnect('a');
  const removed = icon('a');
  take('a').resolve(null);
  await tick();
  delayed.resolve(image(4));
  await tick();
  assert.equal(display(stale), url(image(3)));
  assert.equal(display(removed), url('agentes/codex.svg'));
  assert.equal(display(icon('a')), url('agentes/codex.svg'));

  // Resposta atrasada sem novo desenho no meio: não pode virar o ícone inicial da época seguinte.
  await reconnect('a');
  icon('a'); const late = take('a');
  await reconnect('a');
  late.resolve(image(12));
  await tick();
  assert.equal(display(icon('a')), url('agentes/codex.svg'), 'resposta de época antiga descartada');
  take('a').resolve(null);
  await tick();
  assert.equal(display(icon('a', null)), url('agentes/codex.svg'));
  assert.equal(display(icon('b')), url(image(2)));
  assert.equal(requests.length, 0);

  // Esquecer o PC (removeRemote apaga conns[id]) e parear de novo: a época não pode recomeçar e colidir.
  const forget = async () => { delete conns.d; conns.d = {status: {state: 'closed'}}; await ctx.connection('d', 'ready'); };
  conns.d = {status: {state: 'closed'}};
  await ctx.connection('d', 'ready');
  const first = icon('d');
  take('d').resolve(image(11));
  await tick();
  assert.equal(display(first), url(image(11)));
  await forget();
  icon('d'); const oldReq = take('d');
  await forget();
  const repaired = icon('d');
  take('d').resolve(image(9));
  await tick();
  oldReq.resolve(image(10));
  await tick();
  assert.equal(display(repaired), url(image(9)));
  assert.equal(display(icon('d')), url(image(9)));
  assert.equal(requests.length, 0);

  // Mesmo contrato de invalidação usado após agent_icon_set em agents.js.
  vm.runInContext('agentIcons.delete("a|codex")', ctx);
  const edited = icon('a');
  take('a').resolve(image(5));
  await tick();
  assert.equal(display(edited), url(image(5)));

  conns.local = { name: 'Local', status: { state: 'ready' } };
  vm.runInContext(agentsCode, ctx);
  $('nav-agents').focus();
  $('nav-agents').onclick();
  await tick();
  take('local').resolve(null);
  $('ag-conn').value = 'b';
  $('ag-conn').onchange();
  await tick();
  const panelButton = () => $('ag-list').firstChild.firstChild.children[1];
  const panelIcon = () => panelButton().firstChild;
  assert.equal(display(panelIcon()), url(image(2)));
  const focused = panelButton();
  focused.focus();
  await reconnect('b');
  assert.ok(document.activeElement === focused && panelButton() === focused,
    'reconectar conserva o botão do ícone e seu foco');
  const sidebarIcon = icon('b');
  take('b').resolve(image(8));
  await tick();
  assert.equal(display(panelIcon()), url(image(8)));
  assert.equal(display(sidebarIcon), url(image(8)));
  focused.keydown({ key: 'Escape', preventDefault() {} });
  assert.equal($('agents-panel').hidden, true);
  assert.equal(document.activeElement, $('nav-agents'));
  $('nav-agents').onclick();
  // Nenhum card de terminal foi aberto para c: só a sessão salva em agent_list.
  $('ag-conn').value = 'c';
  $('ag-conn').onchange();
  await tick();
  take('c').resolve(image(2));
  await tick();
  await reconnect('c');
  take('c').resolve(image(6));
  await tick();
  assert.equal(display(panelIcon()), url(image(6)));

  await reconnect('c');
  const delayedPanel = take('c');
  assert.equal(display(panelIcon()), url(image(6)));
  await reconnect('c');
  take('c').reject(new Error('offline'));
  await tick();
  delayedPanel.resolve(image(7));
  await tick();
  assert.equal(display(panelIcon()), url(image(6)));

  await reconnect('c');
  take('c').resolve(null);
  await tick();
  assert.equal(display(panelIcon()), url('agentes/codex.svg'));
  assert.equal(display(icon('b')), url(image(8)));
  assert.equal(requests.length, 0);
  assert.equal($('agents-panel').hidden, false);
  console.log('068: isolamento, reconexão, falha, atraso, inferência e invalidação OK');
})().catch(error => { console.error(error); process.exitCode = 1; });
