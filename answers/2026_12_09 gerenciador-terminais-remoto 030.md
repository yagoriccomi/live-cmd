# Decisões — gerenciador-terminais-remoto — 2026-12-09

**Contexto:** Ticket 053 — migrar projeto e contexto do chat entre PCs.
**Modo:** decidir

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Bloqueante | A migração é recurso do produto ou script de desenvolvimento? | Recurso do live-cmd. | Implementar sobre a transferência de arquivos P2P do app, entre dispositivos emparelhados. |
| 2 | Importante | O que fazer com pastas de build (`target/`, `node_modules/`)? | Excluir e recompilar. | Cópia menor; o primeiro build no destino demora mais. |
| 3 | Importante | Como levar o chat do OpenClaude? | Só a sessão atual. | Copiar o `.jsonl` da conversa para `~/.openclaude/projects/<pasta>/` no destino; retomar com `--resume` no mesmo caminho. |
| 4 | Bloqueante | Na volta, se o destino tiver alterações novas? | Guardar a versão do destino em backup. | Aplicar a cópia recebida e mover as versões locais substituídas para uma pasta de backup; nada se perde. |

**Confirmações:** nenhuma.
**Premissas:** nenhuma.
**Ainda em aberto:** desenho técnico do fluxo (spec).
