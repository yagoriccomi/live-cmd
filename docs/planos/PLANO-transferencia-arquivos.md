# PLANO DE EXECUÇÃO — transferencia-arquivos

| Campo | Valor |
|---|---|
| **Tarefa** | `transferencia-arquivos` (tickets 029–035) |
| **Origem** | descrição livre + `docs/planos/SPEC-transferencia-arquivos.md` |
| **Tipo** | História |
| **Modo de execução** | Loop (sem confirmação) |
| **Data** | 2026-11-28 |
| **Branch** | `feat/transferencia-arquivos` (worktree `S:\Projetos\live-cmd-xfer`, a partir de `46ab573`) |

## 1. Enunciado Canônico

- **Problema:** o desktop só envia um arquivo por vez, inteiro na memória, sem progresso, retomada, pasta, explorador nem download. live-cmd e SSH seguem caminhos diferentes.
- **Resultado esperado:** uma interface única de transferência (listar, enviar, baixar, criar pasta, progresso, cancelar, retomar) usada pela árvore lateral, pelo explorador, pelo soltar no terminal, pelo Ctrl+clique remoto e pelo histórico, igual em live-cmd, SSH e terminal local.
- **Como validar:** `cargo test` no app e no host (testes novos de faixas, compressão por extensão, `free_name`, zstd+SHA, retomada com bloco alterado, SFTP contra mock), `node --test ui/*.test.js` e os E2E novos em `desktop/app/e2e/specs`.

## 2. Escopo

**Vou fazer:** tickets 029, 030, 031, 032, 033, 034, 035, nesta ordem de dependência.

**NÃO vou fazer:**
- App do celular (decisão do dono: só desktop).
- Agente instalado no servidor, `scp`, fallback por shell para transferência (D2: sem SFTP não envia).
- Merge, release, push sem aprovação.

## 3. Premissas Assumidas

| # | Premissa | Por quê | Se estiver errada… |
|---|---|---|---|
| P1 | SFTP no SSH via `ssh.exe -s sftp` com um cliente SFTP em Rust sobre stdin/stdout do processo (crate `russh-sftp`, que aceita qualquer `AsyncRead+AsyncWrite`). | Spec; sem rede própria, mesma chave e `BatchMode`. | Trocar por cliente SFTP v3 mínimo próprio (só open/read/write/stat/readdir/mkdir/rename/remove). |
| P2 | O `ssh::put` atual (exec + PowerShell) continua só para o print (Ctrl+V de imagem); arquivo arrastado passa a ir por SFTP. | D2 vale para "soltar arquivo"; print é recurso já entregue (v0.2.5). | Migrar o print para SFTP também. |
| P3 | Terminal local usa o sistema de arquivos direto (`std::fs`), sem passar pelo host. | Mesmo PC; D4. | — |
| P4 | Progresso por evento Tauri `xfer` (`{job, state, done, total, name, final_path?, error?}`), estados `queued|running|done|error|canceled`. | Padrão dos eventos já emitidos (`term-cwd`). | Ajustar a UI. |
| P5 | zstd no live-cmd fica atrás de `encoding` opcional; host antigo recusaria o campo, então o cliente só o manda se o host anunciar a cap `zstd`. | Spec §Compressão. | — |
| P6 | Histórico em `<data_dir>/xfer-history.jsonl`, uma linha por transferência concluída, com `host_key`. | Padrão do `history.jsonl`. | — |

## 4. Decisão Visual

- **Superfície visual:** sim (árvore lateral, janela do explorador, fila, histórico).
- **Referência:** `docs/prototipos/transferencia-arquivos.html` e os tokens de `ui/style.css`/`aurora.css`.

## 5. Terreno

