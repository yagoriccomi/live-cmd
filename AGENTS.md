# Instruções do projeto

## Autonomia

Investigue, edite e rode testes locais sem pedir confirmação. Escolha a abordagem e siga até verificar o resultado. Consulte-me só se houver decisão de produto, risco de perder trabalho ou alteração em sistemas compartilhados. Peça aprovação antes de push ou release.

## Commits

Documentação e setup de skills são sempre commitados: `README.md`, `AGENTS.md`, `GLOSSARY.md`, `docs/planos/`, `docs/agents/`, `handoff/` e `tickets/`. Logs, prints e arquivos de outros trabalhos na raiz não entram.

## Agent skills

### Issue tracker

Os tickets ficam em Markdown local, um arquivo por ticket em `tickets/NNN-slug.md`. Veja `docs/agents/issue-tracker.md`.

### Triage labels

Os cinco estados de triage são valores em português da linha `**Status:**` do ticket. Veja `docs/agents/triage-labels.md`.

### Domain docs

Layout de contexto único: `GLOSSARY.md` na raiz e ADRs em `docs/adr/`. Veja `docs/agents/domain.md`.
