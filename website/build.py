#!/usr/bin/env python3
"""Generates the static pages (en, pt-BR, zh-CN). Run: python3 website/build.py"""
import base64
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
 title="Apocalipse Download Manager – Free download manager for Windows, Linux and macOS",
 desc="Free, open source, portable download manager with resumable multi-connection downloads, torrents, browser video capture and conversion.",
 h1="Download anything.<br>Resume with ease.", sub="Apocalipse Download Manager is a free, open source and portable download manager for Windows, Linux and macOS.",
 get="Download free", code="View source", shot="Apocalipse Download Manager download list",
 feat="Features", features=[
 ("Fast and resumable","HTTP/HTTPS with multiple connections, mirrors, automatic HTTP/3 and integrity checks."),
 ("Torrents and ED2K","Native torrents, magnet links and ED2K/Kad, with file selection and video preview."),
 ("Browser video capture","Extensions for Chrome, Edge and Firefox, with yt-dlp, HLS and FFmpeg support."),
 ("Media converter","Convert images, audio and video with FFmpeg without overwriting the original."),
 ("Apocalipse Link","Authenticated file transfers between your own computers."),
 ("Your language","Interface in English, Brazilian Portuguese and Simplified Chinese, with several themes.")],
 down="Download", latest="App links point to the latest release on GitHub.", portable="Portable ZIP",
 ext="Browser extensions", start="Get started", steps=[
 "Download and extract the package for your system, then open the app. For the Linux AppImage, mark it as executable first.",
 "Install the browser extension. Chrome/Edge: extract the ZIP, enable developer mode and use <b>Load unpacked</b>. Firefox: open the XPI file.",
 "Open <b>Tools</b> in the app to install yt-dlp and FFmpeg."],
 sums="Verify your download (SHA256SUMS)", donate="Support the project", issues="Report a problem",
 consent="May we use Google Analytics cookies to count visits?", yes="Accept", no="Decline"),
"pt-BR": dict(
 readme="README.md",
 title="Apocalipse Download Manager – Gerenciador de downloads grátis para Windows, Linux e macOS",
 desc="Gerenciador de downloads grátis, de código aberto e portátil, com retomada e várias conexões, torrents, captura de vídeo no navegador e conversão.",
 h1="Baixe de tudo.<br>Retome com facilidade.", sub="O Apocalipse Download Manager é um gerenciador de downloads grátis, de código aberto e portátil para Windows, Linux e macOS.",
 get="Baixar grátis", code="Ver código-fonte", shot="Lista de downloads do Apocalipse Download Manager",
 feat="Recursos", features=[
 ("Rápido e com retomada","HTTP/HTTPS com várias conexões, espelhos, HTTP/3 automático e verificação de integridade."),
 ("Torrents e ED2K","Torrents nativos, links magnet e ED2K/Kad, com seleção de arquivos e prévia de vídeo."),
 ("Captura de vídeo","Extensões para Chrome, Edge e Firefox, com suporte a yt-dlp, HLS e FFmpeg."),
 ("Conversor de mídia","Converta imagens, áudio e vídeo com FFmpeg sem sobrescrever o original."),
 ("Apocalipse Link","Transferências autenticadas de arquivos entre os seus computadores."),
 ("No seu idioma","Interface em português do Brasil, inglês e chinês simplificado, com vários temas.")],
 down="Download", latest="Os links do aplicativo apontam para a versão mais recente no GitHub.", portable="ZIP portátil",
 ext="Extensões de navegador", start="Como começar", steps=[
 "Baixe e extraia o pacote do seu sistema e abra o aplicativo. No Linux, marque o AppImage como executável antes.",
 "Instale a extensão. Chrome/Edge: extraia o ZIP, ative o modo de desenvolvedor e use <b>Carregar sem compactação</b>. Firefox: abra o arquivo XPI.",
 "Abra <b>Ferramentas</b> no aplicativo para instalar o yt-dlp e o FFmpeg."],
 sums="Verificar o download (SHA256SUMS)", donate="Apoiar o projeto", issues="Relatar um problema",
 consent="Podemos usar cookies do Google Analytics para contar as visitas?", yes="Aceitar", no="Recusar"),
"zh-CN": dict(
 readme="README.zh-CN.md",
 title="Apocalipse Download Manager – 适用于 Windows、Linux 和 macOS 的免费下载管理器",
 desc="免费、开源、便携的下载管理器：多连接断点续传、种子下载、浏览器视频捕获和格式转换。",
 h1="想下就下<br>轻松续传", sub="Apocalipse Download Manager 是一款免费、开源、便携的下载管理器，支持 Windows、Linux 和 macOS。",
 get="免费下载", code="查看源代码", shot="Apocalipse Download Manager 下载列表",
 feat="功能特点", features=[
 ("高速与断点续传","HTTP/HTTPS 多连接下载、镜像源、自动 HTTP/3 和完整性校验。"),
 ("种子与 ED2K","原生支持种子、磁力链接和 ED2K/Kad，可选择文件并预览视频。"),
 ("浏览器视频捕获","提供 Chrome、Edge 和 Firefox 扩展，支持 yt-dlp、HLS 和 FFmpeg。"),
 ("媒体转换器","使用 FFmpeg 转换图片、音频和视频，不覆盖原文件。"),
 ("Apocalipse Link","在您自己的电脑之间进行经过身份验证的文件传输。"),
 ("多语言界面","支持简体中文、英语和巴西葡萄牙语界面，并提供多种主题。")],
 down="下载", latest="应用下载链接指向 GitHub 上的最新版本。", portable="便携版 ZIP",
 ext="浏览器扩展", start="快速上手", steps=[
 "下载并解压适合您系统的安装包，然后打开应用。Linux AppImage 需先添加可执行权限。",
 "安装浏览器扩展。Chrome/Edge：解压 ZIP，开启开发者模式，点击<b>加载已解压的扩展程序</b>。Firefox：打开 XPI 文件。",
 "在应用中打开<b>工具</b>，安装 yt-dlp 和 FFmpeg。"],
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
    donate = html.escape(DONATE_URL if DONATE_URL.startswith("https://") else f"{REPO}/blob/main/{t['readme']}")
    return f'''<!doctype html>
<html lang="{code}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{t["title"]}</title><meta name="description" content="{t["desc"]}">{verify}
<link rel="canonical" href="{BASE}{path}">{alts}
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
<section><h2>{t["start"]}</h2><ol>{steps}</ol></section>
<section class="center"><h2>{t["donate"]}</h2><a class="btn" href="{donate}">PayPal</a></section>
</div></main>
<footer><a href="{REPO}">GitHub</a> · <a href="{REPO}/issues">{t["issues"]}</a> · <a href="{donate}">{t["donate"]}</a> · GPL-3.0-or-later</footer>
{consent}<script src="{up}assets/site.js"></script></body></html>
'''

for code, path, _ in LANGS:
    (ROOT / path).mkdir(exist_ok=True)
    (ROOT / path / "index.html").write_text(page(code, path, T[code]), encoding="utf-8")
(ROOT / "sitemap.xml").write_text('<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">' + "".join(f"<url><loc>{BASE}{p}</loc></url>" for _, p, _ in LANGS) + "</urlset>\n")
