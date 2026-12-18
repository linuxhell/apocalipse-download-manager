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
