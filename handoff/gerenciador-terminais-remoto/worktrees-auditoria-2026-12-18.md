# Auditoria das worktrees de agentes (2026-12-18)

Somente leitura. Base de comparação: `exec/fechamento-tickets-desktop`.

Método: para cada arquivo listado em `git status --short`, peguei as linhas que a própria worktree acrescentou (`git diff HEAD`, ou o arquivo inteiro se não rastreado) e contei quantas não aparecem literalmente no arquivo da branch ("ausentes"). Se ausentes=0, o arquivo é lixo, porque o conteúdo já foi integrado. A heurística é por linha: se uma linha foi reformatada na branch, ela conta como ausente. Por isso resíduo de 1 a 3 linhas costuma ser uma versão superada.

Classes: (a) já existe na branch; (b) build, log, tmp ou diagnóstico; (c) alteração real ausente; (c?) resíduo mínimo, provavelmente superado.

## Resumo

- Total: 67 worktrees, sem contar a principal.
- Limpas (sem `status`): 26. Destas, 8 foram criadas hoje e ficaram de fora: `a04668d5`, `a40da7b0`, `a7f00a6e`, `a885afde`, `abbdd82a`, `adbbc628`, `aef91cbe`, `afdee6f5`. As outras 18 estão limpas, integradas ou não: `a04abee7`, `a15e970d`, `a1b8d7c3`, `a2cffc3d`, `a31ea224`, `a4ff490c` (`exec/048-ssh-resize`), `a6b89d7b`, `a8995a07`, `a8d28983`, `ab07e93f`, `ab62bf5c`, `ab7cb71c`, `ac129b81`, `ac2dc9fe`, `ac68f5eb`, `accf632c`, `acd42dde`, `af805e92`. (`ac5b01cd` não conta como limpa: tem um diretório de diagnóstico, ver tabela.)
- Só lixo, classes a/b: 9.
- Resíduo mínimo (c?): 3.
- Alteração real (c): 29.

## Tabela (worktrees com alterações)

