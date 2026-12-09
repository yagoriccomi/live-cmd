# Plano de Implementação em Fatias Verticais: Tickets Bala Traçante (Ticket 009)

**Data:** 2026-11-06  

## Fatias: entrega e aceite separado

| Fatia | Evidência disponível | Aceite ainda necessário |
|---|---|---|
| 1. Conexão | C1 identifica tentativas e encaminha a negociação WebRTC. | Trocar mensagem entre cliente físico e host Windows. |
| 2. Terminal | ConPTY e codec C3 implementados. | Operar terminal interativo no aparelho; conferir teclado, resize e saída. |
| 3. Identidade | C2 distingue pareamento e reconexão; fixtures cobrem o handshake. | Reabrir em outra rede, autenticar sem novo QR e reanexar. Medir primeiro, conforme [007](007-spec-protocolo-mensagens.md); não prometer 1,5 s. |
| 4. Arquivos | C4 no host valida fragmentos, staging e retomada. | Interromper uma transferência de 100 MB, retomar e conferir conteúdo final no destino. |
| 5. Desktop | Interface Tauri e daemon Windows separados por IPC. | Em Windows descartável, verificar inicialização configurada, bandeja e acesso remoto após reinício sem abrir o app manualmente. |

Testes locais de módulo não substituem esses aceites. Não usar perfis pessoais. O cliente mobile é secundário; sua validação física permanece aberta no [008](008-spec-app-mobile-react-native.md).
