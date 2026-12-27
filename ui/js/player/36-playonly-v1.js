/*PLAYONLY-V1*/
/* Abspielen loescht danach: Was nur angesehen wurde, geht wieder, sobald es zu Ende ist oder der Player zugeht. Der Node weiss, was das ist
   (seen.rs): Was schon da war, geladen, behalten oder gesichert wurde, fasst er dabei nicht an. Gibt der Nutzer weiter, was er schaut, bleibt es. */
(function(){
const P=document.getElementById('player');if(!P)return;
const H=document.documentElement,ok=h=>/^[0-9a-f]{96}$/i.test(h||''),T=x=>window.tr?window.tr(x):x,now=new Set();/*in dieser Sitzung zum Ansehen geladen*/
let cur='';
function seen(h){if(now.has(h))return true;try{const x=(allStreams||[]).find(z=>z.sd===h);return !!(x&&x.seen)}catch(e){return false}}
function btn(){const b=document.getElementById('pkeep');if(b)b.style.display=cur&&seen(cur)?'':'none'}
window.tmpPlay=seen;window.tmpMark=h=>{now.add(h);btn()};
window.tmpKeep=h=>{now.delete(h);try{(allStreams||[]).forEach(z=>{if(z.sd===h)delete z.seen})}catch(e){}btn()};
function done(h,beacon){if(!ok(h)||typeof GUEST!=='undefined'&&GUEST)return;const u='/api/streams/del/'+h+'?seen=1';
 if(beacon&&navigator.sendBeacon){navigator.sendBeacon(u);return}
 fetch(u,{method:'POST',keepalive:true}).then(r=>r.json()).then(j=>{if(!j.kept)now.delete(h);if(window.loadStreams)loadStreams()}).catch(()=>{})}
function flush(beacon){const h=cur;cur='';btn();if(h&&seen(h))done(h,beacon)}
const op=window.play;
if(typeof op==='function')window.play=function(sd){if(cur&&cur!==sd)flush(false);cur=sd||'';const r=op.apply(this,arguments);btn();return r};
const kb=document.getElementById('pkeep');
if(kb)kb.onclick=function(){if(!cur)return;tmpKeep(cur);fetch('/api/get/'+cur,{method:'POST'}).catch(()=>{});try{rToast('<span class="x">'+T('Bleibt auf deinem Node')+'</span>')}catch(e){}};
P.addEventListener('ended',()=>setTimeout(()=>flush(false),400));
const pc=document.getElementById('playclose');if(pc)pc.addEventListener('click',()=>setTimeout(()=>flush(false),500));
window.addEventListener('pagehide',()=>flush(true));
document.addEventListener('visibilitychange',()=>{if(document.visibilityState==='hidden'&&P.paused&&P.ended)flush(true)});
})();
