# 055: conversa OpenClaude em sessão aberta pelo app (term.rs:300)

O brief diz que `desktop/app/src/term.rs:300` grava `chat_id: None` e não detecta a conversa. A linha só roda quando `conn != LOCAL`, ou seja, quando a sessão é aberta num PC remoto.

- Sessão local aberta pelo app: `term_create` manda `session_create` ao host. O host trata em `Req::Create` (`desktop/src/lib.rs:488`), chama `note_agent`, depois `AppProvider::agent_started` e então `watch_chat`. A D3 já vale nesse caminho.
- Sessão remota: o `.jsonl` do OpenClaude fica no disco do PC remoto. Um `watch_chat` local olharia o `~/.openclaude/projects` errado e nunca acharia o arquivo. O host remoto já grava o `chat_id` no `agents.json` dele.

Pergunta: o `agents.json` deste app precisa do `chat_id` das sessões remotas?

1. (Recomendada) Não. A migração lê o `agents.json` do próprio PC de origem, que já tem o id. Fechar o 055 sem mudar código.
2. Sim, consultando o host remoto (pedido novo no protocolo). Isso cria um ticket à parte.
3. Sim, ligando o `watch_chat` local também para sessões remotas. Não recomendo: o arquivo nunca seria achado.
