# 035 — Histórico de transferências por máquina

**Status:** Aberto
**Origem:** `answers/2026_11_27 transferencia-arquivos 001.md`; spec `docs/planos/SPEC-transferencia-arquivos.md`.
**Blocked by:** 029

## Escopo

Toda transferência concluída entra num histórico guardado por máquina, com data, direção, nome final e tamanho. O histórico aparece no explorador. Clicar abre o arquivo ou o menciona no terminal.

## Critérios de aceite

- O histórico sobrevive a reiniciar o app.
- O nome final mostrado é o que ficou depois de renomear num conflito.
- Ele fica separado por máquina.
