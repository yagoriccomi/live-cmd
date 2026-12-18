# 073 — fase 1 pronta para integrar (2026-12-18)

Branch `exec/073-agente-app`, worktree `.openclaude/worktrees/073-agente-app`, base `8aaa31d` (070 fatias 1 a 4 já integradas). A integração em `exec/fechamento-tickets-desktop` fica com o Orquestrador.

## Commits

| Commit | O quê |
|---|---|
| `4c94f59` | Decisões 044, fase 1 no ticket e ticket 075 (perguntar ao sair) |
| `5175fcc` | Daemon: ferramentas novas repassadas ao app (`agent-app` / `agent_app_reply`), `NOT_RUNNING` sem app |
| `d36be94` | App: executor `agente_app.rs` com os mesmos comandos da tela; tela relê em `agent-applied` |
| `17950c9` | E2E `100-agente-muda-configuracoes` pelo conector real |

## Arquivos tocados

Novos: `desktop/app/src/agente_app.rs`, `desktop/app/e2e/specs/100-agente-muda-configuracoes.mjs`, `tickets/075-perguntar-ao-sair.md`, `answers/2026_12_18 gerenciador-terminais-remoto 044.md`.

Alterados: `desktop/src/agente.rs`, `desktop/src/ipc.rs` (`Events::ouvintes`), `desktop/app/src/main.rs` (`mod agente_app` e desvio no `svc.watch`), `desktop/app/ui/app.js` (ouvinte `agent-applied`), `tickets/073-agente-usa-o-app-inteiro.md`.

Possível conflito: `agente.rs` e `main.rs` também são do Revisor (070 fatias 5 e 7 a 10). As mudanças daqui são acréscimos em blocos próprios.

## Ferramentas novas

`ver_configuracoes`, `mudar_aparencia`, `mudar_servidor`, `mudar_turn`, `mudar_historico`, `iniciar_com_windows`, `mudar_perfis`, `mudar_agentes`, `mudar_transferencia`, `verificar_atualizacao`, `instalar_atualizacao`, `listar_pcs`, `conectar_pc`, `desconectar_pc`.

## Testes

- `cargo test --lib agente` em `desktop/`: passa, com o teste novo `acao_do_app_vai_e_volta`.
- E2E `ONLY=100`: passa. `097`, `098` e `099` passam isolados.
- A bateria completa caiu em cascata ("fetch failed" e "invalid session id") com outro chat usando a porta 4444 do `tauri-driver` ao mesmo tempo. Os specs afetados passam isolados.
- `017-cards-ordem` é intermitente desde antes do 073 (`e2e-0.2.9-b.log`).

## Pendente

- Fase 2 do 073: pareamento e SSH, descrita no ticket.
- 075: perguntar ao sair.

## Verificação independente

Veredito PASS: build, `cargo test --lib` (264 passaram), E2E `098`, `099` e `100`, e sondas contra o daemon e o app real. A conexão do agente não ouve eventos nem forja `agent_app_reply`. Nenhuma ferramenta de parear, SSH ou "Aceitar agente" foi anunciada. Os argumentos inválidos são recusados.

Observação sem bloqueio: o app é considerado aberto quando há qualquer conexão comum ao daemon. Se a conexão de eventos do app cair e outra conexão dele continuar aberta, a ação do agente espera o prazo de 120 s e só então devolve "o live-cmd não está aberto". Melhoria possível: contar só a conexão de eventos do app.
