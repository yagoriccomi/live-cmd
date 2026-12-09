# Especificação Técnica: Protocolo de Mensagens & Sinalização (Ticket 007)

**Data:** 2026-11-06  

## Contrato em uso

- [C1 — presença](../docs/planos/SPEC-C1-presenca.md): a sala identifica o host; não autentica o cliente. Cada tentativa usa um `connection_id` novo. O [Worker e a sala](../signaling/room.ts) encaminham a negociação; o cliente oferece, o host responde.
- [C2 — identidade](../docs/planos/SPEC-C2-identidade.md): o QR fixa a chave pública do host e inclui a OTK. O handshake ocorre no `pty-channel`, vinculado ao transporte. A reconexão usa identidade pareada, não uma segunda OTK. Veja [auth.rs](../desktop/src/auth.rs).
- [C3 — terminal](../docs/planos/SPEC-C3-controle.md): controles JSON e frames binários compartilham o `pty-channel`. O [codec](../desktop/src/proto.rs) usa versão, operação, UUID de 16 bytes, sequência u64 e comprimento u32: 30 bytes de cabeçalho, inteiros big-endian. Entrada e saída levam até 16 KiB por frame. Saída do processo não significa retorno ao prompt.
- [C4 — arquivos](../docs/planos/SPEC-C4-arquivos.md): no `file-channel`, um chunk lógico de até 64 KiB viaja em fragmentos de até 16 KiB. O [codec e staging](../desktop/src/files.rs) usam UUID completo, índice, offset e SHA-256; a retomada distingue chunks persistidos de fragmentos em trânsito.

**Reconexão:** 1,5 s é referência para medição, não prazo garantido. Medições pendentes: usar loopback isolado como baseline e medir separadamente em LAN e pela internet, conforme aprovado em `answers 029`. Em cada cenário, medir com relógio monotônico da nova tentativa C1 até a primeira resposta útil após C2 e reanexo C3. Registrar amostras, falhas e cenário antes de propor otimização. Duração da suíte não é essa latência.
