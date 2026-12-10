# SPEC — Migrar projeto e chat entre PCs (ticket 053)

Decisões do dono: `answers/2026_12_09 gerenciador-terminais-remoto 030.md`. Dúvidas D1–D5 decididas em `answers/2026_12_10 migracao-projeto 053.md` (registro em `docs/planos/DUVIDAS-migracao-projeto.md`). Plano: `docs/planos/PLANO-migracao-projeto.md`.

## Problema

O dono quer levar um projeto do PC A para um PC B mais forte, rodar os testes lá e trazer tudo de volta. A cópia leva os arquivos não versionados, o `.git` e as worktrees em uso. Ela também leva a sessão atual do OpenClaude. A ida e a volta usam o mesmo procedimento.

## Decisões já tomadas (não reabrir)

1. Recurso do live-cmd, sobre a transferência P2P entre dispositivos emparelhados.
2. `target/`, `node_modules/` e caches de build ficam fora. O destino recompila.
3. Vai só a sessão atual do OpenClaude: o `.jsonl` em `~/.openclaude/projects/<pasta-codificada>/`. No destino, a conversa é retomada com `--resume` no mesmo caminho.
4. Arquivo do destino que seria sobrescrito vai antes para uma pasta de backup. O app informa onde ela fica.

## O que já existe (lido em 2026-12-09)

- `desktop/src/files.rs` (SPEC C4): `file-channel` com chunks de 64 KiB (`CHUNK`) e frames de 16 KiB (`FRAG`). Cada chunk leva SHA-256, e o arquivo inteiro também tem SHA-256. Há `file_resume`/`missing`, staging durável em `<data_dir>/staging/<file_id>/data.part` e escrita com `write_atomic` (temporário + fsync + rename).
- Lote de pastas (C4 §8A): `batch_upload_init` e `batch_download_init` com manifesto `entries[] {rel_path, kind, size_bytes, sha256, file_id}`, paginado em até 1000 entradas ou 48 KiB. Também há `batch_resolve` (`overwrite|rename|skip`, raiz `merge|rename`), `batch_status` e `batch_cancel`. Links e reparse points não são seguidos.
- Compressão: `encoding: "zstd"` opcional por arquivo, só quando o host anuncia a cap `zstd`. O SHA vale para o conteúdo original.
- Limites do lote (C4 §9 item 14): 100 000 entradas, 64 níveis, 64 GiB e 1 lote ativo por conexão.
- `desktop/app/src/agents.rs` registra as sessões de agente do app (`agents.json`) com o `session_id` do live-cmd. Esse id **não** é o id da conversa do OpenClaude.

## Termos

