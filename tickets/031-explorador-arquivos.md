# 031 — Explorador de arquivos em duas colunas

**Status:** Aberto
**Origem:** `answers/2026_11_27 transferencia-arquivos 001.md`; spec `docs/planos/SPEC-transferencia-arquivos.md`.
**Blocked by:** 029

## Escopo

Ao escolher "Arquivos…" no menu da sessão ou na barra da janela, abre um explorador com este PC à esquerda e a outra máquina à direita. Arrastar entre as colunas transfere, e também dá para criar pasta e atualizar. A coluna remota abre na raiz do projeto e lembra a última pasta daquela máquina. Navega pelo disco todo.

## Critérios de aceite

- Em 640 × 480 e 560 × 360, origem, destino e ações devem ser acessíveis sem rolar a janela inteira na horizontal. No WebView2 da dev 0.2.7, com ambas as pastas carregadas, o documento ocupou 1013 px e a coluna direita começou em x=520. Cópia local e histórico funcionaram.

- O menu da sessão e a barra abrem uma janela própria, que pode ir para outro monitor sem esconder o terminal.
- Em terminal local, as duas colunas mostram pastas deste PC e permitem copiar entre elas.
- Em transferências remotas de pastas, o ZIP inclui as subpastas e o destino só aparece como concluído após a verificação e a extração.
- Enviar e baixar arquivos e pastas entre as colunas funciona em live-cmd e SSH.
- Sem SFTP no SSH, o explorador não abre a coluna remota e mostra como habilitá-lo naquela máquina.
- Reabrir o explorador volta à última pasta daquela máquina.
