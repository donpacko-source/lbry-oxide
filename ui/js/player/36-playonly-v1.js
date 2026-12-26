/*PLAYONLY-V1*/
/* Abspielen loescht danach: ein Video, das vor dem Abspielen nicht auf dem Node lag, wird nach dem Ansehen geloescht.
   "Laden" (Karte) oder "Behalten" (Player) hebt das auf. Was schon da war, wird nie geloescht. */
(function(){
const P=document.getElementById('player');if(!P)return;
const H=document.documentElement,K='tmpplay',ok=h=>/^[0-9a-f]{96}$/i.test(h||'');
const T=x=>window.tr?window.tr(x):x;
let cur='',inLoad=false,busy={};
function rd(){try{return JSON.parse(localStorage.getItem(K)||'{}')||{}}catch(e){return{}}}
function wr(o){try{localStorage.setItem(K,JSON.stringify(o))}catch(e){}}
function mark(h){const o=rd();o[h]=Date.now();wr(o)}
function unmark(h){const o=rd();if(o[h]){delete o[h];wr(o)}}
function marked(h){return !!rd()[h]}
window.tmpPlay=marked;window.tmpKeep=h=>{unmark(h);btn()};
function btn(){const b=document.getElementById('pkeep');if(b)b.style.display=(cur&&marked(cur))?'':'none'}
async function purge(h,beacon){
 if(!ok(h)||busy[h])return;
 if(beacon&&navigator.sendBeacon){navigator.sendBeacon('/api/streams/del/'+h);return}
 busy[h]=1;
 try{for(let i=0;i<20;i++){
  if(!marked(h))return;
  try{if((await (await fetch('/api/streams/del/'+h,{method:'POST',keepalive:true})).json()).pinned){unmark(h);return}}catch(e){}/*langfristig gesichert: bleibt*/
  await new Promise(r=>setTimeout(r,i?20000:4000));
  if(!marked(h))return;
  let l=[];try{const j=await (await fetch('/api/streams')).json();l=Array.isArray(j)?j:(j.streams||[])}catch(e){}
  const m=l.find(z=>(z.sd||z.sd_hash)===h);
  if(!m||!(m.have>0||m.complete)){unmark(h);try{if(window.loadStreams)loadStreams()}catch(e){}return}
 }}finally{delete busy[h]}
}
function flush(beacon){if(cur&&marked(cur)){const h=cur;cur='';btn();purge(h,beacon)}else{cur='';btn()}}
const op=window.play;
if(typeof op==='function')window.play=function(sd){
 if(cur&&cur!==sd&&marked(cur)){const h=cur;purge(h)}
 cur=sd||'';
 if(ok(sd)&&!H.classList.contains('rl-vo')){
  let have=null,kn=false;try{kn=!!(allStreams&&allStreams.length)}catch(e){}try{have=(typeof allStreams!=='undefined'&&allStreams||[]).find(z=>z.sd===sd)}catch(e){}
  if(have&&(have.have>0||have.complete)){unmark(sd)}else if(kn&&!marked(sd)){mark(sd)}/*Liste noch nicht geladen: lieber behalten*/
 }
 const r=op.apply(this,arguments);btn();return r};
const os=window.start;
if(typeof os==='function')window.start=function(h){if(inLoad)unmark(h);const r=os.apply(this,arguments);btn();return r};
const oa=window.askLoad;
if(typeof oa==='function')window.askLoad=function(t,s,fn,sub){return oa.call(this,t,s,function(){inLoad=true;try{return fn&&fn()}finally{inLoad=false}},sub)};
const kb=document.getElementById('pkeep');
if(kb)kb.onclick=function(){if(cur){unmark(cur);btn();try{rToast('<span class="x">'+T('Bleibt auf deinem Node')+'</span>')}catch(e){}}};
P.addEventListener('ended',()=>setTimeout(()=>flush(false),400));
const pc=document.getElementById('playclose');if(pc)pc.addEventListener('click',()=>setTimeout(()=>flush(false),500));
window.addEventListener('pagehide',()=>flush(true));
P.addEventListener('timeupdate',()=>{if(cur&&marked(cur)&&(!P._tp||Date.now()-P._tp>60000)){P._tp=Date.now();mark(cur)}});
function sweep(){const o=rd(),n=Date.now();Object.keys(o).forEach(h=>{if(h!==cur&&n-o[h]>30*60000)purge(h)})}
setTimeout(sweep,4000);setInterval(sweep,60000);
})();
