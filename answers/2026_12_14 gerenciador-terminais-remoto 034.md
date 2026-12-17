# Decisões — gerenciador-terminais-remoto — 2026-12-14

**Contexto:** Limites aceitos para a cópia no terminal (064), depois do protótipo com os bits de wrap enviados no `screen_snapshot`.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Importante | Caractere largo (ex.: `界`) que cai na borda da linha: como copiar? | Aceitar a quebra. | Sem fork do `vt100`. Nesse caso raro, a cópia mantém uma quebra a mais. |
| 2 | Importante | Dados que já saíram do histórico do host perdem a marca de wrap no attach. Aceitar? | Aceitar o limite. | O snapshot preserva a marca de tudo o que ainda está na tela e no histórico. O trecho que o host já descartou pode copiar com quebras a mais. O protocolo do attach não muda. |

**Confirmações:** Desenho (a): a cópia lê `row_wrapped()` do parser vivo e o `screen_snapshot` envia `wrapped` por linha. Protótipo fora do repositório: `C:/Users/yagor/AppData/Local/Temp/t064-wrapbits.Kyd8/proto` (6 testes aprovados).
**Premissas:** O bit restaurado de uma linha é descartado quando saída nova altera essa linha. O reflow do redimensionamento ainda precisa de teste.
**Ainda em aberto:** Nenhuma decisão de produto.
