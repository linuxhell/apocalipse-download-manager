#!/usr/bin/env python3
"""Generates the static pages (en, pt-BR, zh-CN). Run: python3 website/build.py"""
import base64
import xml.etree.ElementTree as ET
import json
import re
import shutil
from io import BytesIO
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import html
import os
from pathlib import Path

# ---- Fill these in and run again ----
GA_ID = ""          # Google Analytics 4 measurement ID, e.g. "G-XXXXXXXXXX"
GOOGLE_VERIFY = ""  # Search Console "HTML tag" verification code
# -------------------------------------
BASE = "https://linuxhell.github.io/apocalipse-download-manager/"
REPO = "https://github.com/linuxhell/apocalipse-download-manager"
DL = REPO + "/releases/latest/download/"
# Donation link, set by the repository owner as the Actions variable DONATE_URL
DONATE_URL = os.environ.get("DONATE_URL", "").strip()
ROOT = Path(__file__).parent
LANGS = [("en", "", "English"), ("pt-BR", "pt-br/", "Português (BR)"), ("zh-CN", "zh-cn/", "简体中文")]

T = {
"en": dict(
 readme="README.en.md",
 title="Apocalipse Download Manager | Free portable download manager",
 desc="Download Apocalipse for Windows, Linux or macOS. Resume interrupted transfers, select torrent files and save videos with Chrome, Edge or Firefox.",
 h1="Manage downloads.<br>Resume interrupted transfers.", sub="Apocalipse Download Manager is free, open source and portable. Keep direct downloads, torrents and videos in one queue on Windows, Linux or macOS.",
 get="Download free", code="View source", shot="Apocalipse Download Manager download list",
 feat="Features", features=[
 ("Fast and resumable","HTTP/HTTPS with multiple connections, mirrors, automatic HTTP/3 and integrity checks."),
 ("Torrents and ED2K","Open a torrent or magnet link, select the files you want and preview video while it downloads. ED2K/Kad is also supported."),
 ("Browser video capture","Extensions for Chrome, Edge and Firefox, with yt-dlp, HLS and FFmpeg support."),
 ("Media converter","Convert images, audio and video with FFmpeg without overwriting the original."),
 ("Apocalipse Link","Transfer files directly between your computers using authenticated connections with Apocalipse Link."),
 ("Your language","Interface in English, Brazilian Portuguese and Simplified Chinese, with several themes.")],
 down="Download", latest="App links point to the latest release on GitHub.", portable="Portable ZIP",
 ext="Browser extensions", start="How to install Apocalipse", steps=[
 "Choose the x64 package for your computer. Extract the ZIP or tar.gz before opening the app. On Linux, you can also download the AppImage and give it permission to run.",
 "To send downloads from Chrome or Edge, extract the extension ZIP into a folder you will keep. Open <b>Extensions</b>, enable <b>Developer mode</b> and choose <b>Load unpacked</b>. Select the folder containing manifest.json.",
 "In Firefox, open the signed XPI with Firefox and confirm installation. Keep the desktop app open while using the extension.",
 "For video downloads, open <b>Tools</b> in Apocalipse and install or update yt-dlp and FFmpeg. Refresh any tabs that were open before you installed the extension."],
 faq_title="Frequently asked questions", faq=[
 ["Can I use Apocalipse without a browser extension?", "Yes. Paste a direct link into the desktop app to start a download. The extension adds controls to the browser and can send links to the app."],
 ["Why does a download sometimes restart from the beginning?", "Resuming an HTTP download depends on whether the server accepts requests for part of the file. Keep the partial file in place and check that the link has not expired."],
 ["How do I download a video with sound from an X profile?", "Open the desktop app and click Download on the video. If the extension asks for a link, choose Share → Copy link on that post. The post URL lets yt-dlp find separate audio and video tracks for FFmpeg to combine."],
 ["Which Linux package should I choose?", "Use the AppImage if you prefer a single executable. Choose tar.gz if you want to unpack the application into a folder."]],
 sums="Verify your download (SHA256SUMS)", donate="Support the project", issues="Report a problem",
 consent="May we use Google Analytics cookies to count visits?", yes="Accept", no="Decline"),
"pt-BR": dict(
 readme="README.md",
 title="Apocalipse Download Manager | Gerenciador de downloads grátis",
 desc="Baixe o Apocalipse para Windows, Linux ou macOS. Retome downloads, selecione arquivos de torrents e baixe vídeos pelo Chrome, Edge ou Firefox.",
 h1="Organize seus downloads.<br>Retome de onde parou.", sub="O Apocalipse Download Manager reúne arquivos, torrents e vídeos em uma só fila. É gratuito, portátil e de código aberto para Windows, Linux e macOS.",
 get="Baixar grátis", code="Ver código-fonte", shot="Lista de downloads do Apocalipse Download Manager",
 feat="Recursos", features=[
 ("Rápido e com retomada","HTTP/HTTPS com várias conexões, espelhos, HTTP/3 automático e verificação de integridade."),
 ("Torrents e ED2K","Abra um torrent ou link magnet, escolha os arquivos e veja uma prévia do vídeo durante o download. O ADM também aceita ED2K/Kad."),
 ("Captura de vídeo","Extensões para Chrome, Edge e Firefox, com suporte a yt-dlp, HLS e FFmpeg."),
 ("Conversor de mídia","Converta imagens, áudio e vídeo com FFmpeg sem sobrescrever o original."),
 ("Apocalipse Link","Envie arquivos de um computador para outro usando uma conexão autenticada pelo Apocalipse Link."),
 ("No seu idioma","Interface em português do Brasil, inglês e chinês simplificado, com vários temas.")],
 down="Download", latest="Os links do aplicativo apontam para a versão mais recente no GitHub.", portable="ZIP portátil",
 ext="Extensões de navegador", start="Como instalar o Apocalipse", steps=[
 "Escolha o pacote x64 do seu sistema. Extraia o ZIP ou tar.gz antes de abrir o aplicativo. No Linux, você também pode baixar o AppImage e dar permissão de execução ao arquivo.",
 "Para enviar downloads pelo Chrome ou Edge, extraia o ZIP da extensão em uma pasta permanente. Abra <b>Extensões</b>, ative o <b>Modo do desenvolvedor</b> e clique em <b>Carregar sem compactação</b>. Selecione a pasta que contém o arquivo manifest.json.",
 "No Firefox, abra o XPI assinado pela Mozilla e confirme a instalação. Mantenha o aplicativo aberto ao usar a extensão.",
 "Para baixar vídeos, abra <b>Ferramentas</b> no Apocalipse e instale ou atualize o yt-dlp e o FFmpeg. Recarregue as abas que já estavam abertas antes de instalar a extensão."],
 faq_title="Perguntas frequentes", faq=[
 ["Posso usar o Apocalipse sem instalar a extensão?", "Sim. Cole um link direto no aplicativo para iniciar o download. A extensão acrescenta botões ao navegador e permite enviar links ao Apocalipse."],
 ["Por que alguns downloads recomeçam do zero?", "A retomada de um download HTTP depende de o servidor aceitar pedidos de partes do arquivo. Mantenha o arquivo parcial na pasta original e confira se o link ainda é válido."],
 ["Como baixar um vídeo com áudio no perfil do X?", "Com o Apocalipse aberto, clique em Baixar sobre o vídeo. Se a extensão pedir o endereço, escolha Compartilhar → Copiar link na publicação. Com esse link, o yt-dlp pode localizar as faixas de vídeo e áudio para o FFmpeg reuni-las no mesmo arquivo."],
 ["Qual pacote devo baixar no Linux?", "Escolha o AppImage se preferir um único executável. Use o tar.gz se quiser extrair o aplicativo em uma pasta."]],
 sums="Verificar o download (SHA256SUMS)", donate="Apoiar o projeto", issues="Relatar um problema",
 consent="Podemos usar cookies do Google Analytics para contar as visitas?", yes="Aceitar", no="Recusar"),
"zh-CN": dict(
 readme="README.zh-CN.md",
 title="Apocalipse Download Manager | 免费开源下载管理器",
 desc="下载适用于 Windows、Linux 和 macOS 的 Apocalipse。支持断点续传、选择种子文件，并可通过 Chrome、Edge 和 Firefox 扩展下载视频。",
 h1="集中管理下载任务<br>从中断处继续下载", sub="Apocalipse Download Manager 是一款免费、开源的便携式下载管理器。您可以在 Windows、Linux 和 macOS 上通过同一个队列管理普通文件、种子和视频下载。",
 get="免费下载", code="查看源代码", shot="Apocalipse Download Manager 下载列表",
 feat="功能特点", features=[
 ("高速与断点续传","HTTP/HTTPS 多连接下载、镜像源、自动 HTTP/3 和完整性校验。"),
 ("种子与 ED2K","打开种子文件或磁力链接，选择需要的文件，在下载过程中预览视频。也支持 ED2K/Kad。"),
 ("浏览器视频捕获","提供 Chrome、Edge 和 Firefox 扩展，支持 yt-dlp、HLS 和 FFmpeg。"),
 ("媒体转换器","使用 FFmpeg 转换图片、音频和视频，不覆盖原文件。"),
 ("Apocalipse Link","通过 Apocalipse Link 验证连接，在自己的电脑之间传输文件。"),
 ("多语言界面","支持简体中文、英语和巴西葡萄牙语界面，并提供多种主题。")],
 down="下载", latest="应用下载链接指向 GitHub 上的最新版本。", portable="便携版 ZIP",
 ext="浏览器扩展", start="如何安装 Apocalipse", steps=[
 "选择适合您系统的 x64 软件包。先解压 ZIP 或 tar.gz，再打开应用。Linux 用户也可以下载 AppImage 并授予文件执行权限。",
 "如需在 Chrome 或 Edge 中使用扩展，请将扩展 ZIP 解压到长期保留的文件夹。在<b>扩展程序</b>页面开启<b>开发者模式</b>，点击<b>加载已解压的扩展程序</b>，然后选择包含 manifest.json 的文件夹。",
 "使用 Firefox 打开经 Mozilla 签名的 XPI 文件并确认安装。使用扩展时请保持桌面应用运行。",
 "如需下载视频，请在 Apocalipse 的<b>工具</b>中安装或更新 yt-dlp 和 FFmpeg。安装扩展后，请刷新之前打开的标签页。"],
 faq_title="常见问题", faq=[
 ["不安装浏览器扩展也能使用吗？", "可以。将直链粘贴到桌面应用中即可开始下载。安装扩展后，您还可以通过浏览器中的按钮将链接发送到应用。"],
 ["为什么有些下载会从头开始？", "HTTP 断点续传需要服务器支持分段请求。请保留原文件夹中已下载的部分，并确认链接仍然有效。"],
 ["如何在 X 个人主页上下载带声音的视频？", "打开 Apocalipse，点击视频上的下载按钮。如果扩展提示输入链接，请在对应帖子中选择分享 → 复制链接。yt-dlp 可以通过帖子链接查找独立的音轨和视频轨，再由 FFmpeg 合并为一个文件。"],
 ["Linux 用户应选择哪个软件包？", "如果希望直接运行单个文件，请选择 AppImage。如果希望将应用解压到文件夹，请选择 tar.gz。"]],
 sums="校验下载文件 (SHA256SUMS)", donate="支持本项目", issues="反馈问题",
 consent="是否允许使用 Google Analytics Cookie 统计访问量？", yes="接受", no="拒绝"),
}

