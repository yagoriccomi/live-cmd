# 073 — Agente usa o app inteiro pelo conector MCP
**Status:** Em andamento
**Tipo:** task
**Origem:** Pedido do usuário (voz, 2026-12-18).
**Blocked by:** 070
**Relacionado:** [069 — Pesquisa: controle externo do app ativo](069-pesquisa-controle-externo-app-ativo.md), [071 — Terminal como administrador](071-terminal-como-administrador.md).

## Escopo
O 070 entrega terminais e chats. Este ticket estende o conector MCP para o agente usar o app por completo, como o usuário usa na interface:
- mudar configurações (shells, aparência, TURN, sinalização);
- parear e remover celulares e outros PCs;
- adicionar, editar, remover e conectar servidores SSH;
- abrir e fechar conexões com PCs pareados;
- tudo o mais que a interface oferece, com uma ferramenta MCP por ação.

Regras de segurança:
- Ação que concede acesso novo (parear celular ou PC, adicionar servidor SSH, aceitar agente) exige o segundo fator na hora, mesmo com autorização valendo.
- Ação destrutiva (remover pareamento, apagar servidor, fechar sessão) pede o sim do usuário, como no 069.
- Toda ação entra no registro de ações do 070.

## Critérios de aceite
- Cada ação da interface tem uma ferramenta MCP equivalente, com teste no app real em instância isolada.
- Prova de que parear um celular pelo agente sem o segundo fator é recusado.
- Prova de que uma ação feita pelo agente aparece igual na interface do usuário.

## Fase 1 — ações sem risco (feita, 2026-12-18)
Decisões: `answers/2026_12_18 gerenciador-terminais-remoto 043.md` (itens 3 e 4) e `044`.
- O agente muda todas as configurações da tela: aparência, servidor de sinalização, TURN, histórico, iniciar com o Windows, perfis de shell, agentes de IA e faixas de transferência. Também verifica e instala atualização.
- O agente lista, abre e fecha conexões com PCs pareados. Desconectar não remove o pareamento.
- Uma ferramenta por ação, e toda ação entra no registro de ações do 070.
- Nenhuma dessas ações pede o sim do usuário (decisão 044). Fechar sessão continua pedindo, como no 070.
- O app precisa estar aberto, mesmo que só na bandeja. Com o app fechado, o agente recebe "o live-cmd não está aberto".
- A chave "Aceitar agente" fica fora do conector: o agente nunca liga a própria permissão.
- A tela aberta mostra a mudança na hora.
- Teste no app real: spec E2E `100-agente-muda-configuracoes`.

## Próxima fase
- Parear e remover celulares e outros PCs, com o segundo fator na hora para parear.
- Adicionar, editar, apagar e conectar servidores SSH, com o segundo fator para adicionar e o sim do usuário para apagar.
- Prova de que parear um celular pelo agente sem o segundo fator é recusado.
