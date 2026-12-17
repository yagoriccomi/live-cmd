# 066 — Suspender terminais inativos e retomar pela tela

**Status:** Aberto
**Origem:** Pedido do usuário.
**Relacionado:** [063 — Recarregar sessão](063-recarregar-sessao.md), [067 — Estados do chat](067-estados-chat.md).

## Escopo

Encerrar os processos dos terminais de um card após 5 minutos sem atividade, desde que não haja tarefa em execução em primeiro ou segundo plano. Manter no card a última tela visível, identificada como suspensa. Ao interagir com essa tela, abrir um novo terminal e retomar a conversa pelo ID exato, preservando o diretório de trabalho.

## Critérios de aceite

- O encerramento libera os recursos dos processos. Não suspende o card enquanto houver trabalho em curso ou quando não for possível determinar isso com segurança.
- A tela suspensa permanece legível, indica o estado e permite retomar por mouse ou teclado sem escolher a conversa manualmente.
- A retomada começa na primeira interação, mostra o progresso de abertura e não cria terminais duplicados. Se falhar, mantém o histórico e permite tentar novamente.
- Se a conversa ou o trabalho não puder ser retomado com segurança, o terminal permanece aberto.
