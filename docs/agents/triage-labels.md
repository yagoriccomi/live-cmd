# Estados de triage

As skills falam em cinco papéis de triage. Neste projeto, cada papel é um valor da linha `**Status:**` do ticket em `tickets/`.

| Papel nas skills | `**Status:**` no ticket | Significado |
|---|---|---|
| `needs-triage` | `Aberto` | O dono ainda precisa avaliar |
| `needs-info` | `Aguardando informação` | Falta informação de quem pediu |
| `ready-for-agent` | `Pronto para Execução` | Especificado; um agente pode executar sozinho |
| `ready-for-human` | `Pronto para humano` | Precisa de uma pessoa para implementar |
| `wontfix` | `Não será feito` | Não vai ser feito |

Outros valores já em uso e fora da triage:
- `Especificação Aprovada`: a spec foi aprovada e o plano ainda não saiu;
- `Em andamento`: alguém reivindicou o ticket;
- `Fechado (Resolvido)`: o ticket foi entregue.

Quando uma skill mandar aplicar um papel, grave o valor correspondente desta tabela.