- **Origem / destino**: quem envia e quem recebe, em cada viagem. Na volta, os papéis se invertem.
- **Raiz do projeto**: a pasta escolhida, que normalmente é a raiz git principal.
- **Pasta codificada**: o nome que o OpenClaude dá à pasta do projeto em `~/.openclaude/projects/`. Cada `:`, `\`, `/` e `.` do caminho absoluto vira `-`. Exemplo: `S:\Projetos\live-cmd` vira `S--Projetos-live-cmd`.
- **Migração**: uma viagem com `migration_id` (UUID v4), manifesto e relatório.

## Fluxos

### Ida (A para B)

1. No PC A, a pessoa abre "Migrar projeto…" num host emparelhado (B). Ela escolhe a raiz do projeto e, se quiser, a sessão do OpenClaude.
2. A confere a pré-condição de quietude (§Pré-condição). Se falhar, A para e mostra o motivo.
3. A monta o manifesto (§Manifesto) e o envia para B com o `migration_id`.
4. B responde com o caminho de destino (§Caminho), o espaço livre e a lista do que já tem, com os mesmos SHA. Arquivos idênticos não viajam.
5. A envia os arquivos que faltam pelo lote da C4, para a pasta de staging da migração em B (§Cópia atômica).
6. B confere cada SHA e o SHA do manifesto. Depois faz backup, troca e publica.
7. B devolve o relatório: arquivos copiados, arquivos iguais pulados, pasta de backup e comando de retomada do chat. A mostra esse relatório.

### Volta (B para A)

A volta repete o mesmo procedimento, com a origem em B e o destino em A. Nada é especial na volta. Arquivo de A que difere do que chega vai para o backup de A, conforme a decisão 4. Arquivo que existe em A e falta no manifesto de B também vai para o backup (§Remoções), para que o destino reflita a origem.

O PC que inicia a migração pode ser o de origem ou o de destino. A interface sempre pergunta a direção ("enviar para" ou "trazer de"). O protocolo é o mesmo nos dois casos.

## Manifesto

JSON enviado em páginas, como o `entries[]` da C4:

```json
{
  "migration_id": "uuid",
  "v": 1,
  "root_name": "live-cmd",
  "src_root": "S:\\Projetos\\live-cmd",
  "git": { "head": "a541bfd…", "branch": "main", "worktrees": [{ "rel_path": ".openclaude/worktrees/agent-x", "head": "…", "branch": "…" }] },
  "excluded_dirs": ["target", "node_modules", ".gradle", "android/build", ".expo", ".next", "__pycache__", ".venv", "dist"],
  "extra_roots": [{ "src_path": "S:\\Projetos\\live-cmd-xfer", "agent": "…" }],
  "chat": { "folder": "S--Projetos-live-cmd", "file": "<uuid>.jsonl", "size_bytes": 0, "sha256": "…" } ,
  "entries": [{ "rel_path": "src/main.rs", "kind": "file", "size_bytes": 1234, "sha256": "…", "mtime_ms": 0 }]
}
```

- `rel_path` usa `/` e segue o `rel_ok` da C4.
- `chat` é `null` quando a pessoa não leva o chat.
- O manifesto inteiro tem SHA-256 próprio, conferido pelo destino antes da troca.

### Exclusões: pastas de build versus `.gitignore`

O `.gitignore` **não** é o filtro. Ele esconde arquivos locais que precisam viajar, como `.env` e `answers/`. A exclusão usa uma lista fixa de nomes de pasta de build, aplicada em qualquer nível:

`target`, `node_modules`, `.gradle`, `build` (só dentro de `android/`), `.expo`, `.next`, `dist` (só quando estiver no `.gitignore`), `__pycache__`, `.venv`.

A lista é fixa e vale para todo projeto, sem configuração (D1). O relatório mostra cada pasta excluída e seu tamanho. Links e junctions são registrados e não seguidos, como na C4.

### `.git` e worktrees

- O `.git` da raiz viaja inteiro, como arquivos comuns, inclusive `index`, `refs` e `objects`. Assim, `git status` e `HEAD` no destino batem com a origem.
- As worktrees dentro da raiz (ex.: `.openclaude/worktrees/*`) viajam como pastas comuns. O `.git` de cada uma é um arquivo com `gitdir: <caminho absoluto>`, e o `.git/worktrees/<nome>/gitdir` da raiz aponta de volta.
- Com caminho igual, nada muda. Com caminho diferente, o destino reescreve esses dois ponteiros para o novo caminho e roda `git worktree repair` (§Caminho).
- Worktree **fora** da raiz (ex.: `S:\Projetos\live-cmd-xfer`) só viaja se pertencer a um subagente ativo, ainda não concluído pelo chat migrado (D2). O chamador passa ao manifesto a lista explícita dessas raízes extras (`extra_roots`). As demais worktrees de fora não viajam, e o relatório as lista como "não levadas".
- `.git/index.lock` presente é falha de pré-condição.

## Sessão do OpenClaude

### Como a origem identifica a sessão atual

1. Calcula a pasta codificada a partir da raiz do projeto e, se a sessão rodar numa worktree, também do caminho dela.
2. Lista os `*.jsonl` dessa pasta.
3. A candidata é o `.jsonl` com o `mtime` mais recente. Se houver mais de um com escrita nos últimos 10 minutos, a interface mostra a lista (primeira mensagem e horário) e a pessoa escolhe.
4. Quando a sessão foi aberta pelo app, a escolha é automática (D3). Ao abrir um agente OpenClaude, o app detecta o `.jsonl` novo criado na pasta codificada depois do spawn e grava o id da conversa junto do agente em `agents.json`.

Junto com o `.jsonl`, viaja a pasta irmã de mesmo nome (`<uuid>/`), quando existir. Ela guarda anexos e resultados de ferramentas da sessão.

### No destino

O destino grava o arquivo em `~/.openclaude/projects/<pasta-codificada do caminho de destino>/`. Se já existir um arquivo com o mesmo nome e conteúdo diferente, ele vai antes para o backup. O relatório mostra o comando `openclaude --resume <uuid>` e o caminho onde rodá-lo.

O `.jsonl` grava o `cwd` original em cada linha. Com caminho diferente, o chat vai junto (D4): o destino reescreve o `cwd` e os caminhos do projeto em cada linha JSON do `.jsonl` e grava o arquivo na pasta codificada do caminho de destino. Risco aceito: se o OpenClaude mudar o formato do `.jsonl`, a reescrita precisa ser revista.

## Pré-condição: nenhum agente escrevendo

A origem só monta o manifesto quando todas estas condições valem:

- Nenhuma sessão PTY do host tem `cwd` dentro da raiz com processo filho ativo além do shell. As sessões de agente desse projeto (lista do `agents.rs`) precisam estar paradas.
- Não existe `.git/index.lock` nem `.git/worktrees/*/index.lock`.
- O `.jsonl` escolhido não muda por 5 segundos.
- A conferência de quietude se repete no fim: se o `mtime` de algum arquivo do manifesto mudou durante a cópia, a migração falha com "o arquivo X mudou durante o envio" e pode ser repetida.

No destino vale o mesmo teste sobre a pasta de destino antes da troca. Um agente escrevendo em B durante a volta bloqueia a troca.

## Caminho no destino

- **Caminho igual** (padrão): o destino usa `src_root` sem mudança. Se a unidade não existir em B, o app pede outra pasta.
- **Caminho diferente**: a pessoa escolhe a pasta, e o app grava o par origem e destino por host para a volta. No destino, os ponteiros de worktree são reescritos. O chat vai com o `cwd` reescrito (D4). O relatório avisa que os caminhos absolutos no código e nos configs não foram alterados.
- Na volta, o caminho padrão é o `src_root` da ida, guardado no histórico da migração.

## Cópia atômica no destino

1. **Staging**: cada arquivo chega pelo lote da C4 em `<raiz>.live-cmd-migr/<migration_id>/staging/`, uma pasta irmã da raiz no mesmo volume. Isso permite trocar com `rename`. Cada arquivo tem o SHA conferido na chegada.
2. **Verificação**: com tudo recebido, o destino confere o SHA do manifesto e o SHA de cada arquivo em staging. Também repete a pré-condição.
3. **Backup**: para cada arquivo do destino que será substituído ou removido, o destino faz um `rename` para `<raiz>.live-cmd-backup/<AAAA-MM-DD_HHMMSS>/<rel_path>`. Arquivo idêntico (mesmo SHA) fica no lugar e não vai para o backup.
4. **Troca**: cada arquivo novo ou alterado passa do staging para a raiz por `rename`. O diário `<raiz>.live-cmd-migr/<migration_id>/journal.jsonl` registra cada passo antes de executá-lo (`backup`, `place`), com fsync.
5. **Fim**: grava `done` no diário, apaga o staging e mostra a pasta de backup no relatório.

Os arquivos do destino nunca são apagados: são movidos. Backups de migração com mais de N dias são apagados automaticamente (D5). N padrão = 30 dias (premissa, até o dono indicar outro valor). A limpeza só remove pastas de `<raiz>.live-cmd-backup/` mais antigas que N.

### Remoções

Arquivo presente no destino, ausente no manifesto e fora das pastas excluídas vai para o backup. Ficam de fora as pastas excluídas, que pertencem ao build local de cada PC.

## Retomada depois de interrupção

- **Durante a cópia**: cada arquivo usa o `file_resume` da C4, e os chunks com SHA bom são aproveitados. Uma nova tentativa com o mesmo `migration_id` só envia o que falta. O destino guarda a lista de `rel_path` já completos em staging.
- **Durante a troca**: ao abrir, o destino lê o diário de toda migração sem `done`. Ele conclui a troca para a frente, refazendo os `rename`s registrados que ainda não aconteceram, porque todo arquivo já está conferido em staging. Ele nunca deixa a raiz meio trocada.
- **Mudança na origem**: se a origem mudou depois do manifesto (SHA diferente), a migração recomeça com manifesto novo e reaproveita o staging dos arquivos iguais.
- **Expurgo**: staging de migração sem atividade por 24 horas é apagado, como os parciais da C4. O diário nunca é apagado. O backup segue a regra de N dias (D5).

## Critérios de aceite (modelo V)

### Unitário (`cargo test`, sem rede)

- U1. Exclusão: uma árvore com `target/`, `a/node_modules/`, `.env` ignorado no `.gitignore` e `src/x.rs` gera um manifesto sem as duas pastas de build e com `.env` e `src/x.rs`. Cada nome da lista fixa (D1) é excluído; `dist` só sai quando o git o ignora.
- U1b. Raízes extras (D2): uma worktree fora da raiz passada em `extra_roots` entra no manifesto; outra, não passada, aparece só em "não levadas".
- U2. Codificação: `S:\Projetos\live-cmd` gera `S--Projetos-live-cmd`. `S:\Projetos\live-cmd\.openclaude\worktrees\a` gera `S--Projetos-live-cmd--openclaude-worktrees-a`. O resultado bate com uma pasta real em `~/.openclaude/projects` (fixture).
- U3. Escolha da sessão: entre três `.jsonl`, vence o de `mtime` maior. Dois recentes resultam em "ambígua".
- U4. Plano de troca: dados o manifesto e o estado do destino, a função devolve a lista `pular | backup+colocar | colocar | backup` correta, inclusive para as remoções.
- U5. Diário: interromper após cada passo e reabrir conclui a troca com a raiz igual ao manifesto e o backup completo.
- U6. Reescrita de worktree: com caminho diferente, os arquivos `.git` (`gitdir:`) e `.git/worktrees/*/gitdir` apontam para o novo caminho.
- U7. Pré-condição: `index.lock` presente reprova. Um `.jsonl` com `mtime` mudando reprova.
- U8. Reescrita do chat (D4): um `.jsonl` sintético com `cwd` antigo em cada linha sai com o `cwd` novo, e a pasta de destino é a codificada do novo caminho.
- U9. Id da conversa (D3): um `.jsonl` criado depois do spawn na pasta codificada fica associado ao agente.
- U10. Limpeza do backup (D5): com N = 30, backups de 31 dias saem e de 29 dias ficam.

### Integração (`cargo test`, host e cliente no mesmo processo, como nos testes da C4)

- I1. Ida completa entre duas pastas temporárias: o destino tem os mesmos arquivos e SHAs do manifesto. `git status --porcelain` e `git rev-parse HEAD` são iguais nas duas pastas.
- I2. Volta com destino alterado: o arquivo alterado em A vai para o backup, e o de B o substitui. O relatório traz o caminho do backup.
- I3. Conexão cortada no meio da cópia: a nova tentativa envia só o que falta, o que se mede pelo número de chunks.
- I4. Arquivo alterado na origem durante a cópia: a migração falha com a mensagem e a raiz do destino fica intacta.
- I5. Chat: com caminho igual, o `.jsonl` chega em `~/.openclaude/projects/<pasta>/` (com `HOME` falso no teste) com o mesmo SHA. Com caminho diferente, chega na pasta codificada do novo caminho com o `cwd` reescrito.

### Sistema (manual, entre dois PCs reais, roteiro no ticket de aceite)

- S1. A para B pelo app com caminho igual: no B, `git status` e `HEAD` são iguais, e `cargo build` e `cargo test` passam após recompilar.
- S2. `openclaude --resume <uuid>` no B mostra o histórico da conversa.
- S3. Alteração no B, depois volta para A: a alteração chega e a versão anterior de A está no backup informado.
- S4. Desligar o Wi-Fi de B no meio e religar: a migração retoma e conclui.
- S5. Agente rodando no projeto: o app recusa com o motivo.
