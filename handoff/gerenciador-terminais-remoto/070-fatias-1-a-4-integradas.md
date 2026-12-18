# 070 — fatias 1 a 4 integradas (2026-12-18)

Integradas em `exec/fechamento-tickets-desktop` pelo merge `5537feb`, a partir da worktree `agent-a885afde`. Base para o Revisor começar as fatias 5 e 7 a 10.

## Commits

| Commit | Fatia | O quê |
|---|---|---|
| `c1d9b42` | 1 | Pipe aceita agente só com a chave "aceitar agente" ligada (12 h, renovável) |
| `037e6ac` | 2 | Conector MCP de leitura: `listar_alvos`, `listar_sessoes`, `ler_sessao` |
| `04a6f03` | 2 | Conector compila (reconexão após corte) |
| `6b40f5c` | 3 | `enviar`, `criar_sessao`, `renomear`, `fechar` (fechar pede "Permitir" no app; recusa sem resposta em 2 min) |
| `c5d6d74` | 4 | Registro diário (30 dias), barra "Agente conectado" e "Cortar" |
| `4fdaa54` | — | Evidência no ticket e decisão do "Cortar" |

Correções depois da verificação independente (FAIL na primeira, PASS em `5f699ca` e em `106fcc8`):

| Commit | O quê |
|---|---|
| `5f699ca` | Chave conferida a cada pedido (vencida derruba); desligar nas Configurações derruba como o "Cortar"; "Cortar" com `fechar` à espera fecha o pedido no app (guard `Pedido`) e registra `CUT` |
| `106fcc8` | `serve` lê o pipe numa tarefa própria: agente que sai com `fechar` à espera fecha o pedido e registra `GONE`; a chave é gravada em temporário e renomeada (sem janela vazia) |

## Arquivos tocados

Novos: `desktop/src/agente.rs` (chave, confirmação, registro, corte), `desktop/src/bin/live-cmd-mcp.rs`, `desktop/app/ui/agente.js`, specs `097-chave-aceitar-agente.mjs`, `098-agente-confirma-fechar.mjs`, `099-agente-barra-cortar.mjs`, `questions/070-cortar-desliga-chave.md`.

Alterados: `desktop/src/ipc.rs` (hello marcado como agente), `desktop/src/lib.rs`, `desktop/src/session.rs`, `desktop/src/client.rs` (testes), `desktop/src/bin/live-cmd-termd.rs`, `desktop/app/src/main.rs` (comandos `agent_*`), `desktop/app/ui/app.js`, `desktop/app/ui/terminal.html`, `tickets/070-implementar-controle-externo-app-ativo.md`.

Não tocados: `migr*.rs`, 071.

## Decisões fora da spec

- "Cortar" também desliga a chave (a opção mais restritiva; `questions/070-cortar-desliga-chave.md`).
- Os comandos `agent_*` (chave, Permitir/Recusar, lista, registro, Cortar) só aceitam a conexão do app; o agente não chega neles.
- Prazo da confirmação em `agente::PRAZO_CONFIRMA_MS` (2 min; 300 ms no teste).
- `ler_sessao` devolve no máximo 500 linhas dos últimos 64 KiB de histórico.

## Pontos de apoio para as fatias 5 e 7 a 10

- Ferramenta nova do agente: entra no despacho do conector e passa pela checagem da chave e pelo registro em `agente.rs`.
- Ação que precisa do "sim": reusar o fluxo de confirmação do `fechar` (evento `agent-confirm` no app).
- Runner E2E: `ONLY` filtra por trecho do nome, não por padrão; `ONLY=09[789]` não roda nada e sai "tudo ok".
