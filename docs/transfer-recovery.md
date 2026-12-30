# Transferências e recuperação

Abra **Configurações → Geral → Transferências e recuperação**. As opções são locais e ficam desligadas por padrão.

## Antes de iniciar

- **Reserva em disco** define o espaço livre mínimo em MiB. O aplicativo consulta o volume ao enfileirar e ao iniciar. Soma o tamanho restante conhecido à reserva. Tarefas simultâneas, tamanhos desconhecidos e extração de arquivos podem consumir espaço adicional durante a transferência.
- **Exigir SHA-256** bloqueia downloads HTTP diretos sem o hash esperado. Cole os 64 caracteres hexadecimais fornecidos pelo publicador nas opções avançadas do novo download. A verificação acontece antes da publicação do arquivo. Download de mídia adaptativa com áudio separado e Metalink seguem fluxos próprios.
- **Regras** usam domínio exato e extensão. A primeira correspondência define a prioridade quando ela é normal e o limite quando não há limite individual. Zero em KiB/s mantém o padrão.
- **Importar** carrega um perfil para revisão. Clique em **Salvar** para aplicá-lo. A exportação inclui regras e preferências de transferência. Servidores, chaves e credenciais ficam fora do JSON.

## Servidores

Cadastre somente o endereço, como `sftp://arquivos.example.org:22`. Para SFTP, confirme a impressão digital SHA256 com o administrador do servidor e escolha uma chave privada OpenSSH local compatível sem senha. Salve as alterações. Ao usar o servidor, complete o endereço com o usuário e o caminho, como `sftp://usuario@arquivos.example.org:22/pasta/arquivo.zip`. O vínculo da chave inclui host e porta. Se a identidade mudar, confirme a nova impressão digital por outro canal antes de atualizar o cadastro.

FTP usa a porta padrão 21. Para TLS implícito use `ftps://` e para TLS explícito use `ftpes://`. O nome reservado na fila vale também para esses protocolos.

## Retomada e diagnóstico

Após uma interrupção, o painel lista as tarefas recuperadas na inicialização. Se a retomada automática estiver ativa, downloads diretos que estavam transferindo e têm identificador do Nibiru voltam à fila. Pausas manuais continuam pausadas. Lives, inspeções e verificações não reiniciam automaticamente.

**Renovar link** aceita uma URL assinada atualizada com o mesmo protocolo, servidor, porta e caminho. Use em tarefas HTTP paradas sem vínculo ativo com o motor e sem arquivo final. A renovação preserva o destino e as validações do motor. Depois clique em **Tentar novamente** ou **Retomar**.

Em **Diagnóstico**, clique em **Atualizar** para obter outra leitura. O painel mostra os dados disponíveis para o motor que executa a tarefa. O Nibiru registra intervalos por trabalhador, motivos de repetição e amostras de velocidade. A faixa de tempo usa os quartis das velocidades recentes. O histórico considera amostras de transferências segmentadas concluídas, sem limitação, de pelo menos 64 MiB e quatro segundos. O painel mantém até 256 diagnósticos em memória.
