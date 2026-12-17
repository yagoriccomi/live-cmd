# Decisões — gerenciador-terminais-remoto (frontend) — 2026-11-23

**Contexto:** planejar ajustes de frontend para facilitar o uso do app.
**Modo:** levantar

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 1 | Bloqueante | Qual app primeiro | Desktop | Mobile fica para depois |
| 2 | Bloqueante | Maior dor | Achar as coisas + visual | Foco em navegação e legibilidade |
| 3 | Importante | Tamanho da mudança | Ajustes pontuais | Sem reorganizar abas/fluxos |
| 4 | Importante | Organização | Tickets em fatias (formato tickets/mapa.md) | Cada fatia = release pequeno |
| 5 | Importante | Onde se perde | Extras (SSH, Agentes, Histórico), Configurações, Lista de sessões | Uma fatia por área |
| 6 | Importante | Visual primeiro | Os 3 (espaçamento, cores, fonte/ícones); principal: legibilidade | Fatia de legibilidade vem primeiro |
| 7 | Detalhe | Tema | Refinar Aurora | Sem tema novo |

## Rodada 2 — após exemplos com prints (screenshots/print-17954431*.png)

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 8 | Bloqueante | Escopo (contradiz #3) | Reorganizar navegação | Substitui #3 |
| 9 | Importante | Reordenar terminais | Arrastar e soltar + grupos | Ordem salva no host |
| 10 | Importante | Grupos | Automático pela raiz do projeto (git); fora de projeto agrupa pela pasta atual; arraste move entre grupos e cria grupos manuais | Agrupamento automático é o padrão, manual sobrepõe |
| 11 | Importante | Nome do card | Nome da pasta atual; acompanha `cd` salvo renomeado à mão | Caminho continua embaixo |
| 12 | Importante | Shells em "+ Nova sessão" | Detectar instalados (Git Bash, cmd, PS 5/7, distros WSL) + cadastrar outros | Config de shells em Terminal |
| 13 | Importante | Coluna única | Faixa de ícones; painel abre por clique e por hover, com botão de alternância | Comportamento exato do botão em aberto |
| 14 | Importante | Configurações | Tirar Agentes, SSH, Celular (e abas duplicadas) | Fica Aparência, Terminal, Atalhos, Sobre |
| 15 | Importante | Padrão do agente | Salvo por host: agente + comandos extras | Pasta vem das recentes |

**Correções sem pergunta (bugs):** card ativo ilegível (fundo branco, texto claro); nome de sessão remota quebrado (`S:\\Projetos\\\...`).

**Confirmações:** nenhuma
**Premissas:** nenhuma
**Ainda em aberto:**
- Modelo da tela de Agente de IA (usuário quer ver exemplos: cards + recentes / formulário limpo / paleta de busca).

## Rodada 3

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 16 | Importante | Botão de alternância da coluna | Define barra aberta (fixa) ou fechada. Fechada: hover expande temporariamente sobre o conteúdo, aceita clique, recolhe ao tirar o mouse | Substitui o "em aberto" do #13 |

Protótipo da tela de agente: `docs/prototipos/agente-ia.html`.

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 17 | Importante | Modelo da tela de agente | B — formulário limpo | Lista não limita qtd. de agentes; aceita colar pasta e comandos livres |
| 18 | Importante | Autocomplete da pasta | Recentes primeiro + subpastas reais do disco do host ao digitar caminho | Precisa RPC de listar diretório no host |
| 19 | Importante | Autocomplete dos argumentos | Já usados com o agente + opções conhecidas do agente; texto livre continua | Histórico de argumentos por agente no host |
| 20 | Detalhe | Sugestões no celular | Sim, vêm do host | Mesma API serve desktop e mobile |

## Rodada 4 — guias e atalhos (protótipo `docs/prototipos/guias.html`)

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 21 | Importante | Estilo das guias | Estilo 2, mas retangular com quinas arredondadas (padrão das boxes do app) | Sai o semicírculo |
| 22 | Importante | Botões ◧/⬒ fora das guias | ◧ vira a alternância da coluna no menu lateral; ⬒ ganha botão de alternância visível no menu de terminais expandido | Só a página de terminais tem ⬒ |
| 23 | Bloqueante | Regra dos atalhos | Terminal em foco: tecla vai ao terminal; exceções Ctrl+Shift+… e Ctrl+Tab ficam com o app | Tabela aprovada pelo usuário |
| 24 | Importante | Ajustes na tabela | F2 renomeia, Delete fecha, Enter abre (fora do terminal); Ctrl+W do painel dividido vira Ctrl+Shift+W; F1 só fora do terminal | Corrige conflitos com o terminal |
| 26 | Importante | Atalhos de janela | F11 tela cheia (exceção, vale com terminal em foco; Esc sai); F5 recarrega a tela fora do foco, Ctrl+Shift+R com foco (F5 é usado por mc/vim/htop); Ctrl+= / Ctrl+- / Ctrl+0 zoom (hoje vazios em `SHORTCUTS`) | Premissa: revisar |
| 27 | Importante | Arrastar guias | Soltar entre guias, no começo ou no fim da barra reordena (guia continua separada); soltar sobre a área de outro terminal (meio/acima) abre os dois em tela dividida | Ordem das guias independente da lista de terminais |
| 28 | Importante | Inverter lados do dividido | Botão no cabeçalho do dividido troca os painéis; título da guia inverte a ordem junto | Também entra na paleta |
| 29 | Importante | Ordem das guias | Independente da lista de terminais (confirmado) | Fecha premissa do #27 |
| 30 | Importante | F5 | Recarrega a tela dentro e fora do terminal; no dividido só o focado, sem foco os dois; tecla segue também para o programa | Substitui a parte de F5 do #26 |
| 31 | Importante | Fechar guia × encerrar terminal | Encerrar terminal fecha a guia; fechar guia não encerra o terminal e pede confirmação | Entra no ticket 021 |
| 32 | Importante | Modelo dos menus de contexto | A9 (terminal) e B9 (card de sessão), de `docs/prototipos/menus2.html` | Ticket 023 |
| 33 | Importante | Atalho de dividir | `Ctrl+Shift+D` aprovado; paleta sem atalho, vai para seção de personalização em Configurações | Entra no ticket 022 |
| 34 | Importante | Barra rápida do menu do terminal | Buscar, Limpar, Maximizar, Exportar (ordem livre); Copiar/Colar saem do menu (já há botão direito e Ctrl+C/V) | Ticket 023 |
| 35 | Importante | Barra rápida do card de sessão | Renomear, Dividir, Abrir no Explorer, Fixar no topo; Abrir sai (clique já abre) | Ticket 023 |
| 36 | Importante | Dividir pelo card | Sempre coloca a sessão no segundo painel da guia atual; se já houver outro ali, ele vira guia separada | Ticket 023 |
| 37 | Importante | Fixar no topo | Grupo fixo acima de todos os grupos daquele host | Ticket 017 / 023 |
| 38 | Importante | Barra superior da janela | Barra própria integrada no tema Aurora (ícone, nome, minimizar/maximizar/fechar); arrastar e encaixe do Windows continuam | Ticket 024 |
| 39 | Importante | Ícone do app | Escolher entre 5 mockups SVG (`docs/prototipos/icones.html`) | Ticket 024 |
| 40 | Importante | Ícones dos agentes | Padrão com imagem original no app; usuário envia imagem para agente sem padrão; salvos no host (desktop e celular veem) | Ticket 025 |
| 41 | Detalhe | Onde aparece o ícone do agente | Card da lista de sessões e tela de agente; guia continua só texto | Ticket 025 |
| 42 | Importante | Tooltip das guias | Aparece no hover de todas as guias, não só da guia em foco | Ticket 021 |
| 43 | Importante | Scroll sobre a barra de guias | Roda do mouse rola as guias na horizontal | Ticket 021 |
| 44 | Importante | Badges do card | Marcação manual do usuário no lugar de "● ativo": Nenhuma (padrão, sem ícone), Em espera (ampulheta), Travado (cadeado) e outras; ícone também no nome da guia | Ticket 026. Premissa: lista completa a fechar; marcação salva no host |
| 45 | Importante | Ponto à direita do card | Continua: indica saída nova desde a última olhada | Ticket 026 |
| 46 | Importante | Status online/offline | É do host, não do terminal; ponto no cabeçalho do grupo do host | Ticket 026 |
| 47 | Importante | Ícone do app | Variação 2h de `icones.html`: fundo degradê Ametista (#4c1d95 → #8b5cf6), `>` grande com espectro vertical (vermelho → violeta) e contorno branco fino externo, `_` branco | Ticket 024 |
| 48 | Importante | Onde ficam as badges | Salvas no host (confirmado) | Ticket 026 |
| 49 | Importante | Lista de badges | Nenhuma, Em espera, Travado, Precisa de mim, Em andamento, Concluído, Erro, Favorito | Aprovada pelo usuário |
| 25 | Importante | Alternar guias abertas | Ctrl+Tab / Ctrl+Shift+Tab (já existe, funciona com terminal em foco) | Confirmado no #51: só Ctrl+Tab |
| 50 | Importante | Imagem inválida ou grande do agente | Recusar com aviso, não salva | Ticket 025 |
| 51 | Detalhe | Outros atalhos de troca de guia | Nenhum; só Ctrl+Tab / Ctrl+Shift+Tab | Fecha premissa do #25 |
| 52 | Importante | Zoom (Ctrl+= / Ctrl+- / Ctrl+0) | Amplia texto e ícones. Terminal em foco: muda só o tamanho do texto dos terminais, igual em todos (inclusive dividido); sem foco no terminal: muda só o app | Substitui a parte de zoom do #26; ticket 022 |
| 53 | Importante | Bug: seleção não rola ao chegar no topo/base | Arrastar além da borda rola o histórico e a seleção continua | Ticket 027 |
