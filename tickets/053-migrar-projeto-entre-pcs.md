# 053 — Migrar projeto e contexto do chat entre PCs

**Status:** Aberto
**Origem:** Pedido do usuário em 2026-12-09.

## Escopo

Mover depressa o projeto de um PC para outro mais forte, rodar os testes lá e depois trazer tudo de volta ao PC original. A transferência leva:

- todos os arquivos da pasta do projeto, inclusive os não versionados e as worktrees em uso;
- se possível, o contexto do chat atual do OpenClaude, para retomar a conversa no outro PC.

A ida e a volta usam o mesmo procedimento. Antes da cópia, nenhum agente pode estar escrevendo na pasta.

Notas para a triage:

- O OpenClaude grava as sessões em `~/.openclaude/projects/<pasta-codificada>/*.jsonl`. O nome da pasta deriva do caminho do projeto, por exemplo `S--Projetos-live-cmd`. Manter o mesmo caminho nos dois PCs permite retomar com `--resume`.
- Decidido: `target/`, `node_modules/` e caches de build ficam de fora; o destino recompila.
- Decidido: leva só a sessão atual do OpenClaude.
- Decidido: arquivos do destino substituídos vão para uma pasta de backup, nunca são apagados.
- Decidido: recurso do live-cmd, sobre a transferência de arquivos P2P entre dispositivos emparelhados (`answers/2026_12_09 gerenciador-terminais-remoto 030.md`).

## Critérios de aceite

- Um comando ou ação copia a pasta do projeto do PC A para o PC B.
- No PC B, a cópia tem o mesmo `git status` e o mesmo `HEAD` do PC A, incluindo arquivos não versionados.
- O chat atual retoma no PC B com o histórico da conversa.
- O mesmo procedimento traz projeto e chat de volta ao PC A, sem perder alterações feitas no PC B.
- Cópia interrompida não corrompe o destino. A nova tentativa retoma ou recomeça com segurança.
- Arquivo do destino que seria sobrescrito vai antes para uma pasta de backup, e o app informa onde.
