(() => {
  // Microsoft Update file IDs are stable until their signed URL expires.
  // A UUID alone does not make this endpoint a consumed, single-use link.
  const isMicrosoftUpdateFile = (value) => {
    try {
      const url = new URL(value);
      return /^https?:$/.test(url.protocol) && !url.username && !url.password && !url.port
        && /(^|\.)dl\.delivery\.mp\.microsoft\.com$/i.test(url.hostname)
        && /^\/filestreamingservice\/files\/[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}\/?$/i.test(url.pathname);
    } catch { return false; }
  };
  const uupFileName = (pageUrl, downloadUrl) => {
    if (!isMicrosoftUpdateFile(downloadUrl)) return null;
    try {
      const page = new URL(pageUrl);
      if (page.protocol !== "https:" || page.username || page.password || page.port
        || !/^(?:www\.)?uupdump\.net$/i.test(page.hostname) || page.pathname !== "/getfile.php") return null;
      const name = page.searchParams.get("file") || "";
      if (name.length > 240 || /[\x00-\x1f\x7f<>:"/\\|?*]/.test(name)
        || /^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])\./i.test(name)) return null;
      return /\.(?:msu|cab|esd|wim|psf)$/i.test(name) ? name : null;
    } catch { return null; }
  };
  // Link shields such as https://href.li/?https://host/file.iso answer with a
  // small HTML page; the real file is the address carried in the query. Only
  // the root path with a bare (or percent-encoded) absolute URL is unwrapped.
  const unwrapRedirectUrl = (value) => {
    let current = String(value || "");
    for (let depth = 0; depth < 3; depth += 1) {
      let outer;
      try { outer = new URL(current); } catch { return current; }
      if (!/^https?:$/.test(outer.protocol) || outer.pathname !== "/" || outer.search.length < 2) return current;
      let raw = outer.search.slice(1);
      try { if (/^https?%3a/i.test(raw)) raw = decodeURIComponent(raw); } catch { return current; }
      if (!/^https?:\/\/[^/\s]/i.test(raw)) return current;
      let target;
      try { target = new URL(raw + outer.hash); } catch { return current; }
      if (!target.hostname || target.origin === outer.origin) return current;
      current = target.href;
    }
    return current;
  };
  // DASH (.mpd) and Smooth Streaming (.ism/Manifest). Social sites have their
  // own pipelines, which already pick the right file.
  const isDashManifest = (value) => {
    try {
      const url = new URL(value);
      if (!/^https?:$/.test(url.protocol)
        || /(?:^|\.)(?:redd\.it|facebook\.com|fbcdn\.net|instagram\.com|cdninstagram\.com|tiktok\.com|youtube\.com|googlevideo\.com)$/i.test(url.hostname)) return false;
      return /\.mpd$|\.isml?\/manifest$/i.test(url.pathname) || /^#adm\.(?:mpd|ism)$/.test(url.hash);
    } catch { return false; }
  };
  const isStreamManifest = (value) => /\.m3u8(?:$|[?#])/i.test(String(value || "")) || isDashManifest(value);
  // A page may offer the same video as HLS and DASH: keep the HLS route then.
  const preferHls = (urls) => {
    const hls = urls.filter((url) => !isDashManifest(url));
    return hls.length ? hls : urls;
  };
  globalThis.ADM_DOWNLOAD_URLS = Object.freeze({ isMicrosoftUpdateFile, uupFileName, unwrapRedirectUrl, isDashManifest, isStreamManifest, preferHls });
})();
