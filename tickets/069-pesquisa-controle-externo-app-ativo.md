# 069 — Pesquisa: controle externo do app ativo
**Status:** Fechado (Resolvido)
**Tipo:** research
**Origem:** Pedido do usuário (voz, 2026-12-18). Hoje um agente só consegue conferir o app real numa instância isolada de teste. Ele não consegue operar o app que o usuário está usando.
**Relacionado:** [043 — E2E de sinalização local](043-e2e-sinalizacao-local.md), [019 — Tela do agente](019-tela-agente.md), [067 — Estados do chat](067-estados-chat.md).

## Alvos
O usuário quer um alvo só na interface, cobrindo tudo o que o app já alcança:
1. **PC ativo:** sessões PTY locais do app em uso.
2. **Servidores SSH:** as conexões de `ssh.rs` (`ssh_list`, `ssh_connect`, `exec`).
3. **Peers P2P:** outros PCs e o celular pareados pelo canal WebRTC.
4. **Chats de agente dentro do app:** as sessões de `agents.rs` (`agent_list`, `agent_resume`), para o usuário coordenar de fora os agentes que já rodam nos terminais.

## Situação atual
- O e2e (`desktop/app/e2e`, README seção "Teste e2e do app real") usa `tauri-driver` e `msedgedriver` (WebDriver) sobre uma instância separada. A variável `LIVE_CMD_INSTANCE` isola o pipe do daemon, dispensa a instância única e abre o terminal (`desktop/app/src/main.rs`).
- Essa instância não é o app em uso: não tem as sessões, abas e cards reais do usuário.
- O daemon já expõe um pipe local (`ServiceClient`, `live_cmd_echo::ipc`). Não há API documentada para um agente externo listar, ler ou escrever nas sessões do app ativo.

## Decisões já tomadas
Ver [`answers/2026_12_18 gerenciador-terminais-remoto 038.md`](../answers/2026_12_18%20gerenciador-terminais-remoto%20038.md). Em resumo: conector MCP; o agente lê e escreve à vontade, e ação destrutiva pede confirmação; a primeira versão cobre o PC ativo e os chats; o agente pode rodar em qualquer PC pareado, e cada PC aceita ou recusa agentes. A autorização vem de um código de app autenticador (TOTP), digitado no PC onde o usuário está: para acessar o PC do escritório a partir do de casa, a tela de liberação aparece no de casa e o do escritório confere o código. O segredo de cada PC fica só nele e no celular; outro PC não consegue gerar código. Cada código vale uma vez. Em outro PC, todo comando a exige, com renovação a cada 2 h; no próprio PC, só terminal de administrador a exige, com renovação a cada 4 h (ticket [071](071-terminal-como-administrador.md)). Reiniciar o app invalida a autorização daquele PC, e atualizar o app invalida todas, em todos os PCs, desconectando os agentes. O agente só escreve num chat quando ele está aguardando resposta (067). As ações ficam numa lista no app e num arquivo. As perguntas 1 a 5 abaixo estão respondidas; o que falta é o desenho técnico das 6 a 8 e o formato criptográfico da autorização.

## Escopo
Descobrir como um agente (por exemplo, o Claude Code) pode observar e operar o app ativo de fora, e propor o desenho com segurança. Entregável: `docs/planos/SPEC-controle-externo-app-ativo.md` e a decisão registrada no ticket 070.

Perguntas a responder:
1. O que o agente precisa fazer: ler a tela e o histórico de uma sessão, enviar teclas e texto, abrir e fechar sessão, clicar na interface, tirar captura? Separar leitura de escrita.
2. Qual é a superfície: o pipe do daemon (sessões, sem interface), a interface do app (WebView2 com depuração remota ou WebDriver anexado ao processo em uso) ou as duas?
3. Como autorizar: o usuário liga o controle por sessão, com expiração? Que prova o agente apresenta (token local, pipe com ACL do usuário)?
4. Como o usuário vê e interrompe o que o agente faz (indicador na barra, botão de cortar, registro das ações)?
5. O que nunca é permitido sem confirmação na hora (apagar sessão, colar em terminal de produção, ação destrutiva).
6. Funciona também a distância, pelo caminho WebRTC do celular, ou só local?
7. Como o agente escolhe o alvo (PC ativo, servidor SSH, peer P2P) e como a mesma autorização vale ou não para cada um? Controle de um PC remoto nunca pode ser mais amplo do que o que aquele PC já deixou o usuário fazer.
8. Como o agente coordena chats que rodam dentro dos terminais: listar, ler o estado (ver 067), enviar instrução, retomar sessão, e como evitar que dois coordenadores escrevam no mesmo chat ao mesmo tempo.

## Critérios de aceite
- Spec com a superfície escolhida, o modelo de autorização, o limite de leitura e escrita e o registro de ações.
- Cada pergunta acima respondida, com as dúvidas que só o usuário decide levadas pela `perguntas-simples`.
- Ticket 070 atualizado com as fatias de implementação e o plano de teste de cada uma.

## Resultado (2026-12-18)

Spec em `docs/planos/SPEC-controle-externo-app-ativo.md`; fatias no 070; perguntas respondidas em `answers/2026_12_18 gerenciador-terminais-remoto 040.md`.
