# Entrega — Frontend do desktop (tickets 014–027)

**Branch:** `feat/mobile-basic` (local, sem push). Base `cbc4894`, topo `c8fd862`.
**Fonte das decisões:** `answers/2026_11_23 gerenciador-terminais-remoto 024.md` (#1–#53).

## O que entrou

Os 14 tickets saíram de worktrees separadas e foram integrados por merge, um de cada vez, nesta ordem: 014, 027, 015, 016, 021, 024, 018, 019, 017, 023, 026, 022, 020, 025.

RPCs novos no host:

- Ordem, grupos e badges das sessões: `layout_get`/`layout_set`.
- Sugestões de argumentos: `agent_args`, que também entrou em `CAPS`.
- Ícones dos agentes: `agent_icon_get`/`agent_icon_set`.
- Listagem de pastas: o 020 usou o `dir_list`, que já existia.

## Verificação

- `cargo test` em `desktop`: 177 testes passaram e 1 falhou, `d3c_max_message_size_and_profiles` (`lib.rs:2227`). O teste confere os shells detectados nesta máquina, e o 020 viu a mesma falha sem as mudanças dele.
- `cargo check` em `desktop/app`: ok.
- `node --check` em todo `app/ui/*.js`: ok.
- `scripts/contraste-aurora.mjs`: ok.

## Não verificado

- **Nenhum ticket foi testado no app rodando.** Por isso o status dos tickets ficou como "Integrado, falta teste no app".

## Pendências e premissas do loop

- 019: o padrão de agente antigo, salvo em `localStorage`, não é migrado (decisão #54).
- 022: personalização movida para Configurações > Atalhos; F1 só lista (#55, merge `484d374`).
- 026: badges no celular viram ticket separado (#56).
- 027: sem fallback; WebView2 basta (#57).
- 018: confirmar onde fica o bloco `cfg-srv`.
- 025: não há logos empacotados. O ícone mostra a inicial do agente, e `AGENT_LOGO` está marcado com `ponytail:` para receber os logos. O teto da imagem é 48 000 bytes, porque com 48 KiB a mensagem passaria de 65 536.
- 025: o agente deixou um stash já aplicado em `stash@{0}`. Pode ser descartado.