def btn(file, label, alt=False):
    return f'<a class="btn{" alt" if alt else ""}" href="{DL}{file}">{label}</a>'

def package_extensions():
    # Build direct links even when the GitHub API is unavailable or rate limited.
    source = ROOT.parent / "browser-extension"
    dest = ROOT / "downloads"
    dest.mkdir(exist_ok=True)
    version = json.loads((source / "manifest.json").read_text(encoding="utf-8"))["version"]
    chrome = dest / f"apocalipse-chrome-{version}.zip"
    with ZipFile(chrome, "w", ZIP_DEFLATED) as archive:
        for file in sorted(source.rglob("*")):
            if file.is_file() and not any(p.startswith(".") for p in file.relative_to(source).parts):
                archive.writestr(ZipInfo(file.relative_to(source).as_posix()), file.read_bytes(), ZIP_DEFLATED)
    shutil.copyfile(chrome, dest / f"apocalipse-edge-{version}.zip")

    # Preserve Mozilla's original bytes. Never serve an unsigned Firefox build.
    signed = ROOT.parent / "packaging" / "firefox"
    versions = set()
    for file in signed.glob("apocalipse-firefox-*.xpi*"):
        match = re.fullmatch(r"apocalipse-firefox-(\d+(?:\.\d+)*)\.xpi(?:\.b64\.part000)?", file.name)
        if match:
            versions.add(match[1])
    fx = max(versions, key=lambda v: tuple(map(int, v.split("."))))
    path = signed / f"apocalipse-firefox-{fx}.xpi"
    if path.exists():
        data = path.read_bytes()
    else:
        parts = sorted(signed.glob(path.name + ".b64.part*"))
        data = base64.b64decode(b"".join(part.read_bytes() for part in parts))
    with ZipFile(BytesIO(data)) as archive:
        manifest = json.loads(archive.read("manifest.json"))
        if (manifest["version"] != fx or archive.testzip()
                or manifest["browser_specific_settings"]["gecko"]["id"] != "apocalipse-download-manager@linuxhell"
                or "META-INF/mozilla.rsa" not in archive.namelist()):
            raise ValueError(f"Invalid Firefox package: {path.name}")
    (dest / path.name).write_bytes(data)
    return {"chrome": version, "edge": version, "firefox": fx}