| Arquivo | Papel hoje | O que muda |
|---|---|---|
| `desktop/src/files.rs` | C4 host: `fs_list`, upload/download em chunks, resume, staging | `encoding: "zstd"` opcional (032) |
| `desktop/src/client.rs` | `Client::upload`, arquivo inteiro na memória | streaming, download, lista, resume, progresso |
| `desktop/app/src/ssh.rs` | `exec`/`put` | SFTP sobre `ssh.exe -s sftp` |
| `desktop/app/src/xfer.rs` | — | **novo**: interface única + comandos Tauri `xfer_*` + fila |
| `desktop/app/src/term.rs` | `term_upload` | passa a usar `xfer` |
| `desktop/app/ui/terminal.js` | drop, Ctrl+clique, `KEYS`, layout | árvore, Ctrl+Shift+E, drop pela fila, Ctrl+clique remoto |
| `desktop/app/ui/links.js` | regex URL + `C:\` | aceita `/…` absoluto |
| `desktop/app/ui/tree.js` | — | **novo**: árvore lateral |
| `desktop/app/ui/files.html`/`files.js` | — | **novo**: janela do explorador + fila + histórico |

## 6. Contrato comum (todas as fatias seguem)

Alvo de uma aba: `tab = { conn, sid, ssh: {user,host,port} | null }`. `conn == "local"` sem `ssh` = este PC.

Comandos Tauri (em `xfer.rs`):
- `xfer_list(tab, path) -> { path, entries: [{ name, dir, size, mtime }] }`. Erro `NO_SFTP` quando o SSH não tem SFTP.
- `xfer_mkdir(tab, path) -> ()`
- `xfer_upload(tab, local, remote_dir) -> job` (arquivo ou pasta; pasta vira ZIP)
- `xfer_download(tab, remote, local_dir) -> job`
- `xfer_cancel(job) -> ()`
- `xfer_history(host_key) -> [..]`
- `xfer_open_remote(tab, remote) -> { path, opened: bool }` (034)
- Evento `xfer`: `{ job, state, done, total, name, final_path?, error? }`.

## 7. Fatias

| # | Ticket | Fatia | Nível | Depende | Estado |
|---|---|---|---|---|---|
| F1 | 029 | `xfer.rs` + SFTP + local fs + streaming/resume live-cmd + evento `xfer` | alto | — | feito (SFTP v3 próprio em `sftp.rs`, sem `russh-sftp`/tokio; live-cmd: extração de pasta, `fs_mkdir` e retomada de upload entregues na F4) |
| F2 | 033 | árvore lateral + Ctrl+Shift+E + `@caminho` + regex POSIX (sobre o contrato) | médio | contrato | feito (UI; E2E 085 escrito, aguarda backend) |
| F3 | 030 | soltar no terminal pela fila (`archives`, escolher pasta sem cwd, `NO_SFTP`) | médio | F1 | feito (E2E 086 local; remoto, escolher pasta e NO_SFTP sem E2E) |
| F4 | 032 | faixas configuráveis, zstd seletivo, `-C`, limite de banda, bloco alterado | alto | F1 | feito (f713b7e, 59fb20b, abee8f1, 5e78936): faixas, extensões, `-C`, banda, bloco alterado SSH; live-cmd com `encoding: "zstd"` por chunk (SHA do original), `fs_mkdir`, `kind: "folder_zip"` extraído no host sem sobrescrever e recusando zip-slip, tudo atrás das caps `zstd`/`fs_mkdir`/`unzip`; retomada de upload no `xfer_upload` |
| F5 | 031 | janela do explorador (2 colunas, fila) | médio | F1 | feito (E2E 087; follow-ups: terminal ouvir `xfer-mention`, pasta para live-cmd vira .zip) |
| F6 | 034 | Ctrl+clique remoto + limpeza de temporários | médio | F1 | feito (teste Rust; abrir remoto sem E2E, falta host) |
| F7 | 035 | histórico por máquina | médio | F1, F5 | feito (`xhist.rs`, testes Rust) |

## 8. Plano de Testes

| Nível | O que cobre | Falha coberta |
|---|---|---|
| Unidade (Rust) | faixas, compressão por extensão, `free_name`, zstd+SHA, retomada, SFTP mock, offset > 64 GiB | bloco alterado, SHA divergente, sem espaço, sem SFTP |
| Unidade (JS) | `linkAt` POSIX, `@caminho` relativo/absoluto/aspas/controle | nome com `\n` |
| E2E | árvore, drop, explorador, Ctrl+clique, histórico | aviso `NO_SFTP` |

**Comandos:** `cargo test` em `desktop` e `desktop/app`; `node --test desktop/app/ui`; `npm test` em `desktop/app/e2e`.

## 9. Riscos e Rollback

| Risco | Prob. | Impacto | Mitigação |
|---|---|---|---|
| `russh-sftp` não roda sobre pipes do `ssh.exe` | Média | F1 atrasa | P1: cliente SFTP v3 mínimo |
| Conflito com mudanças não commitadas em `main` worktree | Média | merge manual | worktree separada; rebase no fim |

**Rollback:** reverter os commits da branch.

## 10. Definição de Pronto

- [ ] F1–F7 executadas
- [ ] Critérios de aceite dos tickets 029–035
- [ ] `cargo test` e `node --test` passam
- [ ] E2E novos passam
- [ ] `docs/planos/ENTREGA-transferencia-arquivos.md`
- [ ] PR aberto (não mergeado)
