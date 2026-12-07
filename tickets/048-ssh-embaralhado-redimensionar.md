# 048 — Terminal SSH embaralhado após redimensionar

**Status:** Aguardando informação
**Origem:** handoff 005, "Em aberto"; decisão 1 de `answers/2026_12_07 gerenciador-terminais-remoto 027.md`.

## Escopo

Terminal SSH com Claude Code ficou embaralhado depois de redimensionar o painel. Causa provável: redesenho do programa remoto com tamanho diferente do painel.

Falta reproduzir. Quando voltar a acontecer, comparar `stty size` no remoto com o tamanho do painel e anotar aqui.

## Critérios de aceite

- Passo a passo de reprodução registrado.
- Depois disso, o ticket volta para triagem com a causa.
