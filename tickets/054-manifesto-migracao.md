# 054 — Manifesto da migração

**Status:** Aberto
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. Função pura que varre a raiz e gera o manifesto (§Manifesto): `rel_path`, tamanho, SHA-256, `mtime`, lista fixa de pastas de build, links não seguidos, dados do git (`HEAD`, branch, worktrees dentro da raiz). Paginação igual ao `entries[]` da C4. Sem rede.

## Critérios de aceite

- U1 da spec passa.
- Worktree fora da raiz aparece em "não levadas".
- Teste vermelho antes do verde.
