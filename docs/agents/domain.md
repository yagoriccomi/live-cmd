# Documentação de domínio

Como as skills de engenharia usam a documentação de domínio deste repositório. O layout é de contexto único.

## Antes de explorar, leia

- **`GLOSSARY.md`** na raiz: é a linguagem canônica do projeto.
- **`docs/adr/`**: as ADRs da área em que você vai mexer.
- **`docs/planos/SPEC-*.md`**: as specs aprovadas de cada componente e feature.

Se algum desses arquivos não existir, siga em frente sem comentar. A skill `/domain-modeling` cria o que faltar quando um termo ou uma decisão for resolvido.

## Estrutura

```
/
├── GLOSSARY.md
├── docs/adr/
├── docs/planos/
└── desktop/, mobile/, ...
```

## Use o vocabulário do glossário

Quando o texto nomear um conceito de domínio, use o termo como o `GLOSSARY.md` define. Isso vale para título de ticket, proposta de refatoração, hipótese e nome de teste. Não troque por sinônimos que o glossário evita.

Se o conceito não estiver no glossário, há duas saídas:
- você inventou um termo que o projeto não usa: reconsidere;
- falta o termo no glossário: anote para o `/domain-modeling`.

## Aponte conflito com ADR

Se o texto contradiz uma ADR existente, diga isso de forma explícita em vez de passar por cima:

> _Contradiz a ADR-0007, mas vale reabrir porque…_
