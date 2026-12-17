# 057 — Protocolo de migração sobre o lote da C4

**Status:** Aberto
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
