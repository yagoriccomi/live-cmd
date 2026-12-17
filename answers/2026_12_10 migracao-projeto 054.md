# Decisões — migracao-projeto — 2026-12-10

**Contexto:** Ticket 057. O pareamento identifica o remetente, mas não autoriza alterações em uma pasta do destino.
**Modo:** só bloqueantes

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Bloqueante | Quando aprovar a pasta no PC de destino? | Uma vez por pasta e PC emparelhado. | O destino registra aprovação local explícita vinculada à identidade do remetente e à raiz canônica. Início e retomada verificam essa aprovação. Outro PC ou outra pasta exige nova aprovação. O caminho enviado no manifesto não concede acesso. |

**Confirmações:** Nenhuma.
**Premissas:** Nenhuma.
**Ainda em aberto:** Nenhuma decisão de produto para iniciar o 057.
