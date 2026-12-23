# Mapa: app Android

**Prioridade:** baixa. O desktop avança primeiro.
**Desktop conferido até:** ticket 075 (2026-12-23)

## Destino

O app Android oferece as mesmas funções do desktop, quanto o celular permitir.

## Tickets

| Ticket | O que entrega | Bloqueado por |
|---|---|---|
| [A01](A01-retomar-app-no-aparelho.md) | Retomar o app no aparelho | — |
| [A02](A02-terminal-completo.md) | Terminal completo no celular | A01 |
| [A03](A03-reconexao-automatica.md) | Reconectar sozinho | A01 |
| [A04](A04-gerenciar-sessoes.md) | Criar, renomear e encerrar sessões | A01 |
| [A05](A05-varios-pcs.md) | Vários PCs pareados | A01 |
| [A06](A06-conexao-em-redes-dificeis.md) | Conectar em redes difíceis | A01 |
| [A07](A07-lista-organizada-de-sessoes.md) | Lista de sessões organizada como no desktop | A04 |
| [A08](A08-arquivos.md) | Enviar e baixar arquivos | A01 |
| [A09](A09-agentes-paridade.md) | Completar a tela de agentes | A01 |
| [A10](A10-ssh-e-monitor-do-pc.md) | Completar SSH e monitor do PC | A01 |
| [A11](A11-notificacoes.md) | Notificações em segundo plano | A03 |
| [A12](A12-terminal-administrador.md) | Terminal de administrador pelo celular | 071, A04 |
| [A13](A13-agente-pelo-celular.md) | Controle por agente com o celular | 070, A05 |
| [A14](A14-acoes-de-sessao-e-migracao.md) | Recarregar, suspender e migrar pelo celular | 059, 063, 066, A07 |
| [A15](A15-copiar-colar-buscar-links.md) | Copiar, colar, buscar e abrir links | A02 |
| [A16](A16-bloqueio-por-biometria.md) | Bloqueio por biometria | A01 |

Tickets do Android que nasceram na numeração geral e continuam lá:

| Ticket | O que entrega | Bloqueado por |
|---|---|---|
| [028](../028-badges-mobile.md) | Badges das sessões no celular (código pronto, falta conferir no aparelho) | — |
| [072](../072-aprovar-acesso-pelo-app-android.md) | Aprovar o acesso pelo celular | 071 |

Ordem sugerida: A01, A02, A03, A04. Depois, pelo que fizer mais falta.

## O que o celular já tem

Levantado pelo código em 2026-12-23, sem teste no aparelho.

- Pareamento por QR code ou link, com um PC.
- Lista de sessões, troca de sessão e badges.
- Terminal só de texto, com Esc, Tab, Ctrl e setas para cima e para baixo.
- Agentes: criar, retomar, remover, padrão do PC e aviso de espera por confirmação.
- SSH: cadastrar, editar, excluir, testar, conectar e reconectar.
- Histórico: buscar, filtrar, copiar e limpar.
- Ajustes do celular e aparência do PC.

## Fora da paridade

Não fazem sentido no celular: janela e encaixe do Windows (024, 051, 052), atalhos de teclado (022), terminais lado a lado (021), início com o Windows (065) e a pergunta ao sair (075).

## Como manter

- Ticket de desktop criado ou alterado: decidir se afeta o celular. Se afetar, criar ou ajustar o ticket aqui. Se não, e a dúvida puder voltar, registrar em "Fora da paridade".
- Mudança no protocolo que o app antigo recusa: registrar no A01 ou em ticket próprio, antes da release do desktop.
- Atualizar a linha "Desktop conferido até" a cada revisão.
