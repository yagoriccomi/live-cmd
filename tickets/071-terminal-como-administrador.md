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

## Evidência (2026-12-18, branch `exec/071-terminal-admin`)
- Ajudante elevado: `live-cmd-termd --admin-pty <nome> <pid>` aberto por `ShellExecuteExW runas`; dois named pipes com SDDL só do usuário e rótulo de integridade média, `FIRST_PIPE_INSTANCE`, `PIPE_REJECT_REMOTE_CLIENTS`, pid conferido dos dois lados; pipe quebrado mata o shell (reinício fecha o terminal de administrador). Testes `adminpty` (echo pelos pipes, kill, protocolo).
- Hub: `session_create` com `admin` e `code`, `admin_unlock`, `admin_status`, `admin_locked`, `admin_reset` no início do app. Regra única `Hub::admin_digita` (só conexão local e com autorização válida) em `input`, `history_run` e `agent_type`. Sessão de administrador fora do `sessions.json`. Testes `admin_tests` (5), um por regra.
- App: cadastro do autenticador com QR em Configurações, "Perdi o celular" por `--totp-reset` com runas, aviso de UAC mudo, "Novo terminal como administrador" com pedido do código, marcador "Admin" com texto e `aria-label` no card e na aba, aviso "bloqueado" com "Digitar código".
- `comum_de_app_elevado` rodado num processo elevado: ok (no comum `net session` falha, no de administrador passa).
- e2e no app real em instância isolada: `cd desktop/app/e2e && E2E_INSTANCE=e2e071 E2E_PORT=4471 ONLY=100 node run.mjs` → `ok 100-terminal-admin.mjs`.
- Baterias: `desktop` 270 ok, 12 ignorados; `desktop/app` 59 ok; `node --test ui/` 13 ok; clippy 0 erros. Verificação independente: PASS (depois da correção do `history_run`).
- Falta, por isso o Status não muda:
  - digitação de outro PC no terminal de administrador, que liga à autorização de 2 h da fatia 7 do 070 (decisão 044 item 3; a 0.2.10 espera);
  - ligação completa do agente pelo MCP, depois que o Orquestrador integrar o 070;
  - recusa real do UAC e "Perdi o celular" sem teste de verdade, porque este PC eleva sem aviso (`ConsentPromptBehaviorAdmin = 0`).
