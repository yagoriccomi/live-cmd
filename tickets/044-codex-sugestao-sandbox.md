# 044 — Codex sempre sugere `--sandbox danger-full-access`

**Status:** Pronto para Execução
**Origem:** lacuna do T1 (orquestrador, 2026-12-07); decisão 1 de `answers/2026_12_07 gerenciador-terminais-remoto 027.md`.

## Escopo

No diálogo "Novo agente" (`desktop/app/ui/agents.js`, função `sug`), a sugestão `--sandbox danger-full-access` com o aviso some em dois casos:
- host antigo que devolve `agent_args` como lista simples (sem `options`);
- agente Codex com comandos extras definidos em Configurações > Agentes (`cfgOpts`).

Garantir que, com o agente `codex`, a opção `CODEX_FULL_ACCESS` esteja sempre em `argSug`, sem duplicar.

## Critérios de aceite

- Os três caminhos (host novo, host antigo, extras configurados) mostram a sugestão com o aviso "Desativa a sandbox".
- Cenário E2E em `desktop/app/e2e/specs/074-combo-pasta-args.mjs` cobre o caso de extras configurados e falha sem a correção.
