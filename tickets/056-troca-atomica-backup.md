# 056 — Troca atômica no destino com diário e backup

**Status:** Fechado (Resolvido)
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task
**Blocked by:** 054

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. Plano de troca (pular, backup+colocar, colocar, backup), diário `journal.jsonl` com fsync, backup em `<raiz>.live-cmd-backup/<data>/`, remoções, conclusão para a frente ao reabrir, reescrita dos ponteiros de worktree com caminho diferente.

## Critérios de aceite

- U4, U5 e U6 da spec passam.
- Nenhum arquivo do destino é apagado na troca; só movido.
- U10 (D5): backups de migração com mais de N dias são apagados; N = 30 (premissa).
