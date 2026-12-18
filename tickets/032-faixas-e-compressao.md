# 032 — Faixas de tamanho e compressão seletiva

**Status:** Pronto para humano
**Origem:** `answers/2026_11_27 transferencia-arquivos 001.md`; spec `docs/planos/SPEC-transferencia-arquivos.md`.
**Blocked by:** 029

## Escopo

Arquivos pequenos vão direto. Médios e grandes vão em blocos, e os grandes respeitam um limite de banda. Os limites de cada faixa e o limite de banda ficam nas Configurações. Só os tipos que encolhem são compactados. Mídia e arquivos já compactados vão como estão.

## Critérios de aceite

- Mudar os limites nas Configurações muda a faixa usada.
- Um arquivo de texto grande trafega menos bytes do que o próprio tamanho, e chega idêntico.
- Um vídeo não passa pela compactação.
- No SSH, a compressão do próprio SSH (`-C`) só liga em arquivos médios e grandes compressíveis, numa conexão de transferência separada do terminal.
- Em envio e download, tanto por SSH quanto por live-cmd, interromper um arquivo médio e alterar um bloco parcial sem mudar seu tamanho. Na retomada, o bloco alterado é transferido de novo; os blocos íntegros são reaproveitados. O SHA final deve coincidir com o da origem.
- O limite de banda é respeitado na faixa grande.

## Evidência local (2026-12-18)

Provado por execução neste PC, na branch `exec/fechamento-tickets-desktop`:

- `xfer::faixas_seguem_os_limites`, `compressao_por_extensao`, `limite_de_banda`, `retomada_so_reenvia_bloco_alterado`, `retomada_por_sftp` e `download_sftp_so_rebaixa_bloco_alterado` passaram.
- Upload e download zstd ponta a ponta contra o host, e host sem a cap `zstd` recebendo dados brutos (T4), passaram.

Falta uma pessoa validar:

- Tela de Configurações das faixas vista rodando.
- `-C` contra um servidor SSH real.
- Retomada com bloco alterado contra host live-cmd remoto e SSH real.
