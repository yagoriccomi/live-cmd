# Ticket 018 — Configurações enxutas e shells detectados

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** [016](016-coluna-unica.md)

## Contexto

Configurações repetem itens do menu lateral (#14). "+ Nova sessão" não lista todos os shells (#12).

## Escopo

- Configurações ficam com: Aparência, Terminal, Atalhos, Sobre. Saem Agentes, SSH, Celular e abas duplicadas.
- Host detecta shells instalados (Git Bash, cmd, PowerShell 5/7, distros WSL).
- Em Terminal: cadastrar, editar e remover shells extras.
- "+ Nova sessão" lista detectados + cadastrados.

## Critérios de aceite

- Nenhuma aba de configuração duplica o menu lateral.
- Shell cadastrado aparece em "+ Nova sessão" sem reiniciar.
