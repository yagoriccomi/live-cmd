# 050 — Manter as ações do diálogo SSH acessíveis em janelas baixas

**Status:** Aberto
**Origem:** Auditoria no app dev 0.2.7 com WebView2 instalado.

## Escopo

Abrir Servidores SSH, escolher Adicionar servidor e reduzir a janela. Em 640 × 480 e 560 × 360, Salvar e Cancelar ficaram entre y=669 e y=700, fora da área visível. Em 1280 × 800, ambos ficaram acessíveis.

## Critérios de aceite

- Nos três tamanhos, alcançar os campos, Salvar e Cancelar com mouse e teclado, sem aumentar a janela. Rolagem interna é aceitável.
