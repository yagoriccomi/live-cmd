# Decisões — gerenciador-terminais-remoto — 2026-12-18 (perguntas abertas do 069)
**Contexto:** Perguntas deixadas pela spec do controle externo (`docs/planos/SPEC-controle-externo-app-ativo.md`).
**Modo:** decidir

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Importante | Onde aparece a confirmação de ação destrutiva em outro PC | No PC de origem | O destino aceita a confirmação vinda de um par com autorização de 2 h válida |
| 2 | Importante | PCs que não falam com o atualizado mantêm a autorização | Aceitar esse limite | Sem difusão nem servidor central; o prazo de 2 h fecha a janela |
| 3 | Importante | Comando em andamento quando a autorização vence | Termina; nova entrada recusada | O agente para de mandar até receber código novo |
| 4 | Importante | O que liga o agente no próprio PC | Chave "aceitar agente" mais 12 h, renovadas com um clique | Sem código no uso local; esquecido ligado, vence sozinho |
| 5 | Importante | Agente pelo caminho do celular | O app Android tem as mesmas capacidades de um PC | O celular pode ser origem do agente, digitar o código TOTP e mostrar "Permitir/Recusar". Fatia própria do 070, depois da versão desktop |

**Confirmações:** nenhuma.
**Premissas:** nenhuma.
**Ainda em aberto:** nada.
