# 036 — Logar o par ICE escolhido

**Status:** Fechado (Resolvido)
**Origem:** `handoff/gerenciador-terminais-remoto/006 - 25_11_2026 v0.2.3 bandeja e TURN ok.md` (pendências).

## Escopo

Quando o `pty-channel` abre, o host grava no `host.log` os tipos do par ICE selecionado, no formato `local/remoto` (`host`, `srflx`, `prflx`, `relay`). Exemplo: `tentativa <id>: par ICE relay/srflx`. Com `relay` de qualquer lado, a conexão passou pelo TURN. Sem ele, ela é P2P.

## Critérios de aceite

- Cada conexão aberta deixa uma linha `par ICE` no `host.log`.
- Se o par não puder ser lido, a linha mostra `?` e a conexão segue.
