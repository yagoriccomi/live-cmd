# Ticket 022 — Atalhos padrão sem conflito com o terminal

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** [021](021-guias.md)

## Contexto

Atalhos básicos não funcionam (ex.: F2). Regra (#23): com o terminal em foco, a tecla vai para o terminal; exceções (`Ctrl+Shift+…`, `Ctrl+Tab`, `F11`) ficam com o app.

## Escopo

- Fora do terminal: `F2` renomeia, `Delete` fecha, `Enter` abre, `F1` ajuda.
- Painel dividido: `Ctrl+W` sai, `Ctrl+Shift+W` fecha o painel focado.
- Dividir painel: `Ctrl+Shift+D`. Paleta sem atalho padrão; fica numa seção de personalização em Configurações.
- Guias: `Ctrl+Tab` / `Ctrl+Shift+Tab` (já existe).
- Janela: `F11` tela cheia (`Esc` sai); recarregar com `Ctrl+Shift+R`.
- Zoom: `Ctrl+=` ou `Ctrl++` (normal e numpad) aumenta, `Ctrl+-` (normal e numpad) diminui, `Ctrl+0` volta ao padrão; `Ctrl+scroll` continua. Também é exceção à regra #23 (#52):
  - Terminal em foco: muda só o tamanho do texto dos terminais, sempre igual em todos (inclusive os dois painéis do dividido).
  - Sem foco no terminal: muda só o app (texto e ícones), terminais ficam como estão.
- Bug: `PageUp` / `PageDown` não rolam. `Shift+PageUp/PageDown` rola o histórico sempre; sem `Shift`, no shell rola a tela e em programas de tela cheia (vim, less, htop) vai ao programa.

- `F5` recarrega a tela, dentro e fora do terminal. No dividido, só o painel focado; sem foco, os dois. Com o terminal em foco, o `F5` também segue para o programa (mc, htop).

## Critérios de aceite

- Cada atalho funciona no contexto descrito e nenhum rouba tecla do terminal fora das exceções.
- Zoom com terminal em foco muda todos os terminais juntos e não mexe no app; sem foco, muda o app e não mexe nos terminais.
- Tabela de atalhos em Configurações > Atalhos reflete a lista.
