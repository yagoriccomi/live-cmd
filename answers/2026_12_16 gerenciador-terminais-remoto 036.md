# 064: marca de wrap restaurada depois de rolar

**Data:** 2026-12-16

A verificação independente reprovou a candidata: `View.hint` ficava preso à posição na tela. Depois de rolar, outra linha com o mesmo texto (separador `====`) herdava a marca, e a cópia grudava `end` nela. A primeira correção apagava todas as marcas restauradas em qualquer byte de controle, então as linhas antigas voltavam a copiar quebradas já na saída seguinte.

**Decisão:** acompanhar a rolagem. A marca restaurada se move junto com a linha quando a tela rola, e só é apagada quando não der para saber o deslocamento com certeza (scrollback cheio, tela alternativa, margens DECSTBM, inserção ou remoção de linhas).

**Consequência:** mais código no `feed` de `desktop/app/src/term.rs` e testes para cada caso em que a marca precisa cair. A regra de segurança continua: nunca juntar linhas que não eram a mesma linha longa.
