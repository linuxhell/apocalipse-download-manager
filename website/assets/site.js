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
// Points the extension buttons to the files of the latest GitHub release
(function(){if(!window.fetch)return;
fetch('https://api.github.com/repos/linuxhell/apocalipse-download-manager/releases/latest')
.then(function(r){if(!r.ok)throw new Error(r.status);return r.json()})
.then(function(rel){document.querySelectorAll('[data-asset]').forEach(function(a){var re=new RegExp(a.dataset.asset);
var f=rel.assets.find(function(x){return re.test(x.name)});if(f){a.href=f.browser_download_url;a.title=f.name}})})
.catch(function(){})})();
