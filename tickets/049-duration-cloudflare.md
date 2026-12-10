# 049 — Conferir uso de duration dos Durable Objects na Cloudflare

**Status:** Fechado (Resolvido)
**Origem:** handoff 005 (queda por cota de duration no plano free); decisão 1 de `answers/2026_12_07 gerenciador-terminais-remoto 027.md`.

## Escopo

A sinalização caiu em 2026-11-24 porque a cota de duration dos Durable Objects acabou. A sala já usa WebSocket Hibernation (041). Falta conferir no dashboard da Cloudflare que o uso diário de duration ficou bem abaixo da cota.

## Critérios de aceite

- Uso de duration dos últimos 7 dias anotado aqui, com a cota do plano.
- Se ainda passar de 50% da cota, abrir ticket para investigar.

## Medição (2026-12-10)

Fonte: GraphQL Analytics da Cloudflare (`durableObjectsPeriodicGroups`, `sum.duration` em GB-s), conta do Yago, worker `live-cmd-signaling` (DO `SignalingRoom`). Cota do plano free: 13.000 GB-s/dia.

| Dia | Duration (GB-s) | % da cota |
|---|---|---|
| 2026-12-03 | 2,09 | 0,02% |
| 2026-12-04 | 33,79 | 0,26% |
| 2026-12-05 | 60,54 | 0,47% |
| 2026-12-06 | 28,10 | 0,22% |
| 2026-12-07 | 13,52 | 0,10% |
| 2026-12-08 | 16,23 | 0,12% |
| 2026-12-09 | 16,11 | 0,12% |

Pico de 0,47% da cota, bem abaixo dos 50%. Com o Hibernation (041), o problema está resolvido.
