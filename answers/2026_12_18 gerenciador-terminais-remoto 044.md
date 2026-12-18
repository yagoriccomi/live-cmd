# Decisões — gerenciador-terminais-remoto — 2026-12-18 (073, primeira parte)

**Contexto:** primeira parte do 073 (ações sem risco pelo conector MCP), depois das fatias 1 a 4 do 070.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Importante | Trocar o servidor de sinalização pede o sim? | Livre, só registra | A troca reinicia a conexão do PC sem perguntar; fica no registro de ações |
| 2 | Importante | Desconectar um PC pareado pede o sim? | Não pede | Desconectar não apaga nada; fica no registro |
| 3 | Importante | O que o agente faz com o app fechado? | O app precisa estar rodando (pode ser só na bandeja, em segundo plano) | Com o app fechado o agente recebe "o live-cmd não está aberto"; o app não é aberto sozinho |
| 4 | Detalhe | Quais configurações entram | Todas as da tela | Shells, aparência, TURN, sinalização, histórico, iniciar com o Windows, perfis de agentes |
| 5 | Importante | Atualização do app | Verificar e instalar, sem pedir o sim | Instalar reinicia o app e derruba o agente até voltar |
| 6 | Importante | "Sair" continua fechando só o app (023)? | Perguntar ao sair se os terminais continuam | Muda a 023 #5; vira o ticket 075, fora do 073 |

**Premissa (não perguntada, regra de segurança):** a chave "Aceitar agente" fica fora do conector; o agente nunca liga a própria permissão.
**Alterações:** `023` #5 ("Sair" fecha só o app) passa a perguntar; execução no 075.
