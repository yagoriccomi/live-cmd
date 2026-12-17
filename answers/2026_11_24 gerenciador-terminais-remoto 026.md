# Decisões — correção pós-teste v0.2.1 (2026-11-24)

Mapa: `tickets/mapa-correcao-v0.2.1.md`.

| # | Peso | Pergunta | Decisão | Consequência |
|---|---|---|---|---|
| 58 | Bloqueante | M1: como provar cada correção? | Teste automático do app real, que não vire legado | Robô WebDriver (tauri-driver) abre o app e clica. Roda em todo release; o `release.ps1` falha se o teste falhar. |
| 59 | Bloqueante | M1: forma do teste automático | Robô no app real, em todo release | Pega bugs do Tauri, como o do arrastar. Build mais lenta. |
| 60 | Importante | M3: onde pôr ou tirar o badge? | Clique no badge do card | O card tem um espaço de badge, e o clique abre uma lista pequena. Os badges saem do menu de contexto. |
| 61 | Importante | M3/021: o que acontece com o badge ao mover ou inverter? | O badge segue a sessão | O badge pertence ao terminal e não à posição. |
| 62 | Importante | M4: hover no menu da coluna única | O painel do item abre sobre o terminal | O menu tem ícones finos. O painel flutua por cima. QR e similares abrem a tela direto no clique. O vão entre menu e painel não fecha o hover. |
| 63 | Importante | M5: shells e agentes no novo chat | Uma lista só, com os grupos "Shells" e "Agentes" | Os shells cadastrados entram. Os agentes entram como grupo próprio. |
| 64 | Importante | M6/019: seletor de pastas | Seletor nativo do Windows no host local. Navegador próprio no host remoto | O navegador próprio segue o estilo Aurora: pastas, voltar e barra de endereço. |
| 65 | Importante | M7: clique direito no terminal | O menu continua só com Shift, mas sem estragar a seleção | O conserto é a seleção ficar intacta. |
| 66 | Importante | M7: destino do exportar | Janela "Salvar como" do Windows, em `.txt` | Com seleção, salva só o trecho. Sem seleção, salva o buffer inteiro sem repetição. |
| 67 | Importante | 025: onde enviar a imagem do agente? | Em Configurações > Agentes | Cada agente tem o botão "Trocar imagem". Todos mostram a inicial colorida até ter imagem. |

## Premissas

- M2: o arrastar volta com `.disable_drag_drop_handler()` em `main.rs:275`.
- O Ctrl+Home vai para o início do chat.
- O 020 completa com Tab, mostra a lista enquanto se digita e lista o conteúdo sem exigir a `\` final. O visual segue o Aurora.
- Bugs pontuais a consertar:
  - 014: o rename trava a seleção do card.
  - 021: a barra escura atrás das pílulas das guias.
  - 022: a lista do F1 e o contraste das teclas.
  - 027: a seleção não rola ao arrastar além da borda.
- O mobile e o 028 ficam fora.

## Ainda em aberto

- Nada.
