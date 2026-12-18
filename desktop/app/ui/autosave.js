// Debounce de `ms` (0 = imediato) e fila: uma resposta antiga nunca substitui o rascunho nem seu estado.
function autosave(status, save, ms = 500) {
  let revision = 0;
  let pending = Promise.resolve();
  const run = (current) => pending = pending.then(async () => {
    if (current !== revision) return;
    let message;
    try {
      message = await save();
    } catch {
      message = 'Não foi possível salvar. Campos mantidos; altere um campo para tentar novamente.';
    }
    if (current === revision) status.textContent = message;
  });
  return () => {
    const current = ++revision;
    status.textContent = 'Salvando alterações…';
    if (!ms) return run(current);
    return new Promise((r) => setTimeout(r, ms)).then(() => (current === revision ? run(current) : pending));
  };
}

if (typeof module !== 'undefined') module.exports = autosave;
