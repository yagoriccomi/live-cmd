# 064: campo `wrapped` e o app móvel antigo

**Data:** 2026-12-14
**Pergunta:** `questions/064-wrapped-app-movel-antigo.md`

O host novo manda `wrapped` no `screen_snapshot`. O parser do app móvel antigo (`parseHostControl`) é estrito e recusa a mensagem com `INVALID_MESSAGE`.

**Decisão:** exigir app novo. O host manda `wrapped` sempre, sem capacidade nova no handshake. O celular com o app antigo não abre a sessão até ser atualizado.

**Consequência:** o release do host com o 064 precisa sair junto com o app móvel que aceita `wrapped` como opcional (`mobile/src/pty.ts`). As notas de versão devem avisar que é preciso atualizar o celular.
