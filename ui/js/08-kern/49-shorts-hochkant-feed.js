/* ---- Shorts (Hochkant-Feed) ---- */
var SH={mode:'disc',items:[],seen:new Set(),off:0,busy:false,end:false,cur:-1,els:[],io:null,muted:true,warm:new Set()};
try{SH.mode=localStorage.getItem('shmode')||'disc'}catch(e){}
const SHI={heart:'<svg viewBox="0 0 24 24"><path d="M17 2l4 4-4 4"/><path d="M3 11V9a3 3 0 013-3h15"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v2a3 3 0 01-3 3H3"/></svg>',cm:'<svg viewBox="0 0 24 24"><path d="M4 5h16v11H9l-5 4z"/></svg>',sh:'<svg viewBox="0 0 24 24"><path d="M12 3v12"/><path d="M7 8l5-5 5 5"/><path d="M5 13v7h14v-7"/></svg>',tip:'<span class="lbci" style="width:26px;height:26px;margin:0;vertical-align:0"></span>',snd:'<svg viewBox="0 0 24 24"><path d="M4 9v6h4l5 4V5L8 9z"/><path d="M16.5 9a4 4 0 010 6"/></svg>',mute:'<svg viewBox="0 0 24 24"><path d="M4 9v6h4l5 4V5L8 9z"/><path d="M17 9l5 6M22 9l-5 6"/></svg>'};
function shIsShort(x){if(!x||x.kind==='channel'||!x.sd_hash||!x.claim_id)return false;if(isHidden(x))return false;const d=x.duration|0;const tg=(x.tags||[]).map(t=>String(t).toLowerCase());if(tg.indexOf('short')>=0||tg.indexOf('shorts')>=0)return true;return d>0&&d<=90}
function shTopPaint(){document.querySelectorAll('#shtop button').forEach(b=>b.classList.toggle('on',b.dataset.m===SH.mode))}
function shMsg(t){$('shmsg').textContent=t||''}
async function shMore(){
 if(SH.busy||SH.end)return;SH.busy=true;let add=0;
 try{
  if(SH.mode==='abos'){
   if(!subList.length){shMsg('Noch keine Abos. Wechsle zu „Entdecken“ oder abonniere einen Kanal.');SH.end=true}
   else{if(!feedItems.length){shMsg('lade Abos …');await loadFeed();shMsg('')}
    feedItems.slice().sort((a,b)=>(b.release_time||0)-(a.release_time||0)).forEach(x=>{if(!x.fee&&shIsShort(x)&&!SH.seen.has(x.claim_id)){SH.seen.add(x.claim_id);SH.items.push(x);add++}});
    SH.end=true;if(!SH.items.length)shMsg('Keine Shorts in deinen Abos. Probiere „Entdecken“.')}}
  else{
   /* Stufe 0: Hub filtert nach Länge (kind=short, höchstens 90 s); Stufe 1/2: Tags "shorts"/"short" als Ersatz */
   const tq=Math.min(SH.tq|0,2),tg=tq===0?'':(tq===1?'shorts':'short');
   const j=await (await fetch('/api/discover?'+(tq===0?'kind=short&':'')+'order=trend&days=30&lang='+(disc.lang||disc.lp!==''?discLangCode():'')+'&tags='+encodeURIComponent(tg)+'&offset='+SH.off)).json();
   SH.off+=12;
   if(j.ok)(j.items||[]).forEach(x=>{if(!x.fee&&shIsShort(x)&&!SH.seen.has(x.claim_id)){SH.seen.add(x.claim_id);SH.items.push(x);add++}});
   if(add)SH.emp=0;else SH.emp=(SH.emp|0)+1;
   /* keine Treffer: nach 4 leeren Seiten (oder leerer Antwort) nächste Stufe, nach der letzten Schluss */
   if(!j.ok||!(j.items||[]).length||SH.emp>=4){SH.emp=0;if((SH.tq|0)<2){SH.tq=(SH.tq|0)+1;SH.off=0}else SH.end=true}
   if(!add&&!SH.end){SH.busy=false;return shMore()}
   if(!SH.items.length&&SH.end)shMsg('Keine Shorts gefunden.')}
 }catch(e){shMsg('nicht erreichbar')}
 SH.busy=false;if(add)shBuild()}
function shBuild(){
 const f=$('shfeed');
 for(let i=SH.els.length;i<SH.items.length;i++){const e=shItem(SH.items[i],i);SH.els.push(e);f.appendChild(e);if(SH.io)SH.io.observe(e)}
 if(SH.cur<0&&SH.els.length&&tabNow==='shorts')shActivate(0)}
