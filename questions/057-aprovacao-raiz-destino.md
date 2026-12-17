# Ticket 057 — Aprovação da raiz no destino

A SPEC define o caminho padrão e a escolha de caminho alternativo, mas não define como o host recebe uma aprovação local vinculada ao dispositivo e à raiz antes de aceitar uma migração. O `file_step` verifica a confiança no par; isso não comprova aprovação para escrever, substituir ou remover arquivos na raiz indicada pelo manifesto.

1. **Recomendado:** passar ao host uma aprovação local explícita vinculada à chave do par e à raiz canônica. O caminho do manifesto é sugestão, não autorização. Negar na ausência de aprovação, inclusive na retomada.
2. Usar apenas um mapeamento persistido localmente por par, definido em uma etapa de configuração separada.
3. Exigir confirmação local por `migration_id`, incluindo a retomada após reinício.

Qual mecanismo deve fornecer essa aprovação ao host do ticket 057, antes da interface do ticket 059?

**Resposta:** aprovação local explícita, persistida uma vez por pasta e PC emparelhado. Ver [decisão 1](../answers/2026_12_10%20migracao-projeto%20054.md).
