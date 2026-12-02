# Ticket 025 — Ícones dos agentes

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** [017](017-lista-sessoes-grupos.md), [019](019-tela-agente.md)

## Contexto

Sessões de agente não se distinguem na lista (#40, #41).

## Escopo

- Ícones padrão com a imagem original dos agentes conhecidos, empacotados no app.
- Agente sem ícone padrão: usuário envia uma imagem; ela fica salva no host e serve desktop e celular.
- Ícone aparece no card da lista de sessões e na tela de agente. A guia continua só com texto.

## Critérios de aceite

- Agente conhecido mostra o ícone sem configuração.
- Imagem enviada aparece no desktop e no celular do mesmo host.
- Imagem inválida ou grande demais é recusada com aviso, sem quebrar o card.