function shItem(x,i){
 const d=el('div','shv');d.dataset.i=i;
 const th=el('div','shth');if(x.thumbnail)th.style.backgroundImage='url("'+String(x.thumbnail).replace(/"/g,'%22')+'")';d.appendChild(th);
 d.appendChild(el('div','shshade'));
 const cn=chanOfUrl(x.url)||cleanName(x._chan)||'';const cid=x.channel_id||x._chanId;
 const inf=el('div','shinfo');const ch=el('div','shch');ch.appendChild(avatar(cn||'?','av',cid,x.channel_thumb));ch.appendChild(el('span',null,cn||'Kanal'));
 ch.onclick=e=>{e.stopPropagation();if(cid){showTab('suchen');window.scrollTo(0,0);loadChannel(cid,0,cn)}};inf.appendChild(ch);
 inf.appendChild(el('div','shtt',x.title||x.name||''));
 const du=[];if(x.duration)du.push(fmtDur(x.duration));if(x.release_time)du.push(relDate(x.release_time));inf.appendChild(el('div','shdu',du.join(' · ')));d.appendChild(inf);
 const rl=el('div','shrail');
 const mk=(cls,svg,tt,fn)=>{const b=el('button',cls);b.type='button';b.title=tt;b.setAttribute('aria-label',tt);b.innerHTML=svg;b.onclick=e=>{e.stopPropagation();fn(b)};return b};
 const hb=mk('noguest',SHI.heart,'Reposten',b=>shHeart(x,b));if(typeof pickIds!=='undefined'&&pickIds.has(x.claim_id))hb.classList.add('on');hb.dataset.shpk=x.claim_id;rl.appendChild(hb);
 {const hh=mk('soon','<svg viewBox="0 0 24 24"><path d="M12 20.5s-8-4.8-8-10.6A4.4 4.4 0 0112 7.2a4.4 4.4 0 018 2.7c0 5.8-8 10.6-8 10.6z"/></svg><i>bald</i>','Health-Status (bald)',()=>{const o=d.querySelector('.shsoontip');if(o)o.remove();const t=el('div','shsoontip','Bald: Health-Status. Zeigt, wie gesund dieses Video im Netzwerk ist, also wie viele Peers es über das DHT anbieten.');d.appendChild(t);setTimeout(()=>t.remove(),3200)});rl.appendChild(hh)}
 rl.appendChild(mk('',SHI.cm,'Kommentare',()=>shComments(x)));
 if(!GUEST&&x.claim_id&&x.name)rl.appendChild(mk('noguest',LSI.more,'Mehr',()=>lsMenu(x)));
 rl.appendChild(mk('',SHI.sh,'Teilen',()=>shareOpen({sd:x.sd_hash,title:x.title||x.name||'',thumb:x.thumbnail||'',claim:x.claim_id,size:x.size||0})));
 if(!GUEST)rl.appendChild(mk('noguest',SHI.tip,'Tip',()=>tipOpen(x.name||'',x.claim_id,x.title||x.name||'')));
 rl.appendChild(mk('',SH.muted?SHI.mute:SHI.snd,'Ton',b=>{SH.muted=!SH.muted;document.querySelectorAll('.shv video').forEach(v=>v.muted=SH.muted);document.querySelectorAll('.shv .shrail button[title=Ton],.shv .shrail button[title=Sound]').forEach(k=>k.innerHTML=SH.muted?SHI.mute:SHI.snd)}));
 d.appendChild(rl);
 const pz=el('div','shpause');pz.innerHTML='<svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>';d.appendChild(pz);
 const bar=el('div','shbar');bar.appendChild(el('i'));d.appendChild(bar);
 let lt=0,tm=0;
 d.onclick=e=>{const now=Date.now();if(now-lt<320){clearTimeout(tm);lt=0;return}lt=now;tm=setTimeout(()=>{const v=d.querySelector('video');if(!v)return;if(v.paused){v.play().catch(()=>{});d.classList.remove('paused')}else{v.pause();d.classList.add('paused')}},320)};
 return d}
async function shHeart(x,b){const was=typeof pickIds!=='undefined'&&pickIds.has(x.claim_id);if(was&&!b)return;
 await pickToggle({kind:'stream',id:x.claim_id,claim_id:x.claim_id,name:x.name||'',author:chanOfUrl(x.url)||x._chan||'',title:x.title||x.name||''});
 document.querySelectorAll('#shfeed .shrail button[data-shpk="'+x.claim_id+'"]').forEach(k=>k.classList.toggle('on',pickIds.has(x.claim_id)))}
function shBurst(d,e,x){const r=d.getBoundingClientRect();const h=el('div','shheart');h.style.left=(e.clientX-r.left)+'px';h.style.top=(e.clientY-r.top)+'px';h.innerHTML='<svg viewBox="0 0 24 24" fill="none" stroke="#19c9b8" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 2l4 4-4 4"/><path d="M3 11V9a3 3 0 013-3h15"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v2a3 3 0 01-3 3H3"/></svg>';d.appendChild(h);setTimeout(()=>h.remove(),850);
 if(!GUEST&&!pickIds.has(x.claim_id))shHeart(x,null)}
