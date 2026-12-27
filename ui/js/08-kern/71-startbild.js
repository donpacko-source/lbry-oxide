/* ---- Startbild: merkt sich, wie die Startseite aussieht. Beim nächsten Öffnen steht dieses Bild sofort da (start/06-s1.js und 08-bild.js) ---- */
(function(){if(GUEST)return;
 const r=document.documentElement;let t=0;
 function save(){clearTimeout(t);t=0;try{
  if(r.classList.contains('boot')||document.querySelector('#who .chmenu'))return;
  const m=feedMode||'disc',g=$({abos:'feed',disc:'discgrid',resume:'resgrid'}[m]),l=[...g.children].filter(e=>!e.classList.contains('skel')).slice(0,innerWidth<700?4:8);
  if(!modeInit||(!l.length&&m!=='resume'))return;
  localStorage.setItem('boot',JSON.stringify({u:UIV,l:LANG,t:r.dataset.theme,lo:loOn(),hs:r.style.cssText,ph:r.classList.contains('phone'),
   m:m,o:disc.order,n:$('whoami').textContent,h:$('hello').innerHTML,c:$('chips').innerHTML,k:$('trk').innerHTML,g:l.map(e=>e.outerHTML).join('')}))}catch(e){try{localStorage.removeItem('boot')}catch(x){}}}
 window.bootSave=()=>{clearTimeout(t);t=setTimeout(save,1200)};
 addEventListener('pagehide',save);document.addEventListener('visibilitychange',()=>{if(document.hidden)save()});
 setTimeout(save,5000);
 /*Alles geladen: die gemerkte Ansicht gleich mit Leben füllen, nicht erst nach der Antwort zu den Abos*/
 document.addEventListener('DOMContentLoaded',()=>{if(tabNow==='abos'&&feedMode&&!modeInit){modeInit=true;setFeedMode(feedMode,false)}})})();