versions = package_extensions()

def ext(browser, suffix, label):
    version = versions[browser]
    file = f"apocalipse-{browser}-{version}.{suffix}"
    return f'<a class="btn alt" href="{BASE}downloads/{file}" download="{file}">{label} {version}</a>'

def page(code, path, t):
    up = "../" if path else ""
    alts = "".join(f'<link rel="alternate" hreflang="{c}" href="{BASE}{p}">' for c, p, _ in LANGS)
    alts += f'<link rel="alternate" hreflang="x-default" href="{BASE}">'
    switch = "".join(f'<a href="{up + p or "./"}" hreflang="{c}" lang="{c}"{" aria-current=page" if c == code else ""}>{n}</a>' for c, p, n in LANGS)
    verify = f'<meta name="google-site-verification" content="{GOOGLE_VERIFY}">' if GOOGLE_VERIFY else ""
    consent = f'<div id="consent" data-ga="{GA_ID}" hidden>{t["consent"]}<br><button data-a="yes">{t["yes"]}</button><button data-a="no">{t["no"]}</button></div>' if GA_ID else ""
    f = "apocalipse-download-manager-"
    cards = "".join(f'<div class="card"><h3>{a}</h3><p>{b}</p></div>' for a, b in t["features"])
    steps = "".join(f"<li>{s}</li>" for s in t["steps"])
    faq = "".join(
        f"<details><summary>{html.escape(question)}</summary><p>{html.escape(answer)}</p></details>"
        for question, answer in t["faq"]
    )
    app = {
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        "@id": BASE + "#app",
        "name": "Apocalipse Download Manager",
        "url": BASE + path,
        "description": t["desc"],
        "applicationCategory": "UtilitiesApplication",
        "operatingSystem": ["Windows", "Linux", "macOS"],
        "inLanguage": [lang for lang, _, _ in LANGS],
        "isAccessibleForFree": True,
        "offers": {"@type": "Offer", "price": 0, "priceCurrency": "USD"},
        "screenshot": BASE + "assets/screenshot.png",
        "license": "https://www.gnu.org/licenses/gpl-3.0.html",
    }
    structured = json.dumps(app, ensure_ascii=False).replace("<", r"\u003c")
    donate = html.escape(DONATE_URL if DONATE_URL.startswith("https://") else f"{REPO}/blob/main/{t['readme']}")
    return f'''<!doctype html>
<html lang="{code}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{t["title"]}</title><meta name="description" content="{t["desc"]}">{verify}
<link rel="canonical" href="{BASE}{path}">{alts}
<script type="application/ld+json">{structured}</script>
<meta property="og:type" content="website"><meta property="og:title" content="{t["title"]}"><meta property="og:description" content="{t["desc"]}">
<meta property="og:url" content="{BASE}{path}"><meta property="og:image" content="{BASE}assets/og.png"><meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="{up}assets/favicon.png"><link rel="stylesheet" href="{up}assets/style.css"></head><body>
<header><nav class="wrap"><a class="brand" href="./"><img src="{up}assets/favicon.png" alt="" width="32" height="32">Apocalipse Download Manager</a><div class="langs">{switch}</div></nav></header>
<main>
<div class="hero"><img src="{up}assets/logo.png" alt="" width="150" height="150"><h1>{t["h1"]}</h1><p class="sub">{t["sub"]}</p>
<a class="btn" href="#download">{t["get"]}</a> <a class="btn alt" href="{REPO}">{t["code"]}</a><p class="small">Windows · Linux · macOS · GPL-3.0</p></div>
<div class="wrap">
<img class="shot" src="{up}assets/screenshot.png" alt="{t["shot"]}" width="980" height="620">
<section><h2>{t["feat"]}</h2><div class="grid">{cards}</div></section>
<section id="download"><h2>{t["down"]}</h2><div class="grid">
<div class="card" id="windows"><h3>Windows</h3><p>x64</p>{btn(f+"windows-x64-portable.zip", t["portable"])}</div>
<div class="card" id="linux"><h3>Linux</h3><p>x64</p>{btn(f+"linux-x64.AppImage", "AppImage")}{btn(f+"linux-x64-portable.tar.gz", "tar.gz", True)}</div>
<div class="card" id="macos"><h3>macOS</h3><p>Intel (x64)</p>{btn(f+"macos-x64-portable.zip", t["portable"])}</div></div>
<p class="small center">{t["latest"]} <a href="{DL}SHA256SUMS.txt">{t["sums"]}</a></p>
<div class="center card" style="margin-top:20px"><h3>{t["ext"]}</h3>{ext("chrome","zip","Chrome")}{ext("edge","zip","Edge")}{ext("firefox","xpi","Firefox")}</div></section>
<section id="install"><h2>{t["start"]}</h2><ol>{steps}</ol></section>
<section class="faq" id="faq"><h2>{t["faq_title"]}</h2>{faq}</section>
<section class="center"><h2>{t["donate"]}</h2><a class="btn" href="{donate}">PayPal</a></section>
</div></main>
<footer><a href="{REPO}">GitHub</a> · <a href="{REPO}/issues">{t["issues"]}</a> · <a href="{donate}">{t["donate"]}</a> · GPL-3.0-or-later</footer>
{consent}<script src="{up}assets/site.js"></script></body></html>
'''

for code, path, _ in LANGS:
    (ROOT / path).mkdir(exist_ok=True)
    (ROOT / path / "index.html").write_text(page(code, path, T[code]), encoding="utf-8")

# Update a page's date only when its visible content changes, never on rebuild.
LASTMOD = {"en": "2026-12-21", "pt-BR": "2026-12-21", "zh-CN": "2026-12-21"}
XHTML = "http://www.w3.org/1999/xhtml"
ET.register_namespace("xhtml", XHTML)
sitemap = ET.Element("urlset", xmlns="http://www.sitemaps.org/schemas/sitemap/0.9")
alternates = [(code, path) for code, path, _ in LANGS] + [("x-default", "")]
for code, path, _ in LANGS:
    url = ET.SubElement(sitemap, "url")
    ET.SubElement(url, "loc").text = BASE + path
    ET.SubElement(url, "lastmod").text = LASTMOD[code]
    for lang, target in alternates:
        ET.SubElement(url, f"{{{XHTML}}}link", rel="alternate", hreflang=lang, href=BASE + target)
ET.indent(sitemap)
ET.ElementTree(sitemap).write(ROOT / "sitemap.xml", encoding="utf-8", xml_declaration=True)
