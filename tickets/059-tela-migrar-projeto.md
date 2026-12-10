# 059 — Tela "Migrar projeto…" no app desktop

**Status:** Aberto
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task
**Blocked by:** 055, 057, 058

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. Ação no menu do host emparelhado: direção (enviar para / trazer de), raiz, caminho igual ou outro, sessão do chat (automática pelo id guardado ao abrir o agente, D3; escolha quando ambígua), motivo de recusa da pré-condição, progresso, cancelar, relatório com pasta de backup e comando de retomada. Par de caminhos guardado por host para a volta.

## Critérios de aceite

- E2E em `desktop/app/e2e/specs`: abre, recusa com agente ativo, mostra relatório.
- `node --test ui/*.test.js` verde.
