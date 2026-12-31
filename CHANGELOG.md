# Apocalipse Download Manager

## 0.10.4 — 2026-12-31

- Na bandeja, o ADM descarrega a janela da memória depois de 30 segundos e a recria quando for preciso. Iniciado já na bandeja, ele nem a carrega.
- O agendamento e a captura da área de transferência passam a rodar no programa e continuam ativos sem a janela.
- As extensões continuam na versão 0.3.222.

## 0.10.3 — 2026-12-31

- Ao minimizar o ADM ou enviá-lo para a bandeja, o aplicativo solicita ao WebView2 que reduza o uso de memória no Windows e pausa a atualização visual da fila. Downloads e agendamentos continuam ativos.
- A tela Sobre carrega imagens e áudio apenas ao abrir e libera esses recursos ao sair. A imagem de fundo é carregada uma vez por visita.
- Os caches de miniaturas e de novas tentativas têm limites de tamanho. As consultas periódicas à fila não se sobrepõem mais.
- O Nibiru Xtreme permanece na versão 0.3.6 e as extensões na 0.3.222.

## 0.10.2 — 2026-12-30

- O Nibiru Xtreme 0.3.6 confere o tamanho das respostas HTTP retomadas e coordena a gravação e a limpeza de arquivos parciais.
- Downloads FTP preservam o nome escolhido. Há suporte a FTPS, FTPES e cadastro de chaves e impressões digitais SFTP.
- Em **Configurações → Geral → Transferências e recuperação**, configure a reserva de espaço antes do início, a retomada de tarefas diretas interrompidas e as regras de prioridade e velocidade. É possível importar e exportar perfis.
- As opções avançadas aceitam SHA-256 para downloads HTTP diretos. O diagnóstico mostra segmentos e retentativas. Tarefas HTTP compatíveis permitem renovar o link assinado no mesmo servidor e caminho.
- As extensões Chrome, Edge e Firefox continuam na versão 0.3.222.

## 0.10.1 — 2026-12-29

- Vídeos do YouTube incorporados em outros sites são baixados pelo endereço do próprio vídeo; um player incorporado não recebe mais o stream de outro player da página.
- Extensões Chrome, Edge e Firefox 0.3.222.

## 0.10.0 — 2026-12-27

- Vídeos DASH (`.mpd`) e Smooth Streaming (`.ism`) são baixados com vídeo e áudio e detectados pela extensão; os protegidos por DRM são recusados com aviso.
- "Visualizar" em HLS e DASH começa do início, permite avançar, espera as partes que faltam e toca o que já baixou quando o download está pausado.
- Extensões Chrome, Edge e Firefox 0.3.221; páginas XML não são mais alteradas.

## 0.9.9 — 2026-12-26

- O botão "Visualizar" abre vídeos MP4 e HLS que ainda estão baixando e acende assim que eles podem ser assistidos.
- O painel "Partes do arquivo" volta a ler o registro do motor Nibiru Xtreme; um caminho de motor inexistente volta para o motor do pacote.
- O diagnóstico registra a resposta do servidor quando os trechos de um vídeo HLS são recusados. Extensões Chrome, Edge e Firefox 0.3.220.

## 0.9.8 — 2026-12-26

- Motor Nibiru Xtreme 0.3.5: pedidos de parte que dão tempo esgotado ou perdem a conexão são repetidos, e as partes já verificadas são mantidas em vez de recomeçar o download do zero.

## 0.9.6 — 2026-12-16

- Vídeos do X (Twitter) são baixados com áudio, pela página do tweet com o yt-dlp, quando a captura é uma lista de vídeo sem som do `video.twimg.com`.

## 0.9.5 — 2026-12-14

- Motor Nibiru Xtreme 0.3.4 registra no diagnóstico o motivo de downloads recusados pelo site (cabeçalhos úteis, nomes de cookies, início da página de erro e causa provável). O log dos downloads do navegador inclui a página de origem.

## 0.9.4 — 2026-12-14

- Links de redirecionamento do tipo `href.li/?https://...` são resolvidos para o endereço real antes do nome e do download. Extensões Chrome/Edge 0.3.218; Firefox permanece no 0.3.217 assinado.

## 0.9.3 — 2026-12-08

- Integra o Nibiru Xtreme 0.3.3: no Windows e no macOS, certificados HTTPS são validados pelo verificador do sistema, corrigindo downloads recusados por "emissor não confiável".

## 0.8.22 — 2026-11-25

- Atualiza o motor fixado para Nibiru Xtreme 0.2.9, com gravacao seletiva de torrents e pedidos HTTP de ate 128 MiB, mantendo buffers de 4 MiB.
- Exige a capacidade de selecao correta antes de enviar um torrent parcial a um motor externo; mostra orientacao nos tres idiomas.
- Rejeita selecao explicita vazia ou com indice zero, preserva totais de arquivos vazios, retira padding do tamanho exibido e limpa metadados de inspecoes anteriores.
- Remove uma ramificacao de diagnostico constante. Inclui auditoria e medidas de download direto, com limites da comparacao com IDM.

## 0.8.21 — 2026-11-20

- Adiciona Configurações → Temas com oito novas paletas completas, além de branco e preto. Texto, botões, estados, superfícies e barras usam pares coordenados com contraste verificado; a pasta mantém amarelo em todas as paletas.
- Salva a escolha em settings.json, restaura antes da primeira pintura e sincroniza as janelas auxiliares e a extensão pareada. Baixar e Gravar sobre os vídeos acompanham o tema sem precisar abrir o popup.
- Inclui português, inglês e chinês simplificado para temas, estados e legendas do mapa.
- Separa nome, barra de progresso, metadados e ações para impedir que nomes longos cortem as linhas de Downloads, Torrents e Gravações.
- Adiciona um painel de partes recolhível na lista, sem alterar as dimensões da janela. Mostra os blocos confirmados pelos checkpoints dos motores nativo e Xtreme, agrupados em até 128 células. Não inventa posições a partir da porcentagem total nem mapas de peças não expostos pelo motor de torrent.
- Inclui Chrome/Edge 0.3.217 e Firefox 0.3.217 assinado pela Mozilla, com conteúdo equivalente ao pacote validado e assinatura conferida. ADM 0.8.21 para Windows, Linux e macOS Intel.

