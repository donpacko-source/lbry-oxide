/* Umschalter unter dem Player */
let ptabPref=lsGet('pside','c');
function ptabSync(){const pb=$('playbox'),tb=$('ptabs');if(!pb||!tb)return;const vis=id=>{const e=$(id);return !!e&&e.style.display!=='none'&&e.parentNode===pb};
 const m={c:vis('cmbox'),n:vis('pnext'),i:vis('pdesc')};let n=0;tb.querySelectorAll('button').forEach(b=>{const v=!!m[b.dataset.s];b.hidden=!v;if(v)n++});
 let sd=m[ptabPref]?ptabPref:(['c','n','i'].find(k=>m[k])||'c');
 pb.dataset.side=sd;tb.hidden=n<2&&!(m.c&&innerWidth>=1000);tb.querySelectorAll('button').forEach(b=>b.classList.toggle('on',b.dataset.s===sd))}
(function(){const tb=$('ptabs');if(!tb)return;tb.querySelectorAll('button').forEach(b=>b.onclick=()=>{ptabPref=b.dataset.s;lsSet('pside',ptabPref);ptabSync()});
 try{const mo=new MutationObserver(ptabSync);['pnext','pdesc','cmbox'].forEach(id=>{const e=$(id);if(e)mo.observe(e,{attributes:true,attributeFilter:['style']})});addEventListener('resize',ptabSync)}catch(e){}ptabSync()})();
/* Kanal des Anbieters unter dem Player: Antippen öffnet den Kanal */
async function pchanPaint(){
 const box=$('pchan');if(!box)return;box.hidden=true;box.textContent='';{const ms=$('pmsub');if(ms)ms.textContent=''}
 const pi=playInfo;if(!pi)return;const sd=pi.sd,mm=(typeof metaMap!=='undefined'&&metaMap[sd])||{};
 let id=(pi.chan&&pi.chan.id)||mm.cid||'',nm=(pi.chan&&pi.chan.name)||mm.ch||'';
 if(!nm){const n0=pi.name||mm.nm,c0=pi.claim_id||mm.id;
  if(n0&&c0){try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://'+n0+'#'+c0))).json();if(!playInfo||playInfo.sd!==sd)return;
   const it=(j.items||[]).find(x=>x.claim_id===c0)||(j.items||[])[0];if(it){id=it.channel_id||id;nm=chanOfUrl(it.url)||cleanName(it._chan)||nm;pi.chan={id:id,name:nm}}}catch(e){return}}}
 if(!nm||!playInfo||playInfo.sd!==sd)return;
 {const ms=$('pmsub');if(ms)ms.textContent=nm}
 box.appendChild(avatar(nm,'av',id));const t=el('div');t.style.minWidth='0';t.appendChild(el('b',null,nm));t.appendChild(el('small',null,T0('Zum Kanal des Anbieters')));box.appendChild(t);
 box.title=nm;box.onclick=()=>{try{playMini(true)}catch(e){}showTab('suchen');window.scrollTo(0,0);if(id){$('chead').textContent='Kanal';loadChannel(id,0,nm)}else doSearch('@'+nm,'channel')};
 box.hidden=false}
