# 037 — Release do lote de tickets (2026-12-17)

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| R1 | Importante | Spec 090 (contraste no WebView2) reprova e bloqueia o `release.ps1`. | Corrigir antes (recomendada). | Confirmar os pares reprovados por pixel (spec 014) e corrigir o CSS dos que falham de verdade; só então o release. |
| R2 | Importante | Com o 064, o app antigo do celular não abre sessão em host novo. | Publicar só o desktop. | O release 0.2.8 leva o 064; o celular fica sem acesso até o app novo sair. As notas de versão avisam. |
| R3 | Normal | Versão e conteúdo do commit antes do merge na `main`. | 0.2.8 com tudo (recomendada). | Entram a correção do firewall dos testes, a contenção do 057, as notas de tickets e o checklist de teste. |
