# A04 — Criar, renomear e encerrar sessões

**Status:** Aberto
**Prioridade:** Baixa
**Origem:** pedido do usuário (2026-12-23): o app Android deve ter, quanto possível, as mesmas funções do desktop.
**Blocked by:** A01

## Escopo

Hoje cada conexão cria uma sessão nova chamada "Celular", mesmo quando o usuário só quer ver uma que já existe. Também não há como criar, renomear ou encerrar terminais comuns pelo app.

- Conectar mostra a lista de sessões, sem criar nenhuma.
- Nova sessão, com escolha do shell e da pasta.
- Renomear e encerrar, com confirmação ao encerrar.
- O fim de uma sessão não derruba a conexão com o PC.

## Critérios de aceite

- Conectar dez vezes não deixa sessões sobrando no PC.
- Criar, renomear e encerrar pelo celular aparecem no desktop.
- Digitar `exit` numa sessão volta para a lista, ainda conectado.
