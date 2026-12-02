# Apocalipse Download Manager 0.9.2

## Português brasileiro

- Integra o Nibiru Xtreme 0.3.2, fixado à revisão exata `4854eaea959b0e317abff5f3ec8fae6f95492a47` durante a validação desta versão.
- Metalink v4/v3 preserva hashes completos e por blocos, tamanho e espelhos ordenados na fila persistente; a transferência usa o motor nativo, verifica o conteúdo e evita sobrescrever arquivos existentes.
- ED2K usa a recuperação AICH e a descoberta Source Exchange do motor, com registro de recuperação no diagnóstico. O teste independente do motor usa aMule real.
- A remoção de tarefas Metalink usa a limpeza validada do staging do motor e preserva arquivos concluídos, dados de outras tarefas e arquivos desconhecidos.
- Mantém as extensões Chrome/Edge e Firefox 0.3.217. A publicação exige os testes e os pacotes aprovados para Windows, Linux e macOS Intel.

Metalink com URLs privadas assinadas persistidas e DNS personalizado não é suportado por esta integração; a fila falha de forma explícita em vez de ignorar a restrição. WebDAV completo e outras funções ED2K/Kad avançadas continuam em desenvolvimento.

## English

- Integrates Nibiru Xtreme 0.3.2, pinned to the exact validated engine revision. Native Metalink v4/v3 keeps full-file/piece hashes, file size and ordered mirrors in the persistent queue, validates payloads and avoids overwriting existing files.
- ED2K uses AICH recovery and source exchange, including diagnostic recovery events. Independent engine interoperability tests use real aMule.
- Metalink task cleanup delegates to the engine's ownership-checked staging cleanup, preserving completed payloads, retained tasks and unrelated files.
- Browser extensions remain at 0.3.217; Windows, Linux and Intel macOS packaging and validation are required for release. Persisted private signed mirror URLs and custom DNS are not supported by this Metalink integration.

## 简体中文

- 集成 Nibiru Xtreme 0.3.2，固定至经过验证的引擎提交。Metalink v4/v3 持久队列保留完整文件及分块哈希、大小与镜像顺序，使用原生引擎验证内容，避免覆盖已有文件。
- ED2K 使用 AICH 恢复与来源交换，并记录恢复事件。引擎使用真实 aMule 进行独立互操作测试。
- Metalink 暂存清理由引擎检查所有权，保留已完成文件、其他任务及无关文件。
- 浏览器扩展保持 0.3.217，发布须通过 Windows、Linux 与 Intel macOS 打包验证。此集成不支持持久化私有签名镜像 URL 与自定义 DNS。
