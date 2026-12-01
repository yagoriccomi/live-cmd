# Ticket 016 — Coluna lateral única com alternância

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** [014](014-legibilidade-aurora.md)

## Contexto

Hoje são duas colunas (menu + lista). Vira uma só, que encolhe para faixa de ícones e expande com o conteúdo (#13, #16).

## Escopo

- Faixa de ícones quando fechada; painel com o conteúdo da seleção quando aberta.
- Botão de alternância (o antigo ◧ da barra de guias, #22) define aberta fixa ou fechada.
- Fechada: hover expande temporariamente sobre o conteúdo, aceita clique e recolhe ao tirar o mouse.
- Estado salvo em `localStorage`. `Ctrl+Shift+B` continua alternando.

## Critérios de aceite

- Os dois modos funcionam com mouse e teclado; hover não empurra o terminal.
- Botão ◧ some da barra de guias.