## 0.8.20 — 2026-11-16

- Reconhece as playlists Reddit no formato `/link/<post>/asset/<mídia>/HLSPlaylist.m3u8` na resolução do player, na associação de rede e na verificação do worker, mantendo o formato curto anterior.
- Preserva o caminho e todos os parâmetros da URL assinada. Identifica mídias concorrentes pelo asset, sem agrupar incorretamente todas as URLs cujo primeiro segmento é `link`.
- Registra o resultado e o motivo da verificação HLS. Inclui regressões do formato fornecido pelo usuário, com assinatura fictícia nos testes.
- O validador foi exercitado com a playlist real (HTTP 200), sua playlist de vídeo e prefixo MP4 real (HTTP 206): duração 19,933 s e trilha de vídeo verificadas, URL assinada preservada.
- Download confirmado pelo usuário na extensão 0.3.216. Inclui Firefox 0.3.216 assinado pela Mozilla, com payload equivalente ao pacote validado e assinatura conferida.
- Publicação do ADM 0.8.20 para Windows, Linux e macOS; motor Xtreme 0.2.8 preservado.

## Extensão de teste 0.3.215

- Reconhece playlists HLS no filtro de mídia e aceita os hosts exatos de vídeo Reddit; guarda os manifestos por aba e navegação, inclusive com extensão `.m3u8`, preservando URLs assinadas.
- Para um player Blob sem URL exposta no componente, verifica a playlist mestre nativa recente: exige um único player carregado com tamanho de layout, um único identificador de mídia na janela de reprodução e compatibilidade da duração com uma playlist de vídeo analisada pelo worker.
- Vincula o resultado à fonte, página e duração do player. Invalida a associação em mudanças de fonte/metadados e rejeita respostas tardias, playlists antigas e fontes concorrentes.
- Inclui regressões do diagnóstico de 16/11/2026 às 14:06, da associação assíncrona e do filtro/validador HLS. Preserva a gravação existente; Firefox 0.3.215 ainda requer assinatura Mozilla.

## Extensão de teste 0.3.214

- Prioriza a mídia do player Reddit selecionado. Usa o manifesto HLS fornecido pelo próprio elemento/componente ou o HLS do identificador nativo `v.redd.it`, preservando URLs HLS assinadas e evitando faixas DASH de vídeo isoladas.
- Impede que um vídeo em comentário use o `post-id` da publicação principal para baixar uma imagem. Uma mídia ainda não identificada permanece indisponível para download até haver evidência do player; a gravação continua condicionada à reprodução carregada.
- Aplica a mesma resolução ao botão sobre o vídeo e à lista do popup, valida origens e rejeita pistas de mídia conflitantes. Nenhuma resposta recente arbitrária da aba é usada.
- Inclui regressões de post com imagem e vídeo separado, metadados do componente, troca de player e manifesto HLS assinado. Firefox 0.3.214 ainda requer assinatura Mozilla.

## Extensão de teste 0.3.213

- Corrige a alternativa de download do Reddit quando há um player principal e vídeos auxiliares de tamanho zero; players de outros posts com tamanho de layout continuam impedindo associação ambígua ao endereço da página.
- Reconhece `post-id` no player e no post, atravessa slots e rejeita identidades conflitantes.
- Só oferece gravação do Reddit quando o elemento tem fonte e quadros decodificados. Cliques obsoletos em players vazios são rejeitados antes de chamar `play()` ou abrir a sessão de gravação.
- Registra o motivo da resolução e a prontidão de gravação mesmo quando não há clique em Baixar; limita a sondagem TikTok às páginas TikTok.
- Inclui regressões do diagnóstico de 16/11/2026 às 13:33 e do envio de chunks de gravação simulados. Firefox 0.3.213 ainda requer assinatura Mozilla.

## Extensão de teste 0.3.212

- Resolve vídeos do Reddit pelo `permalink`, `content-href` ou fullname do próprio post, inclusive em Shadow DOM; usa a página de um post para um player avulso somente quando ele é o único da página.
- Mantém Baixar oculto quando o player Reddit tem apenas `blob:` sem identidade resolvida; atualiza as ações quando os metadados aparecem e registra a resolução no diagnóstico do clique.
- Preserva o encaminhamento da página completa ao extrator, sem associar faixas de áudio ou vídeo de outros posts. O Firefox 0.3.212 gerado para teste ainda requer assinatura Mozilla.

## 0.8.19 — 2026-11-13

- Captura arquivos `.msu` e endpoints Microsoft Update sem extensão na URL, abrindo a escolha normal de destino.
- Preserva o nome de arquivo da página `getfile.php` do UUP Dump e distingue esses endpoints de links UUID de uso único, mantendo os parâmetros assinados.
- Carrega a mesma política no worker Chromium, no background Firefox e na recuperação de abas. Inclui Firefox 0.3.211 assinado pela Mozilla, com conteúdo e assinatura conferidos.

## 0.8.18 — 2026-11-11

- Inclui o backend Xtreme fixado no AppImage e verifica seu conteúdo real no CI.
- Guarda dados fora da montagem AppImage somente leitura e instala o backend atomicamente sem substituir uma versão existente.
- Preserva Firefox 0.3.210 assinado e Xtreme 0.2.8.

## 0.8.17 — 2026-11-10

- Integra Xtreme 0.2.8: primeiro GET aproveitado, recuperação limitada de 429/503 e corpos interrompidos, cache temporário de limites por origem e buffers reutilizados.
- Faz o slider prevalecer sobre o padrão por tamanho e prepara parciais esparsos no Windows, mantendo validação e publicação atômica.
- Preserva Chrome/Edge e Firefox Mozilla-assinado 0.3.210, sem mudanças na extensão.
- Documenta auditoria do MDM, comparação com hashes e limites de interpretação.

## 0.8.16 — 2026-11-10

