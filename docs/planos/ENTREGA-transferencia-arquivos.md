# ENTREGA — transferencia-arquivos

| Campo | Valor |
|---|---|
| **Tarefa** | `transferencia-arquivos` (tickets 029–035) |
| **Plano** | [`PLANO-transferencia-arquivos.md`](PLANO-transferencia-arquivos.md) |
| **Modo** | Loop |
| **Data** | 2026-11-28 |
| **Branch / Commits** | `feat/transferencia-arquivos` (a partir de `46ab573`), 29 commits até `a91558d` |
| **Status** | Entregue com pendências: o caminho remoto não foi testado contra um host real |

## 1. O que foi feito

O desktop ganhou uma interface única de transferência, a mesma para o terminal local, o live-cmd e o SSH. Ela permite listar, enviar, baixar, criar pasta, acompanhar o progresso, cancelar e retomar.

Essa interface é usada por cinco recursos:
- a árvore lateral (Ctrl+Shift+E, insere `@caminho`);
- o soltar no terminal (vai para `archives` da pasta atual);
- a janela do explorador em duas colunas, com fila;
- o Ctrl+clique em caminho remoto (baixa para uma pasta temporária da aba e abre);
- o histórico por máquina.

O SSH usa SFTP pelo `ssh.exe -s sftp`. Se o servidor não tiver SFTP, o app mostra como ativar e não envia nada.

## 2. Arquivos alterados

| Arquivo | Mudança |
|---|---|
| `desktop/src/files.rs`, `client.rs`, `extras.rs`, `Cargo.toml` | Host e cliente C4 com streaming, retomada por SHA de bloco e zstd opcional por chunk. Novo `fs_mkdir` e extração segura de pasta em ZIP (recusa zip-slip, não sobrescreve). Tudo isso é anunciado nas caps `zstd`, `fs_mkdir` e `unzip`. |
| `desktop/app/src/xfer.rs` | Novo. Comandos `xfer_*`, fila, evento `xfer`, faixas de tamanho, `-C` seletivo e limite de banda. |
| `desktop/app/src/sftp.rs` | Novo. Cliente SFTP v3 mínimo sobre os pipes do `ssh.exe`. |
| `desktop/app/src/xopen.rs` | Novo. Ctrl+clique remoto. Só abre tipos de uma lista de permitidos; o resto só mostra a pasta. Apaga a pasta temporária quando o terminal fecha. |
| `desktop/app/src/xhist.rs` | Novo. Histórico em `xfer-history.jsonl`, separado por `host_key`. |
| `desktop/app/src/ssh.rs` | Os caminhos remotos e a pasta do print vão pelo stdin, nunca no texto do comando (sh, cmd.exe e PowerShell). `pq` também dobra as aspas tipográficas. |
| `desktop/app/src/term.rs`, `main.rs`/`lib.rs` | O soltar no terminal passa pela fila. Comandos novos registrados. |
| `desktop/app/ui/tree.js` (+ teste), `files.html`, `files.js`, `links.js` (+ teste), `terminal.js`, `app.js`, `style.css` | Árvore lateral, explorador, links POSIX absolutos, Ctrl+clique remoto e `xfer-mention`. |
| `desktop/app/e2e/specs/085`, `086`, `087` | E2E da árvore, do soltar em archives e do explorador. |

## 3. Como validar

1. Abra uma aba local e pressione Ctrl+Shift+E. A árvore da pasta atual aparece. Clicar num arquivo insere `@caminho` sem Enter.
2. Arraste um arquivo para o terminal. Ele vai para `<pasta>/archives`; se o nome já existir, o novo recebe ` (1)`.
3. Menu da aba > Arquivos… abre o explorador. Copie de uma coluna para a outra e confira a fila e o histórico.
4. Numa aba SSH, faça Ctrl+clique num caminho `/…`. Um `.pdf` ou `.png` abre; um `.sh` ou `.exe` só mostra a pasta.

**Comandos:**

```bash
cd desktop && cargo test && cargo build --bin live-cmd-termd
cd desktop/app && cargo test && cargo build
node --test desktop/app/ui/
cd desktop/app/e2e && ONLY=085 npm test && ONLY=086 npm test && ONLY=087 npm test
```

## 4. Verificações executadas