| worktree | branch | integrada? | arqs | classe | resumo do que falta na branch |
|---|---|---|---|---|---|
| a0e97036 | worktree-agent-a0e97036 | sim | 1 | c | client.rs: teste `icone_entre_dois_clientes_locais` |
| a1fff3e7 | worktree-agent-a1fff3e7 | sim | 3 | c | aurora/style.css: variante do `#local-new` vazio, `.badge-slot`, `.menu .m-row`; spec e2e `015-hierarquia.mjs` (curta) |
| a234a133 | worktree-agent-a234a133 | sim | 1 | c | client.rs: teste `ticket019_dois_clientes_iniciam_agente_com_padrao_do_host` |
| a2da02ce | worktree-agent-a2da02ce | sim | 1 | c | client.rs: mesmo teste ticket019, outra versão |
| a4358429 | worktree-agent-a4358429 | sim | 4 | c | F5 = `redraw()` em terminal.js, linha de atalhos em terminal.html; specs `022-f5.mjs` e `022-paginacao.mjs` |
| a443e74c | worktree-agent-a443e74c | sim | 1 | c | provider.rs: teste `icone_persiste_apos_reabrir_provider` |
| a4df8bb6 | worktree-agent-a4df8bb6 | não | 1 | a | `021-guia-divide.mjs` já está na branch |
| a503c1de | worktree-agent-a503c1de | sim | 1 | c | provider.rs: teste `autocomplete_host_em_perfil_temporario` |
| a6f6ce06 | worktree-agent-a6f6ce06 | sim | 1 | c | settings.rs: teste `ciclo_de_shells` |
| a72012ad | worktree-agent-a72012ad | sim | 6 | a | files/xhist/terminal já integrados |
| a7540549 | worktree-agent-a7540549 | sim | 7 | a | tudo já integrado |
| a7a0507a | worktree-agent-a7a0507a | sim | 3 | c | item de menu "Renomear" com F2 e ícone em terminal.js; ajuste na spec 065 |
| a7fdc6ca | worktree-agent-a7fdc6ca | sim | 2 | a | selection-scroll.test.js e terminal.js já integrados |
| a8011432 | worktree-agent-a8011432 | não | 1 | a | `021-guia-divide.mjs` já está na branch |
| a8067f44 | worktree-agent-a8067f44 | sim | 1 | b | `test-menu016.mjs` avulso na raiz (sonda) |
| a833f65b | worktree-agent-a833f65b | não | 1 | b | `e2e/probe021.mjs` (sonda) |
| a94f8fa4 | worktree-agent-a94f8fa4 | sim | 6 | c | fixture remote-014 em `014-aurora.mjs`; tokens `--r-*`, `.menu .m-row` e `#local-new` em CSS; padding de files.html; botão "Adicionar shell"; `015-hierarquia.mjs` com medição por screenshot |
| a9767002 | worktree-agent-a9767002 | sim | 1 | c | lib.rs: `LATENCY_LOOPBACK` thread_local, PeerConnection em loopback para teste de latência |
| a9894060 | worktree-agent-a9894060 | sim | 3 | c | term.rs: `slice()` da seleção para cópia; terminal.js com `paintDrag` e padding; `terminal-copy.test.js` |
| a98dc8b9 | worktree-agent-a98dc8b9 | sim | 1 | c | spec `066-selecao-rola.mjs` reescrita (seleção antes da cópia) |
| a9e3b26d | worktree-agent-a9e3b26d | sim | 3 | c | F5 = `redraw()`, atalhos; `022-f5.mjs` |
| aa137d68 | worktree-agent-aa137d68 | sim | 2 | c | 066 reescrita; terminal.js com foco da seleção ao rolar e banner "Seleção copiada." |
| aaf00509 | worktree-agent-aaf00509 | sim | 1 | a | migr_chat.rs idêntico |
| ab39f648 | worktree-agent-ab39f648 | sim | 5 | c | CSS `#local-new` e `.m-row`; "Adicionar shell"; `015-hierarquia.mjs`; diretório `audit015/` (b) |
| ab8f286d | worktree-agent-ab8f286d | sim | 3 | c | comentários de contenção 057 em lib.rs/migr.rs; script `scripts/check-contencao-057.sh` |
| ab95c53c | exec/testes-instaveis | sim | 1 | c | client.rs: descarta a fila enfileirada durante a queda, só na reconexão |
| aba233a0 | worktree-agent-aba233a0 | sim | 1 | c | lib.rs: PeerConnection em loopback (variante sem thread_local) |
| abbe3cbc | worktree-agent-abbe3cbc | sim | 2 | c | F5 = `redraw()`; `022-f5.mjs` (versão curta) |
| abe07fa3 | worktree-agent-abe07fa3 | sim | 5 | c | F5, roda do mouse sem Ctrl; `022-wheel.test.mjs`, `022-f5.mjs`, `022-paginacao.mjs` |
| ac5b01cd | worktree-agent-ac5b01cd | não | 1 dir | b | `diag021-Ithxmp/` (diagnóstico) |
| ad740d13 | exec/015-autosalvar-ajustes | sim | 7 | c | `autosave.js` serializado (resposta antiga não sobrescreve), `change`, `saveAgents`; `--grad` por tema em aurora.css; gradiente do `.btn-primary` |
| adab00b9 | worktree-agent-adab00b9 | sim | 6 | c | igual a a94f8fa4 (variante) |
| add103f0 | worktree-agent-add103f0 | sim | 1 | c | lib.rs: `LATENCY_LOOPBACK` (variante) |
| ade2a47f | worktree-agent-ade2a47f | sim | 5 | c | F5, listener `wheel`; `022-f5`, `022-paginacao`, `022-wheel.test.mjs` |
| ae321f08 | worktree-agent-ae321f08 | sim | 8 | c | igual ao grupo 014/015; `audit-once.mjs` (cópia do robô E2E, b); `build-check.log` e `build015.log` (b) |
| ae3e191b | worktree-agent-ae3e191b | sim | 3 | c? | só 2 linhas de recorte em `terminal-icons.test.cjs`; o resto já está integrado |
| aeb4a97b | worktree-agent-aeb4a97b | sim | 4 | c | `tauri.bundle.conf.json`: `"installerIcon": "icons/icon.ico"`; 3 logs (b) |
| aeefbb01 | worktree-agent-aeefbb01 | não | 1 | c | `014-contraste.mjs`: amostragem de contraste real do WebView2 |
| afb37fb0 | worktree-agent-afb37fb0 | sim | 7 | c? | `CAPS` [15] e fixture c3-extras com `layout_get`, variante da lista; mobile já integrado |
| afd5137f | worktree-agent-afd5137f | sim | 1 | c | lib.rs: `LATENCY_LOOPBACK` (variante) |
| afe4c67d | worktree-agent-afe4c67d | sim | 4 | c? | term.rs: 1 linha (`set_size` com `hint.clear()`); o resto já está integrado |

## Grupos de alterações reais (para decidir)

1. Testes Rust não integrados: a0e97036, a234a133/a2da02ce (ticket019), a443e74c, a503c1de, a6f6ce06.
2. Teste de latência em loopback (`LATENCY_LOOPBACK`) em lib.rs: a9767002, aba233a0, add103f0, afd5137f. São 4 variantes concorrentes.
3. F5 redesenha, roda do mouse e paginação (ticket 022): a4358429, a9e3b26d, abbe3cbc, abe07fa3, ade2a47f.
4. Hierarquia visual e Aurora (tickets 014/015): a1fff3e7, a94f8fa4, ab39f648, adab00b9, ae321f08, aeefbb01.
5. Seleção e cópia (066): a9894060, a98dc8b9, aa137d68, a7a0507a.
6. Itens isolados: ab95c53c (fila na reconexão), ab8f286d (script de contenção 057), ad740d13 (autosave serializado e gradientes), aeb4a97b (`installerIcon`).
