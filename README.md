# live-cmd

Gerenciador de terminais remoto. Abra, use e acompanhe os terminais do seu PC Windows a partir de outro PC, com conexão P2P criptografada e sem conta na nuvem.

## Para que serve

- Deixar terminais (PowerShell, cmd, SSH, agentes como Claude Code e Codex) rodando no PC e voltar a eles de outro lugar, sem perder a sessão.
- Parear um aparelho uma vez, por QR ou por código colado, e depois só ele acessa.
- Mandar e receber arquivos com retomada de onde parou.

O tráfego vai direto entre os aparelhos por WebRTC DataChannel. O servidor de sinalização só apresenta um ao outro. O app já vem apontado para o servidor público do projeto, então ninguém precisa hospedar o seu; quem quiser troca a URL em Configurações. Quando a rede bloqueia a conexão direta, o tráfego passa por um relay TURN, ainda criptografado de ponta a ponta. Sem servidor nenhum, dá para conectar trocando códigos `lcm1.` à mão, inclusive no primeiro pareamento.

## Componentes

| Pasta | O que é | Stack |
|---|---|---|
| `desktop/` | Host: daemon de terminais `live-cmd-termd`, protocolo, pareamento, WebRTC | Rust (ConPTY, `webrtc`) |
| `desktop/app/` | App de bandeja do Windows: host + cliente com interface | Tauri 2, HTML/JS em `ui/` |
| `signaling/` | Servidor de sinalização e emissor da credencial TURN | Cloudflare Workers + Durable Objects |
| `mobile/` | Cliente Android (pausado por ora) | React Native / Expo |

Termos do domínio: [`GLOSSARY.md`](GLOSSARY.md).

## Instalar (usuário)

Baixe o instalador `.exe` da [última release](https://github.com/yagoriccomi/live-cmd/releases/latest). O app atualiza sozinho pelo `latest.json` da release.

## Desenvolver

Pré-requisitos: Windows, Rust (edição 2024), Node.js 22.6+ (os testes usam `--experimental-strip-types`), e para o e2e `cargo install tauri-driver --locked` e o msedgedriver da mesma versão do WebView2.

### Desktop

```bash
cd desktop && cargo build --bin live-cmd-termd && cargo test
cd desktop/app && cargo build && cargo test
```

Teste e2e do app real, um cenário por ticket em `desktop/app/e2e/specs/`:

```bash
cd desktop/app/e2e && node run.mjs            # todos
cd desktop/app/e2e && ONLY=074 node run.mjs   # um cenário
```

O `run.mjs` procura `live-cmd-termd.exe` em `desktop/app/target/debug/`. Copie de `desktop/target/debug/` se faltar. `MSEDGEDRIVER=<caminho>` troca o driver, e `E2E_SIGNALING=ws://127.0.0.1:8787` usa a sinalização local.

Release (build assinado + `latest.json`): `desktop/app/release.ps1`, depois o `gh release create` que ele imprime.

### Sinalização

```bash
cd signaling && npm install
npm run dev        # local em ws://127.0.0.1:8787
npm test
```

Produção: `npx wrangler secret put TURN_SECRET --env public` (uma vez) e `npx wrangler deploy --env public`. Sem `TURN_SECRET`, o Worker não entrega credencial TURN.

## Configuração

| Onde | Para quê |
|---|---|
| Configurações > Servidor de sinalização no app | URL da sinalização. Padrão: `wss://live-cmd-signaling.yago-riccomi-s.workers.dev` (servidor público do projeto, `DEFAULT_SERVER` em `desktop/src/appdata/settings.rs`). Troque só se for usar o seu |
| `%APPDATA%\live-cmd\turn.env` (ou caminho em Configurações) | TURN próprio: `TURN_URLS`, `TURN_SERVICE`, `TURN_SECRET=<segredo>`, `TURN_TTL_S`. Tem prioridade sobre o do Worker |
| `LIVECMD_FORCE_TURN=1` | Força todo o tráfego pelo relay TURN. Serve para testar o TURN |

## Documentação

- `docs/planos/`: planos, specs de protocolo (`SPEC-C1` a `SPEC-C4`) e entregas.
- `tickets/`: um arquivo por ticket. Fluxo em [`docs/agents/issue-tracker.md`](docs/agents/issue-tracker.md).
- `handoff/`: passagens de sessão; o mais recente tem o estado atual.
- `answers/`: decisões tomadas, com data.
- `pesquisas/`: estudos de viabilidade (PTY, NAT, xterm.js).

## Licença

[GPL-3.0](LICENSE).
