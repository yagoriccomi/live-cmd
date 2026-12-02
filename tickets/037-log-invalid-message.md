# 037 — Logar o tipo da mensagem recusada com INVALID_MESSAGE

**Status:** Fechado (Resolvido)
**Origem:** `handoff/gerenciador-terminais-remoto/006 - 25_11_2026 v0.2.3 bandeja e TURN ok.md` (pendências).

## Escopo

Quando o host fecha a conexão com `INVALID_MESSAGE`, seja no handshake ou depois da autenticação, o `host.log` registra o tipo da mensagem recusada (`rejected_kind` em `desktop/src/lib.rs`):

- JSON com `type` string: o tipo, até 32 caracteres, com tudo que não for `[A-Za-z0-9_]` trocado por `?`;
- caso contrário: `ilegível (N bytes, 0xNN)`, com o tamanho e o primeiro byte.

Nenhum outro campo da mensagem vai para o log.

## Critérios de aceite

- O teste `rejected_kind_so_tipo` cobre o tipo, a sanitização, a mensagem ilegível e a ausência do conteúdo.
