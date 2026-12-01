# 029 — Transporte comum de arquivos (live-cmd e SSH)

**Status:** Aberto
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
