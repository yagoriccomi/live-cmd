# 038 — Testes de reanexação e do keepalive da presença

**Status:** Fechado (Resolvido)
**Origem:** `handoff/gerenciador-terminais-remoto/006 - 25_11_2026 v0.2.3 bandeja e TURN ok.md` (pendências).

## Escopo

- (a) Reanexar depois de reconectar: já está coberto pelo e2e `desktop/app/e2e/specs/081-redesenha-reanexa.mjs` (commit 46ab573). Não foi preciso escrever teste novo.
- (b) Reconectar o WS de presença depois de 75 s de silêncio (keepalive de 4bc9e50): `presenca_silenciosa_75s_reconecta` em `desktop/src/lib.rs`. O worker fica mudo e `run` sai com `websocket silent`. O teste usa o relógio pausado do tokio (`test-util` em dev-dependencies), então não espera 75 s reais.

## Observação

A checagem dos 75 s só roda no tick do ping (30/60/90 s). Por isso, na prática, o socket mudo cai em cerca de 90 s. O teste aceita qualquer valor acima de 75 s e abaixo de 91 s.

Decisão de 2026-12-07 (`answers/2026_12_07 gerenciador-terminais-remoto 027.md`, item 2): o prazo prometido passa a ser "cerca de 90 s". O código não muda.

## Critérios de aceite

- `cargo test --lib presenca_silenciosa` passa em menos de 1 s.
