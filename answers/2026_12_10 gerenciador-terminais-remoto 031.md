# Decisões — gerenciador-terminais-remoto — 2026-12-10

**Contexto:** Dúvidas sobre os tickets em aberto do lote `exec/fechamento-tickets-desktop`.
**Modo:** decidir

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Importante | Quem dá o aceite final de 015, 016, 018, 019, 020, 022, 024, 025 e 027 ("falta teste no app")? | O agente testa, o usuário fecha. | O agente roda o app, testa pela janela e anexa prints; o ticket vai para "Pronto para humano". Só o usuário fecha. |
| 2 | Importante | O que fazer com 029 e 042, aprovados só neste PC? | Testar junto ao aceite do 060. | Ficam "Pronto para humano". O roteiro do 060 inclui os passos de 029 e 042 em dois PCs. |
| 3 | Importante | 051 e 052 sem reprodução: o que fazer? | Um teste automático trava o comportamento. | Teste que redimensiona e encaixa a janela; se passar, fecha. Reabre se o defeito voltar. |
| 4 | Importante | 048 e 049 dependem do usuário? | O agente tenta sozinho. | 048: reproduzir com SSH local e Claude Code, comparando `stty size` e o painel. 049: consultar o uso de duration via API/wrangler. Se não der, volta para o usuário. |
| 5 | Detalhe | Como testar o 028 (badges mobile)? | Adiar. | O 028 sai deste lote. |
| 6 | Importante | O que fazer com a branch no fim do lote? | Push, PR e merge. | Aprovação explícita para push, PR e merge na `main` ao fim do lote. |

**Confirmações:** nenhuma.
**Premissas:** nenhuma.
**Ainda em aberto:** nenhuma.
