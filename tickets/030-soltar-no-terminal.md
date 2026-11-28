# 030 — Soltar arquivos e pastas no terminal vai para archives

**Status:** Aberto
**Origem:** `answers/2026_11_27 transferencia-arquivos 001.md`; spec `docs/planos/SPEC-transferencia-arquivos.md`.
**Blocked by:** 029

## Escopo

Soltar arquivos ou pastas sobre o terminal envia tudo para `archives` dentro da pasta atual do terminal, criando a pasta se faltar. Uma pasta inteira vai com as subpastas. Um nome repetido vira `nome (1).ext`, e o aviso mostra o nome final. Os caminhos que chegaram são colados no terminal.

## Critérios de aceite

- Vale igual para live-cmd e SSH.
- Uma pasta com subpastas chega completa, com o SHA conferido.
- Um conflito de nome renomeia e avisa.
- O progresso aparece na fila.
- Se a sessão não informar a pasta atual, pedir que a pessoa escolha a pasta do projeto na máquina remota. Enviar para `archives` dentro dela. Cancelar não transfere nada; nunca presumir um destino.
- Se o SSH abrir o terminal, mas o app não conseguir listar pastas (sem SFTP), não enviar nada. Mostrar como habilitar o explorador naquela máquina.
