# Ticket 024 — Barra superior própria e ícone do app

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** [014](014-legibilidade-aurora.md)

## Contexto

A barra padrão do Windows (cinza, ícone azul) destoa do Aurora, e o ícone do app é genérico (#38, #39).

## Escopo

- Janela sem decoração nativa; barra própria no tema Aurora com ícone, título e botões minimizar, maximizar/restaurar e fechar.
- Arrastar pela barra, duplo clique maximiza, encaixe do Windows (Snap) continua funcionando.
- Novo ícone: variação 2h de `docs/prototipos/icones.html` (fundo Ametista, `>` com espectro vertical e contorno branco externo, `_` branco; #47), exportado para todos os tamanhos do Tauri (`.ico`, `.png`).

## Critérios de aceite

- Sem faixa cinza nativa; botões da janela funcionam com mouse e respondem ao hover.
- Ícone novo na barra, na barra de tarefas e no instalador.
