# Divisão entre os chats (desde 2026-12-18)

Regras definidas pelo usuário (`answers/2026_12_18 gerenciador-terminais-remoto 043.md`). Cinco chats: Orquestrador (execução), Revisor, 071, 073 e bloqueados (063, 062, 065). Todos commitam em `exec/fechamento-tickets-desktop`, cada um em worktree própria.

| Frente | Dono |
|---|---|
| 070, fatias 1 a 4 | Orquestrador (integradas: `070-fatias-1-a-4-integradas.md`) |
| 070, fatias 5 e 7 a 10 | Revisor, a partir de `070-fatias-1-a-4-integradas.md` |
| 057, 058, 059, 066, 072 | Revisor |
| 071 (pré-requisito de 059, 066 e 072) | Chat do 071 |
| 073 (só ações sem risco; pareamento e SSH depois) | Chat do 073, a partir de `070-fatias-1-a-4-integradas.md` |
| 063, 062, 065 | Chat dos bloqueados |
| Integração na branch, push, release e limpeza de worktrees | Orquestrador, único, com o "sim" do usuário antes de cada um |
| Roteiro de conferência único da lista "esperando teste" | Orquestrador (`roteiro-conferencia-0.2.10.md`) |

- **Atenção quem parte de `8aaa31d` ou antes (070 fatias 5/7, 073):** `5f699ca` e `106fcc8` mudaram `desktop/src/agente.rs` (`serve` lê o pipe numa tarefa própria, a chave é conferida a cada pedido, `confirmar` usa um guard `Pedido`, `derrubar_agentes()`) e o fim do teste `pipe_sessao_sobrevive_a_reconexao` em `client.rs`. Trazer a branch antes de pedir integração.
- **Integrado:** 073 fase 1 no merge `24cb149`, às 17:16 de 2026-12-18. O conflito em `agente.rs` foi resolvido mantendo os dois lados. Quem trouxer a branch agora recebe o 070 com as correções e o 073 juntos. O 070-fatia-7 (Revisor) e o 071 continuam sem integrar.
- **Integrado:** 071 no merge `2c8dbc6`. As decisões do 071 nasceram como `044.md`, número que o 073 já usava, e passaram a `045.md`. O e2e `100-terminal-admin.mjs` passou a `101-terminal-admin.mjs`. Daqui em diante, antes de criar um arquivo em `answers/` ou um spec, conferir o último número na branch integrada.
- **Falta para a 0.2.10 (revisto em 2026-12-23, decisões em `answers/2026_12_23 gerenciador-terminais-remoto 047.md`):**
  1. Orquestrador: verificação independente e integração de `exec/070-fatia-8-9`. Ela já contém as fatias 5 e 7 e a base `d17fb55`, sem conflito. Não integrar `exec/070-fatia-5` nem `exec/070-fatia-7` à parte.
  2. Chat do 071: digitação remota no terminal de administrador (decisão 045, item 3) e ligação com o conector MCP, depois do passo 1.
- **Prontas para integrar, sem conflito:** `exec/revisor-status` e `exec/059-tela-migrar`. A `worktree-agent-a0b1c365` (`f425497`) conflita com a 059 e trata do mesmo envio do chat na origem: não integrar sem comparar.
- **065 só na 0.2.11.** Não integrar `exec/065-servico` antes da 0.2.10. Antes do merge: renumerar o `045.md` dela para `046.md` e trazer a branch integrada, preservando `874e580`.
- **064 é do Revisor:** o caso do caractere largo no fim da linha ainda falha (teste ignorado em `exec/revisor-status`).
- Integração: avisar o Orquestrador em `handoff/` (ou ao usuário) quando a branch estiver pronta; ele integra, roda `cargo test --lib` e os E2E tocados.
- A v0.2.9 já está publicada (2026-12-18, com 014 e 027). Não sai nenhuma versão intermediária.
- A 0.2.10 leva o que já está na branch, mais as fatias 1 a 4 do 070 e o 071 (`043.md` #2).
- Limpeza: nenhuma worktree em uso por qualquer dos cinco chats é removida. A lista do que será apagado vai ao usuário antes.
