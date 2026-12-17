# 067 — Mostrar o estado atual do chat no card

**Status:** Aberto
**Origem:** Pedido do usuário.
**Relacionado:** [026 — Badges manuais e status do host](026-badges-status-host.md), [066 — Suspender terminais inativos](066-suspender-terminais-inativos.md).

## Escopo

Melhorar o marcador de atualização do chat para mostrar o que o agente está fazendo, sem confundir esse indicador com a badge manual do card.

## Critérios de aceite

- Distinguir trabalhando, aguardando resposta do usuário, aguardando tarefa em segundo plano e concluído. Exibir falha ou estado desconhecido quando aplicável, sem marcar como concluído com base apenas na falta de saída.
- Atualizar o estado após a ação do usuário e após a conclusão da tarefa em segundo plano, sem depender de o card estar aberto.
- O indicador é legível sem depender apenas de cor. A badge manual continua funcionando.
- O estado usado para suspender sessões no 066 não confunde trabalho em segundo plano com inatividade.
