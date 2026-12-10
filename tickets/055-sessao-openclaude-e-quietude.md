# 055 — Sessão do OpenClaude e pré-condição de quietude

**Status:** Fechado (Resolvido)
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. Codificação do caminho em pasta do OpenClaude, escolha do `.jsonl` atual (mais recente; ambígua se houver dois recentes), pasta irmã `<uuid>/`. Pré-condição: `index.lock`, `.jsonl` estável por 5 s, sessões PTY/agentes com `cwd` na raiz.

## Critérios de aceite

- U2, U3 e U7 da spec passam.
- Codificação conferida contra pasta real de `~/.openclaude/projects` (fixture).
- U9 (D3): ao abrir um agente OpenClaude, o `.jsonl` novo após o spawn fica associado ao agente, e o id da conversa é gravado em `agents.json`.
- U8 (D4): função pura reescreve o `cwd` e os caminhos do projeto em cada linha do `.jsonl` e calcula a pasta codificada do novo caminho.
