# Decisões — gerenciador-terminais-remoto — 2026-12-07

**Contexto:** fechamento dos tickets 036-043 (verificador final PASS, merge `a29a65e` em `feat/mobile-basic`, sem push). Decisões sobre lacunas, conexão manual, Forçar TURN, limpeza e push.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Importante | Lacunas sem ticket (T1 sandbox Codex, 040 pedido malformado derruba conexão, 038 reconexão ~90 s, sobras do handoff 005) | Um ticket para cada; 040 prioritário | Novos tickets em `tickets/`, status "precisa de triagem" |
| 2 | Detalhe | Reconexão após silêncio ~90 s vs 75 s prometidos | Ajustar só o texto do ticket 038 | Código não muda |
| 3 | Importante | Conexão sem servidor no primeiro pareamento | Sim, também no primeiro pareamento | Convite `lcm1` passa a levar a OTK; novo ticket |
| 4 | Importante | Proteção contra código de pareamento vazado | Só validade de 5 min e uso único (igual ao QR) | Sem confirmação no host nem SAS; quem tiver o código nesse prazo pareia |
| 5 | Detalhe | Opção "Forçar TURN" na tela | Remover já | Novo ticket de remoção da UI |
| 6 | Importante | Como fazer o teste P2P vs TURN (H6-1) sem o botão | Variável de ambiente `LIVECMD_FORCE_TURN=1` | H6-1 continua possível |
| 7 | Detalhe | Juntar os dois commits do 041 e apagar worktrees/branches dos agentes | Sim, os dois | Reescreve histórico local não publicado (041 já está dentro do merge `628eff9`) |
| 8 | Importante | Quando fazer push e PR de `feat/mobile-basic` | Depois dos novos tickets | PR maior, inclui lacunas, pareamento sem servidor e remoção do Forçar TURN |
| 9 | Detalhe | Onde fica o botão "Sem servidor" do 046 | Não sei: fica a posição escolhida pelo agente (premissa) | Revisar ao testar |

**Confirmações:** P13 de `answers/2026_11_13 gerenciador-terminais-remoto 018.md` (OTK vale 300 s ou até o uso) continua valendo e agora se aplica também ao código manual.
**Premissas:**
- 9 (Detalhe, "não sei"): botão "Sem servidor" do 046 fica ao lado de "Conectar" no diálogo Adicionar PC, e a tela do QR no host ganha link para o diálogo manual. Revisar no teste do 042 entre PCs.
**Ainda em aberto:** testes manuais do usuário (Orq-T5, Orq-T6, 042 entre PCs/NAT, checklist v0.2.3, 014-027, H6-1 via variável de ambiente).
