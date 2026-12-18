# Roteiro de conferência manual — v0.2.10

Marque cada caixa ao confirmar o resultado. Se algo sair diferente, anote o passo e o que apareceu.

## O que ter à mão

- PC principal com a 0.2.10 instalada (o "PC").
- Segundo PC com a 0.2.10, já pareado com o primeiro (o "PC 2").
- Celular Android com o app novo instalado e pareado.
- Um servidor SSH real (Linux), com e sem SFTP habilitado.
- Um monitor secundário e, se possível, escala do Windows diferente de 100% (ex.: 125%).
- Um arquivo de cerca de 2 GB, um arquivo de texto grande (log) e um vídeo.
- Opcional: pendrive pequeno ou disco virtual quase cheio (exige administrador).
- Opcional: rede diferente para o PC 2 (ex.: roteador do celular), para testar atrás de NAT.

## 1. Só no PC

- [ ] 1.1 Olhe a barra do topo da janela. Esperado: sem faixa cinza do Windows; os botões minimizar, maximizar e fechar respondem ao passar o mouse e funcionam. (024)
- [ ] 1.2 Veja o ícone na barra do app, na barra de tarefas e no instalador. Esperado: ícone novo nos três. (024)
- [ ] 1.3 Percorra as telas principais e Configurações. Esperado: cada tela tem só um botão de destaque; espaçamentos regulares; texto legível em todos os temas. (015)
- [ ] 1.4 Em Configurações, edite um agente e um perfil. Feche o app e abra de novo. Esperado: as alterações continuam lá. (015)
- [ ] 1.5 Passe o mouse sobre o grupo SSH na coluna da esquerda sem clicar. Esperado: a lista de terminais não abre sozinha. (016)
- [ ] 1.6 Abra a lista com clique e leve o mouse devagar até um terminal. Esperado: dá para escolher o terminal sem a lista fechar ou reabrir. (016)
- [ ] 1.7 Olhe a barra de guias. Esperado: o botão ◧ não aparece. (016)
- [ ] 1.8 Abra Configurações. Esperado: nenhuma aba repete o que já está no menu lateral. (018)
- [ ] 1.9 Cadastre um shell novo em Configurações e abra "+ Nova sessão" sem reiniciar. Esperado: o shell novo está na lista. (018)
- [ ] 1.10 Na tela do agente, escolha uma pasta e comandos extras e clique em Iniciar. Esperado: o agente abre naquela pasta com os comandos extras. (019)
- [ ] 1.11 No campo de pasta, digite `S:\Pro`. Esperado: aparecem as subpastas reais. (020)
- [ ] 1.12 Use um argumento uma vez e abra a tela de novo. Esperado: o argumento aparece como sugestão. (020)
- [ ] 1.13 Digite uma pasta que não existe e uma sem permissão. Esperado: o campo continua funcionando, sem travar. (020)
- [ ] 1.14 Teste os atalhos de Configurações > Atalhos, um a um. Esperado: cada um faz o que a tabela diz; no terminal, as teclas normais continuam indo para o terminal. (022)
- [ ] 1.15 Com o terminal em foco, use o zoom (Ctrl + / Ctrl -). Esperado: todos os terminais mudam juntos; o resto do app não muda. (022)
- [ ] 1.16 Clique fora do terminal e use o zoom. Esperado: o app muda; os terminais não. (022)
- [ ] 1.17 Abra um agente conhecido (ex.: Claude). Esperado: o card mostra o ícone dele sem configurar nada. (025)
- [ ] 1.18 Tente enviar como ícone um arquivo que não é imagem e uma imagem muito grande. Esperado: aviso de recusa; o card continua como estava. (025, 068)
- [ ] 1.19 Num terminal, gere bastante saída (mais de 3 telas). Selecione com o mouse de cima para baixo, arrastando para fora do painel, e copie. Esperado: o texto colado vem completo. (027)
- [ ] 1.20 Repita de baixo para cima. Esperado: texto completo. (027)
- [ ] 1.21 Durante a seleção, pare o mouse fora do painel e depois solte. Esperado: a rolagem para ao soltar. (027)
- [ ] 1.22 Repita 1.19 com a tela dividida em dois painéis. Esperado: mesmo resultado em cada painel. (027, 064)
- [ ] 1.23 Deixe uma URL ou caminho longo ocupar várias linhas na tela. Selecione e copie. Esperado: colado numa linha só, sem espaços a mais. (064)
- [ ] 1.24 Copie um trecho com linhas vazias e recuo. Esperado: linhas vazias e recuo preservados. (064)
- [ ] 1.25 Copie só parte de uma linha, pelo teclado e pelo menu do botão direito. Esperado: vem só o que foi selecionado, igual nos dois modos. (064)
- [ ] 1.26 Num agente (chat), mande uma tarefa e observe o marcador do card. Esperado: mostra "trabalhando", depois "aguardando você" ou "concluído", com texto ou ícone além da cor. (067)
- [ ] 1.27 Peça ao agente uma tarefa em segundo plano. Esperado: o card mostra "aguardando tarefa", não "concluído". Ao terminar, atualiza mesmo com o card fechado. (067)
- [ ] 1.28 Ponha uma badge manual num card. Esperado: a badge aparece junto do marcador, sem se confundir. (067)
- [ ] 1.29 Abra a árvore lateral pelo atalho. Esperado: o atalho está listado na Ajuda (F1). (033)
- [ ] 1.30 Na árvore, clique num arquivo fora da pasta atual do terminal. Esperado: o terminal recebe `@` e o caminho completo, sem apertar Enter. (033)
- [ ] 1.31 Arraste com o mouse um arquivo e uma pasta do Explorador do Windows para cima de um terminal local. Esperado: vão para `archives` na pasta do terminal; os caminhos são colados no terminal. (030)
- [ ] 1.32 Solte de novo o mesmo arquivo. Esperado: chega como `nome (1)` e o aviso mostra esse nome. (030, 035)
- [ ] 1.33 Abra o histórico de transferências. Feche o app e abra de novo. Esperado: o histórico continua lá, com o nome final do passo anterior. (035)
- [ ] 1.34 Em Configurações, mude os limites das faixas de transferência. Esperado: a tela abre, salva e mostra os novos valores. (032)
- [ ] 1.35 Abra Arquivos... pela barra e pelo menu da sessão, num terminal local. Esperado: janela própria, que pode ir para outro monitor; as duas colunas mostram pastas deste PC e copiam entre si. (031)
- [ ] 1.36 Reduza a janela de Arquivos ao menor tamanho. Esperado: as duas colunas e os botões ficam acessíveis sem rolar para o lado. (031)
- [ ] 1.37 Feche e reabra Arquivos. Esperado: volta à última pasta usada. (031)
- [ ] 1.38 Opcional, com administrador: copie um arquivo grande para um pendrive ou disco quase cheio. Esperado: erro de falta de espaço; o arquivo não aparece como concluído. (029)

