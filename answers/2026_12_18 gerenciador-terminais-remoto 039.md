# Decisões — gerenciador-terminais-remoto — 2026-12-18 (retomada do handoff 009)
**Contexto:** Retomada após a v0.2.8 publicada, com a 0.2.9 pronta local e pendências de estabilidade.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Bloqueante | Publicar a 0.2.9 agora | Publicar agora | Push da branch para `main` e release v0.2.9 com as correções do 014 e do 027 |
| 2 | Bloqueante | Próxima frente | Corrigir pendências: 092 intermitente e daemon que descarta sessões sem perfil ao reiniciar sem avisar | 069 e 067 ficam para depois |
| 3 | Importante | Até onde ir sem parar | Até o documento revisado; dúvidas novas viram perguntas | Nada de código em área nova sem aprovação |
| 4 | Detalhe | Worktrees antigas de agentes | Apagar só as já integradas na `main`, sem alterações pendentes | As demais ficam para revisão do usuário |

**Confirmações:** nenhuma.
**Premissas:** nenhuma.
**Ainda em aberto:** nenhuma.
