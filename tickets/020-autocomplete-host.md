# Ticket 020 — Autocomplete de pasta e argumentos vindo do host

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** [019](019-tela-agente.md)

## Contexto

Autocomplete na tela de agente (#18, #19); sugestões vêm do host e servem desktop e mobile (#20).

## Escopo

- RPC no host para listar subpastas de um caminho (só diretórios).
- Pasta: recentes primeiro; ao digitar caminho, subpastas reais do disco do host.
- Histórico de argumentos por agente no host + opções conhecidas de cada agente.
- Texto livre continua aceito nos dois campos.

## Critérios de aceite

- Digitar `S:\Pro` sugere as subpastas reais.
- Argumento usado uma vez aparece como sugestão na próxima.
- Caminho inexistente ou sem permissão não quebra o campo.