## 2. Janela no Windows (mouse real)

- [ ] 2.1 Ponha a janela no meio da tela. Puxe a borda de baixo para reduzir e depois ampliar. Solte. Esperado: a borda de cima não se mexe; a janela não pula para o topo. (051)
- [ ] 2.2 Repita pela borda da direita. Esperado: mesmo resultado. (051)
- [ ] 2.3 Com a janela em foco, aperte Windows + seta esquerda e depois Windows + seta direita. Esperado: ocupa a metade certa da tela, sem cobrir a barra de tarefas. (052)
- [ ] 2.4 Depois do encaixe, clique em outro programa e volte. Esperado: a janela continua encaixada, no mesmo lugar e tamanho. (052)
- [ ] 2.5 Repita 2.1 a 2.4 no monitor secundário e com escala de 125%. Esperado: mesmo resultado. (051, 052)

## 3. PC + servidor SSH

- [ ] 3.1 Envie e baixe o arquivo de 2 GB numa aba SSH. Esperado: termina, o app não fica pesado e não aparece aviso de conferência. (029)
- [ ] 3.2 Durante a transferência, derrube a rede e reconecte. Esperado: continua de onde parou. (029)
- [ ] 3.3 Inicie outra e clique em Cancelar. Esperado: o arquivo parcial some do destino. (029)
- [ ] 3.4 Arraste um arquivo e uma pasta com subpastas para a aba SSH. Esperado: chega tudo em `archives`, com o progresso na fila. (030)
- [ ] 3.5 Arraste para uma aba SSH sem pasta atual conhecida. Esperado: o app pede para escolher a pasta; cancelar não envia nada. (030)
- [ ] 3.6 Arraste para um servidor sem SFTP. Esperado: nada é enviado; aparece como habilitar. (030, 031)
- [ ] 3.7 Envie o arquivo de texto grande e o vídeo. Esperado: os dois chegam iguais; a velocidade não pede ação sua. (032)
- [ ] 3.8 Interrompa um arquivo médio, altere um trecho dele sem mudar o tamanho e retome. Esperado: chega idêntico ao novo original. (032)
- [ ] 3.9 Abra a árvore lateral numa aba SSH e clique num arquivo. Esperado: o `@caminho` vai para o terminal. (033)
- [ ] 3.10 No SSH, gere um HTML (ex.: `echo '<h1>oi</h1>' > /tmp/t.html; ls /tmp/t.html`) e dê Ctrl+clique no caminho. Esperado: abre no navegador deste PC. (034)
- [ ] 3.11 Ctrl+clique num caminho que não existe. Esperado: aviso de arquivo não encontrado. (034)
- [ ] 3.12 Abra Arquivos... na aba SSH e mova arquivos e pastas entre as colunas. Esperado: funciona nos dois sentidos. (031)

## 4. Dois PCs

