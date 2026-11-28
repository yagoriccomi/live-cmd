# Transferência de arquivos — decisões (2026-11-27)

Escopo: desktop. Hosts live-cmd e SSH tratados sempre igual (máxima compatibilidade).

1. Menu: "Arquivos…" no menu de contexto da sessão + barra da janela; painel duas colunas local/remoto (estilo WinSCP).
2. Mobile: fora desta versão (só desktop).
3. Soltar arquivo/pasta no terminal: vai para `<pasta atual do terminal>/archives` (cria se faltar).
4. Conflito de nome: renomear para `nome (1).ext` e avisar o nome final.
5. Histórico de transferências: lista no painel, por host, persistente; clicar abre ou menciona.
6. Árvore lateral estilo VS Code: atalho Ctrl+Shift+E; lembra por terminal se estava aberta; começa na pasta atual do terminal.
7. Mencionar arquivo da árvore: insere `@caminho` no terminal.
8. Abrir arquivo remoto: Ctrl+clique em caminho absoluto no terminal; baixa para temporário e abre no programa padrão.
9. Explorador: acesso ao disco todo; inicia na raiz do projeto; lembra a última pasta.
10. Pastas: sempre recursivo; empacotar (zip) na origem, desempacotar sozinho no destino, conferir SHA.
11. Arquivos únicos por faixa de tamanho (limites configuráveis): pequeno direto + SHA; médio em blocos com SHA por bloco (estilo torrent); grande em blocos maiores + controle de banda.
12. Compactação: só tipos que encolhem (zstd); mídia/zip já compactados vão como estão.
13. Tamanho: sem limite, com retomada.
