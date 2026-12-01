# 028 — Badges das sessões no app do celular

**Status:** Aberto
**Origem:** decisão #56 (`answers/2026_11_23 gerenciador-terminais-remoto 025.md`), desdobramento do 026.
**Fora do mapa:** `tickets/mapa-frontend-desktop.md` (mobile está fora dele).

## Escopo

O app do celular lê os badges manuais das sessões pelo RPC `layout_get`, que já existe no host desde o 026, e os mostra no card da sessão. Não há edição pelo celular.

## Critérios de aceite

- Um badge posto no desktop aparece no card da mesma sessão no celular.
- Sessão sem badge continua igual.
