# Dúvidas — migração de projeto entre PCs (ticket 053)

Decisões de produto que o código não responde. A spec usa a opção recomendada até o dono decidir.

| # | Dúvida | Opções | Recomendada |
|---|---|---|---|
| D1 | Quais pastas de build excluir além de `target` e `node_modules`? | (a) só as duas; (b) lista fixa ampliada (`.gradle`, `android/build`, `.expo`, `.next`, `__pycache__`, `.venv`, `dist` ignorado); (c) lista editável por projeto | (b) |
| D2 | Worktree fora da raiz do projeto (ex.: `S:\Projetos\live-cmd-xfer`) viaja? | (a) não, só é listada; (b) viaja como segunda raiz; (c) a pessoa marca quais | (a) |
| D3 | O app deve capturar o id da conversa do OpenClaude ao abrir um agente, para a escolha ser automática? | (a) sim, ler do `.jsonl` criado após o spawn; (b) não, usar sempre o mais recente; (c) sempre perguntar | (a) |
| D4 | Com caminho diferente no destino, o chat vai? | (a) não vai; (b) vai sem mudança e pode não retomar; (c) vai com o `cwd` reescrito em cada linha | (a) |
| D5 | O backup do destino tem limpeza? | (a) nunca automática, só um botão "limpar backups"; (b) apaga após N dias; (c) mantém os N últimos | (a) |
