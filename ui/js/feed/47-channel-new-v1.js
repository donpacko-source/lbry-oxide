/*CHANNEL-NEW-V1*/
(function(){
if(typeof GUEST!=='undefined'&&GUEST)return;
const LS=(k,v)=>{try{if(v===undefined)return localStorage.getItem(k);localStorage.setItem(k,v)}catch(e){}return null};
let seen={},cnt={};try{seen=JSON.parse(LS('chseen')||'{}')||{}}catch(e){seen={}}try{cnt=JSON.parse(LS('chcnt')||'{}')||{}}catch(e){cnt={}}
let rot=0,busy=false;
const now=()=>Math.floor(Date.now()/1000);
const save=()=>{LS('chseen',JSON.stringify(seen));LS('chcnt',JSON.stringify(cnt))};
function paint(){document.querySelectorAll('.chips .chip[data-cid]').forEach(d=>{const id=d.dataset.cid,n=cnt[id]||0;let b=d.querySelector('.nbd');
  if(!n){if(b)b.remove();return}
  if(!b){b=document.createElement('i');b.className='nbd';d.appendChild(b)}
  b.textContent=n>9?'9+':String(n)})}
window.chipBadges=paint;
function mark(id){if(!id)return;seen[id]=now();cnt[id]=0;save();paint()}
if(typeof loadChannel==='function'){const o=loadChannel;window.loadChannel=function(id){try{if(typeof subIds!=='undefined'&&subIds.has(id))mark(id)}catch(e){}return o.apply(this,arguments)}}
async function check(id){
 const j=await (await fetch('/api/channel?id='+encodeURIComponent(id)+'&offset=0&n=10&order=release_time')).json();
 if(!j||!j.ok)return;
 if(!(id in seen)){seen[id]=now();cnt[id]=0;return}
 cnt[id]=(j.items||[]).filter(x=>x.kind!=='channel'&&(x.release_time||0)>seen[id]).length}
async function tick(){
 if(busy||document.hidden||document.documentElement.classList.contains('lo'))return;
 const L=(typeof subList!=='undefined'&&subList)||[];if(!L.length)return;
 busy=true;
 try{const k=Math.min(40,L.length);
  for(let i=0;i<k;i++){const sb=L[(rot+i)%L.length];try{await check(sb.id)}catch(e){}await new Promise(r=>setTimeout(r,250))}
  rot=(rot+k)%L.length;save();paint()}
 finally{busy=false}}
paint();setTimeout(tick,4000);setInterval(tick,600000);
})();
