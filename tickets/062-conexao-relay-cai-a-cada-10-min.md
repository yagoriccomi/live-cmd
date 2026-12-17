# 062 — Investigar quedas de conexão por relay

**Status:** Aberto
**Origem:** `host.log` do host em 2026-12-10, diagnóstico da queda entre os dois PCs.

## Contexto

De 15:40 a 16:20, o host registrou conexões com o "Escritório" pelo par ICE `host/relay`. Parte delas terminou com `connection closed` cerca de 10 min após abrir, seguida de reconexão. Às 16:41, as portas TURN 3478/5349 não responderam a partir deste PC. Também houve `handshake timeout`.

Uma sessão que usa relay depende do TURN para encaminhar tráfego. A indisponibilidade observada às 16:41 não explica, por si só, as quedas anteriores. O host registra `connection closed` para os estados `Failed`, `Closed` e `Disconnected`; a mensagem não identifica a causa.

## Hipóteses

- Falha na renovação da alocação ou das permissões TURN. O intervalo de 10 min não prova expiração: `webrtc` 0.21.1 tenta renovar uma alocação de 600 s após 300 s e renova permissões separadamente.
- Fechamento iniciado pelo cliente ou perda de conectividade sem fechamento explícito.

## Próxima coleta

Correlacionar horários e estados ICE/DTLS no cliente e no host durante uma queda. Se disponíveis, comparar com os horários de renovação e erros do TURN. Não registrar credenciais.

## Critérios de aceite

- Uma conexão por relay fica aberta por mais de 30 min sem `connection closed` (teste com `LIVECMD_FORCE_TURN=1`).
- Se o caminho direto existir, o ICE o prefere ao relay.
