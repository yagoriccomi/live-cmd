import { randomUUID } from 'node:crypto';

export default async (h) => {
  const sid = await h.js(`return (async () => {
    const old = new Set(conns[LOCAL].sessions.map(s => s.session_id));
    const profile = conns[LOCAL].profiles.find(p => /powershell|pwsh/i.test(p.label));
    if (!profile) throw Error('perfil PowerShell ausente');
    await newSession(LOCAL, profile);
    const t = activeTab();
    if (!t || t.conn !== LOCAL || old.has(t.sid)) throw Error('sessão nova não identificada');
    return t.sid;
  })()`);
  const card = `document.querySelector('#local-ul button[data-key="' + CSS.escape(LOCAL + '/' + arguments[0]) + '"]')`;
  const title = name => h.until(`return ${card}?.querySelector('.card-t')?.textContent === arguments[1]`, 15000, sid, name);
  const cd = async path => {
    const marker = randomUUID().slice(0, 8);
    const command = `Set-Location '${path}' -ErrorAction Stop; Write-Output ('${marker}' + (Get-Location).Path)\r`;
    await h.js(`return invoke('term_input', { conn: LOCAL, sessionId: arguments[0], data: arguments[1] })`, sid, command);
    console.log(`term_input aceito: ${sid} ${path}`);
    await h.until(`return activeTab()?.sid === arguments[0] && rowsEl().some(r => r.textContent.trim() === arguments[1])`, 15000, sid, marker + path);
    console.log(`cwd confirmado no shell: ${path}`);
    await h.until(`return dropCwds[LOCAL + '/' + arguments[0]] === arguments[1]`, 15000, sid, path);
    console.log(`term-cwd recebido: ${path}`);
  };
  await cd('C:\\Windows');
  await title('Windows');
  await h.js(`${card}.querySelector('.card-t').dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))`, sid);
  await h.js(`const i = ${card}.closest('li').querySelector('input.rename'); i.value = 'PowerShell'; i.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))`, sid);
  await title('PowerShell');
  await h.until(`return ${card}?.querySelector('.card-s')?.textContent === arguments[1]`, 15000, sid, 'C:\\Windows');
  await cd('C:\\Windows\\System32');
  await h.until(`return ${card}?.querySelector('.card-s')?.textContent === arguments[1]`, 15000, sid, 'C:\\Windows\\System32');
  await title('PowerShell');
};
