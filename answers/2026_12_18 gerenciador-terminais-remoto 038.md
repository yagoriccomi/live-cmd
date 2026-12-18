# Decisões — gerenciador-terminais-remoto — 2026-12-18
**Contexto:** Tickets 069 e 070: um agente externo (Claude Code, Codex, OpenClaude, Antigravity) dispara comandos no PC ativo, em servidores SSH e em PCs pareados, e coordena os chats de agente que rodam nos terminais.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Bloqueante | O que o agente pode fazer com o controle ligado | Ler e escrever à vontade; ação destrutiva (apagar, fechar sessão) pede o sim do usuário | O agente coordena chats sem aprovação por passo |
| 2 | Bloqueante | Como o agente se conecta ao Live CMD | Conector MCP instalado pelo Live CMD | Serve a todos os agentes do usuário, sem depender da tela |
| 3 | Bloqueante | Por onde começar | Primeira versão: PC ativo e chats de agente; SSH e PCs pareados na fatia seguinte | Entrega antes o uso principal (coordenar chats) |
| 4 | Importante | Onde o agente que comanda pode rodar | Em qualquer PC pareado (o usuário escolheu contra a recomendada, que era só no PC do app) | Exige que um PC invadido não consiga comandar os outros (itens 6 e 9) |
| 5 | Importante | Como ligar o controle | Por tempo: 12 h, renovação explícita | Esquecer ligado não deixa aberto para sempre |
| 6 | Importante | PC remoto precisa autorizar | Cada PC tem a própria chave "aceitar agente" | Um PC invadido só alcança os PCs que o usuário liberou |
| 7 | Importante | Como evitar atropelo nos chats | O agente só envia quando o chat está aguardando resposta | Depende do ticket 067 (estados do chat) |
| 8 | Detalhe | Onde ver o que o agente fez | Lista no app, na hora, e arquivo com o histórico | Confere na hora e depois |
| 9 | Bloqueante | Onde fica a chave que autoriza o envio de comandos entre PCs | No celular. O usuário aprova a sessão com biometria, e o celular assina uma autorização de 12 h que os PCs exigem em todo comando. Nenhum PC guarda chave capaz de criar ou estender essa autorização | Um PC invadido não forja autorização nova, mas usa a que estiver valendo até ela vencer |
| 10 | Bloqueante | Como renovar a autorização | O celular pede biometria por notificação; o prazo depende do alvo (item 11) | O agente para se o usuário não renovar (por exemplo, dormindo) |
| 11 | Bloqueante | Quando a biometria do celular é exigida (substitui o prazo único de 12 h dos itens 9 e 10) | Outro PC: sempre, para qualquer terminal ou comando, renovada a cada 4 h. Próprio PC: só para terminal de administrador, renovada a cada 12 h; terminal comum no próprio PC não pede. Reiniciar o app do Live CMD (inclusive por reinício do PC) invalida a autorização e pede biometria de novo; reiniciar só um terminal não | Um PC invadido nunca comanda outro sem a autorização de 4 h; o uso local comum fica sem atrito |
| 12 | Bloqueante | Terminais com permissão de administrador | Terminal comum nunca roda como administrador. Rodar como administrador é escolha explícita por terminal e exige a autorização do item 11 | Novo ticket 071 |
| 14 | Bloqueante | De onde vem o segundo fator (substitui a biometria no celular dos itens 9 a 11) | Código de 6 dígitos de app autenticador (TOTP), digitado no PC onde o usuário está. Para acessar outro PC, a tela de liberação aparece no PC de origem, e o PC de destino confere o código. Cada código vale uma vez | Funciona sem o app do Live CMD no celular. O segredo do autenticador de cada PC fica só nele e no celular, então outro PC invadido não gera código. Limite: um PC de origem invadido vê o código digitado e herda a autorização de 2 h que ele abre |
| 15 | Importante | Aprovar também pelo celular | Depois da primeira versão, o app Android do Live CMD vira segunda forma de aprovar, com o mesmo poder do código do autenticador; o usuário escolhe na hora | Ticket 072 |
| 16 | Importante | Prazo da autorização entre PCs | Passa de 4 h para 2 h | Já aplicado no 069, 071 e 072; o ticket 074 foi absorvido |
| 17 | Importante | Até onde vai o agente | Usa o app inteiro: configurações, pareamento de celulares e PCs, servidores SSH, conexões; conceder acesso novo exige o segundo fator na hora | Ticket 073 |
| 18 | Importante | Prazo da autorização de terminal de administrador no próprio PC | Passa de 12 h para 4 h, por segurança | Já aplicado no 069, 071 e 072 |
| 13 | Importante | O que acontece numa atualização do app | Toda atualização força a renovação de todas as autorizações, em todos os PCs, e desconecta os agentes | Um intruso com autorização valendo perde o acesso a cada atualização |

**Confirmações** (decisões antigas que continuam valendo): nenhuma.
**Premissas** (recomendadas aceitas por "não sei" ou não perguntadas no modo só bloqueantes): nenhuma.
**Ainda em aberto** (dependiam de algo fora desta sessão):
- Se a autorização do celular vale também para comandos no próprio PC ativo, ou só para os envios entre PCs.
- O que acontece com um comando em andamento quando a autorização vence: termina ou é interrompido.
- Desenho criptográfico da autorização (formato, chave do celular, revogação) fica para a spec do 069.
