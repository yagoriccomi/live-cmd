# 052 — Janela sai do encaixe lateral do Windows

**Status:** Aberto
**Origem:** Relato do usuário no Windows; ainda sem reprodução independente.

## Escopo

Com o encaixe de janelas do Windows habilitado, focar a janela principal restaurada e pressionar `Win+Seta direita`. Repetir a partir da janela restaurada com `Win+Seta esquerda`. O usuário relata que o app aceita redimensionamento, mas não permanece na posição de encaixe. Não presumir que a causa seja a mesma do ticket 051.

## Critérios de aceite

- Cada atalho encaixa a janela na metade correspondente da área útil do monitor, respeitando a barra de tarefas.
- A janela mantém tamanho e posição após soltar as teclas e alternar o foco. Só sai do encaixe por ação do usuário ou do Windows.
