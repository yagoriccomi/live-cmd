# Ticket 015 — Espaçamento e hierarquia visual

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, teste no app reprovou no critério 2 (ver Evidência) · **Bloqueado por:** [014](014-legibilidade-aurora.md)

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
