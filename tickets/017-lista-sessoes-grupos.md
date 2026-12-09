# Ticket 017 — Lista de sessões: nome da pasta, grupos e arraste

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Fechado (Resolvido) · **Bloqueado por:** [016](016-coluna-unica.md)

## Contexto

Não dá para reordenar os terminais e o nome do card mostra o caminho inteiro (#9, #10, #11).

## Escopo

- Nome do card = nome da pasta atual; acompanha `cd`, salvo se renomeado à mão. Caminho continua embaixo.
- Grupos automáticos pela raiz do projeto git; fora de projeto, pela pasta atual.
- Arrastar e soltar reordena, move entre grupos e cria grupos manuais; manual sobrepõe o automático.
- Grupo fixo ("Fixar no topo"): fica acima de todos os grupos daquele host (#37).
- Ordem, grupos e grupo fixo salvos no host (valem para todo cliente).

## Critérios de aceite

- Reordenar e mover entre grupos persiste após reiniciar o app.
- `cd` atualiza o nome; renomeado à mão não muda.

## Evidência no app dev (2026-12-09)

- **Critério 1 — passou.** `017-cards-ordem.mjs` (17.816 ms, saída 0): três cards reordenados; ordem conferida após reabrir. Dois cards movidos para grupo manual; associação conferida após nova abertura.
- **Critério 2 — passou após correção.** Na base, o título não acompanhava `cd`. Na revisão `24ec180`, `017-cd-nome.mjs` confirmou que `cd C:\Windows` muda o título para `Windows`. Após renomear para `PowerShell`, `cd C:\Windows\System32` atualizou o subtítulo e preservou o nome manual.
- Verificação independente no WebView2 isolado, sem retry: `017-cards-ordem.mjs` e `017-cd-nome.mjs` passaram. Correção integrada na branch de execução em `46f674c`.
