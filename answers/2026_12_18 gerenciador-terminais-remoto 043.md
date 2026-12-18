# Decisões — gerenciador-terminais-remoto — 2026-12-18 (divisão entre chats)

**Contexto:** os chats Revisor e Orquestrador se sobrepunham no 070 e na release. O 071 e o 073 estavam sem dono, e 063, 062, 065 e 048 estavam bloqueados.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Bloqueante | Quem faz o 071 e quando | Chat novo, dedicado ao 071, começando já | Destrava 059, 066 e 072 do Revisor; três chats tocam o daemon em worktrees separadas |
| 2 | Importante | O 071 entra na 0.2.10 | Sim, a 0.2.10 espera o 071 | Muda a decisão 2 de `042`: a release sai com as fatias 1 a 4 do 070 **e** o 071 |
| 3 | Importante | Quando começa o 073 | Parte já, depois das fatias 1 a 4 do 070: só ações sem risco (configurações, abrir/fechar conexões); pareamento e SSH depois | Pode haver retrabalho se o 070 mudar |
| 4 | Importante | Quem faz o 073 | Chat novo, dedicado ao 073 | Começa só quando o Orquestrador integrar as fatias 1 a 4 |
| 5 | Importante | 063 sem vínculo provado com subagentes | Recarregar só a conversa principal do card; subagentes ficam como estão | Ticket desbloqueado; o escopo de subagentes sai do 063 |
| 6 | Importante | Como colher dados do 062 | Teste forçado de 40 min pelo relay (`LIVECMD_FORCE_TURN=1`), log nos dois PCs | Exige o usuário nos dois PCs numa sessão marcada |
| 7 | Importante | Caminho do 065 | Serviço do Windows | Instalação com administrador; precisa conciliar com os critérios "sem sessão elevada" e "sem guardar senha" |
| 8 | Detalhe | 048 não reproduzido | Esperar acontecer; quando acontecer, `stty size` no remoto | Continua "Aguardando informação" |
| 9 | Importante | Quem faz 063, 062 e 065 | Um chat novo só para os três | Quatro chats em paralelo; o 065 toca o início do daemon |

**Confirmações:** decisões do 071 em `041` (UAC por `runas`; reinício fecha o terminal de administrador) continuam valendo.
**Alterações:** `042` #2 (lançar a 0.2.10 ao fechar as fatias 1 a 4) passa a exigir também o 071.
**Premissas:** nenhuma.
**Ainda em aberto:** no 065, como o serviço abre terminais com a conta do usuário antes do logon sem guardar senha e sem rodar terminal elevado (a spec do chat novo decide).
