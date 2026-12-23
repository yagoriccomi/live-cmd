# A03 — Reconectar sozinho

**Status:** Aberto
**Prioridade:** Baixa
**Origem:** pedido do usuário (2026-12-23): o app Android deve ter, quanto possível, as mesmas funções do desktop.
**Blocked by:** A01

## Escopo

Hoje qualquer queda encerra a conexão e o usuário precisa tocar em Conectar. O app passa a reconectar sozinho e a voltar à mesma sessão, sem perder a saída gerada durante a queda.

- Vale para troca entre Wi-Fi e dados móveis e para a volta do segundo plano.
- O app avisa o PC quando vai para segundo plano e quando volta.

## Critérios de aceite

- Trocar de Wi-Fi para dados móveis volta à mesma sessão sem toque.
- A saída gerada durante a queda aparece depois da volta, ou o app avisa que parte dela se perdeu.
- Nenhuma tecla é enviada duas vezes.
- Desconectar pelo botão não dispara reconexão.
