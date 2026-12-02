# 039 — Teto do backoff da presença

**Status:** Fechado (Resolvido)
**Origem:** `handoff/gerenciador-terminais-remoto/006 - 25_11_2026 v0.2.3 bandeja e TURN ok.md` (pendências).

## Escopo

O laço de presença (`presence` em `desktop/src/lib.rs`) dobra o backoff até 300 s, mas o comentário dizia 30 s.

## Decisão

Vale o código: 300 s. O commit 861eb30 trocou o teto de 30 s para 300 s de propósito ("host espera até 5 min"). Só o comentário ficou para trás e foi corrigido.

## Critérios de aceite

- O comentário de `presence` diz 300 s.
