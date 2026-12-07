# Decisões — gerenciador-terminais-remoto — 2026-12-07

**Contexto:** página interativa do checklist da v0.2.7 (`handoff/gerenciador-terminais-remoto/007 - 07_12_2026 v0.2.7 o que conferir.md`) estava confusa.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Bloqueante | O que mais atrapalha na página | Texto e arrumação | Itens reescritos com passos numerados, sem hash nem número de ticket no título; cada item vira um cartão com botões |
| 2 | Importante | Campo de nota sempre à mostra | Só aparece ao marcar Falhou; Falhou se divide em Totalmente e Parcialmente | Estados `[!]` e `[~]` no `.md` |
| 3 | Importante | Estados além de feito/não feito | Passou, Falhou, Não testado e Não dá para testar agora | Estados `[x]`, `[!]`/`[~]`, `[ ]`, `[-]` |
| 4 | Detalhe | Itens fora do app e pendências técnicas na página | Tirar da página e deixar só no documento | Marcador `<!-- fim do checklist` corta a página; PR #10 registrado como merged |
