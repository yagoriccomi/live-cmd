# Decisões — gerenciador-terminais-remoto — 2026-12-23 (revisão das entregas dos cinco chats)

**Contexto:** revisão do que cada chat entregou desde a divisão do `043.md`. O usuário aceitou em bloco ("Ok") as recomendações apresentadas.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Bloqueante | Ordem entre o 065 (serviço) e o 071 (UAC) | A 0.2.10 sai com a elevação pelo UAC (`041.md`); o serviço do 065 entra na 0.2.11 | O 065 não é integrado antes da 0.2.10. A troca do UAC pelo serviço vale a partir da 0.2.11 |
| 2 | Importante | 070 fatia 7: o que o agente de outro PC pode fazer | Lista fechada: terminais, chats e SSH já cadastrado no destino; sem repasse a um terceiro PC | Mantém o que está em `agente::permitido` |
| 3 | Importante | 070 fatia 8: quando avisar a época nova | No próximo repasse, sem mudar o `hello` do canal P2P | Mantém o que está aplicado; o prazo de 2 h limita a janela |
| 4 | Importante | 070 fatia 9: agente cadastrar servidor SSH | Não no 070. Fica na próxima fase do 073, com o segundo fator na hora | `ssh_save`, `ssh_remove` e `ssh_probe` seguem fora do conector no 070 |
| 5 | Importante | 059: "Trazer de" | Só orienta a iniciar no outro PC com "Enviar para" | Sem `migration_pull`; nada novo no protocolo |
| 6 | Importante | 066: como saber que não há tarefa em segundo plano | Detector de processos-filho do CLI (Toolhelp32) | Destrava o 066; exige a feature `Win32_System_Diagnostics_ToolHelp` |

**Confirmações:** `043.md` #2 (a 0.2.10 espera o 071) e `045.md` #3 (a 0.2.10 espera a digitação remota no terminal de administrador) continuam valendo.
**Numeração:** o `045.md` das branches do 065 vira `046.md` antes de integrar; o `045.md` da branch integrada é o do 071.
**Premissas:** nenhuma.
**Ainda em aberto:** push da branch. O usuário aceitou como backup, mas o repositório é público e isso não tinha sido dito; aguarda confirmação.
