# 035 — Histórico de transferências por máquina

**Status:** Pronto para humano
**Origem:** `answers/2026_11_27 transferencia-arquivos 001.md`; spec `docs/planos/SPEC-transferencia-arquivos.md`.
**Blocked by:** 029

## Escopo

Toda transferência concluída entra num histórico guardado por máquina, com data, direção, nome final e tamanho. O histórico aparece no explorador. Clicar abre o arquivo ou o menciona no terminal.

## Critérios de aceite

- O histórico sobrevive a reiniciar o app.
- O nome final mostrado é o que ficou depois de renomear num conflito.
- Ele fica separado por máquina.

## Evidência local (2026-12-18)

Provado por execução neste PC, na branch `exec/fechamento-tickets-desktop`:

- `xhist::chave_do_host` e `historico_por_host_e_reaberto` passaram (separado por máquina e relido do disco).

Falta uma pessoa validar:

- Abrir o histórico no app e conferir que sobrevive a reiniciar o app.
- Nome final após conflito, numa transferência real.
