# 064: campo `wrapped` no screen_snapshot e o app móvel antigo

O parser do app móvel (`mobile/src/pty.ts`, `parseHostControl`) é estrito: chave desconhecida vira `INVALID_MESSAGE`.
Um celular com o app antigo que recebe `screen_snapshot` com `wrapped` de um host novo rejeita a mensagem.
O cliente Rust do desktop aceita o campo extra sem erro.

Na worktree do 064, o app móvel novo já aceita `wrapped` como campo opcional.

Opções:
1. Aceitar a quebra: o host novo exige app móvel novo. É o mais simples, mas o anexo falha até o usuário atualizar o celular.
2. (recomendada) O host só manda `wrapped` ao cliente que anunciar suporte, por capacidade no handshake ou na versão. O celular antigo continua funcionando.
3. Mandar a marca em mensagem separada (`screen_wrapped`). O app antigo também rejeita tipo desconhecido? Seria preciso conferir.

A opção 2 exige mudar o handshake, e as decisões de 034 dizem que o protocolo do attach não muda. Por isso, essa decisão cabe ao dono.
