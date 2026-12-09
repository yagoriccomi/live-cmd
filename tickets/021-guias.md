# Ticket 021 — Guias: estilo, reordenar, dividir e inverter lados

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Fechado (Resolvido) · **Bloqueado por:** [014](014-legibilidade-aurora.md)

## Contexto

A barra de guias cansa a vista e tem botões de encolher fora de lugar (#21, #22). Falta reordenar guias e inverter o dividido (#27, #28).

## Escopo

- Regressão de responsividade (WebView2, dev 0.2.7): em 640 × 720, cada painel ficou com 24,33 px; a 125% de zoom CSS, o clique de teste no segundo painel saiu da janela. Ambos devem continuar legíveis, clicáveis e receber digitação, empilhando quando necessário. Conferir também a folga do texto junto ao divisor: sobreposição reproduzida no Chrome, ainda não medida no WebView2.

- Estilo 2 de `docs/prototipos/guias.html`, retangular com quinas arredondadas (raio das boxes do app).
- Saem ◧ e ⬒ da barra. ◧ vai para a coluna (ticket 016). ⬒ (recolher topo) vira alternância visível no menu de terminais expandido.
- Arrastar guia: soltar entre guias, no começo ou no fim reordena (continua separada); soltar sobre a área de outro terminal abre os dois divididos.
- Botão ⇄ no cabeçalho do dividido troca os painéis; o título da guia inverte junto. Comando também na paleta.
- Tooltip (host · nome) no hover de todas as guias, não só da guia em foco (#42).
- Roda do mouse sobre a barra de guias rola as guias na horizontal (#43).
- Encerrar o terminal fecha a guia dele. Fechar a guia não encerra o terminal (sessão segue na lista) e pede confirmação.

## Critérios de aceite

- Ordem das guias persiste e não altera a lista de terminais (confirmado, #29).
- Inverter lados mantém foco, proporção e PTYs.

## Evidência no app dev (2026-12-09)

- `probe021.mjs`: após encerrar normalmente e reabrir com o mesmo perfil, a ordem das guias persistiu sem alterar a ordem da lista de terminais.
- `021-guia-divide.mjs` e `verifica-swap.mjs`: no WebView2, os dois painéis aceitaram digitação em janela estreita a 100% e 125% de zoom. Após arrastar o divisor e inverter os lados, cada terminal manteve sua proporção e seu PTY; a digitação continuou no terminal que tinha foco. Correção integrada em `b37e88c`.