- Fixa Nibiru Xtreme 0.2.7 na biblioteca e no backend empacotado: elimina o GET descartável de um byte no início HTTP e permite ajuda entre conexões em trechos já atribuídos, com fronteiras de blocos e retomada preservadas.
- Mostra “Finalizando arquivo…” quando todos os bytes de uma transferência de tamanho conhecido chegaram, mas o backend ainda está ativo. Só a confirmação do backend marca conclusão; gravações ao vivo e torrents não usam essa inferência.
- Inclui informação acessível no progresso e traduções em português, inglês e chinês.
- Documenta os ganhos medidos em fixtures locais e seus limites: não comprova superioridade geral sobre o IDM nem aceleração de torrent/ed2k. Mantém as extensões Chrome/Edge/Firefox 0.3.210, incluindo o XPI Firefox assinado.

## 0.8.15 — 2026-11-10

- Chrome/Edge 0.3.210 transfere diretamente a resposta do formulário POST para o ADM, preservando a escolha do destino e eliminando o segundo pedido que provocava HTTP 429 nos ZIPs do UUP Dump.
- Verifica o ADM antes de enviar o POST e permite fallback para o navegador nessa situação; após o envio, falhas não repetem automaticamente o formulário.
- Usa o tamanho decodificado para respostas HTTP comprimidas e libera o leitor do stream ao concluir ou falhar.
- Inclui o Firefox 0.3.210 assinado pela Mozilla, com a correção de POST e correspondência com o código documentada nas notas de release. Mantém Xtreme 0.2.6.


## 0.8.14 — 2026-11-08

- Inclui Xtreme 0.2.6, que anuncia a porta TCP real nas respostas ao handshake ED2K e reforça a descoberta UPnP com endereços IPv4 locais e reenvios SSDP dentro do prazo.
- Separa conexões TCP recebidas de handshakes ED2K concluídos no cabeçalho e nos campos do log; descreve ID baixo como acesso ED2K não confirmado pelo servidor, sem atribuir automaticamente a causa a um bloqueio TCP.
- Preserva a ordem UPnP/login e a repetição limitada de login da 0.8.13, além do Firefox 0.3.209 assinado sem alterações.

## 0.8.13 — 2026-11-08

- ED2K aguarda a tentativa UPnP antes de cada servidor, incluindo a descoberta após uma falha anterior, eliminando o login concorrente com encaminhamento em segundo plano.
- Quando a porta TCP só é confirmada depois de um login com ID baixo, permite uma única nova tentativa de login; mantém o ID retornado pelo servidor, o cancelamento e o limite de tentativas.
- Mensagem de recuperação nos três idiomas e regressões com roteador SSDP/SOAP local e servidor ED2K de pacotes reais.
- Mantém Xtreme 0.2.5 e Chrome/Edge/Firefox 0.3.209, incluindo o XPI Firefox assinado sem alterações.

## 0.8.12 — 2026-11-06

- Chrome/Edge 0.3.209 seleciona o player carregado e principal antes de um placeholder central ou prévias menores.
- Grava a reprodução atual sem reiniciar o vídeo nem esperar outro play quando ele já está tocando; respeita botões ocultos mesmo sob CSS da página.
- Inclui Firefox 0.3.208 assinado, conferido contra o código 0.3.208 e por assinatura e hashes internos. As mudanças 0.3.209 permanecem no Chrome/Edge.
- Mantém Xtreme 0.2.5.

## 0.8.11 — 2026-11-06

- Prioriza a fonte do player clicado sobre playlists de anúncios/prévias: um MP4 direto não é substituído por HLS de outro vídeo. Players vazios não herdam playlists, e HLS direto analisa apenas seu próprio manifesto.

- Chrome/Edge 0.3.208 atualiza ações de players que recebem o MP4 depois de criar o overlay, revelando Baixar e ocultando Gravar quando há download direto.
- Gravação com estado Iniciando nos três idiomas, proteção contra cliques simultâneos, timeout de reprodução, limpeza do stream e restauração do loop em caso de falha. Firefox mantém o XPI assinado 0.3.207.

- Inclui Xtreme 0.2.5 com seleção conjunta de portas TCP e UDP/uTP, corrigindo a inicialização que falhou no CI Windows com erro 10013.
- Mantém uTP e portas explícitas; tentativas automáticas têm limite e liberam reservas abandonadas.
- Preserva as melhorias de início HTTP, Vimeo com áudio e Firefox 0.3.207 assinado.

## 0.8.10 — 2026-11-06

- Inclui Xtreme 0.2.4: elimina consultas HTTP prévias quando o limite é uma conexão e testes de faixa que não seriam usados em arquivos pequenos ou abaixo do tamanho mínimo de divisão.
- Mantém retomada validada e o limite de threads; as medições locais demonstram ganho de início, sem ganho contínuo comprovado em múltiplas conexões.
- Alinha a versão dos metadados Tauri com a versão do aplicativo; mantém Firefox 0.3.207 assinado.

## 0.8.9 — 2026-11-06

- Corrige MP4 sem áudio ao capturar uma playlist HLS de vídeo isolado no Vimeo: usa a página específica e o player para resolver e juntar vídeo e áudio pelo yt-dlp.
- Reconhece páginas de vídeo e embeds do Vimeo, preservando o hash de vídeos não listados. Mantém links de CDN, coleções, sites diferentes e requisições de formulário fora dessa conversão.
- Usa a sessão do navegador como alternativa para inspeção e download do Vimeo, como nos demais sites com suporte a sessão.

## 0.8.8 — 2026-11-01

- Compacta a janela de download com altura pelo conteúdo e expansão automática de até 700 pixels lógicos.
- Preserva metadados e seleção de arquivos de torrents à esquerda, com rolagem própria na lista. Opções avançadas usam o espaço livre à esquerda ou uma faixa inferior quando os metadados estão visíveis; nove caminhos recentes à direita.

## 0.8.7 — 2026-11-01

- Reduz os caminhos recentes de download de 12 para 9 no armazenamento e na janela, mantendo o padrão primeiro.

## 0.8.6 — 2026-10-31

- Corrige raiz duplicada em torrents: separa `dir` e `out` no RPC, respeitando o nome reservado e torrents de arquivo único.
- Usa Xtreme 0.2.3 e verifica a capacidade `BitTorrent-Out` antes de iniciar payload; orienta atualizar engines externos antigos nos três idiomas.
- Preserva o conteúdo de pastas de torrents anteriores, sem movimentação ou exclusão automática.

