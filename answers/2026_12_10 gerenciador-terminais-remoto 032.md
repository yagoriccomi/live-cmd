# Decisões — gerenciador-terminais-remoto — 2026-12-10

**Contexto:** Achados do teste do 015 e diagnóstico da queda entre os PCs.
**Modo:** decidir

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Importante | Configurações tem duas ações primárias ("Salvar agentes", "Salvar perfis"). | Salvar sem botão. | Configurações grava ao alterar cada campo (salvamento automático) e os dois botões saem. |
| 2 | Importante | Contraste abaixo de 4,5:1 (`.btn-primary` 2,85:1, badges 1,42:1, "Cancelar" 4,14:1). | Corrigir agora. | Ajustar cores até 4,5:1, com prints de antes e depois. |
| 3 | Importante | A conexão estabelecida caiu com o TURN fora. | O usuário espera que a conexão sobreviva. | A sessão usava `host/relay`, sem caminho direto; a queda com o TURN fora é inevitável nesse caso. Queda a cada 10 min com TURN no ar vira o ticket 062. |
| 4 | Importante | Apps de teste usam a pasta de dados e a sala do app instalado. | Separar a pasta. | Testes abrem o app com pasta de dados própria e sem a sala real. |

**Confirmações:** nenhuma.
**Premissas:** nenhuma.
**Ainda em aberto:** reiniciar o coturn no srv-docker (sem acesso SSH deste PC).
