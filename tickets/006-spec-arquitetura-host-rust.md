# Especificação Técnica: Host Daemon & Cliente Desktop em Rust (Ticket 006)

**Data:** 2026-11-06  

## Host Windows entregue

O aplicativo Tauri e o processo `live-cmd-termd` têm ciclos de vida separados. O daemon é dono das sessões e do host WebRTC. A interface conversa com ele por named pipe do usuário; fechar ou atualizar a interface não exige encerrar o terminal. Veja [daemon](../desktop/src/bin/live-cmd-termd.rs) e [IPC](../desktop/src/ipc.rs).

O backend usa [ConPTY do Windows](../desktop/src/conpty.rs), não `portable-pty`. A [tabela de sessões](../desktop/src/session.rs) controla anexos, sequências de entrada e buffer de saída para replay. Isso não preserva processos após reiniciar o Windows.

Identidade, transporte e arquivos seguem o [ticket 007](007-spec-protocolo-mensagens.md). Linux e macOS não integram esta entrega. Inicialização automática e acesso após reinício continuam sujeitos ao aceite da fatia 5 do [009](009-plano-implementacao-fatias.md).
