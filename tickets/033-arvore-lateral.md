# 033 — Árvore de arquivos ao lado do terminal (Ctrl+Shift+E)

**Status:** Aberto
**Origem:** `answers/2026_11_27 transferencia-arquivos 001.md`; spec `docs/planos/SPEC-transferencia-arquivos.md`.
**Blocked by:** 029

## Escopo

Ctrl+Shift+E abre e fecha uma árvore de pastas ao lado do terminal, no estilo do VS Code. Ela começa na pasta atual do terminal. Clicar num arquivo escreve `@caminho` no terminal, para mencioná-lo no chat aberto. Cada terminal lembra se a árvore estava aberta, mesmo depois de reiniciar o app.

## Critérios de aceite

- O atalho aparece na Ajuda (F1).
- Vale igual para live-cmd, SSH e terminal local.
- Clicar num arquivo escreve `@caminho` no terminal, entre aspas quando tiver espaço. Dentro da pasta atual, o caminho é relativo; fora dela, absoluto. A menção fica para revisão: o clique não envia Enter. Nomes com quebras de linha ou caracteres de controle não são inseridos.
- O estado aberto ou fechado é guardado por terminal.
