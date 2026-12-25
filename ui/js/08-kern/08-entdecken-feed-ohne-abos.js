/* ---- Entdecken: Feed ohne Abos ---- */
let disc={kind:'video',ptags:'',order:'trend',days:30,lang:false,len:'',tags:'',offset:0,busy:false,items:[],seen:new Set(),more:false,hideSeen:true,mix:null,_mr:0,lp:'auto',phase:1},feedMode='';
try{Object.assign(disc,JSON.parse(localStorage.getItem('disc')||'{}'));disc.busy=false;disc.items=[];disc.seen=new Set()}catch(e){}
try{feedMode=localStorage.getItem('feedmode')||''}catch(e){}
function discPaint(){
 disc.kind='video';
 document.querySelectorAll('#discord .fc').forEach(b=>b.classList.toggle('on',b.dataset.o===disc.order));
 $('fdaysw').style.display=disc.order==='top'?'':'none';$('discdays').value=String(disc.days);document.querySelectorAll('#flen .fc').forEach(b=>b.classList.toggle('on',b.dataset.l===(disc.len||'')));const fn=(disc.lang?1:0)+(disc.len?1:0);$('fcnt').textContent=fn?String(fn):'';$('fbtn').classList.toggle('on',fn>0);$('disclang').checked=!!disc.lang;$('disclangl').classList.toggle('on',!!disc.lang);tickPaint()}
/* Sprache für Entdecken: 'auto' nimmt die Sprache des Geräts (nur der Sprachcode, nichts wird gesendet außer dem Filter selbst), '' = alle */
function discLangCode(){let c=disc.lp;if(c==='auto'){try{c=String((navigator.languages&&navigator.languages[0])||navigator.language||'').slice(0,2).toLowerCase()}catch(e){c=''}}return /^[a-z]{2}$/.test(c||'')?c:''}
async function discLoad(more){
 if(disc.busy)return;
 const g=$('discgrid'),msg=$('discmsg');
 if(!more){disc.offset=0;disc.items=[];disc.seen=new Set();disc.phase=1;g.textContent='';
  const sn=disc.kind==='video'?snapGet(discSnapKey()):null;
  if(sn&&sn.length){try{sn.slice(0,12).forEach(x=>g.appendChild(vTile(x)));g.classList.add('stale')}catch(e){g.textContent='';skel(g,3)}}else skel(g,3)}
 disc.busy=true;msg.textContent='';$('discmore').disabled=true;let add=0;if(!more)disc._auto=0;
 let qo=disc.order,qd=disc.days,qoff=disc.offset;
 if(disc.order==='mix'){if(!more||!disc.mix){const P=[['top',7],['top',30],['top',90],['top',365],['trend',0]];const pk=P[Math.floor(Math.random()*P.length)];disc.mix={o:pk[0],d:pk[1],base:Math.floor(Math.random()*(pk[0]==='trend'?15:40))*12};disc._mr=0}qo=disc.mix.o;qd=disc.mix.d;qoff=disc.mix.base+disc.offset}
 const q='/api/discover?order='+qo+'&days='+qd+'&lang='+(disc.kind==='video'&&disc.phase!==2?discLangCode():'')+'&tags='+encodeURIComponent(disc.kind==='video'?topicQ(disc.tags||'',disc.phase!==2?discLangCode():''):(disc.ptags||''))+'&kind='+encodeURIComponent(disc.kind||'video')+'&offset='+qoff;
 try{const j=await (await fetch(q)).json();
  if(!more&&j.ok){g.textContent='';g.classList.remove('stale')}else g.querySelectorAll('.skel').forEach(x=>x.remove());
  if(!j.ok){msg.textContent=j.error||'Fehler';disc.more=false}
  else{add=0;(j.items||[]).forEach(x=>{if(x.kind==='channel'||!x.claim_id||disc.seen.has(x.claim_id)||isHidden(x)||!lenOk(x))return;if(disc.kind==='video'&&disc.hideSeen&&(x.local||seenState(x.sd_hash)==='done'))return;disc.seen.add(x.claim_id);disc.items.push(x);g.appendChild(disc.kind==='video'?vTile(x):pcTile(x));add++});
   if(!more&&disc.kind==='video'&&disc.items.length>=6&&disc.phase===1)snapPut(discSnapKey(),disc.items);
   disc.offset+=12;disc.more=(j.items||[]).length>=1;
   if(!disc.items.length)msg.textContent=disc.kind==='video'?'Nichts gefunden. Probiere andere Themen oder schalte „nur Deutsch“ aus.':'Hier gibt es noch nichts. Tipp: Veröffentliche selbst etwas mit passender Kategorie, oder suche nach einem anderen Tag.'}
 }catch(e){if(!g.classList.contains('stale'))g.textContent='';msg.textContent='nicht erreichbar'}
 disc.busy=false;if(disc.order==='mix'&&disc.mix&&!disc.items.length&&!disc._mr&&!disc.more&&!/nicht|\bnot\b/i.test(msg.textContent)){disc._mr=1;disc.mix.base=0;disc.offset=0;return discLoad(true)}
 if(disc.kind==='video'&&disc.phase!==2&&!disc.lang&&discLangCode()&&!disc.more&&!/nicht|\bnot\b/i.test(msg.textContent)){disc.phase=2;disc.offset=0;return discLoad(true)}
 if((disc.len||(disc.hideSeen&&disc.kind==='video'))&&disc.more&&add===0&&(disc._auto||0)<6){disc._auto=(disc._auto||0)+1;return discLoad(true)}
 $('discmore').style.display=disc.more&&disc.items.length?'':'none';$('discmore').disabled=false}
function lenMatch(l,x){if(!l)return true;const d=x.duration|0;if(!d)return false;return l==='s'?d<300:l==='m'?d>=300&&d<1200:l==='l'?d>=1200&&d<3600:d>=3600}
function lenOk(x){return disc.kind!=='video'||lenMatch(disc.len,x)}
function discSave(){try{localStorage.setItem('disc',JSON.stringify({kind:disc.kind,order:disc.order,days:disc.days,lang:disc.lang,lp:disc.lp,len:disc.len,tags:disc.tags}))}catch(e){}}

