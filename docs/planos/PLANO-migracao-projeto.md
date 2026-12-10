# PLANO DE EXECUÇÃO — migracao-projeto

| Campo | Valor |
|---|---|
| **Tarefa** | `migracao-projeto` (ticket 053, filhos 054–060) |
| **Origem** | `tickets/053-migrar-projeto-entre-pcs.md` + `docs/planos/SPEC-migracao-projeto.md` |
| **Data** | 2026-12-09 |
| **Mapa** | `tickets/mapa-migracao-projeto.md` |

## 1. Enunciado

- **Problema:** não há como levar um projeto inteiro (com `.git`, worktrees e não versionados) e o chat atual para outro PC e trazer de volta.
- **Resultado:** a ação "Migrar projeto…" do app faz a ida e a volta pelo `file-channel`. Ela tem staging, troca atômica com diário e backup, e retoma depois de queda.
- **Como validar:** `cargo test` em `desktop` (U1–U10, I1–I5), E2E da tela e roteiro S1–S5 entre dois PCs.

## 2. Fatias e ordem

| Ticket | Fatia | Camada | Depende de | Paralelo com |
|---|---|---|---|---|
| 054 | Manifesto (varredura, exclusões, git) | `desktop/src` (novo módulo `migr.rs`) | — | 055 |
| 055 | Sessão do OpenClaude e quietude | `desktop/src/migr.rs` (funções puras) | — | 054 |
| 056 | Troca atômica, diário, backup, worktrees | `desktop/src/migr.rs` | 054 | 055 |
| 057 | Protocolo sobre o lote C4 + retomada | `desktop/src/files.rs`, `client.rs` | 054, 056 | — |
| 058 | Chat na migração | `desktop/src/migr.rs`, `files.rs` | 055, 057 | — |
| 059 | Tela "Migrar projeto…" | `desktop/app/src`, `desktop/app/ui` | 055, 057, 058 | — |
| 060 | Aceite em dois PCs | manual | 059 | — |

054 e 055 podem rodar em paralelo, cada um em sua worktree. Se os dois criarem `migr.rs`, quem mesclar por último resolve o conflito: são funções independentes.

## 3. Premissas

| # | Premissa | Se estiver errada |
|---|---|---|
| P1 | Staging e backup ficam em pastas irmãs da raiz, no mesmo volume, para a troca ser por `rename`. | Copiar com fsync e aceitar troca mais lenta. |
| P2 | A codificação da pasta do OpenClaude troca `:`, `\`, `/` e `.` por `-`. Ela foi conferida em `~/.openclaude/projects` (`S--Projetos-live-cmd`). | Ajustar a função em 055. A fixture pega o erro. |
| P3 | O lote da C4 (1 lote ativo por conexão, 100 000 entradas, 64 GiB) comporta um projeto sem pastas de build. | Dividir a migração em vários lotes. |
| P4 | Host antigo recusa o controle novo, e o cliente detecta pela cap `migrate`. | — |
| P5 | Backups de migração são apagados após N = 30 dias (D5). | Trocar N quando o dono indicar. |

## 4. Fora do escopo

- Mobile.
- Sincronização contínua ou bidirecional automática. Cada viagem é uma ação.
- Lista de exclusões configurável por projeto (D1 escolheu lista fixa).

## 5. Dúvidas

D1–D5 decididas em `answers/2026_12_10 migracao-projeto 053.md` (registro em `docs/planos/DUVIDAS-migracao-projeto.md`). Impacto: D1 e D2 em 054; D3 em 055 e 059; D4 em 055 e 058; D5 em 056.
