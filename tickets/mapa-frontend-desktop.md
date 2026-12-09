# Mapa de Caminho: Frontend do Desktop (navegação e legibilidade)

**Labels:** `wayfinder:map`
**Tracker:** markdown local (`tickets/`)
**Status do Mapeamento:** Integrado (014–027 em feat/mobile-basic, sem teste no app). Entrega: docs/planos/ENTREGA-frontend-014-027.md

## Auditoria de responsividade e janelas

Reproduzidos no WebView2: [016 — menu lateral](016-coluna-unica.md), [021 — terminais divididos](021-guias.md), [031 — explorador](031-explorador-arquivos.md) e [050 — diálogo SSH](050-dialogo-ssh-janela-baixa.md).

Relatos no Windows, pendentes de reprodução: [051 — janela volta ao topo](051-janela-volta-ao-topo.md) e [052 — janela sai do encaixe lateral](052-janela-sai-do-encaixe-windows.md).

## Destino

App desktop fácil de ler e de navegar: Aurora refinado, coluna lateral única, lista de sessões com grupos e arraste, configurações enxutas, tela de agente em formulário com autocomplete vindo do host, guias legíveis e atalhos sem conflito com o terminal. Cada ticket é uma fatia entregue em release pequeno.

## Notas

- **Decisões:** `answers/2026_11_23 gerenciador-terminais-remoto 024.md` (#1–#49).
- **Protótipos:** `docs/prototipos/agente-ia.html` (modelo B), `docs/prototipos/guias.html` (estilo 2, quinas arredondadas). Servir para ver pelo Tailscale: `python -m http.server 8765 --bind 100.93.9.33 -d docs/prototipos` → `http://100.93.9.33:8765/`.
- **Código:** `desktop/app/ui/` (`terminal.html`, `terminal.js`, `aurora.css`, `style.css`, `extras.js`, `historico.js`); RPCs novos no host Rust.
- **Mobile:** fora deste mapa, mas os RPCs do ticket 020 servem os dois.

## Fatias (ordem de execução)

| Ticket | Fatia | Decisões | Bloqueado por |
|---|---|---|---|
| [014](014-legibilidade-aurora.md) | Legibilidade do Aurora + bug do card ativo | #2, #6, #7 | — |
| [015](015-espacamento-hierarquia.md) | Espaçamento e hierarquia visual | #6 | 014 |
| [016](016-coluna-unica.md) | Coluna lateral única com alternância | #13, #16, #22 | 014 |
| [017](017-lista-sessoes-grupos.md) | Lista de sessões: nome da pasta, grupos, arraste | #9, #10, #11 | 016 |
| [018](018-configuracoes-shells.md) | Configurações enxutas + shells detectados | #12, #14 | 016 |
| [019](019-tela-agente.md) | Tela de agente (formulário B) + padrão por host | #15, #17 | 016 |
| [020](020-autocomplete-host.md) | Autocomplete de pasta e argumentos vindo do host | #18, #19, #20 | 019 |
| [021](021-guias.md) | Guias: estilo, reordenar, dividir, inverter lados | #21, #22, #27, #28 | 014 |
| [022](022-atalhos.md) | Atalhos padrão sem conflito com o terminal | #23–#26, #33 | 021 |
| [023](023-menus-contexto.md) | Menus de contexto (terminal A9, card B9) | #32–#37 | 017, 021 |
| [024](024-barra-janela-icone.md) | Barra superior própria e ícone do app | #38, #39 | 014 |
| [025](025-icones-agentes.md) | Ícones dos agentes (padrão e enviados) | #40, #41 | 017, 019 |
| [026](026-badges-status-host.md) | Badges manuais no card e status do host | #44–#46 | 017, 023 |
| [027](027-selecao-rolagem.md) | Seleção no terminal rola a tela na borda (bug) | #53 | — |

## Ainda não especificado

*(Nada em aberto)*

## Fora de escopo

- App mobile.
- Tema novo (só refinar o Aurora).
