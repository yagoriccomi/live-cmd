# Mapa — Correção pós-teste v0.2.1 e prevenção de regressões

**Label:** wayfinder:map
**Status do Mapeamento:** Concluído em 2026-11-30. Todas as decisões estão em `answers/2026_11_24 gerenciador-terminais-remoto 026.md` (#58–#67) e foram executadas até a v0.2.5 (`docs/planos/PLANO-correcao-v0.2.4.md`). Falta o teste do usuário no app.

## Destino

Os tickets 014–027 passam no teste do usuário no app rodando. O processo também muda: nenhuma entrega é chamada de "integrada" sem ter sido verificada no app.

## Notas

- Fonte: o teste do usuário em 2026-11-24, sobre a v0.2.1.
- Skills: `sabatina-mp`, `modelagem-de-dominio-mp`.
- As decisões #1–#57 em `answers/` continuam valendo, a não ser que um ticket deste mapa as revogue.
- Não mexer no mobile (028 fica fora).
- Planejar, não executar: este mapa produz decisões. A correção vem depois, ticket por ticket.

### Resultado do teste

- Passaram: 014 (com o bug de rename), 015, 022 (a lista F1 ficou feia) e 024.
- Falharam: 016, 017, 018, 019, 020, 021, 023, 025, 026 e 027.

## Decisões até aqui

- [M2 — Drag-and-drop não funciona em nenhum lugar](#m2): o drop handler nativo do Tauri, ligado por padrão, intercepta o arraste.
  - Correção: adicionar `.disable_drag_drop_handler()` no `WebviewWindowBuilder` de `desktop/app/src/main.rs:275`.
  - É a única janela do app, então a mesma correção vale para os cards (017) e as guias (021).
  - O JS das guias e dos cards já está correto.
  - Fechado.
- [M1 — Por que tantos itens chegaram quebrados?](#m1): robô WebDriver no app real em todo release; o `release.ps1` falha se o E2E falhar (#58, #59). Fechado.
- [M3 — Onde vivem os badges](#m3): clique no espaço de badge do card; o badge segue a sessão (#60, #61). Executado em b066cc0. Fechado.
- [M4 — Coluna lateral única com hover correto](#m4): o painel flutua sobre o terminal e o hover só expande (#62). Executado em 3c253c2 (spec 073). Fechado.
- [M5 — Shells e agentes cadastrados no "novo chat"](#m5): uma lista com os grupos Shells e Agentes (#63). Executado em 6053b2d. Fechado.
- [M6 — Autocomplete de caminho](#m6): seletor nativo no host local, navegador Aurora no remoto, Tab completa (#64). Executado em 385488b e dafed93. Fechado.
- [M7 — Menu de contexto no terminal e exportar](#m7): o menu continua com Shift e preserva a seleção; exportar abre "Salvar como" em `.txt` (#65, #66). Executado em dc8d9f4. Fechado.
- [M8 — Seleção com rolagem e Ctrl+Home](#m8): arrastar além da borda rola; Ctrl+Home vai ao topo. Executado em 1f4b6dd (spec 072). Fechado.
- [M9 — Bugs pontuais](#m9): 014 em 35e2e4e, 021 em c4b5fd5, 022 em d78f4a8 e 025 em Configurações > Agentes (#67, 1ddda9b). Fechado.

## Ainda não especificado

- Nada. O navegador "como o Windows" foi decidido em #64. A estética comum dos menus foi resolvida pelos tickets 022 e 023.

## Fora de escopo

- 028, badges no mobile.

---

# Tickets

## M1 — Por que tantos itens chegaram quebrados? (grilling, fronteira)

Pergunta: que gate de verificação passa a ser obrigatório antes de dizer "pronto"? Opções:

- (a) Smoke test E2E no WebView via tauri-driver ou Playwright para cada critério de aceite.
- (b) Um roteiro manual curto rodado pelo agente com prints (`print-*.png`) antes de entregar.
- (c) O critério de aceite vira um teste JS headless da lógica de UI (drag, hover, Tab).
- (d) O usuário testa no fim de cada ticket, não no fim do lote de 14.

Causa provável: os 14 tickets foram feitos em worktrees paralelos e mergeados sem rodar o app. O drag-and-drop falhou em três lugares (017, 021, card), o que sugere uma causa comum no WebView2/Tauri, como `dragDropEnabled`.

## M2 — Drag-and-drop não funciona em nenhum lugar (research, fronteira)

Pergunta: por que o HTML5 DnD não dispara no app? Hipótese: o `dragDropEnabled` do Tauri, que vem `true` por padrão, intercepta os eventos de drag. Isso destrava 017 (ordem e grupos) e 021 (dividir guia).

## M3 — Onde vivem os badges (grilling, fronteira)

Pergunta: o usuário diz que os badges "não deveriam ser do menu de contexto, mas no próprio card" (023/026). Qual é a forma: um botão no card, um clique no badge, um popover? E os badges devem seguir a sessão ao inverter os lados ou entrar na segunda guia (021)?

## M4 — Coluna lateral única com hover correto (grilling, fronteira)

Pergunta (016): qual é o layout visual de uma coluna só? Regra de hover: o hover mostra o painel do item do menu sob o mouse. Itens sem painel (QR) navegam direto para a tela. O espaço entre o menu e o painel não pode fechar o hover. Precisa de um protótipo?

## M5 — Shells e agentes cadastrados no "novo chat" (grilling, fronteira)

Pergunta (018): os shells cadastrados não aparecem como opção. É preciso uma lista equivalente para os agentes de IA. É uma lista única ou duas? E o 019 "não salvou o padrão do host": é bug ou mal-entendido de onde o padrão é salvo?

## M6 — Autocomplete de caminho (grilling; bloqueado por M4 pela estética)

Pergunta (020):
- Tab completa.
- A lista aparece enquanto se digita, sem precisar da seta.
- O conteúdo da pasta aparece sem a `\` final.
- O visual segue o Aurora.

Fica aqui também o "navegador como o Windows" do 019: diálogo nativo (`tauri-plugin-dialog`) para o host local, e o que fazer para o host remoto?

## M7 — Menu de contexto no terminal e exportar (grilling, fronteira)

Pergunta (023):
- O clique direito sem Shift deve abrir o menu? Hoje o xterm consome o evento.
- O menu não pode destruir a seleção.
- Exportar com seleção baixa só o trecho selecionado para a máquina local.
- Exportar sem seleção baixa o buffer inteiro, sem repetição dos redesenhos. Isso exige um buffer limpo e não o log bruto.

## M8 — Seleção com rolagem e Ctrl+Home (task; bloqueado por M1)

Pergunta (027): por que arrastar além da borda não rola? Acrescentar Ctrl+Home para ir ao início, espelhando o Ctrl+End.

## M9 — Bugs pontuais (task; bloqueado por M1)

- 014: renomear o chat trava a seleção do card até reiniciar.
- 021: barra escura com uma linha clara no topo, atrás das pílulas das guias. É uma reclamação repetida.
- 022: lista F1 desalinhada e botões de tecla com contraste no limite.
- 025: só o Claude ganhou ícone, e genérico. Não há tela para enviar a imagem. Pergunta: onde fica o envio, em Configurações > Agentes?
