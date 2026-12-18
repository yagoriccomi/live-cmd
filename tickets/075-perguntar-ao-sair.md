# 075 — Perguntar ao sair se os terminais continuam
**Status:** Aberto
**Tipo:** task
**Origem:** Decisão do usuário (`answers/2026_12_18 gerenciador-terminais-remoto 044.md`, item 6), durante o 073.
**Relacionado:** [066 — Suspender terminais inativos](066-suspender-terminais-inativos.md), [067 — Estados do chat](067-estados-chat.md).

## Escopo
Hoje "Sair" fecha só o app e os terminais continuam rodando (decisão 023, item 5), para o celular seguir conectado. O usuário quer escolher na hora:
- ao sair, o app pergunta se os terminais continuam rodando;
- "continuar": comportamento de hoje, o celular segue com acesso;
- "encerrar": os terminais fecham junto com o app e o celular perde o acesso até o app abrir de novo.

## Critérios de aceite
- A pergunta aparece em todo "Sair" (bandeja e menu).
- "Encerrar" deixa o PC sem nenhum processo do live-cmd.
- "Continuar" mantém o comportamento atual, com teste no app real.
