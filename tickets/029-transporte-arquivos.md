# 029 — Transporte comum de arquivos (live-cmd e SSH)

**Status:** Pronto para humano
**Origem:** `answers/2026_11_27 transferencia-arquivos 001.md`; spec `docs/planos/SPEC-transferencia-arquivos.md`.
**Blocked by:** —

## Escopo

O app desktop passa a ter uma forma única de listar pastas, enviar e baixar arquivos, igual para máquinas live-cmd e SSH. Os arquivos são lidos e gravados aos poucos, nunca inteiros na memória. O progresso aparece numa fila com opção de cancelar. Uma transferência interrompida retoma de onde parou e confere o SHA no fim. No SSH, tudo usa a mesma conexão e chave do terminal, sem instalar nada no servidor.

## Critérios de aceite

- Não impor um teto fixo por arquivo. Cobrir a fronteira de 64 GiB do transporte atual com testes de tamanho e offset acima desse valor, sem alocar o conteúdo inteiro. Falta de espaço real deve interromper a operação sem marcar sucesso nem sobrescrever o destino.
- Enviar e baixar um arquivo de 2 GB funciona em live-cmd e em SSH sem estourar a memória do app.
- Derrubar a conexão no meio e reconectar continua do ponto em que parou.
- O SHA do destino bate com o da origem, e se não bater o app avisa.
- Cancelar remove o arquivo parcial do destino.

## Evidência local (2026-12-10)

Provado por execução neste PC (`cargo test --offline xfer::`, 13 passaram):

- Sem teto por arquivo no caminho do app (`xfer.rs`, `sftp.rs`, offsets `u64`). O host ainda limita em `max_file: 64 * GIB` (`desktop/src/files.rs:344`), que é o teto do transporte atual citado acima.
- `offsets_acima_de_64_gib`: 70 GiB + 5 sem alocar o conteúdo.
- 2 GB local e por SFTP com servidor falso em processo: pico de 16 MB.
- Retomada: `retomada_so_reenvia_bloco_alterado`, `retomada_por_sftp`, `download_sftp_so_rebaixa_bloco_alterado`.
- SHA divergente vira `SHA_MISMATCH` e apaga o parcial (`sha_divergente_e_erro`).
- Cancelar apaga o parcial (`cancelar_apaga_parcial`).

Falta uma pessoa validar:

- Disco cheio num volume pequeno real (VHD ou pendrive; exige admin). Pelo código, o erro 112 vira `NO_SPACE` antes de publicar.
- 2 GB, retomada e cancelamento com servidor SSH real e com host live-cmd remoto.
