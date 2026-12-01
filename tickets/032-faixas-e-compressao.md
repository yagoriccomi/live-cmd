# 032 — Faixas de tamanho e compressão seletiva

**Status:** Aberto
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
