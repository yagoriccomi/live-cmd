# 063 — Recarregar sessão pelo menu do card

**Status:** Aberto
**Origem:** Pedido do usuário.

## Escopo

Adicionar **Recarregar sessão** ao menu de contexto dos cards de sessões de IA. A ação encerra o terminal atual e os terminais dos subagentes ativos dessa sessão, abre novos terminais e retoma cada conversa pelo seu ID exato. Preserva o projeto, o diretório de trabalho e o provedor de cada conversa. Subagentes já concluídos e sessões de outros cards não são reabertos nem encerrados.

O caso de uso é recarregar a configuração de um plugin que falhou na abertura do chat, sem procurar a conversa manualmente ou iniciar uma conversa vazia.

## Critérios de aceite

- O menu oferece **Recarregar sessão** e avisa antes de interromper processos em execução.
- O agente principal e seus subagentes ativos voltam em novos terminais, cada um com o mesmo histórico e diretório de trabalho. O card volta a apontar para a sessão retomada.
- Antes de encerrar qualquer terminal, validar se todas as conversas do grupo podem ser retomadas. Se faltar um ID ou histórico, informar qual conversa impede a ação e manter os terminais abertos.
- Se uma retomada falhar após o encerramento, informar quais conversas voltaram e quais falharam. Preservar os IDs para nova tentativa, sem substituir o histórico por um chat vazio.
- Validar que o novo processo relê a configuração do plugin e que nenhuma sessão alheia é afetada.

## Diagnóstico local — 2026-12-10

O agrupamento visual dos cards não identifica subagentes. Mesmo projeto ou diretório não comprova vínculo com o agente principal. O ID do terminal também não comprova o ID da conversa. Claude Code e OpenClaude procuram um arquivo de histórico pelo ID do terminal; Codex usa `resume --last`, Antigravity usa `--continue`, e perfis personalizados não têm contrato de retomada exata. Nenhum desses caminhos confirma qual histórico o novo processo carregou.

Antes de habilitar o menu, é preciso comprovar o vínculo com cada subagente ativo e validar o provedor, o ID da conversa, o histórico e o diretório de todo o grupo. Sem essa evidência, manter todos os terminais abertos. Diagnóstico por leitura, sem executar provedores ou abrir históricos reais.
