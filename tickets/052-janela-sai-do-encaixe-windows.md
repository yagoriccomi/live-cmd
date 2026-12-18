# 052 — Janela sai do encaixe lateral do Windows

**Status:** Pronto para humano
**Origem:** Relato do usuário no Windows; ainda sem reprodução independente.

## Escopo

Com o encaixe de janelas do Windows habilitado, focar a janela principal restaurada e pressionar `Win+Seta direita`. Repetir a partir da janela restaurada com `Win+Seta esquerda`. O usuário relata que o app aceita redimensionamento, mas não permanece na posição de encaixe. Não presumir que a causa seja a mesma do ticket 051.

## Critérios de aceite

- Cada atalho encaixa a janela na metade correspondente da área útil do monitor, respeitando a barra de tarefas.
- A janela mantém tamanho e posição após soltar as teclas e alternar o foco. Só sai do encaixe por ação do usuário ou do Windows.

## Evidência local (2026-12-18)

- **Causa:** o encaixe do Windows gera `Moved`, e 400 ms depois o `fit_window` roda. O retângulo externo encaixado (`951,0,1929,1017`) inclui a borda invisível, por isso estoura a área útil `0,0,1920,1008`. O fit então encolhe e move a janela 9 px, e o Windows deixa de considerá-la encaixada. A causa é a mesma raiz do 051 (retângulo externo versus visível), mas o gatilho é outro.
- **Correção:** a mesma `fit_visible` do 051.
- **Prova:** robô Win32 com `keybd_event` Win+Right e Win+Left, depois clique e troca de foco. Na base, a janela termina em `final dwm=951,0,1911,999` (direita) e `9,0,969,999` (esquerda): saiu do encaixe. Com a correção, termina em `960,0,1920,1008` e `0,0,960,1008`, as metades exatas da área útil. Teste unitário `snap_halves_are_preserved_052`.
- **Comando:** `cd desktop/app && cargo test window_fit`.
- **Para o humano:** testar com monitor secundário e com escala diferente de 100%.
