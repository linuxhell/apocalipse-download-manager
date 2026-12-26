# Apocalipse Download Manager

[Site oficial e guia de instalação](https://linuxhell.github.io/apocalipse-download-manager/pt-br/)

Versão 0.9.0: fila transacional em SQLite, Nibiru 0.3.0 com HTTP/3 automático, aprendizado de conexões, IOCP/io_uring quando disponíveis e retomada BLAKE3. QUIC Link ganha recuperação de caminhos e medições por interface. Veja [implementação, testes e limites](docs/UPGRADE-2026-11-27.md).

[Português](README.md) · [English](README.en.md) · [简体中文](README.zh-CN.md)

Gerenciador de downloads livre e portátil para Windows, Linux e macOS x64.

[**Baixar**](https://github.com/linuxhell/apocalipse-download-manager/releases/latest)

| Plataforma | Pacote |
| --- | --- |
| Windows x64 | [Portable ZIP](https://github.com/linuxhell/apocalipse-download-manager/releases/latest/download/apocalipse-download-manager-windows-x64-portable.zip) |
| Linux x64 | [Portable tar.gz](https://github.com/linuxhell/apocalipse-download-manager/releases/latest/download/apocalipse-download-manager-linux-x64-portable.tar.gz) · [AppImage](https://github.com/linuxhell/apocalipse-download-manager/releases/latest/download/apocalipse-download-manager-linux-x64.AppImage) |
| macOS x64 | [Portable ZIP](https://github.com/linuxhell/apocalipse-download-manager/releases/latest/download/apocalipse-download-manager-macos-x64-portable.zip) |
| Chrome | [0.3.220 ZIP](https://linuxhell.github.io/apocalipse-download-manager/downloads/apocalipse-chrome-0.3.220.zip) |
| Edge | [0.3.220 ZIP](https://linuxhell.github.io/apocalipse-download-manager/downloads/apocalipse-edge-0.3.220.zip) |
| Firefox | [0.3.220 XPI](https://linuxhell.github.io/apocalipse-download-manager/downloads/apocalipse-firefox-0.3.220.xpi) |

![Downloads](assets/screenshots/downloads.png)

O slider de threads fica visível na janela de novo download. Seu valor prevalece sobre os padrões do motor. A caixa logo abaixo salva imediatamente a preferência por site; mudar o slider atualiza o valor salvo e desmarcar remove essa preferência, preservando credenciais e outras configurações do site.

## Começar

1. Baixe o pacote portátil, extraia e abra o aplicativo. O pacote inclui Nibiru Xtreme, compilado da mesma revisão fixada usada pelo ADM.
2. Para integração com o navegador, instale a extensão correspondente. No Chrome/Edge, extraia o ZIP e use **Carregar sem compactação** no modo de desenvolvedor. No Firefox, abra o XPI assinado pela Mozilla.
3. Abra **Ferramentas** para instalar ou atualizar os motores necessários, como yt-dlp e FFmpeg. O AppImage também inclui o motor Xtreme e mantém os dados fora da montagem somente leitura. No Linux, dê permissão de execução ao AppImage.

## Versão 0.8.21

Adiciona **Configurações > Temas** com oito novas paletas, além de branco e preto, e sincronização automática dos botões Baixar/Gravar da extensão. Mantém a pasta amarela, oferece português, inglês e chinês simplificado, protege as linhas contra nomes longos e mostra partes confirmadas em um painel recolhível na janela atual. Inclui Chrome/Edge 0.3.218, Firefox 0.3.218 assinado pela Mozilla e ADM para Windows, Linux e macOS Intel.

## Recursos

- HTTP/HTTPS com retomada, múltiplas conexões, espelhos e verificação SHA-256.
- Torrents, magnet e ED2K/Kad nativos, seleção de arquivos e prévia de vídeo.
- Captura de mídia pelo navegador, yt-dlp, HLS, FFmpeg e gravações progressivas.
- Apocalipse Link para transferências autenticadas com TLS entre computadores.
- Credenciais por site no cofre seguro do sistema; interface em português, inglês e chinês simplificado.

## Versão 0.8.18

No AppImage, inclui o backend Xtreme fixado e mantém os dados fora da montagem somente leitura. O motor é instalado sem substituir uma versão existente.

Inclui Nibiru Xtreme 0.2.8: aproveita o primeiro GET, respeita 429/503 e Retry-After, aprende temporariamente limites por origem e recupera ranges interrompidos preservando blocos concluídos. Reutiliza buffers e prepara arquivos esparsos no Windows. O slider prevalece sobre o padrão por tamanho e respeita o máximo escolhido. Veja a [integração e limites](docs/MDM-HTTP-INTEGRATION-2026-11-10.md). Mantém Firefox 0.3.210 assinado pela Mozilla.

Chrome/Edge 0.3.210 corrige o download de arquivos gerados por formulários POST, como os ZIPs do UUP Dump: transfere a resposta já recebida para o ADM e mantém a escolha do destino, sem descartar o arquivo nem repetir o pedido ao site. Se o ADM estiver indisponível antes do envio, o navegador pode assumir; falhas após o POST não o repetem automaticamente. Respostas HTTP comprimidas usam o tamanho real dos dados decodificados.

Inclui o XPI **Firefox 0.3.210 assinado pela Mozilla**, com a mesma correção de POST disponível no Chrome/Edge.

### Correções preservadas

Preserva as correções do Xtreme 0.2.6: respostas ao handshake ED2K anunciam a porta TCP realmente aberta, em vez de zero. A descoberta UPnP tenta os endereços IPv4 locais e repete solicitações SSDP perdidas no mesmo prazo. O cabeçalho separa conexões TCP recebidas de negociações ED2K concluídas, e o log de login inclui esses contadores. Mantém a correção de ordem entre UPnP e login da 0.8.13. Um encaminhamento ou teste TCP bem-sucedido não garante ID alto; o servidor confirma o resultado do protocolo.

Corrige a ordem entre UPnP e login ED2K: uma descoberta anterior sem resposta não libera o login enquanto outra busca tenta abrir as portas em segundo plano. Se o encaminhamento TCP só for confirmado após receber ID baixo, repete o login uma única vez para o servidor testar a porta novamente. Preserva o ID realmente retornado, o cancelamento e a conexão com outros servidores; UPnP confirmado sozinho não garante ID alto.

Chrome/Edge 0.3.210 prioriza o player com dados carregados, respeitando a área do vídeo principal, a reprodução e o áudio antes de usar apenas a posição na tela. Isso evita escolher um player vazio ou uma prévia sobreposta. Gravar acompanha a reprodução atual, sem voltar ao início nem esperar outro `play()` quando o vídeo já está tocando. Botões ocultos continuam ocultos mesmo quando o CSS da página tenta exibi-los.

Inclui o XPI Firefox 0.3.210 assinado pela Mozilla enviado pelo usuário, com assinatura criptográfica, hashes internos e correspondência com o código conferidos. As alterações de player e gravação da 0.3.209 estão no Chrome, Edge e Firefox.

O Xtreme 0.2.6 preserva a correção da 0.2.5 para a seleção automática da porta de torrents: reserva UDP/uTP antes de abrir TCP no mesmo número e libera tentativas que falhem. Corrige a inicialização com erro 10013 observada no CI Windows, mantendo uTP e portas explícitas. Se usa um motor configurado à parte, atualize-o em Configurações → Ferramentas.

Preserva a redução da espera inicial em downloads HTTP/HTTPS introduzida no Xtreme 0.2.4: uma thread começa pelo GET, e arquivos pequenos dispensam um teste de faixa desnecessário. Preserva a retomada e o limite escolhido no slider. A [comparação local](https://github.com/linuxhell/nibiru-xtreme/blob/main/benchmarks/http-startup-2026-11-06.md) mede tempo de início; não demonstra aumento da velocidade contínua da Internet.

Corrige capturas do Vimeo que baixavam uma playlist HLS só de vídeo e geravam MP4 sem áudio. Com uma página de vídeo específica na captura, o ADM resolve a apresentação completa pelo player do Vimeo e usa o yt-dlp para selecionar e juntar vídeo e áudio. Preserva identificadores de vídeos não listados; links diretos sem contexto de página continuam diretos.

Compacta a janela de adicionar download: altura ajustada ao conteúdo, opções avançadas à esquerda e nove caminhos recentes à direita. A expansão automática fica limitada a 700 pixels lógicos, respeitando a área útil da tela.

Reduz de 12 para 9 os caminhos recentes na janela de download, mantendo o caminho padrão primeiro.

Corrige a pasta duplicada nos torrents: o destino reservado pelo ADM é enviado ao Xtreme como pasta-base e nome final separados. Torrents de um único arquivo também usam o caminho final correto. Requer Xtreme 0.2.3 ou superior; atualize-o em Configurações → Ferramentas se estiver usando um executável configurado à parte. Pastas de downloads anteriores não são movidas automaticamente.

A atualização mantém os nomes e caminhos dos executáveis. Só conclui após validar o novo conjunto e remover os arquivos antigos; falhas nessa limpeza também restauram a versão anterior. Temporários abandonados de ferramentas são limpos após validar os executáveis instalados, com proteção para atualizações em andamento e backups de recuperação.

Corrige a atualização do FFmpeg/FFprobe no Windows: substituição com restauração do par em caso de falha, temporários exclusivos e limpeza de backups sem transformar uma atualização concluída em erro. Se outro processo bloquear a troca, o ADM preserva os arquivos anteriores e orienta a fechar a operação em andamento.

Corrige nomes de filmes com espaços ou pontos finais no nome-base e mantém temporários de mídia em uma pasta própria, identificada por tarefa. A finalização seleciona somente a mídia produzida e preserva arquivos existentes. O número de conexões escolhido também vale para fragmentos do YouTube. Inclui correções de concorrência no cache de thumbnails e validação de torrents pelo Xtreme 0.2.2. Veja a [auditoria e seus limites](docs/AUDIT-2026-10-27.md).

Corrige a sobreposição do título com os controles de torrents na janela compacta. Os botões passam para a linha seguinte quando necessário, nos três idiomas.

A janela de download não usa mais números nas etapas e mostra até **9 pastas recentes**, com o caminho padrão primeiro. O release inclui a extensão Firefox **0.3.210 assinada pela Mozilla**, além de Chrome/Edge 0.3.210.

**Converter arquivo** está disponível na barra de downloads, na janela de adicionar download e nas ações dos downloads concluídos. Escolha um arquivo local ou use o arquivo já baixado. O FFprobe identifica o conteúdo e as trilhas reais, mesmo quando a extensão está errada. Capas embutidas não contam como vídeo. MP4 só com áudio oferece formatos de áudio; vídeo sem áudio oferece apenas formatos de vídeo. Quando há áudio e vídeo, todos os quadros são verificados antes de tratar um vídeo inteiramente preto como áudio; essa análise pode demorar em arquivos longos.

Formatos de saída: PNG, WebP sem perdas, JPEG, TIFF e BMP; FLAC, WAV, MP3, M4A, Opus e Ogg; MP4, MKV, MKV sem perdas e WebM. A lista depende dos codificadores disponíveis no FFmpeg instalado. Há seleção de trilha de áudio, progresso e cancelamento. A conversão preserva o original e salva outro arquivo sem sobrescrever arquivos existentes. Codificação sem perdas não recupera detalhes já perdidos; JPEG e os formatos com perdas usam alta qualidade. Imagens animadas reconhecidas são tratadas como vídeo para conservar os quadros.

Instale **FFmpeg com FFprobe** em **Configurações → Ferramentas**. A janela de download ajusta a altura ao conteúdo, com opções avançadas sempre visíveis e duas colunas quando há espaço. Miniaturas recebidas da extensão são preservadas; imagens inválidas tentam a alternativa do YouTube. Chrome/Edge: **0.3.210**; Firefox mantém o XPI assinado **0.3.210**.

A janela se amplia ao abrir **Adicionar download**, dando mais espaço ao formulário, ao controle de threads e às opções avançadas. Ao fechar, ela recupera o tamanho e a posição anteriores; em telas pequenas, a rolagem continua disponível.

O botão **Visualizar** do ED2K é habilitado após a primeira parte verificada por MD4: até **9.728.000 bytes**, cerca de 9,28 MiB. Não existe um limite fixo de 30–40 MB baixados. Os peers priorizam o começo e o final do arquivo antes do meio; MP4/AVI podem precisar do índice no final. Trechos ainda ausentes aguardam os dados.

Uma nova tentativa automática conserva a prévia já verificada durante a conferência desta execução. O resultado da nova conferência pode invalidar partes; reiniciar o aplicativo ou retomar manualmente exige nova verificação. Se nenhum peer tiver as partes restantes, o download continuará incompleto, preservando o parcial e tentando novamente.

Esta versão também corrige a liberação de bloqueios HTTP, a remoção da identidade de retomada ao excluir downloads comuns, o encerramento dos listeners do Xtreme e gravações simultâneas no cache criptografado. ADM **0.9.0**, Xtreme **0.3.0**, Chrome/Edge **0.3.218**, Firefox **0.3.218**.

## Compilar e contribuir

Use o Rust fixado em `rust-toolchain.toml` e as dependências de sistema indicadas no [CI](.github/workflows/ci.yml). Execute `cargo test --workspace --locked` e `node --test tests/*.test.cjs`. O CI testa os três sistemas e o laboratório de transportes; verificações adicionais em Debian, Fedora e Arch podem ser ativadas manualmente. O workflow Release reutiliza os artefatos aprovados pelo CI.

Veja [CHANGELOG.md](CHANGELOG.md), [a revisão técnica](docs/AUDIT-2026-10-22.md), [desempenho](docs/PERFORMANCE.md) e [segurança](SECURITY.md). Após este fechamento, a manutenção seguirá os bugs encontrados no uso diário.

[PayPal](https://www.paypal.com/cgi-bin/webscr?cmd=_donations&business=jv12802%40gmail.com&currency_code=BRL) · GPL-3.0-or-later.