## 0.8.5 — 2026-10-28

- Mantém nomes e caminhos dos executáveis ao atualizar; falha na remoção de arquivos antigos também restaura o conjunto anterior.
- Fecha e limpa a área temporária com repetição breve de operações bloqueadas no Windows.
- Remove candidatos abandonados `.apocalipse-new-*` e áreas `.adm-tool-update-*` conhecidas com mais de uma hora, após validar as ferramentas instaladas. Preserva backups de recuperação, conteúdo desconhecido, links simbólicos e atualizações com lock ativo.
- Adiciona testes de limpeza, proteção de atualização ativa, preservação de arquivos e restauração após falha de limpeza no Windows.

## 0.8.4 — 2026-10-27

- Corrige atualização de FFmpeg/FFprobe com restauração do conjunto se qualquer substituição falhar.
- Usa temporários e backups exclusivos; uma falha de limpeza de backup não sinaliza falha após validar os novos binários.
- Repete brevemente renomeações bloqueadas no Windows e informa nos três idiomas quando a ferramenta continua em uso, preservando a versão anterior.
- Adiciona testes de rollback do par e teste Windows com handle bloqueando o FFprobe, incluindo nova tentativa após desbloquear.

## 0.8.3 — 2026-10-27

- Normaliza nomes portáveis, inclusive espaços/pontos no nome-base, limites Unicode e nomes reservados do Windows.
- Isola temporários de mídia por tarefa; finaliza sem sobrescrever arquivos e não remove pastas por semelhança de nome.
- Respeita conexões escolhidas no YouTube, corrige gravações simultâneas de thumbnails e valida extrações antes da publicação.
- Reutiliza o parser de torrents do Xtreme 0.2.2, com suporte v2/híbrido, e remove o parser duplicado.
- Mantém Firefox 0.3.207 assinado e os recursos da versão anterior. Auditoria: docs/AUDIT-2026-10-27.md.

## 0.8.2 — 2026-10-24

- Corrige título e controles sobrepostos na página Torrents; cabeçalho se adapta à janela compacta nos três idiomas.

## 0.8.1 — 2026-10-24

- Remove os números das etapas da janela de download e mostra até 12 pastas recentes.
- Inclui Firefox 0.3.207 assinado pela Mozilla; Chrome/Edge 0.3.207.

## 0.8.0 — 2026-10-24

- Conversão inteligente de arquivos locais e downloads concluídos: imagem, áudio e vídeo, três idiomas, detecção de trilhas e tela preta, progresso e cancelamento; preserva o original.
- Janela de download ampliada, opções avançadas sempre visíveis.
- Corrige preservação e alternativas de miniaturas do YouTube; extensão Chrome/Edge 0.3.207.

## 0.7.1 — 2026-10-22

- Slider de threads visível; salvar, atualizar e remover a preferência por site imediatamente, nos três idiomas.
- A escolha do slider prevalece sobre os padrões do motor e a seleção automática de conexões.
- Xtreme 0.2.1: confiança TLS do sistema e diagnóstico seguro de certificados; verificação dos três ZIPs do NirSoft.

## 0.7.0 — 2026-10-22

- ED2K: cooperative header/tail scheduling for early verified video preview; stable preview readiness across automatic rechecking.
- Portable packages pin Nibiru Xtreme 0.2.0 and verify its checksum.
- Remove duplicated portable candidate workflow; retain Linux distro checks and separate test artifacts from final publication.
- Keep the lockfile fixed during validation and packaging.

## Português do Brasil

Versão de segurança e estabilidade após uma auditoria completa do código. Link: nomes de arquivos enviados por outros dispositivos não podem mais sair da pasta escolhida, apagar a raiz de um compartilhamento, nem zerar um arquivo em um upload sem tamanho; a senha agora é comparada em tempo constante. Torrents com estrutura muito aninhada não travam mais o app. Tarefas que falhavam antes de iniciar não ocupam mais uma vaga da fila, e aumentar o limite de downloads simultâneos inicia a fila na hora. Arquivos temporários com senha e cookies agora são sempre apagados, e os cookies ficam com permissão apenas do usuário. Interface: o controle de threads do download funciona de novo, textos que apareciam como chaves foram traduzidos, e a seleção não vale mais para itens ocultos. A extensão 0.3.206 recusa pedidos de download forjados por páginas (redes privadas e corpos de outra origem), tem timeout nas chamadas ao desktop e o XPI do Firefox é assinado pela Mozilla.

## English

Security and stability release following a full code audit. Link: file names sent by other devices can no longer leave the chosen folder, delete a share root, or zero out a file on an upload without a length; the password is now compared in constant time. Deeply nested torrents no longer crash the app. Tasks that failed before starting no longer hold a queue slot, and raising the simultaneous download limit starts the queue immediately. Temporary files holding passwords and cookies are always removed, and cookies are readable only by the user. Interface: the per-download threads control works again, texts that showed up as raw keys are translated, and selection no longer applies to hidden items. Extension 0.3.206 rejects download requests forged by web pages (private networks and cross-origin bodies), has timeouts on calls to the desktop, and the Firefox XPI is Mozilla-signed.

## 简体中文

经过完整代码审计后的安全与稳定性版本。局域网共享：其他设备发送的文件名不能再跳出所选文件夹、删除共享根目录，或在没有长度的上传中清空文件；密码改为恒定时间比较。嵌套过深的种子不再使应用崩溃。在开始前失败的任务不再占用队列名额，提高同时下载数上限会立即启动队列。含密码和 Cookie 的临时文件始终会被删除，Cookie 仅用户可读。界面：下载线程控件恢复正常，显示为原始键名的文本已翻译，选择不再作用于隐藏项目。扩展 0.3.206 拒绝网页伪造的下载请求（内网地址和跨源请求体），对桌面端的调用设置了超时，Firefox XPI 已由 Mozilla 签名。

---

# Apocalipse Download Manager 0.6.0 — Extensão 0.3.205

## Português do Brasil

