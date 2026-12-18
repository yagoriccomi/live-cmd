const { test } = require('node:test');
const assert = require('node:assert/strict');
const { readFileSync } = require('node:fs');

const html = readFileSync(`${__dirname}/terminal.html`, 'utf8');

test('Configurações não exige botão para salvar agentes e perfis', () => {
  assert.equal(html.match(/id="(?:ag-prof-save|prof-save)"/g)?.length ?? 0, 0);
  for (const id of ['ag-prof-msg', 'prof-msg']) {
    assert.match(html, new RegExp(`<[^>]+role="status"[^>]+id="${id}"`));
  }
});

test('gravações não se sobrepõem; erro mantém o rascunho e permite nova tentativa', async () => {
  const autosave = require('./autosave');
  const status = { textContent: '' };
  let draft = 'primeiro';
  const attempts = [];
  const first = Promise.withResolvers();
  const save = autosave(status, async () => {
    attempts.push(draft);
    if (attempts.length === 1) return first.promise;
    if (attempts.length === 2) throw new Error('IO_ERROR');
    return 'Salvo';
  }, 0);
  const initial = save();
  await Promise.resolve();
  draft = 'intermediário';
  save();
  draft = 'último';
  const queued = save();
  assert.deepEqual(attempts, ['primeiro']);
  first.resolve('Salvo');
  await initial;
  assert.match(status.textContent, /Salvando/);
  await queued;
  assert.deepEqual(attempts, ['primeiro', 'último']);
  assert.match(status.textContent, /Não foi possível salvar/);
  assert.equal(draft, 'último');
  await save();
  assert.equal(status.textContent, 'Salvo');
});

test('debounce junta alterações seguidas numa gravação só', async () => {
  const autosave = require('./autosave');
  const status = { textContent: '' };
  let calls = 0;
  const save = autosave(status, async () => { calls++; return 'Salvo'; }, 30);
  save(); save(); const last = save();
  await new Promise((r) => setTimeout(r, 10));
  assert.equal(calls, 0);
  assert.match(status.textContent, /Salvando/);
  await last;
  assert.equal(calls, 1);
  assert.equal(status.textContent, 'Salvo');
});
