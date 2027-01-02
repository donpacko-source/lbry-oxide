/* plBig: In diesem Reiter stand der große Player, als man woanders hinging. Kommt man zurück, ist er wieder groß */
let plBig='';
function playMini(on){const p=$('playbox');if(p.classList.contains('mini')!==!!on)plBig='';p.classList.toggle('mini',on);p.classList.toggle('vonly',!!on);pbReset();if(on){try{const s=(localStorage.getItem(p.classList.contains('vonly')?'pbpos2':'pbpos')||'').split(',');if(s.length===2&&s[0]){p.style.left=s[0];p.style.top=s[1];p.style.right='auto';p.style.bottom='auto'}}catch(e){}pbFit()}}
/* Der kleine Player bleibt immer ganz im Bild: Die gemerkte Stelle kann aus dem Querformat oder einem höheren Fenster stammen */
function pbLow(){const t=$('tabs'),r=t&&t.getBoundingClientRect();return r&&r.height&&r.top>innerHeight/2?Math.min(innerHeight,r.top):innerHeight}
function pbFit(){const p=$('playbox');if(!p.style.left||p.style.display==='none')return;const r=p.getBoundingClientRect(),low=p.classList.contains('mini')?pbLow():innerHeight;
 p.style.left=Math.max(4,Math.min(innerWidth-r.width-4,r.left))+'px';p.style.top=Math.max(4,Math.min(low-r.height-4,r.top))+'px'}
(function(){const pb=$('playbox'),hd=pb.querySelector('.phead');if(!hd)return;let d=null;
 hd.addEventListener('pointerdown',e=>{if(e.target.closest('button'))return;const r=pb.getBoundingClientRect();d={x:e.clientX,y:e.clientY,l:r.left,t:r.top,w:r.width,h:r.height,mv:false};try{hd.setPointerCapture(e.pointerId)}catch(x){}});
 hd.addEventListener('pointermove',e=>{if(!d)return;const dx=e.clientX-d.x,dy=e.clientY-d.y;if(!d.mv&&Math.abs(dx)+Math.abs(dy)<6)return;if(!d.mv){d.mv=true;pb.classList.add('float');pb.style.width=d.w+'px';hd.style.cursor='grabbing'}
  pb.style.left=Math.max(4,Math.min(innerWidth-d.w-4,d.l+dx))+'px';pb.style.top=Math.max(4,Math.min(innerHeight-Math.min(d.h,innerHeight-8)-4,d.t+dy))+'px';pb.style.right='auto';pb.style.bottom='auto'});
 const up=()=>{hd.style.cursor='';if(d&&d.mv&&pb.classList.contains('mini')){try{localStorage.setItem('pbpos',pb.style.left+','+pb.style.top)}catch(e){}}d=null};
 hd.addEventListener('pointerup',up);hd.addEventListener('pointercancel',up);
 hd.addEventListener('dblclick',e=>{if(e.target.closest('button'))return;try{localStorage.removeItem('pbpos')}catch(x){}pbReset()});
 window.addEventListener('resize',()=>{if(!pb.classList.contains('float')&&!pb.style.left)return;pbFit()})})();
