# Ticket 017 — Lista de sessões: nome da pasta, grupos e arraste

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** [016](016-coluna-unica.md)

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
