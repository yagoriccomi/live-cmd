# Decisões — gerenciador-terminais-remoto — 2026-12-18 (071)
**Contexto:** Perguntas para a spec do terminal de administrador (ticket 071).
**Modo:** decidir

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Crítica | Como abrir processo elevado sem o daemon elevado | Ajudante elevado aberto com o aviso do UAC (`ShellExecute` `runas`) | Sem instalação; exige alguém no PC para o "Sim"; a distância fica aguardando |
| 2 | Importante | Terminal de administrador ao reiniciar o app | Fecha junto | Nunca sobra processo elevado sem dono |

**Confirmações:** nenhuma.
**Premissas:** nenhuma.
**Ainda em aberto:** nada.
