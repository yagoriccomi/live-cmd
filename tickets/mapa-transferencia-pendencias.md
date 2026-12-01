# Mapa — Pendências da transferência de arquivos

**Label:** wayfinder:map
**Status do Mapeamento:** Aberto em 2026-12-01.

## Destino

A transferência de arquivos (tickets 029–035, PR #7, merge 73847af) funciona contra hosts remotos reais. Ela também se recupera bem de falhas: quando o SHA falha, a retomada aproveita os blocos bons, e uma pasta grande não trava o canal.

## Notas

- Fonte: a seção 7 de `docs/planos/ENTREGA-transferencia-arquivos.md`.
- Spec: `docs/planos/SPEC-transferencia-arquivos.md`. Premissas P1–P7 no relatório de entrega.
- O mobile fica fora, por decisão do dono.
- Este mapa planeja. A execução vem depois, ticket por ticket.

## Decisões até aqui

- [T1 — Teste contra servidor remoto real](#t1): o dono já tem os servidores e usa o app contra eles no dia a dia. Os problemas encontrados viram tickets próprios.
- [T2 — Retomada após falha do SHA final](#t2): Não será feito. O SHA de cada bloco já barra dado ruim na chegada; o SHA final só falha se o arquivo mudou durante o envio ou o disco corrompeu, e aí recomeçar do zero é o certo. Muda só a mensagem: "o arquivo mudou durante o envio; enviando de novo".
- [T3 — Extração do ZIP fora do laço do canal](#t3): a extração roda numa thread separada e o canal continua respondendo. A fila mostra "extraindo…" até o aviso de pronto. Se cancelar ou falhar, a pasta parcial é apagada e o ZIP fica no host, como hoje.
- [T4 — Testes automáticos que faltam](#t4): só o teste do host sem a cap `zstd`. O host falso e a queda de conexão ficam para o uso real (T1), sem interface nova só para teste.

## Ainda não especificado

Nada. Execução: T2 (mensagem), T3 e T4.

## Fora de escopo

- O app do celular.

---

## T1

**Tipo:** verificação
**Status:** Pronto para humano

Precisa de um host live-cmd remoto e de um servidor SSH (com SFTP e sem SFTP).

### Critérios de aceite

- Enviar para um host live-cmd remoto e para um servidor SSH funciona, tanto arquivo quanto pasta.
- Quando a aba não tem `cwd`, o app pede para escolher a pasta.
- Num servidor sem SFTP, aparece o aviso `NO_SFTP` e nada é enviado.
- Cancelar no meio da transferência para o envio e deixa a fila consistente.
- Ctrl+clique remoto baixa e abre o arquivo; executáveis continuam bloqueados.
- O histórico abre e sobrevive a um reinício do app.
- Arrastar de verdade com o mouse funciona (o E2E só simula o evento).
- O explorador lista as unidades do host.
- `-C` contra um servidor real comprime só nas faixas previstas.
- A tela de Configurações das faixas aparece certa com o app rodando.

Cada falha vira um ticket próprio.

## T2

**Tipo:** decisão
**Status:** Aberto

Hoje, quando o SHA final falha, `live_up` recomeça do zero.

### Pergunta

Como reaproveitar os blocos bons? Opções:
- O host devolve o SHA de cada bloco e o cliente reenvia só os divergentes.
- O cliente compara bloco a bloco com o arquivo parcial do host.

Decidir também o custo extra no protocolo C4 e a compatibilidade com hosts antigos (cap nova ou não).

## T3

**Tipo:** decisão
**Status:** Aberto

A extração do ZIP no host roda dentro do laço do canal (nota `ponytail:` no código). Por isso, uma pasta grande trava o canal até a extração terminar.

### Pergunta

Mover a extração para uma thread ou task separada, com progresso enviado pelo canal? Ou extrair em streaming enquanto os blocos chegam? Definir também o que acontece se a extração for cancelada no meio.

## T4

**Tipo:** implementação
**Status:** Aberto

Testes que faltam:
- Host sem a cap `zstd` recebendo dados crus.
- `live_up` contra um host falso; hoje ele exige um `Client` concreto, então decidir se vale extrair um trait só para o teste.
- Conexão caindo no meio da transferência; não existe relay que corte o tráfego.