/* Download im Node anstoßen (wie beim normalen Abspielen): ohne diesen Auftrag holt niemand die Blobs, /file/ wartet dann ins Leere */
var SHG=new Set();
function shGet(x){if(!x||!x.sd_hash||x.local||SHG.has(x.sd_hash))return;SHG.add(x.sd_hash);try{fetch('/api/get/'+x.sd_hash+'?watch=pre',{method:'POST'}).catch(()=>{})}catch(e){}}
/*Jetzt wird es wirklich angesehen*/
function shNow(x){if(GUEST||!x||!x.sd_hash||x.local)return;SHG.add(x.sd_hash);fetch('/api/get/'+x.sd_hash+'?watch=1',{method:'POST'}).catch(()=>{})}
function shUrl(x){return '/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):'')}
var SW={q:[],run:0,rdy:new Set()};
/*Im Mobilnetz (außer Stufe Performance) lädt nur das Short, das man gerade ansieht*/
function shWarm(x,front){if(GUEST||!x||SH.warm.has(x.sd_hash)||mobHold())return;SH.warm.add(x.sd_hash);if(front)SW.q.unshift(x);else SW.q.push(x);shPump()}
function shPump(){if(mobHold()){SW.q.forEach(x=>SH.warm.delete(x.sd_hash));SW.q=[];return}while(SW.run<2&&SW.q.length){const x=SW.q.shift();SW.run++;let fin=false;if(!GUEST)shGet(x);const done=ok=>{if(fin)return;fin=true;SW.run--;if(ok)SW.rdy.add(x.sd_hash);shBadge();shPump()};
 try{const ac=new AbortController();setTimeout(()=>{ac.abort();done(false)},25000);
  fetch(shUrl(x),{headers:{Range:'bytes=0-262143'},signal:ac.signal}).then(r=>{const rd=r.body&&r.body.getReader?r.body.getReader():null;if(!rd||!r.ok&&r.status!==206){ac.abort();done(false);return}rd.read().then(()=>{ac.abort();done(true)}).catch(()=>done(false))}).catch(()=>done(false))}catch(e){done(false)}}}
function shBadge(){let n=0;SH.items.forEach((x,i)=>{if(i>SH.cur&&i<=SH.cur+20&&SW.rdy.has(x.sd_hash))n++});
 const on=n>0&&tabNow!=='shorts';document.querySelectorAll('#tabs button[data-t=shorts],#side [data-go=shorts]').forEach(b=>b.classList.toggle('rdy',on))}
function shPreMode(){try{return localStorage.getItem('shpre')||'hour'}catch(e){return 'hour'}}
async function shFill(){if(GUEST||shPreMode()==='aus'||mobHold())return;
 let g=0;while(SH.items.length<20&&!SH.end&&g++<8){if(SH.busy){await new Promise(r=>setTimeout(r,800));continue}await shMore()}
 SH.items.slice(SH.cur<0?0:SH.cur+1,(SH.cur<0?0:SH.cur+1)+20).forEach(x=>shWarm(x));shBadge()}
var shBgT=null;
function shBgStart(){clearInterval(shBgT);const m=shPreMode();if(GUEST||m==='aus')return;
 shBgT=setInterval(()=>{if(tabNow==='shorts')return;SH.warm=new Set();SW.rdy=new Set();SW.q=[];shReset(SH.mode,true)},m==='live'?600000:3600000)}
setTimeout(()=>{shTopPaint();shFill();shBgStart()},5000);
function shVid(d,x,pre){let v=d.querySelector('video');if(v)return v;
 v=document.createElement('video');v.loop=true;v.muted=SH.muted;v.playsInline=true;v.setAttribute('playsinline','');v.preload=pre||'auto';shGet(x);v.src=shUrl(x);d.classList.add('wait');d.insertBefore(v,d.querySelector('.shshade'));
 v.addEventListener('loadedmetadata',()=>{d.classList.toggle('vert',v.videoHeight>v.videoWidth)});
 /* nur das aktuelle Video darf laufen: ein spaet startendes Nachbar-Video (z. B. nach einem Neuversuch) wird sofort angehalten */
 v.addEventListener('play',()=>{if(SH.els[SH.cur]!==d){v.pause();v.muted=true}});
 v.addEventListener('playing',()=>d.classList.remove('wait'));v.addEventListener('canplay',()=>{if(!v.paused)d.classList.remove('wait')});
 v.addEventListener('waiting',()=>{if(!v.paused)d.classList.add('wait')});
 v.addEventListener('timeupdate',()=>{const b=d.querySelector('.shbar i');if(b&&v.duration)b.style.width=(v.currentTime/v.duration*100)+'%'});
 v.addEventListener('error',()=>{
  /* abgebautes Video (shDrop) oder Fehler eines Nachbarn ohne Anzeige: ignorieren */
  if(!v.isConnected||!v.getAttribute('src'))return;
  /* Server voll / Blob noch unterwegs: bis zu 3 Mal automatisch neu versuchen, bevor die Meldung kommt */
  d._er=(d._er|0)+1;
  if(d._er<=3){d.classList.add('wait');setTimeout(()=>{if(!v.isConnected||!v.getAttribute('src'))return;v.src=shUrl(x)+'&r='+d._er;try{v.load()}catch(e){}if(d===SH.els[SH.cur])v.play().catch(()=>{})},1200*d._er);return}
  d.classList.remove('wait');d.querySelector('.shdu').textContent='lädt nicht – wische weiter'});
 v.addEventListener('playing',()=>{d._er=0});return v}
function shActivate(i){
 if(i===SH.cur||i<0||i>=SH.els.length)return;
 SH.cur=i;shMsg('');
 SH.els.forEach((d,k)=>{if(GUEST?k!==i:(k<i-1||k>i+1)){if(d.querySelector('video'))shDrop(d)}});
 shNow(SH.items[i]);const d=SH.els[i];const v=shVid(d,SH.items[i]);v.preload='auto';
 /* Nur das aktuelle Video lädt voll; Nachbarn (eins zurück, eins vor) holen nur den Anfang, damit sie nicht um die Bandbreite konkurrieren */
 for(let k=i-1;k<=i+1;k++){if(GUEST||k===i||k<0||k>=SH.els.length)continue;const nx=SH.items[k];if(mobHold()&&!nx.local&&!SHG.has(nx.sd_hash))continue;const w=shVid(SH.els[k],SH.items[k],'metadata');w.pause();if(w.preload!=='metadata')w.preload='metadata';SH.els[k].classList.remove('paused')}
 /* alle anderen Videos der Liste anhalten und stumm schalten, damit nie zwei zugleich zu hoeren sind */
 document.querySelectorAll('#shfeed video').forEach(w=>{if(w!==v){w.pause();w.muted=true}});
 d.classList.remove('paused');v.muted=SH.muted;v.play().catch(()=>{});
 if(typeof playMini==='function'&&$('playbox').style.display!=='none')try{playMini(true)}catch(e){}
 for(let k=2;k<=20;k++)shWarm(SH.items[i+k]);shBadge();
 if(i>=SH.els.length-3)shMore()}
function shDrop(d){d._er=0;const v=d.querySelector('video');if(v){v.pause();v.removeAttribute('src');v.load();v.remove()}d.classList.remove('paused','wait');const b=d.querySelector('.shbar i');if(b)b.style.width='0'}
function shStop(){document.querySelectorAll('#shfeed video').forEach(w=>w.pause())}
function shComments(x){
 const sh=$('shsheet');$('shsbody').appendChild($('cmbox'));sh.classList.add('on');cmOpen(x.claim_id);$('cmbox').style.marginTop='0'}
function shCloseSheet(){const sh=$('shsheet');if(!sh.classList.contains('on'))return;sh.classList.remove('on');const pb=$('playbox');if(pb)pb.appendChild($('cmbox'));try{cmClose()}catch(e){}}
$('shsclose').onclick=shCloseSheet;
function shOpen(){
 shTopPaint();shBadge();
 if(!SH.io){SH.io=new IntersectionObserver(es=>{es.forEach(e=>{if(e.isIntersecting&&e.intersectionRatio>=.6)shActivate(+e.target.dataset.i)})},{root:$('shfeed'),threshold:[.6]})}
 if(!SH.items.length&&!SH.busy){shMore();return}
 const d=SH.els[SH.cur];if(d){const v=d.querySelector('video');if(v)v.play().catch(()=>{})}else if(SH.els.length)shActivate(0)}
function shReset(m,bg){SH.mode=m;try{localStorage.setItem('shmode',m)}catch(e){}
 SH.els.forEach(e=>{if(SH.io)SH.io.unobserve(e);shDrop(e)});SH.items=[];SH.els=[];SH.seen=new Set();SH.off=0;SH.end=false;SH.cur=-1;SH.tq=0;SH.emp=0;$('shfeed').textContent='';shMsg('');shTopPaint();if(bg)shFill();else shMore();shBadge()}
document.querySelectorAll('#shtop button').forEach(b=>b.onclick=()=>{if(b.dataset.m!==SH.mode)shReset(b.dataset.m)});
