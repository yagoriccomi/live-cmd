# 058 — Levar a sessão do OpenClaude na migração

**Status:** Pronto para humano
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task
**Blocked by:** 055, 057

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. O `.jsonl` e a pasta irmã viajam junto, gravados em `~/.openclaude/projects/<pasta>/` do destino, com backup se já existir diferente. Com caminho diferente, o chat vai com o `cwd` de cada linha reescrito e é gravado na pasta codificada do novo caminho (D4). Relatório com `openclaude --resume <uuid>`.

## Critérios de aceite

- I5 da spec passa (HOME falso).
- Caminho diferente: o `.jsonl` chega na pasta codificada do novo caminho, com o `cwd` de cada linha reescrito, e o relatório mostra `openclaude --resume <uuid>` no novo caminho.

## Evidência local — 2026-12-18

- `migration_open` aceita `chat_root` opcional (caminho da raiz na origem, só texto). O chat entra no manifesto em `.live-cmd-chat/<uuid>.jsonl` e `.live-cmd-chat/<uuid>/...`, sai da troca da raiz e vai para `<HOME>/.openclaude/projects/<encode_path(raiz)>/` via `migr_chat::install_chat` (reescreve o `cwd` de cada linha; recusa link/junção fora do HOME). Relatório: `chat: {id, path, cwd, resume: "openclaude --resume <uuid>"}`.
- Recusa sem gravar nada: id não-UUID, mais de uma sessão, item fora de `<uuid>/`, sem `chat_root`.
- HOME injetado em `Files.home` (padrão `USERPROFILE`); os testes usam pasta temporária.
- Testes: `i5_chat_caminho_igual` (mesmo SHA, anexo, resume), `i5_chat_caminho_diferente` (pasta codificada do novo caminho, `cwd` das 2 linhas reescrito, nada na pasta antiga), `chat_invalido_recusa`. Vermelho antes: `NotFound` ao ler o `.jsonl` (raiz com prefixo `\?\` gerava pasta errada).
- `cd desktop && cargo test`: 257 passaram, 2 rodadas, saida=0. `cd desktop/app && cargo test`: 57 passaram, saida=0.
- Pendência: a origem (app) ainda precisa enviar `chat_root` e os arquivos do chat no manifesto.
