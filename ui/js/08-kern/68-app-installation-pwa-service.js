/* ---- App-Installation (PWA): Service Worker und Installieren-Knopf ---- */
(function(){
 let ev=null;const card=$('pwacard'),go=$('pwago');
 const standalone=()=>{try{return matchMedia('(display-mode: standalone)').matches||navigator.standalone===true}catch(e){return false}};
 if('serviceWorker' in navigator&&window.isSecureContext&&!standalone()){try{navigator.serviceWorker.register('/sw.js').catch(()=>{})}catch(e){}}
 window.addEventListener('beforeinstallprompt',e=>{e.preventDefault();ev=e;if(card&&!GUEST)card.style.display=''});
 window.addEventListener('appinstalled',()=>{ev=null;if(card)card.style.display='none'});
 if(go)go.onclick=async()=>{if(!ev)return;try{ev.prompt();await ev.userChoice}catch(e){}ev=null;if(card)card.style.display='none'};
})();

