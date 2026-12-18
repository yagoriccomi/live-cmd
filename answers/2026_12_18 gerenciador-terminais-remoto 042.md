# Decisões — gerenciador-terminais-remoto — 2026-12-18

**Contexto:** pendências do handoff 009 fechadas (092, daemon sem perfil, bateria E2E). Faltava escolher o próximo trabalho e o momento do lançamento.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Bloqueante | Próximo trabalho | 070, fatias 1 a 4 (pipe com chave, conector MCP de leitura, escrita com confirmação, registro e "Cortar") | Testes instáveis do daemon e o 071 ficam para depois |
| 2 | Importante | O que entra na 0.2.10 | Lançar ao fechar as fatias 1 a 4, junto com o que já está na branch | Sem release antes disso; push e release seguem pedindo o "sim" |
| 3 | Importante | 36 worktrees com alterações não salvas | Examinar e listar o que não existe na branch, sem apagar nada | O usuário decide depois sobre cada uma |
| 4 | Detalhe | Conferência manual de 027, 028, 031, 064, 067, 068 | Depois da 0.2.10, com um roteiro curto por ticket | Os tickets seguem abertos até lá |

**Confirmações:** "lançar tudo junto" (pedido do usuário, 2026-12-18) continua valendo, agora com o marco das fatias 1 a 4.
**Premissas:** nenhuma.
**Ainda em aberto:** nenhuma.
