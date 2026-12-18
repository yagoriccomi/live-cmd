# 069 — Pesquisa: controle externo do app ativo
**Status:** Aberto
**Tipo:** research
**Origem:** Pedido do usuário (voz, 2026-12-18). Hoje um agente só consegue conferir o app real numa instância isolada de teste. Ele não consegue operar o app que o usuário está usando.
**Relacionado:** [043 — E2E de sinalização local](043-e2e-sinalizacao-local.md).

## Situação atual
- O e2e (`desktop/app/e2e`, README seção "Teste e2e do app real") usa `tauri-driver` e `msedgedriver` (WebDriver) sobre uma instância separada. A variável `LIVE_CMD_INSTANCE` isola o pipe do daemon, dispensa a instância única e abre o terminal (`desktop/app/src/main.rs`).
- Essa instância não é o app em uso: não tem as sessões, abas e cards reais do usuário.
- O daemon já expõe um pipe local (`ServiceClient`, `live_cmd_echo::ipc`). Não há API documentada para um agente externo listar, ler ou escrever nas sessões do app ativo.

## Escopo
Descobrir como um agente (por exemplo, o Claude Code) pode observar e operar o app ativo de fora, e propor o desenho com segurança. Entregável: `docs/planos/SPEC-controle-externo-app-ativo.md` e a decisão registrada no ticket 070.

Perguntas a responder:
1. O que o agente precisa fazer: ler a tela e o histórico de uma sessão, enviar teclas e texto, abrir e fechar sessão, clicar na interface, tirar captura? Separar leitura de escrita.
2. Qual é a superfície: o pipe do daemon (sessões, sem interface), a interface do app (WebView2 com depuração remota ou WebDriver anexado ao processo em uso) ou as duas?
3. Como autorizar: o usuário liga o controle por sessão, com expiração? Que prova o agente apresenta (token local, pipe com ACL do usuário)?
4. Como o usuário vê e interrompe o que o agente faz (indicador na barra, botão de cortar, registro das ações)?
5. O que nunca é permitido sem confirmação na hora (apagar sessão, colar em terminal de produção, ação destrutiva).
6. Funciona também a distância, pelo caminho WebRTC do celular, ou só local?

## Critérios de aceite
- Spec com a superfície escolhida, o modelo de autorização, o limite de leitura e escrita e o registro de ações.
- Cada pergunta acima respondida, com as dúvidas que só o usuário decide levadas pela `perguntas-simples`.
- Ticket 070 atualizado com as fatias de implementação e o plano de teste de cada uma.
