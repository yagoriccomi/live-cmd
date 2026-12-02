# 043 — E2E com sinalização local

**Status:** Fechado (Resolvido)
**Origem:** `handoff/gerenciador-terminais-remoto/005 - 24_11_2026 TURN e conexao manual.md`, "Em aberto".

## Escopo

O robô E2E usava sempre o servidor de sinalização da Cloudflare. Com `E2E_SIGNALING` definido, `desktop/app/e2e/run.mjs` grava `app.json` na pasta de dados temporária com esse servidor. Sem a variável, nada muda.

## Como rodar

```
cd signaling && npm run dev          # wrangler dev --local em 127.0.0.1:8787
cd desktop/app/e2e && E2E_SIGNALING=ws://127.0.0.1:8787 npm test
```

`ws://` só é aceito para `localhost` e `127.0.0.1` (`settings::valid_server`).

## Critérios de aceite

- Sem `E2E_SIGNALING`: comportamento atual.
- Com `E2E_SIGNALING`: app e host do E2E usam a sinalização local.
