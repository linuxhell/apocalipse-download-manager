# Apocalipse Download Manager 0.10.0

## Português brasileiro

- **Vídeos DASH (`.mpd`) e Smooth Streaming (`.ism`):** o ADM agora baixa esses formatos com vídeo e áudio, e a extensão os detecta nas páginas.
- **"Visualizar" corrigido em HLS:** no VLC, a prévia podia começar perto do fim da parte baixada, ou não tocar com o download pausado. Agora ela começa do início, permite avançar e espera as partes que ainda não chegaram. Com o download pausado, toca o que já baixou. Depois de retomar o download, clique em "Visualizar" de novo.
- **DRM:** em vídeos DASH e Smooth Streaming protegidos, o ADM avisa e não baixa, em vez de entregar um arquivo que não toca.
- Extensões Chrome, Edge e Firefox 0.3.221: além de DASH e Smooth Streaming, elas não alteram mais páginas XML.
- Limitação: em Smooth Streaming não é possível baixar só o áudio.

## English

- **DASH (`.mpd`) and Smooth Streaming (`.ism`) videos:** ADM now downloads these formats with video and audio, and the extension detects them on web pages.
- **"Preview" fixed for HLS:** in VLC, the preview could start near the end of the downloaded part, or not play while the download was paused. It now starts at the beginning, lets you seek, and waits for parts that have not arrived yet. While paused, it plays what is already downloaded. After resuming the download, click "Preview" again.
- **DRM:** for protected DASH and Smooth Streaming videos, ADM tells you and does not download, instead of leaving a file that does not play.
- Chrome, Edge and Firefox extensions 0.3.221: besides DASH and Smooth Streaming, they no longer change XML pages.
- Limitation: audio-only download is not available for Smooth Streaming.

## 简体中文

- **DASH（`.mpd`）和 Smooth Streaming（`.ism`）视频：**ADM 现在可以下载这些格式的视频和音频，扩展也能在网页中识别它们。
- **修复 HLS"预览"：**在 VLC 中，预览可能从已下载部分的末尾附近开始，或在下载暂停时无法播放。现在从头开始播放，可以拖动进度，并等待尚未到达的分段。暂停时播放已下载的部分。恢复下载后，请再次点击"预览"。
- **DRM：**对于受保护的 DASH 和 Smooth Streaming 视频，ADM 会提示并停止下载，不再留下无法播放的文件。
- Chrome、Edge 和 Firefox 扩展 0.3.221：除支持 DASH 和 Smooth Streaming 外，不再修改 XML 页面。
- 限制：Smooth Streaming 不支持仅下载音频。
