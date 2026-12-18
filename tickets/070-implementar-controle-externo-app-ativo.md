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

## Fatias (spec do 069)
Desenho em [`docs/planos/SPEC-controle-externo-app-ativo.md`](../docs/planos/SPEC-controle-externo-app-ativo.md), seção 9. Cada fatia prova no e2e isolado e prova que o controle desligado recusa o agente.

1. Pipe aceita agente e chave "aceitar agente". Teste: recusa com chave desligada; app não muda.
2. Conector MCP de leitura (alvos, sessões, tela). Teste: cliente MCP de teste lê sessão criada pelo app.
3. Escrita local e confirmação de ação destrutiva. Teste: escrita chega ao terminal; fechar sem "Permitir" é recusado.
4. Registro de ações e indicador com "Cortar". Teste: toda ação no arquivo; "Cortar" derruba o conector.
5. Chats com estado do 067 e trava de coordenador (depende do 067). Teste: envio recusado fora de "aguardando resposta"; segundo agente recusado.
6. Segredo TOTP e autorização local de 4 h (para o 071). Teste: vetores RFC 6238; código reusado e reinício recusam.
7. Repasse a PC pareado com autorização de 2 h. Teste: dois daemons isolados; código de outro PC e pedido além do permitido recusados.
8. Época por versão e invalidação na atualização. Teste: versão nova num daemon apaga as autorizações do par.
9. SSH pelo alvo. Teste: sessão SSH aberta pelo agente aparece no app.

10. App Android igual a um PC: origem do agente, código TOTP e "Permitir/Recusar". Teste: agente pelo celular comanda o PC e é recusado sem código.

Decisões das perguntas abertas: `answers/2026_12_18 gerenciador-terminais-remoto 040.md`.

- Fatia 6 (TOTP e autorização local, daemon): `cd desktop && cargo test --lib totp` 8 passaram (vetores RFC 6238, anti-replay, bloqueio, prazo, DPAPI). `cargo test` completo: 245 ok, 1 falha instável e diferente por rodada (`caps_probe_responde_sem_derrubar`, depois `pipe_sessao_sobrevive_a_reconexao`), ambas passam isoladas; fora do módulo novo.
