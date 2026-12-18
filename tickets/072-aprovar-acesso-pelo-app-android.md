# 072 — Aprovar o acesso pelo app Android
**Status:** Aberto
**Tipo:** task
**Origem:** Pedido do usuário (voz, 2026-12-18).
**Blocked by:** 071
**Relacionado:** [069 — Pesquisa: controle externo do app ativo](069-pesquisa-controle-externo-app-ativo.md), [071 — Terminal como administrador](071-terminal-como-administrador.md), [`answers/2026_12_18 gerenciador-terminais-remoto 038.md`](../answers/2026_12_18%20gerenciador-terminais-remoto%20038.md).

## Escopo
A primeira versão usa só o código do app autenticador (TOTP) como segundo fator. Este ticket acrescenta o app Android do Live CMD como segunda forma de aprovar, com o mesmo poder: tudo o que o código do autenticador libera (terminal de administrador no próprio PC, acesso a outro PC), o app Android também libera.

- O usuário escolhe na hora: digitar o código do autenticador ou aprovar no app Android.
- As mesmas regras de validade valem para os dois: 4 h para outro PC, 12 h para terminal de administrador no próprio PC, e renovação forçada ao reiniciar ou atualizar o app.
- Aprovar no Android não pode ser mais fraco que o código: a aprovação é assinada por uma chave que fica só no celular, e outro PC não consegue forjá-la.

## Critérios de aceite
- Prova de que a aprovação pelo Android libera exatamente o que o código libera, e nada além.
- Prova de que um PC sem a chave do celular não consegue gerar uma aprovação aceita.
- Os dois caminhos funcionam no mesmo PC, e desligar um não afeta o outro.
