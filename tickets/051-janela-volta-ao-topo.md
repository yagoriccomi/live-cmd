# 051 — Janela volta ao topo ao ser redimensionada

**Status:** Pronto para humano
**Origem:** Relato do usuário no Windows; ainda sem reprodução independente.

## Escopo

Com a janela principal restaurada, posicioná-la no meio da área de trabalho, longe das bordas de encaixe. Reduzir e depois ampliar pela borda inferior. O usuário relata que a janela volta ao topo da tela independentemente do tamanho. Trata-se de posição vertical, não de ficar sobre outros aplicativos.

## Critérios de aceite

- Ao redimensionar pela borda inferior ou direita, a borda superior permanece na posição escolhida, enquanto houver espaço disponível.
- Após soltar o mouse, a janela não salta para o topo. Validar separadamente do encaixe pelo teclado (052).

## Evidência local (2026-12-18)

- **Causa:** a janela `terminal` não tem decoração, mas o Windows mantém uma borda invisível de redimensionamento (9 px à esquerda, à direita e embaixo, medida com `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)`). Quando a borda inferior chega perto da barra de tarefas, o `fit_window` mede pelo retângulo externo, vê um estouro falso e prende `y` até a área caber, o que desloca a janela para cima. A causa não está no JavaScript da UI.
- **Correção:** `window_fit::fit_visible` faz o encaixe pelo retângulo do cliente (`inner_position`/`inner_size`) e converte o resultado de volta para coordenadas externas.
- **Prova:** teste `bottom_resize_near_taskbar_keeps_top_051`, que falhava com o `fit` antigo e passa com o novo. Robô Win32 (`SetCursorPos` + `mouse_event`) arrastando a borda inferior até 8 px da barra: depois de soltar, a janela continua com o topo em `y=375` (`win=450,375,1800,1005`). O robô não reproduziu o salto na base de forma estável. O salto até `y=0` só apareceu com o cursor passando da área útil, e isso é o encaixe vertical do próprio Windows.
- **Comando:** `cd desktop/app && cargo test window_fit`.
- **Para o humano:** confirmar com o mouse real.
