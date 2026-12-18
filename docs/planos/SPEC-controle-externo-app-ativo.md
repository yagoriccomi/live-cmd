# SPEC — Controle externo do app ativo (069)

Decisões do usuário: [`answers/2026_12_18 gerenciador-terminais-remoto 038.md`](../../answers/2026_12_18%20gerenciador-terminais-remoto%20038.md). Esta spec responde às perguntas 6 a 8 do ticket 069 e define o formato da autorização. As perguntas abertas foram respondidas em `answers/2026_12_18 gerenciador-terminais-remoto 040.md`.

## 1. Superfície

- O Live CMD instala um **conector MCP** local. O agente (Claude Code, Codex, OpenClaude, Antigravity) o abre como processo filho e fala com ele por stdio.
- O conector não guarda estado nem segredo. Ele só traduz ferramentas MCP em pedidos ao **daemon do PC onde roda**, pelo pipe local já existente. O pipe aceita só o usuário do Windows dono do daemon e exige o token local do daemon.
- O conector se apresenta como **agente**, com nome do programa e um identificador de conexão. O daemon distingue pedido de agente de pedido da interface do app; só pedidos de agente passam pelas regras abaixo.
- A interface do app (WebView) não é superfície do agente na primeira versão. Captura de tela e clique ficam fora (o 073 cobre o resto do app por ferramentas MCP, uma por ação).
- Com o controle desligado, o daemon recusa toda conexão marcada como agente com "controle desligado". Nada muda para o app e para o celular.

## 2. Ferramentas da primeira versão (PC ativo e chats)

Leitura (sem confirmação): listar sessões; ler tela atual e histórico de uma sessão; listar chats de agente com o estado do 067; ler o registro de ações.

Escrita (sem confirmação): enviar texto e teclas a uma sessão; criar sessão; renomear; retomar chat encerrado; enviar instrução a um chat (regras da seção 7).

Pede o sim do usuário na hora: fechar ou apagar sessão; remover chat; qualquer ação que conceda acesso novo (073, que também exige o segundo fator). O pedido aparece no app como aviso com "Permitir" e "Recusar"; sem resposta em 2 min, vale "Recusar". Quando o alvo é outro PC, o aviso aparece no PC de origem, onde o usuário está; o destino aceita a confirmação vinda de um par com autorização de 2 h válida (`answers/2026_12_18 gerenciador-terminais-remoto 040.md`, 1).

Terminal de administrador (071): abrir ou escrever exige autorização do segundo fator (seção 4).

## 3. Escolha do alvo e limite (pergunta 7)

- Toda ferramenta recebe um **alvo**: `local` (PC ativo) ou o identificador de um PC pareado (a chave pública dele). Servidor SSH é uma sessão dentro de um alvo, não um alvo à parte: o agente abre ou usa a sessão SSH pelo PC que já a alcança. `listar_alvos` devolve o PC ativo e os PCs pareados conectados, com o estado "aceita agente" e "autorização válida até".
- Para outro PC, o daemon local repassa o pedido pelo canal P2P já autenticado, como um cliente comum. O PC de destino aplica **as mesmas regras que aplica a esse cliente** hoje, mais três: sua chave "aceitar agente" ligada, autorização de 2 h válida para o PC de origem, e confirmação para ação destrutiva. O pedido repassado nunca ganha poder que o cliente comum não teria. Assim o controle remoto nunca é mais amplo do que o PC remoto já permite.
- O PC de destino não repassa adiante: um pedido de agente que chega por P2P não pode sair por P2P para um terceiro PC. Para alcançar o terceiro, o agente usa a origem direto, e o terceiro exige a própria autorização.
- Ordem de entrega (decisão 3): primeira fatia só `local`; PCs pareados e SSH na fatia seguinte.

## 4. Autorização com o app autenticador

### 4.1 Segredo
- Cada PC gera um segredo TOTP próprio (160 bits, RFC 6238, SHA-1, 6 dígitos, passo de 30 s) ao ligar o recurso. Ele aparece uma vez como QR `otpauth://` para o app autenticador, com o nome do PC no rótulo.
- O segredo fica só nesse PC, cifrado com DPAPI do usuário do Windows, e no celular. Nunca trafega pelo P2P nem pelo pipe. Nenhum PC guarda segredo de outro.

