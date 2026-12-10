# 054 — Manifesto da migração

**Status:** Fechado (Resolvido)
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. Função pura que varre a raiz e gera o manifesto (§Manifesto): `rel_path`, tamanho, SHA-256, `mtime`, lista fixa de pastas de build, links não seguidos, dados do git (`HEAD`, branch, worktrees dentro da raiz). Paginação igual ao `entries[]` da C4. Sem rede.

## Critérios de aceite

- U1 da spec passa.
- U1b da spec passa. Lista fixa de exclusões (D1): `target`, `node_modules`, `.gradle`, `android/build`, `.expo`, `.next`, `__pycache__`, `.venv` e `dist` só quando ignorado pelo git. Sem configuração por projeto.
- Worktree fora da raiz entra só se vier na lista explícita de raízes extras do chamador (subagente ativo, D2). As outras aparecem em "não levadas".
- Teste vermelho antes do verde.
