# SPEC — Transferência de arquivos no desktop (live-cmd e SSH)

Decisões do dono: `answers/2026_11_27 transferencia-arquivos 001.md`. Dúvidas abertas: `docs/planos/DUVIDAS-transferencia-arquivos.md`.

## Problema

Hoje o desktop só envia arquivo soltando sobre o terminal, um por vez. O arquivo inteiro é lido para a memória. Não há barra de progresso, retomada, envio de pasta, explorador nem download. Hosts live-cmd e SSH seguem caminhos diferentes. O dono quer um explorador local/remoto, uma árvore lateral e Ctrl+clique para abrir arquivos remotos. Live-cmd e SSH devem se comportar igual.

## O que já existe (pesquisa, 2026-11-27)

- **Host live-cmd** (`desktop/src/files.rs`, SPEC C4): já implementa o `file-channel` completo. Tem listagem de pastas (`fs_list` paginado, disco todo), upload e download em chunks de 64 KiB com SHA-256 por chunk, `missing`/`resume`, staging durável, lote de pastas (§8A, manifesto com `rel_path`), conflito e `free_name`, além de limites (`max_file` 64 GiB). A C4 §11 deixa a compressão fora do escopo.
- **Cliente desktop** (`desktop/src/client.rs::upload`): usa só `file_upload_init` com o arquivo inteiro lido na memória. Não faz download, lista, lote, retomada nem progresso.
- **SSH** (`desktop/app/src/ssh.rs`): roda `ssh.exe` como processo. O `put` manda o conteúdo pelo stdin de um `exec` (sh, com fallback para PowerShell), também com o arquivo inteiro na memória. Não há SFTP.
- **Pasta atual**: o host lê o OSC 7 e manda o evento `term-cwd`, que a UI guarda em `dropCwds`. No SSH, o OSC 7 só chega se o shell remoto o emitir.
- **Soltar sobre o terminal** (`ui/terminal.js`, `onDragDropEvent`): já envia para `<pasta>/archives`. Sem pasta conhecida, vai para `Downloads/archives`.
- **Links** (`ui/links.js`): Ctrl+clique reconhece URL e caminho `C:\`. Num caminho, só faz `revealItemInDir` local, que está errado para sessão remota.
- **Menu da sessão**: `cardMenu` já existe, com "Copiar caminho", "Abrir no Explorer" e outros. Os atalhos estão na tabela `KEYS`.

## Histórias

1. Como usuário, quero abrir "Arquivos…" no menu da sessão ou na barra da janela, para ver lado a lado as pastas deste PC e as da outra máquina.
2. Como usuário, quero enviar e baixar arquivos e pastas no explorador, com progresso e opção de cancelar, para mover o que preciso sem sair do app.
3. Como usuário, quero soltar arquivos ou pastas sobre o terminal, para que cheguem em `archives` dentro da pasta atual do terminal.
4. Como usuário, quero que um nome repetido vire `nome (1).ext` e que o app me diga o nome final, para não perder nada.
5. Como usuário, quero que uma transferência interrompida continue de onde parou, para não recomeçar arquivos grandes.
6. Como usuário, quero abrir a árvore de arquivos com Ctrl+Shift+E, para ver a pasta atual do terminal e mencionar arquivos no chat com `@caminho`.
7. Como usuário, quero que cada terminal lembre se a árvore estava aberta, para manter meu layout.
8. Como usuário, quero dar Ctrl+clique num caminho absoluto do terminal remoto, para baixar o arquivo e abri-lo no programa padrão.
9. Como usuário, quero um histórico de transferências por máquina, para reabrir ou mencionar o que já veio.
10. Como usuário, quero que SSH e live-cmd se comportem igual, para não pensar em qual tipo de conexão estou.

## Decisões de implementação

### Transporte comum

Uma interface única no app desktop atende às duas origens: listar, enviar, baixar, criar pasta e consultar progresso.

- **live-cmd**: usa o `file-channel` da C4 que já existe. O cliente Rust ganha lista, download, lote, retomada e progresso por eventos. O arquivo passa a ser lido e escrito em streaming, nunca inteiro na memória.
- **SSH**: usa SFTP pelo próprio `ssh.exe`, com `-s sftp`, na mesma autenticação e com `BatchMode`. A biblioteca Rust de SFTP só fala o protocolo, sem rede própria: um crate SFTP sobre stdin/stdout do processo, a escolher no ticket. Retomada por offset (`stat` do arquivo parcial no destino). SHA no fim, com `sha256sum` ou `Get-FileHash` pelo `exec`. É descartado o agente remoto instalado no servidor, porque exige instalação e quebra a regra de compatibilidade máxima. É descartado o `scp`, que não lista pastas nem retoma.

### Faixas de tamanho (limites nas Configurações)

| Faixa | Padrão | Como vai |
|---|---|---|
| Pequeno | ≤ 10 MB | direto, com SHA do arquivo |
| Médio | ≤ 1 GB | blocos com SHA por bloco, retomada |
| Grande | > 1 GB | blocos maiores, limite de banda |

Nos dois transportes, a retomada só reaproveita blocos cujo SHA-256 no destino coincide com o da origem. O tamanho do arquivo parcial não prova integridade. No live-cmd, um bloco lógico pode reunir vários frames de 64 KiB; assim, os blocos grandes não exigem mudar o frame. No SSH, verificar por faixa de bytes; sem suporte a hash remoto por faixa, reler o bloco via SFTP para calcular seu SHA. Conferir também o SHA do arquivo completo antes de anunciar sucesso.

### Compressão seletiva

zstd só para extensões compressíveis (texto, código, exe, dll, json, csv e afins). Mídia e arquivos já compactados vão crus (jpg, png, mp4, mp3, zip, 7z, gz, docx/xlsx). No live-cmd, isso exige estender a C4 com um campo opcional `encoding: "zstd"` no `file_upload_init` e no `file_download_init`. O SHA passa a valer para o conteúdo original. Uma versão de protocolo antiga recusa o campo, e então o envio vai sem compressão. No SSH, a compressão é a do próprio OpenSSH (`-C`) só nas faixas média e grande, para tipos compressíveis, numa conexão de transferência separada do terminal, porque o SFTP não comprime por arquivo. Se o SFTP faltar, nada é enviado: o app mostra como habilitar o explorador naquela máquina.

### Pastas

Nos dois transportes, empacotar a pasta inteira em ZIP na origem e conferir o SHA-256 do pacote recebido antes da extração. Extrair em pasta temporária no destino, rejeitando entradas que escapem dela. Publicar a pasta final só após extração completa, sem sobrescrever arquivos existentes. O lote por manifesto da C4 não substitui o ZIP decidido pelo dono.

### Pasta atual e `archives`

O destino é `archives` dentro da pasta atual informada pelo terminal (OSC 7). Rodar `pwd` em outro shell não revela a pasta da sessão aberta. Quando a sessão não informar a pasta atual, a pessoa escolhe a pasta do projeto na máquina remota. O envio vai para `archives` dentro dela. Cancelar não envia nada.

### Árvore lateral

Painel à esquerda do terminal, aberto com Ctrl+Shift+E. O estado aberto/fechado é guardado por aba, no mesmo layout persistido onde já ficam badges e grupos. A árvore começa na pasta atual do terminal e lista sob demanda (`fs_list` ou SFTP `readdir`). O clique em arquivo escreve `@caminho` no terminal, entre aspas se tiver espaço. O caminho é relativo à pasta atual quando estiver dentro dela, senão absoluto.

### Explorador "Arquivos…"

Janela própria, que pode ir para outro monitor. Em sessões remotas, as colunas mostram este PC e a outra máquina. Em terminais locais, tanto a árvore quanto o explorador ficam disponíveis; as duas colunas permitem copiar entre pastas deste PC. Arrastar entre colunas transfere. A coluna remota abre na raiz do projeto (raiz git da sessão, quando conhecida, senão a pasta atual) e lembra a última pasta por host. Abaixo das colunas ficam a fila de transferências (progresso, cancelar) e a aba Histórico.

### Ctrl+clique remoto

Em sessão remota, o caminho absoluto (`C:\…` ou `/…`) é baixado para `%TEMP%\live-cmd\<host>\` e aberto com `openPath`. Em HTML, baixar somente o arquivo clicado, sem buscar estilos ou imagens vizinhas. As cópias daquele terminal são apagadas quando ele é encerrado; o original remoto não muda. Em sessão local, nada muda. O regex passa a aceitar caminhos POSIX absolutos.

### Histórico

Lista persistente por host no `data_dir` do app: data, direção, origem, nome final e tamanho. Clicar abre o arquivo (local, se existir) ou menciona.

## Decisões de teste

- Rust: testes unitários do roteador de faixas, da escolha de compressão por extensão, do `free_name`, do round-trip zstd + SHA e da retomada (corte no meio e continuação). SFTP contra o servidor de teste OpenSSH do Windows (`localhost`), se disponível. Senão, um mock de stdin/stdout.
- E2E (padrão em `desktop/app/e2e`): explorador abre pelo menu e pela barra; soltar arquivo e pasta cria `archives` e renomeia em conflito; Ctrl+Shift+E abre e fecha e lembra por aba; clique na árvore escreve `@caminho`; Ctrl+clique remoto abre o arquivo baixado; histórico aparece depois de reiniciar o app.
- Matriz: cada cenário roda em sessão live-cmd e em sessão SSH.
