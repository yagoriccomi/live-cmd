# Handoff 005 — TURN e conexão manual (2026-11-24)

Plano: `docs/planos/PLANO-conexao-manual-turn.md`. Branch `feat/mobile-basic`, sem push.

## Regras
- Responder em português curto. Código, caminhos e erros ficam verbatim.
- `.rs` e `.js` em `app/` usam CRLF.
- Matar processo só por PID.
- Push, release e merge em `main` pedem "pode publicar" do usuário.
- Mobile e ticket 028 estão fora do escopo.

## Feito
- `861eb30`: o Worker passou a usar a Hibernation API (já em produção, versão `58d6e031`).
  - Causa da queda: acabou a cota de duration dos Durable Objects no plano free.
  - O host agora espera até 300 s entre tentativas.
  - A cota volta em 2026-11-25 às 00:00 UTC. Depois disso, conferir no dashboard que o uso de duration caiu.
- `8a650ba`: o Worker manda `payload.turn = {urls, username, credential}` em todo `hello` quando `TURN_SECRET` existe.
  - A credencial é renovada quando restam menos de 5 h.
  - O código está em `signaling/room.ts` (`turnCredential`, `TURN_TTL_S`).
  - `npm test`: 37 passam.
  - **Ainda não foi publicado.**

## Estado sujo
- `desktop/src/lib.rs` tem +57 linhas sem commit, de um agente interrompido no meio. Ele começava TURN com usuário e senha fixos, o evento `Event::Gathered` e o modo manual do host.
  - Revisar ou descartar (`git diff desktop/src/lib.rs`).
  - O arquivo está com LF e precisa voltar a CRLF.
- `tickets/015-espacamento-hierarquia.md` tem uma linha alterada pelo usuário. Não mexer.

## TURN (dados reais)
- URLs, só IPv4:
  - `turn:turn.yagoriccomi.com.br:3478?transport=udp`
  - `turn:turn.yagoriccomi.com.br:3478?transport=tcp`
  - `turns:turn.yagoriccomi.com.br:5349?transport=tcp`
- Credencial coturn `use-auth-secret`:
  - `username = <vencimento unix s>:live-cmd`
  - `credential = base64(HMAC-SHA1(segredo, username))`
  - TTL 6 h; renovar a cada 1 h.
- `%APPDATA%\live-cmd\turn.env` está preenchido neste PC, com `TURN_URLS`, `TURN_SERVICE`, `TURN_SECRET` e `TURN_TTL_S`.
  - Nunca mostrar nem logar o segredo.

## Decisões do usuário
- Em produção, a credencial vem do Worker. O segredo nunca vai no binário.
- Em Configurações, um campo com o caminho de um `.env` de TURN. Esse `.env` tem prioridade sobre o Worker.
- Opção temporária "Forçar TURN" (`iceTransportPolicy: relay`) para provar o relay entre os dois PCs. O usuário remove depois.
- Teste no 4G só quando o mobile funcionar.

## Próximo
1. Desktop, fatia 1, TURN:
   - ler o `.env` (caminho vindo de Configurações; padrão `%APPDATA%\live-cmd\turn.env`) ou o `payload.turn` do `hello`;
   - gerar a credencial HMAC a cada conexão;
   - somar os servidores TURN ao STUN em `desktop/src/lib.rs:82`;
   - adicionar a opção "Forçar TURN";
   - teste: a config TURN entra no `RTCConfiguration`.
2. Desktop, fatia 2, conexão manual por código:
   - código `lcm1.` + base64url de um JSON com o SDP completo, sem trickle, e a chave pública do host;
   - teste Rust com dois peers locais;
   - cenário no E2E (`desktop/app/e2e`).
3. Ações do usuário, que pedem autorização dele, nesta ordem:
   1. Em `signaling/`, rodar `npx wrangler secret put TURN_SECRET --env public`.
   2. Em `signaling/`, rodar `npx wrangler deploy --env public`.
   3. Copiar o `turn.env` para o PC do escritório.
4. Fatia 3, v0.2.2:
   - subir a versão;
   - rodar `desktop/app/release.ps1` com o gate E2E;
   - publicar só depois do "pode publicar".

## Em aberto
- O robô E2E usa o servidor de sinalização do Cloudflare. O ideal é um servidor local.
- Pedido desconhecido derruba a conexão. Deveria responder `NOT_FOUND` por pedido.
- Comentário ponytail velho em `signaling/room.ts`.
- As linhas 7 e 16 do plano ainda falam em usuário/senha e em `turn.json`.
- Renomear `CHECKLIST-teste-v0.2.0.md` para 0.2.1.
- Terminal SSH embaralhado: provável problema de redesenho do Claude Code depois de redimensionar. Se voltar, comparar `stty size` com o tamanho do painel.
