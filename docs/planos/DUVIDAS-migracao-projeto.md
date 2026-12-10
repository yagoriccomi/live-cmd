# Dúvidas — migração de projeto entre PCs (ticket 053)

Decisões de produto que o código não responde. Todas decididas pelo dono em `answers/2026_12_10 migracao-projeto 053.md`.

| # | Dúvida | Opções | Recomendada | Decisão |
|---|---|---|---|---|
| D1 | Quais pastas de build excluir além de `target` e `node_modules`? | (a) só as duas; (b) lista fixa ampliada (`.gradle`, `android/build`, `.expo`, `.next`, `__pycache__`, `.venv`, `dist` ignorado); (c) lista editável por projeto | (b) | Decidida: (b) lista fixa ampliada. |
| D2 | Worktree fora da raiz do projeto (ex.: `S:\Projetos\live-cmd-xfer`) viaja? | (a) não, só é listada; (b) viaja como segunda raiz; (c) a pessoa marca quais | (a) | Decidida: viaja só se for de subagente ativo, ainda não concluído pelo chat migrado; as demais só são listadas. |
| D3 | O app deve capturar o id da conversa do OpenClaude ao abrir um agente, para a escolha ser automática? | (a) sim, ler do `.jsonl` criado após o spawn; (b) não, usar sempre o mais recente; (c) sempre perguntar | (a) | Decidida: (a) guardar ao abrir. |
| D4 | Com caminho diferente no destino, o chat vai? | (a) não vai; (b) vai sem mudança e pode não retomar; (c) vai com o `cwd` reescrito em cada linha | (a) | Decidida: (c) vai, com `cwd` reescrito e gravado na pasta codificada do novo caminho. |
| D5 | O backup do destino tem limpeza? | (a) nunca automática, só um botão "limpar backups"; (b) apaga após N dias; (c) mantém os N últimos | (a) | Decidida: (b) apaga após N dias; N = 30 (premissa). |
