// Highlights the visitor's platform card
(function(){var u=navigator.userAgent,os=/Windows/.test(u)?'windows':/Android|iPhone|iPad/.test(u)?'':/Mac/.test(u)?'macos':/Linux/.test(u)?'linux':'';
var c=os&&document.getElementById(os);if(c)c.classList.add('you')})();
// Google Analytics loads only if an ID is configured AND the visitor accepts
(function(){var b=document.getElementById('consent');if(!b)return;var id=b.dataset.ga;
function load(){var s=document.createElement('script');s.async=true;s.src='https://www.googletagmanager.com/gtag/js?id='+id;document.head.appendChild(s);
window.dataLayer=window.dataLayer||[];window.gtag=function(){dataLayer.push(arguments)};gtag('js',new Date());gtag('config',id)}
var v;try{v=localStorage.getItem('consent')}catch(e){}
if(v==='yes')return load();if(v==='no')return;b.hidden=false;
b.addEventListener('click',function(e){var a=e.target.dataset.a;if(!a)return;try{localStorage.setItem('consent',a)}catch(x){}b.hidden=true;if(a==='yes')load()})})();

// Keep /latest/download links available until a complete release is public.
(async function () {
  const label = document.getElementById("current-release");
  if (!label) return;
  const repo = "linuxhell/apocalipse-download-manager";
  const releases = "https://github.com/" + repo + "/releases/";
  const prefix = releases + "latest/download/";
  const links = [...document.querySelectorAll('#download a[href]')].filter(a => a.href.startsWith(prefix));
  try {
    const response = await fetch("https://api.github.com/repos/" + repo + "/releases/latest", {
      credentials: "omit", referrerPolicy: "no-referrer", cache: "no-store"
    });
    if (!response.ok) return;
    const release = await response.json();
    const tag = release.tag_name;
    if (release.draft || release.prerelease || !/^v\d+\.\d+\.\d+$/.test(tag)) return;
    const urls = links.map(a => releases + "download/" + tag + "/" + a.href.slice(prefix.length));
    const assets = new Set(release.assets.filter(a => a.state === "uploaded" && a.size > 0)
      .map(a => a.browser_download_url));
    if (!urls.length || !urls.every(url => assets.has(url))) return;
    links.forEach((link, i) => { link.href = urls[i]; });
    label.href = releases + "tag/" + tag;
    label.textContent += " · " + tag;
  } catch {
    // Offline, rate limited or blocked by the browser. The static links still work.
  }
})();