Novas janelas de conflito: ao baixar um arquivo que já existe, ou ao extrair um arquivo compactado em um destino que já tem arquivos, o ADM pergunta o que fazer (Renomear, Substituir, Pular ou, na extração, Excluir a pasta antiga), no idioma da interface e com a opção de lembrar a escolha. O ADM em execução nunca é substituído nem excluído, e arquivos em uso são detectados antes de mudar qualquer coisa. A janela de Adicionar download foi refeita em três passos (Link, Mídia encontrada, Salvar) e mostra as 6 últimas pastas em cartões.

## English

New conflict dialogs: when a download already exists, or when extracting an archive into a destination that already has files, ADM asks what to do (Rename, Replace, Skip or, for extraction, Delete the old folder), in the interface language and with an option to remember the choice. The running ADM is never replaced or deleted, and files in use are detected before anything changes. The Add download dialog was redesigned in three steps (Link, Media found, Save) and shows the 6 most recent folders as cards.

## 简体中文

新的冲突对话框：下载的文件已存在，或将压缩包解压到已有文件的位置时，ADM 会询问如何处理（重命名、替换、跳过，解压时还可删除旧文件夹），使用界面语言，并可记住选择。正在运行的 ADM 绝不会被替换或删除，占用中的文件会在做任何更改前被检测。“添加下载”对话框改为三个步骤（链接、找到的媒体、保存），并以卡片显示最近的 6 个文件夹。

---

# Apocalipse Download Manager 0.5.9 — Extensão 0.3.205

## Português do Brasil

Barras de progresso: pausado fica amarelo (erro vermelho, concluído verde). Fonte nova (Inter, embutida) e botões maiores e mais suaves, ícones das linhas em traço preto (lixeira e pasta). A janela "Remover selecionados" ganhou cartões grandes. O arquivo .zip de diagnóstico agora é comprimido com Deflate no nível máximo (cerca de 9 vezes menor). Colar um link do YouTube no ADM usa o navegador instalado para os cookies e repete sem cookies se eles não puderem ser lidos. Janela do Apocalipse Link corrigida e no menu lateral; abrir pela bandeja usa o tamanho do IDM.

## English

Progress bars: paused is yellow (failed red, completed green). New bundled Inter font, roomier softer buttons, monochrome row icons (trash and folder). The "Remove selected" dialog uses large option cards. The diagnostic .zip is now Deflate-compressed at the maximum level (about 9x smaller). Pasting a YouTube link into ADM uses the installed browser for cookies and retries without cookies when they cannot be read. Apocalipse Link window fixed and in the sidebar; opening from the tray uses the IDM size.

## 简体中文

进度条：暂停为黄色（失败为红色，完成为绿色）。新增内置 Inter 字体、更宽松柔和的按钮，以及单色行图标（垃圾桶和文件夹）。“移除所选”对话框改为大号选项卡片。诊断 .zip 现在使用最高级别 Deflate 压缩（体积约缩小 9 倍）。向 ADM 粘贴 YouTube 链接时使用已安装浏览器的 Cookie，无法读取时会不带 Cookie 重试。Apocalipse Link 窗口已修复并移至侧边栏；从托盘打开时使用 IDM 尺寸。

---

# Apocalipse Download Manager 0.5.8 — Extensão 0.3.205

## Português do Brasil

O ADM não mostra mais uma tela branca ao iniciar com o Windows (a janela só aparece quando a interface está pronta, e nunca no início oculto pela bandeja). O modo escuro agora é salvo e volta ao reabrir o ADM. ADM e extensão ganharam contorno preto de 1 px.

## English

ADM no longer flashes a blank white window when it starts with Windows (the window only appears once the UI is ready, and never on a tray-hidden start). Dark mode is now saved and restored when ADM reopens. ADM and the extension now have a 1 px black outline.

## 简体中文

ADM 随 Windows 启动时不再闪现空白窗口（窗口仅在界面就绪后显示，托盘隐藏启动时不显示）。深色模式现在会保存，重新打开 ADM 时恢复。ADM 和扩展现在都有 1 像素的黑色边框。

---

# Apocalipse Download Manager 0.5.7 — Extensão 0.3.204

## Português do Brasil

Colar um link do YouTube no ADM não falha mais quando o Edge/Chrome usa criptografia que o yt-dlp não consegue ler ("Failed to decrypt with DPAPI"): o ADM repete a análise e o download sem os cookies do navegador.

## English

Pasting a YouTube link into ADM no longer fails when Edge/Chrome uses encryption yt-dlp cannot read ("Failed to decrypt with DPAPI"): ADM retries the analysis and the download without browser cookies.

## 简体中文

当 Edge/Chrome 使用 yt-dlp 无法读取的加密（“Failed to decrypt with DPAPI”）时，向 ADM 粘贴 YouTube 链接不再失败：ADM 会在不使用浏览器 Cookie 的情况下重试分析和下载。

---

# Apocalipse Download Manager 0.5.6 — Extensão 0.3.204

## Português do Brasil

Downloads do YouTube coladas no ADM não falham mais em PCs sem Chrome: o ADM usa o navegador instalado (Edge, Brave, Chrome, Chromium ou Firefox) para os cookies e tenta de novo sem cookies se o banco do navegador estiver ilegível. A miniatura do YouTube também ganhou uma imagem de reserva quando a capa principal não existe.

## English

YouTube downloads pasted into ADM no longer fail on PCs without Chrome: ADM uses the installed browser (Edge, Brave, Chrome, Chromium or Firefox) for cookies and retries without cookies when the browser store is unreadable. YouTube thumbnails also get a fallback image when the main cover does not exist.

## 简体中文

在没有 Chrome 的电脑上，粘贴到 ADM 的 YouTube 下载不再失败：ADM 会使用已安装的浏览器（Edge、Brave、Chrome、Chromium 或 Firefox）读取 Cookie，浏览器数据库无法读取时会不带 Cookie 重试。YouTube 缩略图在主封面不存在时也有备用图片。

---

# Apocalipse Download Manager 0.5.5 — Extensão 0.3.204

## Português do Brasil

Downloads do YouTube coladas no ADM não falham mais em PCs sem Chrome: o ADM usa o navegador instalado (Edge, Brave, Chrome, Chromium ou Firefox) para os cookies e tenta de novo sem cookies se o banco do navegador estiver ilegível. A miniatura do YouTube também ganhou uma imagem de reserva quando a capa principal não existe.

