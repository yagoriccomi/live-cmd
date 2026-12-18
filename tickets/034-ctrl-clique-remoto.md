# 034 — Ctrl+clique abre arquivo da outra máquina

**Status:** Pronto para humano
**Origem:** `answers/2026_11_27 transferencia-arquivos 001.md`; spec `docs/planos/SPEC-transferencia-arquivos.md`.
**Blocked by:** 029

## Escopo

Em sessão remota, Ctrl+clique num caminho absoluto do terminal (`C:\...` ou `/...`) baixa o arquivo para uma pasta temporária e o abre no programa padrão deste PC. Em sessão local, o comportamento atual continua.

## Critérios de aceite

- Um mockup HTML gerado na outra máquina abre no navegador deste PC com Ctrl+clique.
- Caminhos `/home/...` também são reconhecidos.
- Um arquivo inexistente mostra um aviso.
- Em HTML, baixa só o arquivo clicado.
- As cópias temporárias daquele terminal são apagadas quando ele é encerrado. O original remoto não muda.
- Um download interrompido ou com SHA divergente não abre o programa padrão nem reutiliza uma cópia antiga com o mesmo nome.
- O caminho impresso no terminal é tratado como nome de arquivo, nunca como comando. Executáveis, scripts e atalhos baixados não são iniciados automaticamente: mostrar sua localização para inspeção.

## Evidência local (2026-12-18)

Provado por execução neste PC, na branch `exec/fechamento-tickets-desktop`:

- `xopen::bloqueia_executaveis` e `pasta_temporaria_sem_fuga` passaram.
- Caminho remoto vai pelo stdin nos comandos SSH (commit `746cd64`).

Falta uma pessoa validar:

- Ctrl+clique num mockup HTML de outra máquina real (live-cmd e SSH), arquivo inexistente e limpeza das cópias ao fechar o terminal.
