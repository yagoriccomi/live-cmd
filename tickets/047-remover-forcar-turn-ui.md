# 047 — Remover "Forçar TURN" da tela; usar `LIVECMD_FORCE_TURN=1`

**Status:** Pronto para Execução
**Origem:** decisões 5 e 6 de `answers/2026_12_07 gerenciador-terminais-remoto 027.md`.

## Escopo

- Tirar a caixa `turn-force` de `desktop/app/ui/terminal.html` e o que a lê/grava em `terminal.js` e no comando `set_turn` de `desktop/app/src/main.rs`.
- `force_relay` deixa de vir de `turn-settings.json`; vem da variável de ambiente `LIVECMD_FORCE_TURN=1` (lida em `desktop/src/lib.rs`, onde a política `Relay` é aplicada). Um `turn-settings.json` antigo com `force_relay` não quebra a leitura.
- Remover o comentário `ponytail` sobre o "Forçar TURN" temporário.
- Atualizar `docs/planos/PLANO-conexao-manual-turn.md` (linhas que citam "Forçar TURN") com o teste H6-1 via variável de ambiente.

## Critérios de aceite

- Sem a variável, ICE usa todos os candidatos; com `LIVECMD_FORCE_TURN=1`, só relay. Teste unitário cobre os dois.
- A tela de Configurações não mostra mais a opção. Testes e2e que usavam `turn-force` ajustados.
