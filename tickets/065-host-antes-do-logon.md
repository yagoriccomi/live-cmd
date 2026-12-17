# 065 — Disponibilizar o host antes do logon do Windows

**Status:** Aberto
**Origem:** Pedido do usuário.
**Relacionado:** [010 — ConPTY fora do app](010-pesquisa-conpty-fora-do-app.md).

## Escopo

Adicionar uma opção, desligada por padrão, para iniciar o host do live-cmd junto com o Windows, antes do logon. A interface gráfica não precisa abrir. Reavaliar as restrições de identidade, credenciais e ConPTY registradas no 010 para escolher a abordagem.

## Critérios de aceite

- Com a opção ligada, após reiniciar o PC e sem iniciar sessão no Windows, outro PC emparelhado conecta e usa um terminal autorizado.
- A opção não cria sessões com privilégios administrativos nem dispensa a autenticação e o pareamento. Nenhuma senha de logon é armazenada pelo app para habilitar o recurso.
- Com a opção desligada, o host não inicia antes do logon. O funcionamento normal após o logon continua disponível.
- Fazer logon depois da inicialização não cria um segundo host nem derruba a conexão existente.
