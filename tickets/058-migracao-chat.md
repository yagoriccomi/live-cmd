# 058 — Levar a sessão do OpenClaude na migração

**Status:** Aberto
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task
**Blocked by:** 055, 057

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. O `.jsonl` e a pasta irmã viajam junto, gravados em `~/.openclaude/projects/<pasta>/` do destino, com backup se já existir diferente. Só com caminho igual (D4). Relatório com `openclaude --resume <uuid>`.

## Critérios de aceite

- I5 da spec passa (HOME falso).
- Caminho diferente: chat não vai e o relatório explica.
