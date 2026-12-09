import rename from './069-rename-nome-card.mjs';

export default async (h) => {
  await h.js(`newSession(LOCAL)`);
  await h.until(`return activeTab()?.sid && rowsEl().some(r => />/.test(r.textContent))`, 15000);
  const cd = path => h.js(`const t = activeTab(); invoke('term_input', { conn: t.conn, sessionId: t.sid, data: arguments[0] })`, `cd ${path}\r`);
  await cd('C:\\Windows');
  await h.until(`return document.querySelector('#local-ul .card-t')?.textContent === 'Windows'`, 15000);
  await rename(h);
  await cd('C:\\Windows\\System32');
  await h.until(`return document.querySelector('#local-ul [data-key]')?.textContent.includes('System32') && document.querySelector('#local-ul .card-t')?.textContent === 'nome-e2e'`, 15000);
};
