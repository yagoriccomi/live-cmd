# 073 — Agente usa o app inteiro pelo conector MCP
**Status:** Aberto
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
