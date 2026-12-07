# 042 — Conexão manual por códigos `lcm1.` (sem servidor)

**Status:** Aberto
**Origem:** fatia 2 de `docs/planos/PLANO-conexao-manual-turn.md`.

## Escopo

O PC remoto gera um código de convite. O host cola o convite e devolve um código de resposta. O PC remoto cola a resposta e a conexão P2P abre sem o servidor de sinalização. Implementado nos commits `1f70d1f` (núcleo Rust) e `5b73079` (UI e E2E). O status fica `Aberto` porque o dono precisa avaliar as decisões abaixo.

## Critérios de aceite

- Dois peers conectam só trocando códigos: teste `manual_codes_connect` em `desktop/src/client.rs`.
- Um código inválido mostra erro claro: cenário E2E `desktop/app/e2e/specs/086-conexao-manual.mjs`.
- Um peer não autenticado nunca é aceito.

## Decisões tomadas (o plano deixava em aberto)

1. **Formato.** O convite leva `cid` e o SDP de oferta. A resposta leva o SDP e a `pk` do host. O ICE gathering termina antes de gerar o código, sem trickle.
2. **Segurança.** O caminho manual vale só para um host já pareado. O convite não leva OTK, e não há TOFU. Se a `pk` da resposta difere da `host_pk` fixada, o cliente recusa com `WRONG_HOST` antes de aplicar o SDP. Depois do DTLS, o handshake C2 (`Binding` com os fingerprints reais) autentica os dois lados, como na sala. O primeiro pareamento continua pelo link/OTK da sala.
3. **Sigilo.** Os códigos não são segredos, porque a autenticação vem do C2. Mesmo assim, o diálogo não os registra em log.
4. **Validade.** O host espera a resposta por 300 s. Sem auto-reconexão: cada código serve para uma tentativa.
5. **Onde fica.** No PC remoto, o item "Conectar sem servidor…" aparece no menu de contexto só quando o PC não está conectado. No host, o painel Parear tem o link "conectar sem servidor". Um único diálogo serve aos dois lados.
6. **Runtime.** Cada conexão manual no host roda numa thread `live-cmd-manual` com runtime próprio (comentário `ponytail:` em `desktop/src/lib.rs`).

## Pendências

- Testar entre dois PCs reais e atrás de NAT com TURN.
- Decidir se o pareamento inicial também deve ser possível sem servidor (OTK no convite).

- 046 (fechado): o código manual também serve no primeiro pareamento, com a OTK do QR (300 s, uso único).
