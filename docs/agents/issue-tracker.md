# Issue tracker: tickets em Markdown local

Os tickets deste projeto ficam em `tickets/`, um arquivo por ticket. Não há GitHub Issues em uso.

## Convenções

- Nome do arquivo: `tickets/NNN-slug.md`, numeração global de três dígitos que continua a partir do maior número existente.
- Título: `# NNN — Título`.
- Logo abaixo do título ficam as linhas `**Status:**`, `**Origem:**` e, quando houver dependência, `**Blocked by:** NNN, NNN`.
- Os valores de `**Status:**` estão em `docs/agents/triage-labels.md`.
- Seções do corpo: `## Escopo` e `## Critérios de aceite`.
- A spec de uma feature fica em `docs/planos/SPEC-<feature>.md`. O plano de execução fica em `docs/planos/PLANO-<feature>.md`.
- Mapas que agrupam tickets ficam em `tickets/mapa*.md`.
- Comentários e histórico entram no fim do arquivo, sob `## Comentários`.
- Tickets do app Android ficam em `tickets/android/ANN-slug.md`, com numeração própria (`A01`, `A02`…), e entram em `tickets/android/mapa.md`. Os antigos 028 e 072 continuam em `tickets/`.

## Quando uma skill disser "publicar no issue tracker"

Crie `tickets/NNN-slug.md` com o próximo número livre. Se a feature tiver mapa, acrescente o ticket nele.

## Quando uma skill disser "buscar o ticket"

Leia `tickets/NNN-*.md`. O usuário normalmente passa o número ou o caminho.

## Operações do wayfinder

- **Mapa**: `tickets/mapa-<esforço>.md`.
- **Ticket filho**: `tickets/NNN-slug.md`. A linha `**Tipo:**` registra `research`, `prototype`, `grilling` ou `task`.
- **Bloqueio**: a linha `**Blocked by:**`. O ticket fica livre quando todos os listados estão com `**Status:** Fechado (Resolvido)`.
- **Fronteira**: tickets abertos, sem bloqueio e não reivindicados. Vence o de menor número.
- **Reivindicar**: grave `**Status:** Em andamento` antes de começar.
- **Resolver**: acrescente a resposta sob `## Resposta`, grave `**Status:** Fechado (Resolvido)` e registre um resumo com link no mapa.
