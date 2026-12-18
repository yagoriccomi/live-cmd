# 070 — Implementar o controle externo do app ativo
**Status:** Aberto
**Tipo:** task
**Origem:** Pedido do usuário (voz, 2026-12-18).
**Blocked by:** 069, 067

## Escopo
Implementar o que a spec do 069 aprovar: uma interface local para um agente observar e operar o app em uso, com autorização do usuário, indicador visível e registro de ações. Este ticket será dividido em fatias pequenas (uma por capacidade, por exemplo ler sessão, enviar entrada, capturar tela) depois da spec.

Alvos a cobrir, pela ordem que o 069 definir: PC ativo, servidores SSH, peers P2P e chats de agente dentro dos terminais.

## Critérios de aceite
- Fica a definir pelo 069. Mínimo já decidido: nada funciona sem o usuário ligar o controle; o usuário vê quando um agente está conectado e corta a conexão com um clique; toda ação do agente fica registrada.
- Cada fatia tem prova no app real, na instância isolada do e2e, e uma prova de que o controle desligado recusa o agente.
- O app e o daemon do usuário não mudam de comportamento quando o controle está desligado.