## English

YouTube downloads pasted into ADM no longer fail on PCs without Chrome: ADM uses the installed browser (Edge, Brave, Chrome, Chromium or Firefox) for cookies and retries without cookies when the browser store is unreadable. YouTube thumbnails also get a fallback image when the main cover does not exist.

## 简体中文

在没有 Chrome 的电脑上，粘贴到 ADM 的 YouTube 下载不再失败：ADM 会使用已安装的浏览器（Edge、Brave、Chrome、Chromium 或 Firefox）读取 Cookie，浏览器数据库无法读取时会不带 Cookie 重试。YouTube 缩略图在主封面不存在时也有备用图片。

---

# Apocalipse Download Manager 0.5.4 — Extensão 0.3.204

## Português do Brasil

As miniaturas dos downloads voltaram a aparecer na lista, em tamanho pequeno (46×26) para a janela compacta, e a da prévia do diálogo Adicionar download ficou menor.

## English

Download thumbnails show again in the list at a small size (46×26) for the compact window, and the preview thumbnail in the Add download dialog is smaller.

## 简体中文

下载缩略图重新显示在列表中，尺寸较小（46×26），适合紧凑窗口；“添加下载”对话框中的预览缩略图也变小了。

---

# Apocalipse Download Manager 0.5.3 — Extensão 0.3.204

## Português do Brasil

O yt-dlp agora é baixado e atualizado pelas versões nightly (yt-dlp-nightly-builds) em todas as plataformas: Windows, Linux e macOS.

## English

yt-dlp is now downloaded and updated from the nightly builds (yt-dlp-nightly-builds) on every platform: Windows, Linux and macOS.

## 简体中文

yt-dlp 现在在所有平台（Windows、Linux 和 macOS）上通过 nightly 构建（yt-dlp-nightly-builds）下载和更新。

---

# Apocalipse Download Manager 0.5.2 — Extensão 0.3.204

## Português do Brasil

O Apocalipse Link saiu de Configurações e agora fica na barra lateral, abaixo de Gravações. Ao clicar, ele abre na janela inteira.

## English

Apocalipse Link moved out of Settings into the sidebar, below Recordings. Clicking it opens the full-size window.

## 简体中文

Apocalipse Link 已从设置移至侧边栏的“录制”下方。点击后会打开全尺寸窗口。

---

# Apocalipse Download Manager 0.5.1 — Extensão 0.3.204

## Português do Brasil

Corrige a janela do Apocalipse Link (layout em três colunas, sem texto empilhado) e deixa na aba Link das Configurações apenas o botão para abrir a janela separada. Abrir o app pela bandeja ou por um link do navegador agora sempre usa o tamanho do IDM (980×620), centralizado.

## English

Fixes the Apocalipse Link window layout (three columns, no stacked text) and leaves only the "open in a separate window" button in the Settings Link tab. Opening the app from the tray or from a browser link now always uses the IDM size (980×620), centred.

## 简体中文

修复 Apocalipse Link 窗口布局（三栏，不再文字堆叠），设置中的 Link 标签页只保留“在单独窗口中打开”按钮。从托盘或浏览器链接打开应用时，始终使用 IDM 大小（980×620）并居中。

---

# Apocalipse Download Manager 0.5.0 — Extensão 0.3.204

## Português do Brasil

Nova janela compacta, do tamanho do IDM (980×620): fundo branco, texto preto e os temas foram removidos. Navegação: Downloads, Torrents, Gravações, Configurações, Doação e Sobre. Ferramentas, idioma, rede, extensão, Apocalipse Link e logs agora ficam em abas dentro de Configurações. Há um modo escuro opcional em Configurações > Geral. Cada download é uma linha densa, com barra azul (vermelha se falhar, verde ao concluir). A extensão também ficou branca com texto preto (popup e botões Baixar/Gravar), sem temas.

## English

New compact IDM-sized window (980×620): white background, black text, and themes are gone. Navigation: Downloads, Torrents, Recordings, Settings, Donate and About. Tools, language, network, extension, Apocalipse Link and logs now live in tabs inside Settings. An optional dark mode is in Settings > General. Every download is a dense single row with a blue progress bar (red on failure, green when completed). The extension is now white with black text too (popup and Download/Record buttons), with no themes.

## 简体中文

全新紧凑窗口，大小与 IDM 相同（980×620）：白底黑字，已移除主题。导航：下载、种子、录制、设置、捐赠、关于。工具、语言、网络、扩展、Apocalipse Link 和日志现在位于设置内的标签页。设置 > 常规中提供可选的深色模式。每个下载为一行紧凑显示，进度条为蓝色（失败为红色，完成为绿色）。扩展也改为白底黑字（弹窗以及下载/录制按钮），不再有主题。

---

# Apocalipse Download Manager 0.4.91 — Extensão 0.3.203

## Português do Brasil

O download pelo botão Baixar não envia mais o Referer da página quando o servidor só aceita o pedido sem ele (caso do `video.twimg.com`). O ícone do app passa a ser o "A" do Apocalipse, e o ícone da janela/barra de tarefas segue a cor do tema atual.

## English

Downloads from the Download button no longer send the page Referer when the server only accepts the request without it (the `video.twimg.com` case). The app icon is now the Apocalipse "A", and the window/taskbar icon follows the current theme colour.

## 简体中文

当服务器仅在不带 Referer 时才接受请求（如 `video.twimg.com`），下载按钮不再发送页面 Referer。应用图标改为 Apocalipse 的“A”，窗口/任务栏图标跟随当前主题颜色。

# Apocalipse Download Manager 0.4.90 — Extensão 0.3.203

## Português do Brasil

Inclui o XPI do Firefox 0.3.203 assinado pela Mozilla, com as mesmas correções de conexão e de overlay do Chrome e do Edge. O app é idêntico ao 0.4.89.

## English

Ships the Mozilla-signed Firefox XPI 0.3.203 with the same connection and overlay fixes as Chrome and Edge. The app is identical to 0.4.89.

## 简体中文

