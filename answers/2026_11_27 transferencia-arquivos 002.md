# Transferência de arquivos — decisões de 27/11/2026

Modo: levantar. Complementa a rodada 001.

- D3: se o terminal não revelar a pasta atual, escolher a pasta do projeto na máquina remota. Enviar para `archives` dentro dela; cancelar não envia nada.
- D4: árvore e explorador também nos terminais locais. O explorador permite copiar entre duas pastas deste PC.
- D6: Ctrl+clique em HTML baixa só o arquivo clicado, sem buscar imagens ou estilos vizinhos.
- D8: explorador em janela própria, que pode ir para outro monitor.
- D2: se o SSH abrir o terminal, mas o app não conseguir listar pastas (sem SFTP), não enviar nada. Mostrar como habilitar o explorador naquela máquina.
- D5: `@caminho` relativo à pasta atual quando o arquivo estiver dentro dela; fora dela, absoluto.
- D7: apagar as cópias temporárias do Ctrl+clique quando aquele terminal for encerrado. O original remoto não muda.
- D9: no SSH, usar compressão do próprio SSH (`-C`) só em arquivos médios e grandes compressíveis, numa conexão de transferência separada do terminal.
