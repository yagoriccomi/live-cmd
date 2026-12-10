# 055 — Sessão do OpenClaude e pré-condição de quietude

**Status:** Aberto
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. Codificação do caminho em pasta do OpenClaude, escolha do `.jsonl` atual (mais recente; ambígua se houver dois recentes), pasta irmã `<uuid>/`. Pré-condição: `index.lock`, `.jsonl` estável por 5 s, sessões PTY/agentes com `cwd` na raiz.

## Critérios de aceite

- U2, U3 e U7 da spec passam.
- Codificação conferida contra pasta real de `~/.openclaude/projects` (fixture).
