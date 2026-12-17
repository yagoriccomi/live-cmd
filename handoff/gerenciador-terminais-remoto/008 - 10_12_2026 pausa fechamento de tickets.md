# 008 — 10/12/2026: pausa do fechamento de tickets

Atualizado em 14/12/2026, às 23:46. O usuário pediu "para tudo". O loop foi cancelado, a verificação do 064 foi interrompida e nenhum agente está ativo. Retome só quando ele pedir.

As candidatas abaixo ficaram nas worktrees, sem integração, push ou release. Antes de retomar, confira `git status` na branch `exec/fechamento-tickets-desktop` e em cada worktree. Preserve os arquivos não rastreados, incluindo os testes das candidatas.

## Candidatas

| Ticket | Worktree em `.openclaude/worktrees/` | Estado e próximo passo |
| --- | --- | --- |
| 027 | `agent-a7fdc6ca` | **Aprovada** pela verificação independente. Correção do foco da seleção com rolagem automática em `terminal.js` e teste `selection-scroll.test.js`. Pendente: teste manual no WebView2 (3 ou mais telas nos dois sentidos, mouse parado fora do painel, painel dividido). |
| 028 | `agent-afb37fb0` | **Aprovada.** O celular só envia `layout_get` a host que anuncia `agent_args` (`v0.2.0`–`v0.2.7`). Fixture C3 corrigida. Pendente: tela nativa do celular, hosts reais e o ponta a ponta "badge do desktop aparece no celular". |
| 031 | `agent-a72012ad` | **Aprovada.** Abre na raiz Git ou, sem ela, na pasta atual da sessão. A última pasta salva tem precedência. Mínimo de 560 × 360 e botão **Arquivos…** na barra. Pendente: WebView2 real e P2P entre dois PCs. A transferência depende do 029. Achado antigo fora do escopo: SSH aberto pelo celular pode mostrar erro de pasta na coluna. |
| 058 | `agent-aaf00509` | **Parte local aprovada.** `install_chat` em `desktop/src/migr_chat.rs`: com caminho igual os bytes ficam intactos; com caminho diferente o `cwd` é reescrito; há backup e recusa de fuga do HOME. A migração continua desabilitada. Pendente: protocolo e tela (dependem do 057) e `openclaude --resume`. Riscos menores anotados: janela entre checagem e escrita, backup no mesmo milissegundo, temporário só com PID e `id` `CON`/`NUL`. |
| 064 | `agent-afe4c67d` | **Implementada, sem verificação independente** (a verificação foi interrompida). O `screen_snapshot` leva `wrapped` por linha; `term.rs` guarda a marca em `View.hint` e a usa na cópia; `mobile/src/pty.ts` aceita o campo. Decisões 034 e 035: o host manda `wrapped` sempre, e o app móvel antigo deixa de abrir a sessão até atualizar. O release do host e o do app novo precisam sair juntos. Próximo passo: repetir a verificação independente, sem sockets. A worktree não tem `mobile/node_modules`. |
| 067 | `agent-a7540549` | **Aprovada.** A lista truncada do daemon `v0.2.7` não apaga aviso positivo, e o teste cobre isso. Pendente: app e daemon reais. |
| 068 | `agent-ae3e191b` | **Aprovada.** A época do cache vem de contador global, e esquecer o PC apaga as entradas de ícone dele. Pendente: WebView2, sincronização entre PCs e recusa de imagens inválidas pelo host. |

## Restrições e outros bloqueios

- **Firewall:** o checkout principal contém alterações em `desktop/Cargo.toml`, `desktop/Cargo.lock` e `desktop/src/lib.rs`. Os testes WebRTC foram limitados a loopback, com mDNS desativado. A compilação offline passou, mas a ausência do alerta não foi validada em execução. Não altere regras do Windows. Mantenha as verificações offline, estáticas ou sintéticas, sem abrir app, daemon, navegador, serviços, sockets ou dados reais.
- **057:** mantenha a migração desabilitada. O isolamento de escrita C4 e as provas I1–I4 estão pendentes.
- **063:** não encerre terminais sem comprovar vínculo, provedor, ID, histórico e diretório.
- **015/016:** aceite e contraste no WebView2 pendentes.
- **029/042/060:** dependem de dois PCs.
- **051/052:** reprodução real no Windows.
- **048:** aguarda informação.
- **062:** precisa de logs correlacionados; `connection closed` não demonstra expiração TURN.
- A triagem de 14/12 não achou outro ticket que dê para avançar só com testes locais.
- Último inventário: 67 arquivos numerados, 30 fechados e 37 sem fechamento, incluindo quatro especificações sem status. O número 32 identifica o lote original, não a contagem atual do repositório.
- Não inicie agentes duplicados. Não integre candidata sem verificação independente. Peça aprovação antes de push ou release.