- [x] Build: `cargo build` do app e do `live-cmd-termd` passaram.
- [x] Testes: `desktop` 186 ok (11 ignorados), `desktop/app` 39 ok, `node --test` 2 ok, E2E 085, 086 e 087 ok, sobre o commit `a91558d`.
- [x] Segurança: dois ciclos de verificação adversarial. O primeiro achou injeção por caminho remoto, lista de bloqueio contornável e C1 na árvore (corrigido em `746cd64`). O segundo achou a pasta do print vinda do OSC 7 (corrigido em `a91558d`). Os scripts sh e PowerShell foram rodados localmente com pasta hostil: os bytes chegaram íntegros e nenhum comando foi injetado.
- [ ] Comportamento remoto conferido: não foi feito, por falta de servidor SSH e de host live-cmd remoto nesta sessão.
- [ ] Critérios de aceite: os locais foram cobertos. Os remotos estão na seção 7.

## 5. Premissas assumidas (revisar)

| # | Premissa | Por quê | Como mudar se estiver errada |
|---|---|---|---|
| P1 | O SSH usa um cliente SFTP v3 próprio (`sftp.rs`) sobre `ssh.exe -s sftp`, no lugar de `russh-sftp`. | Evita tokio e uma dependência grande; reaproveita a chave e o `BatchMode`. | Trocar `sftp.rs` por `russh-sftp`. |
| P2 | O print (Ctrl+V de imagem) continua por `ssh::put` (exec + PowerShell). Arquivo arrastado vai por SFTP. | O print já tinha sido entregue na v0.2.5. | Migrar o print para SFTP. |
| P3 | O terminal local usa `std::fs` direto, sem passar pelo host. | É o mesmo PC. | — |
| P4 | O progresso é emitido pelo evento `xfer` com os estados `queued`, `running`, `done`, `error` e `canceled`. | Segue o padrão dos eventos existentes. | Ajustar a UI. |
| P5 | O cliente só usa zstd, `fs_mkdir` e ZIP se o host anunciar a cap correspondente. | Um host antigo recusaria os campos novos. | — |
| P6 | O histórico fica em `<data_dir>/xfer-history.jsonl`. | Segue o padrão do `history.jsonl`. | — |
| P7 | O Ctrl+clique remoto usa uma lista de tipos permitidos (documento, mídia, texto, código, compactado). | Uma lista de bloqueio deixaria passar tipos perigosos esquecidos (`.msc`, `.chm`, `.xll`). | Editar `OPENABLE` em `xopen.rs`. |

## 6. Decisão visual

- **Mockup:** sim, em `docs/prototipos/transferencia-arquivos.html`.
- **Tokens:** os de `ui/style.css` e `aurora.css`, sem cor nova.

## 7. Pendências e fora de escopo

Não verificado (falta servidor remoto nesta sessão):
- enviar para live-cmd e SSH remotos;
- escolher a pasta quando a aba não tem `cwd`;
- aviso `NO_SFTP` contra um servidor real;
- cancelar no meio da transferência;
- Ctrl+clique remoto;
- histórico: abrir e sobreviver a um reinício;
- arraste real com o mouse (o E2E simula o evento);
- lista de unidades no explorador;
- `-C` contra um servidor real;
- tela de Configurações das faixas vista rodando.

Testes que faltam:
- host sem a cap `zstd` recebendo dados crus;
- `live_up` contra um host falso (hoje exige um `Client` concreto);
- conexão caindo no meio da transferência (não há relay que corte o tráfego).

Limitações conhecidas:
- Quando o SHA final falha, `live_up` recomeça do zero em vez de reaproveitar os blocos bons.
- A extração do ZIP no host roda dentro do laço do canal (nota `ponytail:` no código). Uma pasta grande trava o canal até terminar.
- Ficou fora do escopo: o app do celular, por decisão do dono.

## 8. Próximo passo natural

Revisar este relatório, autorizar o push e abrir o PR em rascunho. Depois, testar com um servidor SSH real (Linux e Windows) e com um host live-cmd remoto, seguindo a lista da seção 7.

## 9. Rastreabilidade

- **Jira:** não se aplica (o projeto usa `tickets/`).
- **Arquivo de regras do projeto:** nada novo.
