# Decisões — gerenciador-terminais-remoto — 2026-11-16

**Contexto:** app mobile básico para testar comunicação e interação.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Bloqueante | Aparelho de teste | Android físico via `adb` Wi-Fi | Sem emulador; build instalado por `adb` sem cabo |
| 2 | Bloqueante | Como o celular acha o PC | Mesmo servidor de sinalização Cloudflare que o desktop usa | Reaproveita o fluxo de pareamento/conexão do cliente desktop |
| 3 | Bloqueante | Escopo do app | Terminal simples | Conectar, digitar, ver saída, Ctrl+C; sem abas, arquivos ou QR |
| 4 | Importante | Instalação | Pode instalar em `mobile/` e atualizar SDK/Java | Build Android nativo (Expo dev build + `react-native-webrtc`) liberado |

**Confirmações:** nenhuma
**Premissas:** nenhuma
**Ainda em aberto:** nenhuma
