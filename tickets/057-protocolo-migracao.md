# 057 — Protocolo de migração sobre o lote da C4

**Status:** Pronto para humano
**Origem:** Ticket 053, `docs/planos/PLANO-migracao-projeto.md`.
**Tipo:** task
**Blocked by:** 054, 056

## Escopo

Spec: `docs/planos/SPEC-migracao-projeto.md`. Controles novos no `file-channel` (host em `desktop/src`, cliente em `desktop/src/client.rs`): abrir migração com manifesto, resposta do destino com caminho, espaço livre e arquivos iguais; envio pelo lote C4 para o staging da migração; verificação e troca; relatório. Retomada pelo mesmo `migration_id`. Expurgo do staging em 24 h. Registrar o desvio na SPEC-C4.

## Critérios de aceite

- I1, I2, I3 e I4 da spec passam.
- Host antigo recusa o controle e o cliente mostra "host sem suporte a migração".

## Evidência local — 2026-12-10

Na candidata `agent-ab8f286d`, aprovação e staging ficam fora da build normal. A verificação independente e a rechecagem local confirmaram: `migr::Manifest` compilou e vinculou; os três imports de aprovação e staging retornaram `E0432`; os 29 testes de migração passaram. A verificação independente também confirmou que a sonda rejeita módulo privado (`E0603`) e linker inválido.

Contenção aplicada localmente em `exec/fechamento-tickets-desktop`, sem commit. A sonda confirma ausência na build, não isolamento de escrita C4. Os critérios I1–I4 seguem pendentes.

## Evidência local — 2026-12-18

Contenção do `c3cf0f8` removida: aprovação (`migr::approve_root_local`/`approved_root`) e troca (`migr_apply`) entram na build; `scripts/check-contencao-057.sh` apagado.

Host (`desktop/src/migr_host.rs`, submódulo de `files.rs`), cap `migration`:
- `migration_open {migration_id, root}`: nega `UNAUTHORIZED` sem aprovação local para (raiz canônica, chave do par); vale também na retomada, que reabre por aqui. `root` com `..` é recusado no parse.
- `migration_entries` (até 1000 por página, `rel_ok` em cada caminho): devolve o que falta em staging, com o `file_id` parcial para `file_resume`.
- `file_upload_init` com `migration_id`: só aceita item do manifesto (mesmo tamanho e SHA); escreve em `<raiz>.live-cmd-migr/<id>/staging/`, com `no_links` antes e depois de criar as pastas.
- `migration_commit`: confere SHA de todo o staging e recusa link/junção na raiz; só então chama `migr_apply::apply`. Devolve `backup_path` quando houve backup.

Testes (`cargo test --lib migr_host`, 7 passam): `i1_ida_completa` (SHAs, `git status` e HEAD iguais), `i2_volta_com_backup`, `i3_retomada_envia_so_o_que_falta` (soma dos chunks = total; aprovação revogada nega a retomada), `i4_origem_mudou_raiz_intacta` (upload divergente recusado, commit `HASH_MISMATCH`, raiz intacta; `migr::changed` detecta tamanho/mtime na origem), `sem_aprovacao_nega`, `caminho_do_par_nao_escapa` (junção na raiz), `controle_desconhecido_em_host_antigo`.

Cliente: `client::migration_supported(caps)` e `Client::migration_request` não enviam sem a cap e devolvem `NO_MIGRATION` = "host sem suporte a migração" (teste `migracao_exige_cap`). Mostrar o texto na tela fica para a UI (059).

Baterias: `cd desktop && cargo test` saida=0 (246 passam, 2 rodadas); `cd desktop/app && cargo test` saida=0 (54 passam).

Pendente do escopo, fora de I1–I4: espaço livre na resposta do open, expurgo do staging em 24 h, registrar o desvio na SPEC-C4.
