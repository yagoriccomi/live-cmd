# Decisões — gerenciador-terminais-remoto — 2026-12-18 (071, execução)
**Contexto:** dúvidas surgidas ao executar o terminal de administrador (ticket 071).
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Importante | O Windows deste PC eleva sem mostrar o aviso do UAC (`ConsentPromptBehaviorAdmin = 0`); o "Sim" no PC não acontece | O app detecta e mostra aviso fixo em Configurações sugerindo ligar o aviso do UAC | Nada muda sozinho; até o usuário ligar, a única barreira é o código do autenticador |
| 2 | Importante | Trocar o segredo do autenticador sem o celular antigo | Troca com o código atual; sem ele, pede a confirmação de administrador do Windows (UAC) | Quem perdeu o celular resolve sozinho; intruso sem acesso de administrador não troca |
| 3 | Importante | Terminal de administrador acessado do celular ou de outro PC | Por enquanto, de fora só se vê; a digitação remota liga na autorização de 2 h da fatia 7 do 070, e a 0.2.10 espera essa fatia | A release atrasa até a fatia 7 (Revisor) integrar; este chat faz a ligação depois |

**Confirmações:** nenhuma.
**Premissas:** nenhuma.
**Ainda em aberto:** nada.
