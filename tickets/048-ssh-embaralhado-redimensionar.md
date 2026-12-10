# 048 — Terminal SSH embaralhado após redimensionar

**Status:** Aguardando informação
**Origem:** handoff 005, "Em aberto"; decisão 1 de `answers/2026_12_07 gerenciador-terminais-remoto 027.md`.

## Escopo

Terminal SSH com Claude Code ficou embaralhado depois de redimensionar o painel. Causa provável: redesenho do programa remoto com tamanho diferente do painel.

Falta reproduzir. Quando voltar a acontecer, comparar `stty size` no remoto com o tamanho do painel e anotar aqui.

## Critérios de aceite

- Passo a passo de reprodução registrado.
- Depois disso, o ticket volta para triagem com a causa.

## Tentativa de reprodução (2026-12-10, agente, só testes headless)

Não reproduzido. Caminho do resize conferido:

1. UI `desktop/app/ui/terminal.js` `fit()`: debounce de 100 ms com o último valor (trailing); `resizeActive()` manda `term_resize` com o tamanho de cada painel.
2. Hub `desktop/src/session.rs` `Session::apply_size`: aplica o tamanho do último que redimensionou; só chama o PTY se mudou.
3. `desktop/src/conpty.rs` `resize`: `ResizePseudoConsole`. O ssh.exe lê o tamanho do próprio console e manda o `window-change` ao servidor; o live-cmd não fala SSH direto.

Passos tentados:
- Sem sshd local (serviço `sshd` ausente) e o servidor falso de `sftp.rs` só fala SFTP; não deu para medir `stty size` remoto.
- `conpty::tests::rajada_de_resizes_termina_no_ultimo_tamanho`: 41 resizes seguidos num ConPTY com cmd.exe; `mode con` mostra o último (133x41).
- `session::tests::rajada_de_resizes_aplica_o_ultimo`: 31 resizes na tabela de sessões; PTY e `size()` ficam com o último.

Hipóteses que restam: o ssh.exe (OpenSSH do Windows) não repassar o window-change em toda mudança do console, ou o Claude Code redesenhar mal mesmo com o tamanho certo. Quando acontecer de novo: rodar `stty size` no remoto e comparar com o painel.