### 4.2 Fluxo entre PCs (origem A, destino B)
1. O agente em A pede algo em B sem autorização válida. B responde "autorização necessária", com um desafio: número aleatório de 16 bytes, válido por 2 min.
2. A mostra a tela de liberação: "Digite o código do autenticador de **B**".
3. A envia a B, pelo canal P2P já autenticado pelas chaves de pareamento: o código, o desafio e o identificador da conexão.
4. B confere o código com o seu segredo (aceita o passo atual e o anterior), o desafio (existe, não venceu, não foi usado) e o canal (a chave do par é a de A).
5. B cria a autorização em memória: par A, prazo de 2 h, época atual (4.4). Responde "liberado até HH:MM".

O código prova a B que o usuário tem o celular, sem A conhecer o segredo de B. O desafio amarra o código a esse pedido. O canal amarra a autorização ao PC A: outro PC que veja o código não a usa.

### 4.3 Anti-replay
- B guarda o último passo TOTP aceito e recusa qualquer código de passo igual ou anterior (cada código vale uma vez, inclusive entre pares diferentes).
- O desafio é de uso único e preso à conexão.
- Após 5 códigos errados em 10 min, B recusa novas tentativas por 10 min e registra o evento.

### 4.4 Validade e invalidação
- A autorização vive só na memória do daemon do destino. Reiniciar o app ou o PC a apaga (decisão 11).
- Prazos: 2 h para pedidos vindos de outro PC; 4 h para terminal de administrador no próprio PC (o fluxo local é o mesmo, sem passo P2P: A = B).
- Cada PC tem uma **época**: o número da versão do app. A autorização guarda a época do destino e a da origem.
- Atualização (decisão 13): o PC atualizado reinicia, então perde as próprias autorizações e derruba os agentes conectados. Ao reconectar a cada par, ele envia "época nova", assinada com a chave de pareamento. O par que recebe apaga **todas** as autorizações que concedeu e que recebeu, de qualquer PC, e desconecta os agentes. PC desligado aplica ao reconectar. Limite: dois PCs que não falam com o atualizado mantêm a autorização entre si até ele aparecer ou o prazo vencer. Esse limite é aceito; o prazo de 2 h fecha a janela (`answers/2026_12_18 gerenciador-terminais-remoto 040.md`, 2).
- Vencida a autorização com comando em andamento: o comando já enviado termina e nova entrada é recusada até código novo (`answers/2026_12_18 gerenciador-terminais-remoto 040.md`, 3).

### 4.5 Uso local sem segundo fator
Terminal comum no próprio PC não pede código (decisão 11). No próprio PC, a chave "aceitar agente" liga o agente por 12 h, renovadas com um clique no app, sem código (`answers/2026_12_18 gerenciador-terminais-remoto 040.md`, 4).

## 5. Indicador e interrupção
- Com agente conectado, a barra do app mostra "Agente conectado: <nome>" com o alvo e o prazo. Botão "Cortar" desconecta todos os agentes na hora e revoga as autorizações daquele PC.
- O PC de destino mostra o mesmo indicador para agentes vindos de outro PC, com o nome do PC de origem.

## 6. Registro de ações
- Toda ação de agente (incluindo recusas) entra numa lista no app, atualizada na hora, e num arquivo por dia (JSON por linha) na pasta de dados do Live CMD: hora, PC de origem, agente, alvo, ferramenta, sessão, resultado. Texto enviado ao terminal fica resumido (primeiros 200 caracteres); segredos colados não são filtrados, por isso o arquivo herda a permissão só do usuário.
- O registro fica em cada PC que executa a ação; a origem registra o pedido e o resultado.
- Retenção: 30 dias, apagados ao abrir o app.

## 7. Coordenação de chats (pergunta 8)
- `listar_chats` devolve id, nome, pasta, agente e estado do 067 (trabalhando, aguardando resposta, aguardando tarefa em segundo plano, concluído, falha, desconhecido).
- `ler_chat` devolve a tela e o histórico recente.
- `enviar_ao_chat` só é aceito com o estado "aguardando resposta" (decisão 7). Fora dele, o daemon recusa com "chat ocupado", sem enfileirar.
- **Trava de coordenador:** o primeiro agente que envia a um chat ganha a trava dele por 10 min, renovada a cada envio. Outro agente recebe "chat coordenado por <agente> em <PC>". A trava cai ao vencer, ao desconectar o dono ou quando o usuário digita no chat. O usuário sempre pode escrever; ele não pega trava.
- `retomar_chat` usa a retomada já existente (mesmo id de sessão).

