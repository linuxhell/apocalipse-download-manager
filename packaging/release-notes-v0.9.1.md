# Apocalipse Download Manager 0.9.1

## Limpeza dos arquivos auxiliares / Auxiliary file cleanup

- Corrige os arquivos `.nibiru-http.part` e `.nibiru-http.part.json` deixados quando um servidor aceita o primeiro intervalo, recusa os seguintes e o download termina por uma conexão única.
- “Remover somente da lista” limpa os arquivos auxiliares do motor, preservando o arquivo baixado. A limpeza aguarda o motor fechar os arquivos e preserva dados de retomada ainda referenciados por outra tarefa da fila.
- Downloads interrompidos continuam preservando seus dados de retomada até a conclusão ou remoção explícita da tarefa.
- Inclui Nibiru Xtreme 0.3.1. As extensões continuam na versão 0.3.217.

The HTTP engine now discards segmented resume artifacts after a successful single-connection fallback. Removing a task only from the list cleans its private engine sidecars while preserving downloaded payloads and resume state referenced by retained tasks. Failed transfers keep their resumable segments.

Tests reproduce a server that accepts the prefix range but returns HTTP 200 for later ranges, verify exact output bytes and auxiliary cleanup, and verify that failed fallback downloads retain resumable data. Cleanup tests cover completed-file preservation, shared destinations and waiting for the engine lock; Windows also checks case-insensitive destination matching.

Files orphaned by an older version after their task was already removed are not found through directory scans. With ADM closed, the exact obsolete `.nibiru-http.part` and `.nibiru-http.part.json` files can be removed manually; preserve the completed installer itself.
