export default async (h) => {
  const path = String.raw`S:\Projetos\Aurora`;
  // Card só existe para conexão conhecida (terminal.js registra em conns ao listar remotos).
  const result = await h.js(`const label = arguments[0];
    conns['remote-014'] = { name: 'Remoto 014', status: { state: 'ready' }, sessions: [], profiles: [] };
    const card = sessionItem('remote-014', {session_id:'014', label, state:'running'});
    const t = card.querySelector('.card-t').textContent; delete conns['remote-014']; return t`, path.replaceAll('\\', '\\\\'));
  h.eq(result, path, 'caminho no card remoto');
  console.log('014 caminho remoto:', result);
};
