# 041 — Comentário `ponytail:` desatualizado em `signaling/room.ts`

**Status:** Fechado (Resolvido)
**Origem:** `handoff/gerenciador-terminais-remoto/005 - 24_11_2026 TURN e conexao manual.md`, "Em aberto".

## Escopo

O comentário dizia que o estado da sala vivia só em memória e pedia a Hibernation API. O `worker.ts` já usa Hibernation e reconstrói os peers pelos anexos dos sockets. O comentário passa a descrever isso. A credencial TURN não é salva e volta a ser emitida no próximo `refreshTurn`.

## Critérios de aceite

- Nenhum `ponytail:` em `room.ts` contradiz o `worker.ts`.