/* Videobeschreibung unter dem Player */
async function playDesc(){
 const box=$('pdesc');if(!box)return;box.style.display='none';box.textContent='';box.classList.remove('open');
 const pi=playInfo;if(!pi)return;const sd=pi.sd;
 let d=pi.desc;
 if(d==null){const nm=pi.name||((typeof metaMap!=='undefined'&&metaMap[sd])||{}).nm,cid=pi.claim_id||((typeof metaMap!=='undefined'&&metaMap[sd])||{}).id;
  if(!nm||!cid)return;
  try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://'+nm+'#'+cid))).json();if(!playInfo||playInfo.sd!==sd)return;
   const it=(j.items||[]).find(x=>x.claim_id===cid)||(j.items||[])[0];d=it&&it.description||'';if(playInfo)playInfo.desc=d}catch(e){return}}
 d=String(d||'').trim();if(!d||!playInfo||playInfo.sd!==sd)return;
 const t=el('div','pdt');
 const re=/(https?:\/\/[^\s<>"')]+)|((?:\d{1,2}:)?\d{1,2}:\d{2})/g;let last=0,m;
 while((m=re.exec(d))){if(m.index>last)t.appendChild(document.createTextNode(d.slice(last,m.index)));
  if(m[1]){const a=el('a',null,m[1].length>60?m[1].slice(0,57)+'…':m[1]);a.href=m[1];a.target='_blank';a.rel='noopener noreferrer';t.appendChild(a)}
  else{const q=m[2].split(':').map(Number),sec=q.length===3?q[0]*3600+q[1]*60+q[2]:q[0]*60+q[1];const b=el('button','ts',m[2]);b.type='button';b.onclick=()=>{const v=$('player');try{v.currentTime=sec;v.play().catch(()=>{})}catch(e){}};t.appendChild(b)}
  last=m.index+m[0].length}
 if(last<d.length)t.appendChild(document.createTextNode(d.slice(last)));
 box.appendChild(t);
 if(d.length>110||d.split('\n').length>2){const b=el('button','pdm','Mehr');b.type='button';b.onclick=()=>{const o=box.classList.toggle('open');b.textContent=o?'Weniger':'Mehr'};box.appendChild(b)}
 box.style.display=''}
/* Start-Wächter: Das Video soll immer anlaufen, Metadaten dürfen später kommen. Kommt binnen 2,5 s nichts an, wird die Anfrage neu gestellt (bis 3 Mal). Währenddessen ruhen die Hintergrundabfragen. */
function pStartGuard(sd,url){clearTimeout(window._pw);let n=0,wait=0,got=false;const v=$('player');
 /* Kommen schon Daten an (Ereignis „progress“), ist die Anfrage nicht verloren, nur langsam (SD-Blob und erster Blob brauchen im Netz oft über 2,5 s): dann nicht neu anfragen, sondern weiter warten */
 v.addEventListener('progress',()=>{got=true},{once:true});
 const chk=()=>{if(!playInfo||playInfo.sd!==sd||$('playbox').style.display==='none'){PQ=0;return}
  if(v.readyState>=1||v.currentTime>0||v.error&&n>=3){PQ=0;return}
  if(got&&++wait<=8){window._pw=setTimeout(chk,2500);return}
  if(++n>3){PQ=0;return}
  got=false;v.addEventListener('progress',()=>{got=true},{once:true});
  PQ=Date.now()+8000;v.src=url+(url.indexOf('?')<0?'?':'&')+'r='+n;try{v.load()}catch(e){}
  if(lsGet('autoplay','1')!=='0')v.play().catch(()=>{});window._pw=setTimeout(chk,4000)};
 window._pw=setTimeout(chk,4000);
 v.addEventListener('loadedmetadata',()=>{PQ=0},{once:true})}
function play(sd,title,claimId,size,live){{const pbx=$('playbox');if(pbx.style.display==='none'||pbx.classList.contains('mini')||!window._plBack)window._plBack={y:window.scrollY,tab:(typeof tabNow!=='undefined'?tabNow:'')}}if(!playInfo||playInfo.sd!==sd)playInfo={sd:sd,title:title,claim_id:claimId,size:size,name:''};playClaim=claimId||'';playLive=!!live;$('ptip').style.display=claimId&&!GUEST?'':'none';$('pmore').style.display=claimId&&!GUEST?'':'none';$('pshare').style.display=sd?'':'none';playMini(false);const v=$('player');$('playtitle').textContent=title||'';setTimeout(()=>{if(window.pmapPull)window.pmapPull()},250);if(window.pltReset)window.pltReset();const purl='/file/'+sd+(live?'?live=1'+(size>0?'&size='+Math.round(size):''):'');{const th=thumbs&&playInfo.thumb?thumbSrc(playInfo.thumb):'';th?v.poster=th:v.removeAttribute('poster')}v.src=purl;PQ=Date.now()+8000;pStartGuard(sd,purl);{const vol=parseFloat(lsGet('vol',''));if(vol>=0&&vol<=1)v.volume=vol}$('playbox').style.display='';window.scrollTo(0,0);if(lsGet('autoplay','1')!=='0')v.play().catch(()=>{});cmOpen(claimId||'');playDesc();pchanPaint()}
$('player').addEventListener('volumechange',()=>lsSet('vol',String($('player').volume)));
/* Startzeit-Messung: zeigt unter dem Player, wo die Zeit beim Start bleibt */
var PLT={t:0,e:{}};
(function(){const v=$('player');const box=document.createElement('div');box.id='plt';box.className='sm mut';box.style.cssText='margin:6px 2px 0;font-size:11px';v.parentNode.insertBefore(box,v.nextSibling);
 const nm={loadstart:'Anfrage',loadedmetadata:'Metadaten',loadeddata:'erstes Bild',playing:'läuft'};
 const T=x=>window.tr?window.tr(x):x;const paint=()=>{const a=Object.keys(nm).filter(k=>PLT.e[k]!=null).map(k=>T(nm[k])+' '+(PLT.e[k]/1000).toFixed(1)+' s');box.textContent=a.length?'Start: '+a.join(' · '):''};
 Object.keys(nm).forEach(ev=>v.addEventListener(ev,()=>{if(PLT.t&&PLT.e[ev]==null){PLT.e[ev]=performance.now()-PLT.t;paint()}}));
 v.addEventListener('waiting',()=>{if(PLT.t&&PLT.e.playing!=null){PLT.w=(PLT.w||0)+1;box.textContent=box.textContent.replace(/ · \d+× (Pause|pauses?)$/,'')+' · '+PLT.w+'× '+T('Pause')}});
 window.pltReset=()=>{PLT={t:performance.now(),e:{}};box.textContent='Start: lädt …'}})();