function plMinimize(){const b=window._plBack;playMini(true);if(b&&b.tab===(typeof tabNow!=='undefined'?tabNow:''))requestAnimationFrame(()=>window.scrollTo(0,b.y))}
$('pmin').onclick=()=>plMinimize();
/* VONLY-V1: kleines Video antippen = Pause/Weiter, ziehen = verschieben (Position wird gemerkt) */
(function(){const pb=$('playbox'),v=$('player');let d=null,jd=0;const on=()=>pb.classList.contains('mini')&&pb.classList.contains('vonly');
 const fit=()=>{if(v.videoWidth>0&&v.videoHeight>0){const r=v.videoWidth/v.videoHeight;pb.style.setProperty('--pvr',r.toFixed(4));const k=mpScale(),[a,b]=r<1?[150,40]:r>2.2?[260,66]:[240,60];pb.style.setProperty('--pvw','min('+Math.round(a*k)+'px,'+Math.min(92,Math.round(b*k))+'vw)')}pbFit()};window.mpFit=fit;v.addEventListener('loadedmetadata',fit);v.addEventListener('resize',fit);fit();
 v.addEventListener('pointerdown',e=>{if(!on())return;const r=pb.getBoundingClientRect();d={x:e.clientX,y:e.clientY,l:r.left,t:r.top,w:r.width,h:r.height,mv:false,id:e.pointerId}});
 v.addEventListener('pointermove',e=>{if(!d||e.pointerId!==d.id)return;const dx=e.clientX-d.x,dy=e.clientY-d.y;if(!d.mv&&Math.abs(dx)+Math.abs(dy)<8)return;if(!d.mv){d.mv=true;try{v.setPointerCapture(e.pointerId)}catch(x){}}
  pb.style.left=Math.max(4,Math.min(innerWidth-d.w-4,d.l+dx))+'px';pb.style.top=Math.max(4,Math.min(pbLow()-d.h-4,d.t+dy))+'px';pb.style.right='auto';pb.style.bottom='auto'});
 const up=()=>{if(!d)return;const mv=d.mv;d=null;if(mv){jd=Date.now();try{localStorage.setItem('pbpos2',pb.style.left+','+pb.style.top)}catch(e){}}};
 v.addEventListener('pointerup',up);v.addEventListener('pointercancel',up);
 v.addEventListener('click',e=>{if(!on()||Date.now()-jd<400)return;if(v.paused)v.play().catch(()=>{});else v.pause()})})();
/* SWIPEMIN-V1: Wischen nach unten auf dem Video minimiert den Player und bringt die Liste zurück (wie bei YouTube) */
(function(){const pb=$('playbox'),v=$('player');let d=null,jd=0;
 v.addEventListener('pointerdown',e=>{if(e.pointerType==='mouse'||pb.classList.contains('mini')||pb.classList.contains('float')||document.fullscreenElement)return;const r=v.getBoundingClientRect();if(e.clientY>r.bottom-64)return;d={x:e.clientX,y:e.clientY,t:Date.now(),on:false,id:e.pointerId,k:0}});
 v.addEventListener('pointermove',e=>{if(!d||e.pointerId!==d.id)return;const dx=e.clientX-d.x,dy=e.clientY-d.y;
  if(!d.on){if(Math.abs(dy)<10&&Math.abs(dx)<10)return;if(dy<0||Math.abs(dx)>Math.abs(dy)*0.7){d=null;return}d.on=true;pb.style.transition='none';try{v.setPointerCapture(e.pointerId)}catch(x){}}
  const k=Math.max(0,dy);d.k=k;pb.style.transform='translateY('+Math.round(k*0.55)+'px)';pb.style.opacity=String(Math.max(.35,1-k/360))});
 const end=()=>{if(!d)return;const on=d.on,k=d.k,dt=Math.max(1,Date.now()-d.t);d=null;if(!on)return;jd=Date.now();
  pb.style.transition='transform .18s ease,opacity .18s ease';
  if(k>90||(k>30&&k/dt>0.6)){pb.style.transform='translateY(140px)';pb.style.opacity='0';setTimeout(()=>{pb.style.transition='';pb.style.transform='';pb.style.opacity='';plMinimize()},170)}
  else{pb.style.transform='';pb.style.opacity='';setTimeout(()=>{pb.style.transition=''},200)}};
 v.addEventListener('pointerup',end);v.addEventListener('pointercancel',end);
 v.addEventListener('click',e=>{if(Date.now()-jd<400){e.preventDefault();e.stopPropagation()}},true)})();$('pexp').onclick=()=>{playMini(false);window.scrollTo(0,0)};
let playClaim='';const NXC={};
var NEXTQ=null;
