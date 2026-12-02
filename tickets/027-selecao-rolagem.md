# Ticket 027 — Seleção no terminal rola a tela ao chegar na borda

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** —

## Contexto

Bug (#53): ao arrastar a seleção até o topo ou a base do terminal, a tela não rola. Não dá para copiar texto maior que a área visível.

## Escopo

- Arrastar a seleção além do topo ou da base rola o histórico continuamente, e a seleção acompanha.
- Velocidade aumenta conforme o mouse se afasta da borda.
- Vale em cada painel do modo dividido, sem afetar o outro painel.

## Critérios de aceite

- Selecionar e copiar um texto de várias telas de altura, nos dois sentidos.
- Soltar o mouse para a rolagem; o texto copiado vem completo.
