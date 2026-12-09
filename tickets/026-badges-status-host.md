# Ticket 026 — Badges manuais e status do host

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Fechado (Resolvido) · **Bloqueado por:** [017](017-lista-sessoes-grupos.md), [023](023-menus-contexto.md)

## Contexto

O "● ativo" no card fala do terminal, mas o status útil é o do host (#44–#46).

## Escopo

- Sai o "● ativo" do card. No lugar, badge escolhida pelo usuário (lista aprovada):
  - Nenhuma (padrão, sem ícone)
  - Em espera ⏳ — aguardando algo de fora
  - Travado 🔒 — bloqueado, não mexer
  - Precisa de mim ❗ — pede resposta ou revisão
  - Em andamento ▶ — trabalho rodando
  - Concluído ✓ — pronto para revisar ou fechar
  - Erro ✕ — falhou, olhar depois
  - Favorito ★ — atalho pessoal
- Badge escolhida pelo menu do card (ticket 023) e salva no host, para desktop e celular verem igual.
- Ícone da badge aparece também no nome da guia.
- O ponto à direita do card continua: saída nova desde a última olhada.
- Status online/offline vira ponto no cabeçalho do grupo do host.

## Critérios de aceite

- Trocar a badge atualiza card e guia na hora e sobrevive a reiniciar o app.
- Host offline aparece no cabeçalho do grupo, não em cada card.

## Evidência no app dev (2026-12-09)

No WebView2, escolher `Travado` atualizou o card e a guia imediatamente. Após sair normalmente e reabrir o app com o mesmo perfil, a mesma sessão manteve a badge. Ao simular a desconexão de um host com dois cards, os cards foram recolhidos e um único indicador apareceu no cabeçalho. O teste verificou a apresentação, não a detecção de uma queda de rede real.

`060-badge.mjs` confirmou que dividir, inverter e separar painéis preserva a badge na sessão correta. Selecionar `Nenhuma` removeu a badge.
