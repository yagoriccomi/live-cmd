# Decisões — migracao-projeto — 2026-12-10

**Contexto:** Dúvidas D1–D5 da SPEC-migracao-projeto (ticket 053).
**Modo:** decidir

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| D1 | Importante | Quais pastas de build ficam de fora? | Lista fixa ampliada: `target`, `node_modules`, `.gradle`, `android/build`, `.expo`, `.next`, `__pycache__`, `.venv`, `dist` quando ignorado pelo git. | Exclusões fixas no manifesto; sem configuração por projeto. |
| D2 | Importante | Worktree fora da raiz do projeto viaja? | Só se for de um subagente ativo, ainda não concluído pelo chat migrado. Demais não viajam. | O manifesto precisa saber quais worktrees pertencem a agentes ativos da sessão; as outras só aparecem no relatório. |
| D3 | Importante | Guardar o id da conversa OpenClaude ao abrir agente? | Sim, guardar ao abrir. | O app lê o `.jsonl` criado após o spawn e associa ao agente. |
| D4 | Importante | Caminho diferente no destino: o chat vai? | Vai, com o caminho ajustado. | Reescrever `cwd` e caminhos do projeto em cada linha do `.jsonl` e gravar na pasta codificada do novo caminho; risco de mudança de formato do OpenClaude. |
| D5 | Importante | Backup do destino tem limpeza? | Apagar após N dias. | N padrão = 30 dias (premissa). Limpeza automática só remove backups de migração mais antigos que N. |

**Confirmações:** nenhuma.
**Premissas:** N = 30 dias em D5, até o usuário indicar outro valor. D4 reescreve só strings JSON que são o caminho do projeto ou estão abaixo dele (`cwd`, `file_path`); menções em texto livre ficam iguais. Sessão "ambígua" = 2 ou mais `.jsonl` alterados nos últimos 10 min.
**Ainda em aberto:** nenhuma.

## Adendo — 055, id da conversa em sessão remota

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| Q055 | Importante | O `agents.json` deste app precisa do id da conversa das sessões abertas em PC remoto? | Não (recomendada, `questions/2026_12_09 migracao-projeto 055.md`). | A migração parte do PC de origem, cujo host já grava o `chat_id` das sessões locais (`lib.rs:488` → `provider.rs:126`). `term.rs:300` (remoto) fica sem mudança. |

## Adendo — 054, `build` sob `android/`

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| D1b | Importante | `build` dentro de `android/` em qualquer nível (ex.: `android/app/build`, 4 GB) fica de fora? | Sim, em qualquer nível abaixo de `android/`. | `excluded()` em `desktop/src/migr.rs` exclui `build` com algum ancestral `android`; `build` fora de `android/` continua viajando. |
