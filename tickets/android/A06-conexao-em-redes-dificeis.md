# A06 — Conectar em redes difíceis

**Status:** Aberto
**Prioridade:** Baixa
**Origem:** pedido do usuário (2026-12-23): o app Android deve ter, quanto possível, as mesmas funções do desktop.
**Blocked by:** A01

## Escopo

O celular só tenta conexão direta. Em redes restritas ela pode falhar, enquanto o desktop já tem servidor de retransmissão (TURN) e conexão manual por código.

- Usar o servidor de retransmissão configurado pelo usuário.
- Conexão manual por código, inclusive no primeiro pareamento (equivalente ao 042 e ao 046).
- Mostrar se a conexão está direta ou por retransmissão.

## Critérios de aceite

- Com a conexão direta bloqueada, o celular conecta pela retransmissão.
- Com a sinalização fora do ar, o celular conecta por código.
- Credenciais e códigos não aparecem em log.