## 8. Celular a distância (pergunta 6)
O celular hoje é cliente P2P do PC, com as permissões que já tem. O app Android tem as mesmas capacidades de um PC: pode ser origem do agente, digitar o código TOTP e mostrar "Permitir/Recusar". Entra como fatia própria, depois da versão desktop (`answers/2026_12_18 gerenciador-terminais-remoto 040.md`, 5). A aprovação pelo app Android como segundo fator é o 072.

## 9. Fatias de implementação (070)
Cada fatia tem prova na instância isolada do e2e e prova de que o controle desligado recusa o agente.

1. **Pipe aceita agente e chave de controle.** Marca "agente" na conexão do pipe; chave "aceitar agente" persistida; recusa com controle desligado. Teste: unidade no daemon (recusa, aceite, app não afetado); e2e com instância isolada.
2. **Conector MCP de leitura.** Binário stdio; `listar_alvos`, `listar_sessoes`, `ler_sessao`. Teste: cliente MCP de teste contra instância isolada lê uma sessão criada pelo app.
3. **Escrita local e confirmação.** `enviar`, `criar_sessao`, `renomear`; fechar/apagar com aviso "Permitir/Recusar" e recusa após 2 min. Teste: escrita aparece no terminal; fechar sem resposta é recusado; com "Permitir" fecha.
4. **Registro e indicador.** Lista no app, arquivo diário, retenção, botão "Cortar". Teste: cada ação das fatias 2-3 aparece no arquivo; "Cortar" derruba o conector em menos de 1 s.
5. **Chats.** `listar_chats`, `ler_chat`, `enviar_ao_chat` com estado do 067, trava de coordenador, `retomar_chat`. Depende do 067. Teste: envio recusado em "trabalhando"; segundo agente recusado com a trava; trava cai ao vencer e ao usuário digitar.
6. **Segredo TOTP e autorização local.** Geração, QR, DPAPI, verificação com anti-replay e bloqueio por erros, autorização em memória de 4 h para o 071. Teste: vetores da RFC 6238; código reusado recusado; reinício apaga; prazo vencido recusa.
7. **Repasse a PC pareado.** Alvo remoto, desafio, tela de liberação na origem, autorização de 2 h no destino, sem repasse em cadeia, mesmas permissões do cliente comum. Teste: dois daemons isolados; sem código recusa; código de outro PC recusa; código visto por um terceiro PC não serve; pedido além do permitido ao cliente comum recusa.
8. **Época e atualização.** Época = versão; aviso assinado de época nova; apagar autorizações e derrubar agentes. Teste: simular versão nova num daemon; o par apaga as autorizações ao reconectar.
9. **SSH pelo alvo.** Sessões SSH abertas pelo agente no PC que as alcança. Teste: servidor SSH de teste local; sessão aberta pelo agente aparece no app.

## Pontos de apoio no código
- Pipe local, ACL por SID e token: `desktop/src/ipc.rs` (`Endpoint::user`, `ServiceClient`, `Server`, `Hello` com `build`, `LIVE_CMD_INSTANCE` para o e2e).
- Autenticação do par P2P (Ed25519, transcrito amarrado à conexão, OTK no pareamento): `desktop/src/auth.rs` (`transcript`, `sign`, `verify`, `Host`).
- Pedidos do cliente ao host (lista do que um cliente comum pode fazer): `desktop/src/proto.rs` (`Req`, `parse_control`).
- Sessões e retomada: `desktop/src/session.rs`, `desktop/src/lib.rs`.
- Chats de agente: `desktop/app/src/agents.rs` (`agent_list`, `agent_resume`, `view`).
- PCs pareados e conexão: `desktop/app/src/term.rs` (`term_connections`, `connect`, `remote_add`).
- SSH: `desktop/app/src/ssh.rs`, `desktop/src/ssh.rs`.
- Dependências já presentes para TOTP e assinatura: `hmac`, `sha1`, `ed25519-dalek` em `desktop/Cargo.toml`.
