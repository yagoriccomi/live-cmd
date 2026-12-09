export default async (h) => {
  const path = String.raw`S:\Projetos\Aurora`;
  const result = await h.js(`const label = arguments[0];
    const card = sessionItem('remote-014', {session_id:'014', label, state:'running'});
    return card.querySelector('.card-t').textContent`, path.replaceAll('\\', '\\\\'));
  h.eq(result, path, 'caminho no card remoto');
  console.log('014 caminho remoto:', result);
};
