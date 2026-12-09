# Especificação Técnica: Cliente Mobile em React Native (Ticket 008)

**Data:** 2026-11-06  

## Entrega mobile secundária

A entrada é [App.tsx](../mobile/App.tsx): câmera para QR e SecureStore para identidade. O [cliente WebRTC](../mobile/src/conn.ts) negocia como offerer, autentica e anexa uma sessão. As [telas implementadas](../mobile/src/screens/) substituem a árvore hipotética de `expo-router`.

**Evidência local:** `node --experimental-strip-types --test mobile/src/auth.test.ts mobile/src/pty.test.ts` valida identidade, frames e controles com vetores compartilhados. Não exercita câmera, teclado virtual, ciclo de vida ou rede física.

**Aceite pendente:** testar leitura do QR, entrada e saída interativas, mudança de rede e reconexão sem novo QR em Android e iOS reais. Não considerar biometria, notificação de retorno ao prompt nem transferência retomável no aparelho entregues por existir suporte no host. Prioridade atual: Windows.
