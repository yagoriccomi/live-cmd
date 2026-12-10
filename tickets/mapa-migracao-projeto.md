# Mapa — Migrar projeto e chat entre PCs

**Label:** wayfinder:map
**Status do Mapeamento:** Aberto em 2026-12-09.

## Destino

Ticket 053: levar o projeto e a sessão atual do OpenClaude do PC A ao PC B e trazer de volta, pelo live-cmd, sem corromper nem perder arquivo.

## Notas

- Spec: `docs/planos/SPEC-migracao-projeto.md`. Plano: `docs/planos/PLANO-migracao-projeto.md`.
- Decisões: `answers/2026_12_09 gerenciador-terminais-remoto 030.md`.
- Dúvidas abertas: `docs/planos/DUVIDAS-migracao-projeto.md` (D1 a D5).

## Tickets

- [054 — Manifesto da migração](054-manifesto-migracao.md)
- [055 — Sessão do OpenClaude e quietude](055-sessao-openclaude-e-quietude.md)
- [056 — Troca atômica com diário e backup](056-troca-atomica-backup.md) — blocked by 054
- [057 — Protocolo de migração](057-protocolo-migracao.md) — blocked by 054, 056
- [058 — Levar a sessão do OpenClaude](058-migracao-chat.md) — blocked by 055, 057
- [059 — Tela "Migrar projeto…"](059-tela-migrar-projeto.md) — blocked by 055, 057, 058
- [060 — Aceite entre dois PCs](060-aceite-migracao-dois-pcs.md) — blocked by 059

## Fora de escopo

- App do celular.
- Mais de uma sessão do OpenClaude por migração.
- Copiar pastas de build.
