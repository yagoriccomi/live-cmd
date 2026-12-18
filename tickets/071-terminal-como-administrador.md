# 071 — Terminal como administrador, separado dos comuns
**Status:** Aberto
**Tipo:** task
**Origem:** Pedido do usuário (voz, 2026-12-18). Decisões em [`answers/2026_12_18 gerenciador-terminais-remoto 038.md`](../answers/2026_12_18%20gerenciador-terminais-remoto%20038.md), itens 11 e 12.
**Relacionado:** [069 — Pesquisa: controle externo do app ativo](069-pesquisa-controle-externo-app-ativo.md), [070 — Implementar o controle externo](070-implementar-controle-externo-app-ativo.md).

## Situação atual
O app não tem código para elevar terminal (não há `runas`, manifesto `requireAdministrator` nem checagem de elevação em `desktop/`). Não há como abrir um terminal de administrador pelo app.

## Escopo
- Terminal comum nunca roda como administrador, mesmo que o app ou o daemon tenham sido abertos elevados.
- O usuário pode abrir, por terminal, um terminal de administrador. É uma escolha explícita e fica marcada de forma visível no card e na aba.
- Abrir ou usar terminal de administrador exige a autorização do segundo fator (código do app autenticador, digitado no PC onde o usuário está):
  - no próprio PC, válida por 4 h;
  - em outro PC, válida por 2 h (em outro PC qualquer comando já exige essa autorização, pelo 069).
- Vencida a autorização, o terminal de administrador para de aceitar entrada até novo código.
- Reiniciar o app do Live CMD (o que inclui reiniciar o PC) também invalida a autorização; reiniciar só um terminal não invalida: o código é pedido de novo, mesmo antes das 4 h (ou das 2 h, em outro PC). A autorização não fica gravada em disco de forma que sobreviva ao reinício.
- Atualização do app força a renovação de todas as autorizações, em todos os PCs: as de 4 h e as de 2 h caem, os agentes conectados são desconectados e o código é pedido de novo. Assim um intruso que tenha uma autorização valendo perde o acesso.
- Vale para o usuário no app e para um agente pelo conector MCP do 070.

## Critérios de aceite
- Prova de que um terminal comum aberto por um app elevado roda sem elevação (por exemplo, `net session` falha nele).
- Prova de que o terminal de administrador só abre com a autorização válida e recusa entrada depois que ela vence ou depois de reiniciar o app.
- O marcador de administrador aparece no card e na aba sem depender só de cor.
- Teste no app real, em instância isolada.

## Perguntas para a spec
- Como o daemon cria um processo elevado sem rodar inteiro elevado (serviço separado, tarefa agendada, `ShellExecute` com `runas` e o aviso do UAC do Windows).
- Como o terminal de administrador sobrevive a reinício do app, se é que deve sobreviver.

Decisões das perguntas para a spec: [`answers/2026_12_18 gerenciador-terminais-remoto 041.md`](../answers/2026_12_18%20gerenciador-terminais-remoto%20041.md). Elevação pelo aviso do UAC; reinício do app fecha o terminal de administrador.

## Evidência (parcial, 2026-12-18)
- Terminal comum de app elevado: `conpty.rs` cria o processo com token Safer "usuário comum" e integridade média (`CreateProcessAsUserW`) quando o processo está elevado. Prova automática: `cd desktop && cargo test --lib -- --ignored comum_de_app_elevado` num terminal "Como administrador" (exige `net session` falhar no filho). Ainda não rodado elevado.
- Regra de autorização: `desktop/src/admin.rs` (`Admin::abrir/entrada/reinicio`, relógio injetado, sobre `totp.rs`). Testes: recusa antes do UAC sem código, entrada recusada após 4 h, reinício revoga e devolve os terminais a fechar. Vermelho visto (3 falhas com a checagem desligada) e verde.
- Baterias: `cd desktop && cargo test` saida=0 (257 ok, 12 ignorados); `cd desktop/app && cargo test` saida=0 (57 ok); `node --test ui/` saida=0.
- Falta: ajudante elevado (`--admin-pty` por `ShellExecuteExW runas` + pipe com ACL do usuário), ligar `Admin` ao caminho de entrada/criação do hub e ao reinício, pedido na UI e marcador no card e na aba. Por isso o Status não muda.
