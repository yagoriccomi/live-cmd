# 046 — Primeiro pareamento sem servidor (código manual com OTK)

**Status:** Fechado (Resolvido)
**Origem:** decisões 3 e 4 de `answers/2026_12_07 gerenciador-terminais-remoto 027.md`. Estende o 042.

## Escopo

A conexão manual por códigos `lcm1.` (042) hoje só vale para um host já pareado. Ela deve funcionar também no primeiro pareamento, sem servidor de sinalização.

- O segredo do pareamento é a mesma OTK do QR: emitida pelo host, vale 300 s e um uso (P13 de `answers/2026_11_13 gerenciador-terminais-remoto 018.md`).
- Proteção decidida: só validade e uso único. Sem confirmação no host e sem SAS.
- O cliente precisa receber do host a OTK e a `host_pk` antes do handshake C2, para fixar a chave do host (sem TOFU).
- O código com OTK é segredo: nunca em log, nem no `host.log`.
- Caminho já pareado do 042 continua igual (`WRONG_HOST` antes do SDP).

## Critérios de aceite

- Teste em Rust: dois peers sem pareamento prévio pareiam só trocando códigos e depois reconectam pela sala normal.
- OTK expirada ou já usada: falha com erro claro e nada é gravado em `clients`.
- `host_pk` diferente da recebida: recusa antes de aplicar o SDP.
- Cenário E2E do diálogo "Conectar sem servidor" cobre o primeiro pareamento.
- `docs/planos/PLANO-conexao-manual-turn.md` e o ticket 042 atualizados com o novo fluxo.

## Nota de fechamento

Resolvido. No diálogo Adicionar PC, o botão "Sem servidor" converte o link de pareamento (OTK + `host_pk`) em convite `lcm1.` (`remote_manual_pair`). O cliente fixa a `host_pk` do link antes do handshake. A OTK vale 300 s e só uma vez, como no QR. Não há confirmação no host nem SAS. O pin é gravado só no `ready`. O código nunca vai para log. O caminho já pareado do 042 não mudou. Testes: `client::manual_first_pairing` (OTK expirada, caminho feliz, reuso recusado) e e2e `089-primeiro-pareamento-manual`.
