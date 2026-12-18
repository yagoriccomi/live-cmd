# Ticket 015 — Espaçamento e hierarquia visual

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Pronto para humano · **Bloqueado por:** [014](014-legibilidade-aurora.md)

## Contexto

Segundo pilar visual (#6): espaçamento e hierarquia, depois da legibilidade.

## Escopo

- Escala única de espaçamento e raio de borda (as "boxes do app") em variáveis CSS.
- Títulos, seções e ações primárias distinguíveis de secundárias.

## Critérios de aceite

- Paddings e raios das telas vêm das variáveis, sem valores soltos.
- Ação primária de cada tela visualmente única.

## Evidência local (2026-12-10)

App dev da branch `exec/fechamento-tickets-desktop` (`desktop/app`, `cargo build`), aberto com CDP. Prints em `screenshots/015/` (terminais, agentes, parear, dispositivos, config). Sonda: `%TEMP%/e2e016/p015.mjs`. Ela compõe o fundo subindo os ancestrais (alpha e opacity multiplicados) e mede contra cada parada de degradê, ficando com o pior caso.

**Critério 1 (paddings e raios das variáveis):** aprovado após `fix(015)`. Antes havia 14 valores soltos (`aurora.css`, `style.css`, `files.html`). O teste `desktop/app/ui/spacing.test.js` agora barra px soltos em `padding*` e `border-radius`.

**Critério 2 (ação primária única por tela):**

| Tela | Primárias visíveis | Padding | Contraste da primária (pior) |
|---|---|---|---|
| Terminais | `empty-new` | 6px 14px | 2,85 |
| Agentes | `ag-new` | 8px 14px | 15,13 |
| Parear | "+ Novo código" | 8px 14px | 15,13 |
| Dispositivos | "+ Novo código" | 8px 14px | 15,13 |
| Configurações | `ag-prof-save`, `prof-save` | 6px 14px | 2,85 |

Reprova em Configurações: há duas primárias visíveis ("Salvar agentes" e "Salvar perfis"). Falta decidir qual delas vira secundária, ou se cada seção conta como uma tela.

**Fora do critério (para o 014):** `.btn-primary` com degradê (`style.css:262`) usa texto branco sobre a parada `#ff4fd8`, o que dá 2,85:1 (abaixo de 4,5). Badges "● feito" e "● padrão" medem 1,42:1, e "Cancelar" mede 4,14:1.

## Candidata de correção (2026-12-10)

Na worktree `agent-ad740d13`, a decisão de [salvar sem botão](../answers/2026_12_10%20gerenciador-terminais-remoto%20032.md) remove as duas ações de salvar. A verificação independente no Chromium isolado, com ponte simulada, confirmou edição e exclusão parcial de agentes, edição de perfis, preservação do rascunho após erro e recarga. Menor contraste medido nos quatro temas: **7,036:1**. Build, 43 testes Rust e 5 testes JS passaram na rechecagem.

**Pendente:** WebView2 não foi iniciado porque o isolamento de rede não foi comprovado. Windows Sandbox não estava disponível e a consulta ao Hyper-V foi negada. Faltam a validação no WebView2, os prints de antes e depois e o aceite humano. A candidata não foi integrada; a ponte simulada não comprova persistência nativa.

## Contraste no WebView2 real (2026-12-17)

`ONLY=090 node run.mjs` em `desktop/app/e2e` (instância isolada do robô, spec `090-contraste-webview2.mjs`, cor e fundo efetivo por `getComputedStyle`) reprovou o mínimo de 4,5:1 em Configurações nos quatro temas. Pior par em todos: o status verde `#cfg-look-st` (`.card-st.ok`, "● padrão"/"● editado"), 1,419:1. Também abaixo: "Copiar tema" (Aurora 3,933; Magenta 3,938; Cosmo 2,783), "Salvar agentes"/"Salvar perfis" (Aurora 4,234; Cosmo 4,392), link "Ver logs" (Ametista 3,152; Magenta 4,221; Cosmo 4,481) e o subtítulo do tema no Cosmo (3,388). Cards da janela principal: pior par 10,066:1 no Aurora. Nos outros três temas, a coleta dos cards voltou vazia e precisa ser repetida. O método não lê os pixels do vidro: confirmar os pares reprovados pela captura do spec 014 antes de corrigir.

## Evidência do fechamento (2026-12-18)

Decisão do dono (`answers/2026_12_10 gerenciador-terminais-remoto 032.md`): Configurações salva ao alterar cada campo; os botões "Salvar agentes" (`#ag-prof-save`) e "Salvar perfis" (`#prof-save`) saíram. Commit `68f31f9`.

- Salvamento automático em `desktop/app/ui/autosave.js`: debounce de 500 ms, fila sem sobreposição, resposta antiga não sobrescreve o estado. Erro fica visível ("Não foi possível salvar. Campos mantidos…") e o rascunho continua nos campos. A validação existente roda antes de gravar.
- `node --test ui/*.test.js` (em `desktop/app`): 9 de 9 aprovados, incluindo os 3 de `autosave.test.js`.
- Contraste medido no WebView2 real (`ONLY=090 node run.mjs`, limite 4,5:1, 3:1 texto grande), pior ponto em Configurações: dark 4,353 e magenta 4,359 (ambos em texto grande, `span.tile.tile-lg`), ametista 5,412, cosmo 5,277. Telas principais: 10,2 a 10,7. As cores de `.btn-primary`, badges e "Cancelar" já tinham sido escurecidas em `157a8b7`. Também aprovaram `ONLY=014`, `070`, `080` e `095`.

Falta conferir no app: editar agente/perfil, fechar e reabrir a janela, e ver se a alteração ficou.