包含 Mozilla 已签名的 Firefox XPI 0.3.203，与 Chrome 和 Edge 拥有相同的连接与按钮修复。应用本身与 0.4.89 相同。

# Apocalipse Download Manager 0.4.89 — Extensão 0.3.203

## Português do Brasil

A ponte local atende cada conexão em uma thread própria, evitando que requisições lentas ou rajadas de diagnósticos atrasem o heartbeat da extensão. O idioma salvo no `settings.json` é restaurado na abertura, como o tema. A extensão deixa de registrar cada vídeo de prévia ignorado a cada varredura e, no Chrome e no Edge, passa a ter ID fixo (`lfgkfogkggkgacahaidkbhggdolpojjf`). Firefox continua com o XPI assinado 0.3.202.

## English

The local bridge serves each connection on its own thread so slow requests or diagnostic bursts cannot delay the extension heartbeat. The language saved in `settings.json` is restored on startup, like the theme. The extension no longer reports every skipped preview video on every scan and now has a fixed ID on Chrome and Edge (`lfgkfogkggkgacahaidkbhggdolpojjf`). Firefox keeps the signed 0.3.202 XPI.

## 简体中文

本地桥为每个连接使用独立线程，避免缓慢请求或诊断请求激增延迟扩展心跳。启动时恢复 `settings.json` 中保存的语言（与主题一致）。扩展不再在每次扫描时上报每个被跳过的预览视频，并在 Chrome 和 Edge 上使用固定 ID（`lfgkfogkggkgacahaidkbhggdolpojjf`）。Firefox 继续使用已签名的 0.3.202 XPI。

# Apocalipse Download Manager 0.4.88 — Extensão 0.3.202

## Português do Brasil

Corrige playlists HLS sem `.m3u8` na URL (detectadas por Content-Type), o download de vídeo errado em páginas com vários vídeos de mesma duração, o botão Baixar nos YouTube Shorts e a exportação de gravações repetidas (`título.recording (1).webm`), agora com mensagem de erro visível. Após um 403 por impressão digital TLS, o yt-dlp é repetido uma vez imitando um navegador. A verificação de manifesto assinado das ferramentas foi ligada ao instalador e só é aplicada depois que uma chave pública for cadastrada (`docs/tool-update-signing.md`). Extensão 0.3.202 com XPI assinado.

## English

Fixes HLS playlists without `.m3u8` in the URL (detected by Content-Type), wrong-video downloads on pages with several equal-length videos, the Download button on YouTube Shorts and export of repeated recordings (`title.recording (1).webm`), now with a visible error message. After a 403 caused by TLS fingerprinting, yt-dlp is retried once impersonating a browser. Signed-manifest verification for tools is wired into the installer and enforced only once a public key is configured (`docs/tool-update-signing.md`). Extension 0.3.202 with the signed XPI.

## 简体中文

修复 URL 中不含 `.m3u8` 的 HLS 播放列表（按 Content-Type 检测）、多个等长视频页面下载错误视频、YouTube Shorts 下载按钮缺失，以及重复录制（`标题.recording (1).webm`）无法导出的问题，并显示错误提示。遇到因 TLS 指纹导致的 403 时，yt-dlp 会模拟浏览器重试一次。工具的已签名清单校验已接入安装器，添加受信任公钥后才强制执行（`docs/tool-update-signing.md`）。扩展 0.3.202，含已签名 XPI。

# Apocalipse Download Manager 0.4.85 — Extensão 0.3.191

## Português do Brasil

A extensão 0.3.191 aplica à reconexão automática a recuperação do processo de captura já usada pelo botão Conectar, mantendo o token salvo. Também recupera quando o ADM fica disponível depois de abrir o popup. Chrome, Edge e Firefox usam o A azul moderno do tray. Firefox inclui o XPI assinado fornecido pelo mantenedor. A correção do tema da versão 0.4.84 permanece incluída.

## English

Extension 0.3.191 applies the Connect button's worker recovery to automatic reconnection, preserving the stored token, including when ADM becomes available after opening the popup. Chrome, Edge and Firefox use the modern blue A tray icon. Firefox includes the maintainer-supplied signed XPI. The 0.4.84 theme persistence fix remains included.

## 简体中文

扩展 0.3.191 在自动重新连接时使用连接按钮已有的捕获进程恢复逻辑，保留已保存的令牌，并在打开弹窗后 ADM 恢复可用时尝试恢复。Chrome、Edge 和 Firefox 使用托盘的现代蓝色 A 图标。Firefox 包含维护者提供的已签名 XPI。继续包含 0.4.84 的主题保存修复。


# Apocalipse Download Manager 0.4.84 — extensão / extension / 扩展 0.3.190

## 0.4.84 — 2026-10-03

- PT-BR: Corrige a restauração do tema ao iniciar: o tema salvo em settings.json prevalece sobre a memória da janela. Validado pelo usuário após reiniciar o Windows com a extensão existente. A extensão 0.3.190 permanece inalterada.
- EN: Restore the persisted desktop theme at startup instead of overwriting it with a missing or stale webview cache. User-validated after a Windows restart with the existing extension. Browser extension 0.3.190 is unchanged.
- 简体中文：启动时恢复已保存的桌面主题，避免窗口缓存缺失或过期时覆盖配置。用户已在 Windows 重启后使用现有扩展验证。浏览器扩展 0.3.190 保持不变。

# Apocalipse Download Manager 0.4.79 — extensão / extension / 扩展 0.3.189

## 0.4.79 — 2026-10-01

- Direct audio analysis offers post-download FFmpeg conversion; MP4 retains its existing options without the extra control.
- Optional authenticated QUIC receives in Link, extra-path attempts, transfer progress/cancellation and HTTPS fallback.
- Explicit RFC 9842 dictionary downloads in Tools and bounded MoQ object capture in Recordings, with three-language controls.
- Existing files are preserved by the new transports and direct-audio conversion. MARS remains research.
- General-log health, queue/settings persistence failures and extension transport/storage health are now visible in diagnostics and exports. Caught UI errors retain trace correlation; JSON and quoted secrets are sanitized.
- Browser extension updated to 0.3.189. The Firefox package in this release is the Mozilla-signed XPI supplied by the maintainer (SHA-256 `06c39c075b04a81fb2db53338a5a074d424c60e74beff92497b6d6d69e58c78e`).


