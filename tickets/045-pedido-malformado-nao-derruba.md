# 045 — Pedido malformado de tipo conhecido não derruba a conexão

**Status:** Fechado (Resolvido)
**Nota:** `proto::bad_request` reconhece envelope válido + tipo conhecido + payload inválido; `lib.rs` responde `error INVALID_MESSAGE` com o `request_id` e mantém a conexão. Envelope inválido segue fatal. Teste: `proto::tests::pedido_malformado_vira_erro_por_pedido`.
**Origem:** lacuna do 040; decisão 1 de `answers/2026_12_07 gerenciador-terminais-remoto 027.md` (prioritário).

## Escopo

Hoje (`desktop/src/proto.rs`, decodificação de controle) um pedido de tipo conhecido com campo inválido (por exemplo `cols` 0, `agent` inválido, `label` longo) é fatal: o host fecha a conexão com `INVALID_MESSAGE`. O usuário perde todas as sessões por causa de um pedido ruim.

Quando o envelope é válido (`v` 1, `connection_id` certo, `request_id` UUID v4), o host deve responder `error INVALID_MESSAGE` com o `request_id` desse pedido e manter a conexão, como o 040 já faz com `NOT_FOUND`.

## Critérios de aceite

- Envelope válido + tipo conhecido + payload inválido: erro por pedido, conexão segue.
- Envelope inválido (sem `request_id`, outra `connection_id`, JSON quebrado, `v` errado): continua fatal.
- Teste unitário em `proto.rs` falha antes da correção e passa depois; `proto::tests::unknown_request_vira_not_found` continua passando.
