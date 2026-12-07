# 049 — Conferir uso de duration dos Durable Objects na Cloudflare

**Status:** Pronto para humano
**Origem:** handoff 005 (queda por cota de duration no plano free); decisão 1 de `answers/2026_12_07 gerenciador-terminais-remoto 027.md`.

## Escopo

A sinalização caiu em 2026-11-24 porque a cota de duration dos Durable Objects acabou. A sala já usa WebSocket Hibernation (041). Falta conferir no dashboard da Cloudflare que o uso diário de duration ficou bem abaixo da cota.

## Critérios de aceite

- Uso de duration dos últimos 7 dias anotado aqui, com a cota do plano.
- Se ainda passar de 50% da cota, abrir ticket para investigar.
