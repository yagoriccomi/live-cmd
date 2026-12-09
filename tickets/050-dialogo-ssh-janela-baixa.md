# 050 — Manter as ações do diálogo SSH acessíveis em janelas baixas

**Status:** Fechado (Resolvido)
**Origem:** Auditoria no app dev 0.2.7 com WebView2 instalado.

## Escopo

Abrir Servidores SSH, escolher Adicionar servidor e reduzir a janela. Em 640 × 480 e 560 × 360, Salvar e Cancelar ficaram entre y=669 e y=700, fora da área visível. Em 1280 × 800, ambos ficaram acessíveis.

## Critérios de aceite

- Nos três tamanhos, alcançar os campos, Salvar e Cancelar com mouse e teclado, sem aumentar a janela. Rolagem interna é aceitável.

## Evidência no app dev (2026-12-09)

Na base `42e0315`, Tab não alcançou `ssh-tmux` em 640×480. Após a correção `c28d173`, `050-ssh-responsivo.mjs` passou no WebView2 em 1280×800, 640×480 e 560×360. Tab alcançou os controles, incluindo Salvar e Cancelar; seus centros ficaram acessíveis ao ponteiro após a rolagem interna. A conferência final passou sem retry (2699 ms), sem salvar servidor nem abrir conexão SSH.