## Português do Brasil

> [!IMPORTANT]
> **Baixe o novo Apocalipse Download Manager 0.4.78, instale a extensão 0.3.188 e atualize o aria2 em Ferramentas para usufruir dos benefícios.**

Esta versão sai de uma auditoria completa de código, revisada linha a linha e com toda a suíte de testes (Rust e navegador) rodada e confirmada antes da publicação. Corrige vários bugs reais de perda de dados e de comportamento silenciosamente incorreto:

- `queue.json` e `settings.json` agora são gravados de forma atômica (arquivo temporário + `rename`); um travamento no meio da escrita já apagou a fila de downloads e as regras de host no passado — isso não acontece mais, e um arquivo corrompido é posto de lado (`.corrupt-<hora>`) em vez de silenciosamente virar um estado vazio.
- Upload pelo Apocalipse Link (painel móvel, porta 17655): uma conexão interrompida no meio não destrói mais o arquivo original; o corpo da requisição agora tem limite de 1 MiB antes de ser lido na memória, e conexões ociosas não autenticadas têm tempo limite.
- Um mirror fora do ar não descarta mais os outros mirrors saudáveis já confirmados na mesma busca.
- Downloads HTTP com mirrors ou SHA-256 esperado agora usam o motor nativo em vez do aria2, que ignorava os dois silenciosamente e mesmo assim marcava a tarefa como concluída.
- A verificação de SHA-256 não sobrescreve mais o hash esperado com o hash de um arquivo corrompido (o que fazia a próxima checagem "passar" contra o mesmo arquivo ruim).
- "Remover do disco" não apaga mais arquivos de mídia de mesmo nome que não têm relação com a tarefa (ex.: remover um download HTTP comum não varre mais `.mp3/.flac/...` do usuário).
- Extração automática de arquivos não sobrescreve mais uma pasta existente com o mesmo nome.
- Correção de um bug introduzido numa versão anterior: a detecção de erro 429 (limite de taxa) usava busca de texto e podia disparar em falso por um nome de arquivo ou contagem de bytes contendo "429"; agora verifica o status HTTP real.
- Pacotes Windows, Linux tar.gz/AppImage e macOS são x64; Firefox inclui o XPI assinado pela Mozilla fornecido pelo mantenedor.

## English

> [!IMPORTANT]
> **Download the new Apocalipse Download Manager 0.4.78, install browser extension 0.3.188, and update aria2 in Tools to benefit from these improvements.**

This release comes from a full code audit, reviewed line by line, with the entire test suite (Rust and browser) re-run and confirmed before publishing. It fixes several real data-loss bugs and silently-incorrect behavior:

- `queue.json` and `settings.json` are now written atomically (temp file + rename); a crash mid-write used to permanently erase the download queue and host rules — that can no longer happen, and a corrupted file is set aside (`.corrupt-<timestamp>`) instead of silently becoming empty default state.
- Apocalipse Link uploads (mobile panel, port 17655): a connection interrupted mid-upload no longer destroys the original file; the request body is now capped at 1 MiB before being buffered, and unauthenticated idle connections now time out.
- A single unreachable mirror no longer discards the other healthy mirrors already confirmed in the same probe.
- HTTP downloads with mirrors or an expected SHA-256 now use the native engine instead of aria2, which silently ignored both and still marked the task Completed.
- SHA-256 verification no longer overwrites the expected hash with a corrupted file's own digest (which used to make the next check "pass" against the same bad file).
- "Remove from disk" no longer deletes unrelated same-named media files (e.g. removing a plain HTTP download no longer sweeps the user's own `.mp3`/`.flac`/etc.).
- Automatic archive extraction no longer overwrites an existing folder with the same name.
- Fixed a bug introduced in an earlier release: 429 (rate limit) detection used plain text matching and could false-trigger on a filename or byte count containing "429"; it now checks the real HTTP status.
- Windows, Linux tar.gz/AppImage and macOS packages are x64; Firefox includes the supplied Mozilla-signed XPI.

## 简体中文

> [!IMPORTANT]
> **请下载新版 Apocalipse Download Manager 0.4.78，安装浏览器扩展 0.3.188，并在"工具"中更新 aria2，以享受这些改进。**

此版本基于一次完整的代码审计：逐行审查，并在发布前重新运行并确认了全部测试套件（Rust 与浏览器端）。修复了多个真实存在的数据丢失问题和静默的错误行为：

- `queue.json` 和 `settings.json` 现在以原子方式写入（临时文件 + 重命名）；以前在写入过程中崩溃会永久清空下载队列和主机规则——现在不会再发生，损坏的文件会被重命名保留（`.corrupt-<时间戳>`），而不是被静默替换为空的默认状态。
- Apocalipse Link 上传（移动端面板，17655 端口）：上传中途连接中断不再破坏原始文件；请求体在缓冲前现有 1 MiB 的大小限制，未认证的空闲连接现在会超时断开。
- 单个失效的镜像不再导致同一次探测中已确认健康的其他镜像被一并丢弃。
- 带有镜像或预期 SHA-256 的 HTTP 下载现在改用原生引擎，而不是会静默忽略这两项、却仍将任务标记为已完成的 aria2。
- SHA-256 校验不再用损坏文件自身的摘要覆盖预期哈希（这曾导致下一次校验对同一个坏文件"通过"）。
- "从磁盘删除"不再删除与任务无关的同名媒体文件（例如删除普通 HTTP 下载不会再清除用户自己的 `.mp3`/`.flac` 等文件）。
- 自动解压不再覆盖已存在的同名文件夹。
- 修复了早期版本引入的一个缺陷：429（限速）检测此前使用纯文本匹配，可能因文件名或字节计数中含有 "429" 而误触发；现在改为检查真实的 HTTP 状态码。
- Windows、Linux tar.gz/AppImage 和 macOS 软件包均为 x64；Firefox 包含维护者提供的 Mozilla 签名 XPI。

[Histórico anterior / Previous releases / 历史版本](https://github.com/linuxhell/apocalipse-download-manager/releases)
