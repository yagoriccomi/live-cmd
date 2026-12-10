# 056 — Troca atômica no destino com diário e backup

**Status:** Aberto
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task
**Blocked by:** 054

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. Plano de troca (pular, backup+colocar, colocar, backup), diário `journal.jsonl` com fsync, backup em `<raiz>.live-cmd-backup/<data>/`, remoções, conclusão para a frente ao reabrir, reescrita dos ponteiros de worktree com caminho diferente.

## Critérios de aceite

- U4, U5 e U6 da spec passam.
- Nenhum arquivo do destino é apagado; só movido.
