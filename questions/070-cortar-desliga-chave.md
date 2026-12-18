# 070: "Cortar" também desliga a chave "aceitar agente"?

A spec (§6) pede que "Cortar" derrube os agentes em menos de 1 s, mas não diz se a chave continua ligada. Se continuar, o conector reconecta na chamada seguinte.

**Escolha feita (a mais restritiva):** "Cortar" derruba os agentes e desliga a chave. Para voltar, o usuário liga "Aceitar agente" de novo.

Alternativas: manter a chave ligada e só derrubar (o agente volta sozinho), ou derrubar e bloquear só aquele agente até o fim do prazo.
