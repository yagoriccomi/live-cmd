# Decisões — destravar pendências 019–027 (2026-11-23)

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 54 | Importante | 019: migrar o padrão de agente antigo do `localStorage` para o host? | Não copiar | Quem tinha padrão local reconfigura uma vez; sem código de migração. |
| 55 | Importante | 022: onde fica a personalização dos atalhos? | Em Configurações | Seção "Atalhos" em Configurações; F1 mostra só a lista. |
| 56 | Detalhe | 026: badges no app do celular agora? | Ticket separado | Fora deste mapa; novo ticket de mobile. |
| 57 | Detalhe | 027: fallback sem `caretRangeFromPoint`? | WebView2 basta | Sem fallback; app só roda em WebView2. |

## Premissas

- 025: logos embutidos só quando o usuário fornecer os arquivos; até lá, inicial do agente.
- Teste no app rodando fica com o usuário, numa build de teste.

## Ainda em aberto

- Nada.
