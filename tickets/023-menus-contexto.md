# Ticket 023 — Menus de contexto do terminal e do card de sessão

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Fechado (Resolvido) · **Bloqueado por:** [017](017-lista-sessoes-grupos.md), [021](021-guias.md)

## Contexto

O menu do terminal tem 18 itens soltos, alguns repetidos em Configurações. O do card só tem Renomear e Encerrar (#32–#37). Modelos escolhidos: A9 e B9 de `docs/prototipos/menus2.html`.

## Escopo

- Os dois menus: barra rápida de ícones no topo, seções com rótulo e ícone à esquerda; atalho em cinza claro à direita (na barra, no tooltip).
- Terminal: barra com Buscar, Limpar, Maximizar e Exportar. Seções Painel (Dividir `Ctrl+Shift+D`, Inverter lados) e Guia (Renomear `F2`, Fechar guia `Ctrl+Shift+W`). Saem Copiar/Colar, Tema, fontes, Paleta, Nova sessão, Reabrir e Atalhos.
- Card: barra com Renomear, Dividir, Abrir no Explorer e Fixar no topo. Seção Projeto (Copiar caminho, Copiar branch, Iniciar agente aqui), Organizar (Mover para grupo) e Perigo (Encerrar sessão `Del`). Abrir sai do menu (clique já abre).
- Dividir pelo card: a sessão vai sempre para o segundo painel da guia atual; se já houver outra ali, ela vira guia separada.
- Fixar no topo: grupo fixo acima de todos os grupos daquele host.

## Critérios de aceite

- Todo item do menu funciona e o atalho exibido é o real.
- Encerrar sessão fica separado e pede confirmação.

## Evidência no app dev (2026-12-09)

No WebView2, `F2` renomeou a guia ou o card em foco. Com foco no terminal, a tecla seguiu para a sessão sem abrir o editor. O rótulo contextual apareceu inteiro. Cancelar o encerramento preservou a sessão; confirmar removeu o card descartável.

A conferência cobriu divisão com o segundo painel ocupado, grupos, fixação e exportação do buffer e da seleção para arquivos temporários. Após `cd` real, o app enviou ao Explorer exatamente o caminho da sessão. A verificação interceptou a chamada antes de abrir a janela nativa e não acessou a área de transferência pessoal. Correção integrada em `1d28e6e`.
