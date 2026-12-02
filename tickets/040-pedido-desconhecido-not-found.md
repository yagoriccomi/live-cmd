# 040 — Pedido desconhecido responde NOT_FOUND

**Status:** Fechado (Resolvido)
**Origem:** `handoff/gerenciador-terminais-remoto/005 - 24_11_2026 TURN e conexao manual.md`, "Em aberto".

## Escopo

Um pedido com `type` que o host não conhece derrubava a conexão com `INVALID_MESSAGE`. Agora o host responde `error NOT_FOUND` com o `request_id` do pedido e a conexão segue. Assim um cliente mais novo que o host não perde a sessão.

## Critérios de aceite

- Envelope válido (`v` 1, `connection_id` certo, `request_id` UUID v4) com tipo desconhecido: `NOT_FOUND` por pedido, não fatal.
- Tipo conhecido malformado, sem `request_id` ou com outra conexão: continua fatal (`INVALID_MESSAGE`).
- Teste: `proto::tests::unknown_request_vira_not_found`.
