# 058 — Levar a sessão do OpenClaude na migração

**Status:** Aberto
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task
**Blocked by:** 055, 057

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. O `.jsonl` e a pasta irmã viajam junto, gravados em `~/.openclaude/projects/<pasta>/` do destino, com backup se já existir diferente. Com caminho diferente, o chat vai com o `cwd` de cada linha reescrito e é gravado na pasta codificada do novo caminho (D4). Relatório com `openclaude --resume <uuid>`.

## Critérios de aceite

- I5 da spec passa (HOME falso).
- Caminho diferente: o `.jsonl` chega na pasta codificada do novo caminho, com o `cwd` de cada linha reescrito, e o relatório mostra `openclaude --resume <uuid>` no novo caminho.
