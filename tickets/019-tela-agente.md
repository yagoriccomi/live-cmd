# Ticket 019 — Tela de agente (formulário B) e padrão por host

**Labels:** `wayfinder:task` · **Pai:** [mapa-frontend-desktop](mapa-frontend-desktop.md) · **Status:** Integrado em feat/mobile-basic, falta teste no app · **Bloqueado por:** [016](016-coluna-unica.md)

## Contexto

Seletor de agente feio e pouco intuitivo; padrão salvo no app em vez do host (#15, #17). Modelo B de `docs/prototipos/agente-ia.html`.

## Escopo

- Formulário: Agente (lista), Pasta (campo + 📁 + caminho completo embaixo), Comandos extras (texto livre), "Salvar como padrão deste PC", Cancelar / Iniciar.
- Aceita colar caminho de pasta e comandos livres; sem limite de agentes.
- Padrão (agente + comandos extras) salvo no host. Pasta vem das recentes.

## Critérios de aceite

- Padrão salvo num cliente aparece em outro cliente do mesmo host.
- Iniciar abre o agente na pasta com os comandos extras.
