# Plano: correção da conferência v0.2.1 (tickets pendentes)

Fonte: `tickets/mapa-correcao-v0.2.1.md` e o feedback do usuário (27/11/2026).
Modo Loop: premissas registradas; sem push nem release sem aprovação (AGENTS.md).

Oráculo: um spec E2E por ticket em `desktop/app/e2e/specs/`, vermelho antes da correção e verde depois. A suíte inteira (`node desktop/app/e2e/run.mjs`) deve ficar verde no fim.

| # | Ticket | Resultado esperado | Estado |
|---|---|---|---|
| 1 | 014 | `F2` com card ou guia focado renomeia; não vai ao terminal | feito (spec 071) |
| 2 | 027 | Seleção com rolagem continua depois de soltar o botão | feito (spec 072) |
| 3 | 016 | Hover só expande o menu lateral, sem trocar página. Sem botão de alternar. Clique no ícone abre a página mantendo o estado do menu; segundo clique no mesmo ícone inverte o estado | feito (spec 073) |
| 4 | 020 | Tab completa e acrescenta `\` em pasta. Sugestão aparece em opacidade baixa na caixa. Seta para baixo vai da caixa à lista. A caixa de argumentos usa o mesmo componente | feito (spec 074) |
| 5 | 021 | Arrastar guia na barra superior solta na posição do cursor, com animação | feito (spec 075) |
| 6 | 017 | Cards e guias movem com animação. Grupo tem menu de contexto: renomear, excluir, mover para cima ou para baixo | feito (spec 076) |
| 7 | 022 | Tabela de atalhos sem texto espremido | feito (spec 077) |
| 8 | 023 | Menu de contexto legível: contraste e tamanho | feito (spec 078) |
| 9 | 025 | Ícones de agente usam bem o espaço do card | feito (spec 079) |

Premissas: animações em CSS (`transition`/FLIP), sem dependência nova. Excluir grupo devolve os cards para "sem grupo"; não encerra sessão.
