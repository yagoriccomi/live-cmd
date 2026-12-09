# Ticket 016 — Coluna lateral única com alternância

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** [014](014-legibilidade-aurora.md)

## Contexto

Hoje são duas colunas (menu + lista). Vira uma só, que encolhe para faixa de ícones e expande com o conteúdo (#13, #16).

## Escopo

- Faixa de ícones quando fechada; painel com o conteúdo da seleção quando aberta.
- Botão de alternância (o antigo ◧ da barra de guias, #22) define aberta fixa ou fechada.
- Fechada: passar sobre os ícones não abre a lista de terminais. Clique, Enter ou Espaço no ícone Terminais abre a lista. Mover o ponteiro até um terminal não fecha a lista.
- Estado salvo em `localStorage`. `Ctrl+Shift+B` continua alternando.

## Critérios de aceite

- Na dev 0.2.7 (WebView2), passar sobre SSH abriu a lista de terminais; parar na lacuna de 2 px a fechou. O teste deve verificar que o hover não abre a lista e que, após abertura explícita, atravessar lentamente a lacuna permite selecionar o terminal sem reabrir a lista.
- Botão ◧ some da barra de guias.
