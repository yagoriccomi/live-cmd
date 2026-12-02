# Ticket 014 — Legibilidade do Aurora

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** —

## Contexto

Maior dor: ler e achar as coisas (#2). Refinar o Aurora, sem tema novo (#7). Prioridade é legibilidade (#6).

## Escopo

- Contraste de texto sobre os fundos roxos (texto secundário, rótulos, placeholders).
- Tamanho e peso de fonte consistentes; ícones com tamanho e alinhamento uniformes.
- Bug: card ativo da lista de sessões com fundo branco e texto claro (ilegível).
- Bug: nome de sessão remota quebrado (`S:\\Projetos\\\...`).

## Critérios de aceite

- Texto principal e secundário com contraste mínimo WCAG AA (4.5:1) nas telas principais.
- Card ativo legível; nome remoto exibido como caminho normal.
- Nenhuma mudança de layout ou navegação nesta fatia.