- [ ] 4.1 Do PC 2, envie e baixe o arquivo de 2 GB numa sessão do PC. Esperado: termina sem travar o app. (029)
- [ ] 4.2 Derrube a rede no meio e reconecte; depois cancele outra. Esperado: retoma do ponto; cancelar apaga o parcial. (029)
- [ ] 4.3 No PC 2, arraste arquivo e pasta para um terminal do PC. Esperado: chega em `archives` com as subpastas. (030)
- [ ] 4.4 Repita a retomada com trecho alterado (3.8) entre os PCs. Esperado: chega idêntico. (032)
- [ ] 4.5 No PC 2, abra a árvore lateral numa sessão do PC e clique num arquivo. Esperado: `@caminho` no terminal. (033)
- [ ] 4.6 No PC, gere um HTML num terminal; no PC 2, dê Ctrl+clique no caminho. Esperado: abre no navegador do PC 2. (034)
- [ ] 4.7 Feche esse terminal no PC 2. Esperado: a cópia temporária some; o original no PC continua. (034)
- [ ] 4.8 No PC 2, abra Arquivos... numa sessão do PC e copie uma pasta com subpastas. Esperado: só aparece como concluído depois de chegar inteira. (031)
- [ ] 4.9 Veja o histórico de transferências no PC 2. Esperado: separado por máquina. (035)
- [ ] 4.10 No PC, troque a imagem de um agente. Esperado: no PC 2 o mesmo agente mostra a nova imagem sem reenviar. (068)
- [ ] 4.11 Desconecte o PC 2, troque a imagem no PC, reconecte. Esperado: a nova imagem chega no PC 2. (068)
- [ ] 4.12 Crie dois agentes diferentes com o mesmo nome e ponha imagem só num. Esperado: o outro não recebe a imagem. (068)
- [ ] 4.13 No PC 2, esqueça o PC e pareie de novo. Esperado: os ícones voltam certos. (068)
- [ ] 4.14 Com o PC 2 desconectado, use "Conectar sem servidor..." e troque os códigos com o PC. Esperado: conecta. (042)
- [ ] 4.15 Cole um código errado. Esperado: mensagem de erro clara. (042)
- [ ] 4.16 Opcional: repita 4.14 com o PC 2 em outra rede. Esperado: conecta. (042)

## 5. PC + celular

- [ ] 5.1 No celular, abra uma sessão do PC. Esperado: abre normalmente com o app novo. (064)
- [ ] 5.2 Ponha uma badge num card no PC. Esperado: aparece no mesmo card no celular. (028)
- [ ] 5.3 Veja um card sem badge no celular. Esperado: igual a antes. (028)
- [ ] 5.4 Envie uma imagem de agente no PC. Esperado: aparece no celular. (025)
- [ ] 5.5 Salve um padrão de agente no celular e abra a tela do agente no PC. Esperado: o padrão aparece. (019)

## 6. Migração

A 0.2.10 não tem tela de migração (é o ticket 059, ainda por fazer). Estes passos só valem depois do 059; até lá, marque "não disponível".

- [ ] 6.1 Migre uma pasta de projeto do PC para o PC 2. Esperado: arquivos iguais; o Git mostra o mesmo estado. (057)
- [ ] 6.2 Tente migrar para um PC com versão antiga. Esperado: aviso "host sem suporte a migração". (057)
- [ ] 6.3 Migre um projeto com chat do agente para um caminho diferente. Esperado: o relatório mostra o comando `openclaude --resume`; rodá-lo no PC 2 reabre a conversa. (058)

## Sem passo manual

- 017: fechado; ordem dos cards e nome por `cd` provados no app real.
- 021: fechado; ordem das guias e inversão de lados provadas no app real.
- 023: fechado.
- 026: fechado.

## Cobertura

| Ticket | Passos |
|---|---|
| 015 | 1.3, 1.4 |
| 016 | 1.5, 1.6, 1.7 |
| 017 | sem passo |
| 018 | 1.8, 1.9 |
| 019 | 1.10, 5.5 |
| 020 | 1.11, 1.12, 1.13 |
| 021 | sem passo |
| 022 | 1.14, 1.15, 1.16 |
| 023 | sem passo |
| 024 | 1.1, 1.2 |
| 025 | 1.17, 1.18, 5.4 |
| 026 | sem passo |
| 027 | 1.19, 1.20, 1.21, 1.22 |
| 028 | 5.2, 5.3 |
| 029 | 1.38, 3.1, 3.2, 3.3, 4.1, 4.2 |
| 030 | 1.31, 1.32, 3.4, 3.5, 3.6, 4.3 |
| 031 | 1.35, 1.36, 1.37, 3.6, 3.12, 4.8 |
| 032 | 1.34, 3.7, 3.8, 4.4 |
| 033 | 1.29, 1.30, 3.9, 4.5 |
| 034 | 3.10, 3.11, 4.6, 4.7 |
| 035 | 1.32, 1.33, 4.9 |
| 042 | 4.14, 4.15, 4.16 |
| 051 | 2.1, 2.2, 2.5 |
| 052 | 2.3, 2.4, 2.5 |
| 057 | 6.1, 6.2 |
| 058 | 6.3 |
| 064 | 1.22, 1.23, 1.24, 1.25, 5.1 |
| 067 | 1.26, 1.27, 1.28 |
| 068 | 1.18, 4.10, 4.11, 4.12, 4.13 |
