# 064 — Preservar quebras reais ao copiar do terminal

**Status:** Aberto
**Origem:** Relato do usuário: texto copiado ganha quebras e espaços que inutilizam links e caminhos de arquivos.
**Relacionado:** [027 — Seleção e rolagem](027-selecao-rolagem.md).

## Escopo

Ao copiar uma seleção do terminal, juntar as partes de uma mesma linha que só quebrou por falta de largura. Preservar as quebras de linha reais, as linhas vazias e os espaços que fazem parte do texto. Não inserir espaços de preenchimento da tela nem inferir quebras pelo formato do texto.

## Critérios de aceite

- Uma URL e um caminho de arquivo que ocupam várias linhas visuais são copiados cada um em uma única linha, sem caracteres extras.
- Texto com quebras reais, linhas vazias, recuo e espaços dentro de caminhos é copiado sem perder essa estrutura.
- Uma seleção parcial não inclui texto fora da seleção. O comportamento é o mesmo via teclado e menu, inclusive na seleção que rola pelo histórico e em cada painel dividido.
- Há teste de regressão que distingue quebras reais e visuais na mesma seleção.

## Evidência local — 2026-12-10

A verificação independente da candidata `agent-a9894060` aprovou a seleção parcial nos cenários testados, mas reprovou a cópia quando `界` não cabe na última coluna. O `vt100 0.18.1` não marca essa quebra visual. A geometria final coincide com a de um CRLF ou movimento ANSI; a seleção não pode distinguir os casos.

Uma prova isolada no parser passou em quatro testes sintéticos: cópia na tela e no histórico sem preenchimento; CRLF e ANSI preservados; reprodução da tela e do diff. A prova desativa a compactação de linhas com quebra visual, o que pode aumentar a memória do histórico. Não foi integrada. Falta preservar a marca sem desativar a compactação e cobrir redimensionamento, grade de uma linha e as demais rotas afetadas.
