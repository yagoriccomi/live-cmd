# 062 — Conexão por relay cai a cada 10 minutos

**Status:** Aberto
**Origem:** `host.log` do host em 2026-12-10, diagnóstico da queda entre os dois PCs.

## Contexto

De 15:40 a 16:20, cada conexão com o "Escritório" usou o par ICE `host/relay` e terminou com `erro connection closed` cerca de 10 min depois de abrir. O cliente reconectou em seguida (`ready` → `DTLS conectado`). Às 16:41 o TURN (`turn.yagoriccomi.com.br`, 3478/5349) parou de responder e nenhuma conexão abriu mais (`handshake timeout`).

Uma conexão por relay depende do TURN; sem caminho direto entre os PCs, a queda do TURN derruba a sessão. O defeito aqui é a queda periódica com o TURN no ar.

## Hipóteses

- Allocation ou permission do TURN não renovada (lifetime padrão 600 s).
- Credencial com prazo menor que o esperado, ou keepalive do canal sem efeito sobre o relay.

## Critérios de aceite

- Uma conexão por relay fica aberta por mais de 30 min sem `connection closed` (teste com `LIVECMD_FORCE_TURN=1`).
- Se o caminho direto existir, o ICE o prefere ao relay.
