/* ---- Bibliothek ---- */
let allStreams=[],libSig='',libFilter='all',selMode=false;const LIB_PAGE=60;let libNow=[];/*die Karten, die gerade dastehen*/let libShow=LIB_PAGE,libFk='';/* Bibliothek: nur die ersten 60 Karten im DOM, den Rest auf Knopfdruck (spart Speicher bei großen Bibliotheken) */const sel=new Set();
let seenMap={};try{seenMap=JSON.parse(localStorage.getItem('lib:seen')||'{}')||{}}catch(e){}
let libStat='all',libChan='',libSort='new';try{libSort=localStorage.getItem('lib:sort')||'new'}catch(e){}
function seenSave(){try{const k=Object.keys(seenMap);if(k.length>400)k.sort((a,b)=>seenMap[a].t-seenMap[b].t).slice(0,k.length-400).forEach(z=>delete seenMap[z]);localStorage.setItem('lib:seen',JSON.stringify(seenMap))}catch(e){}}
function seenState(sd){const s=seenMap[sd];if(!s)return'';if(s.d>0&&s.p>=s.d*.92)return'done';return s.p>5?'part':''}
function libTerms(q){const t={words:[],ch:'',min:0,max:0,year:0};(q||'').toLowerCase().split(/\s+/).filter(Boolean).forEach(w=>{let m;
 if((m=/^kanal:(.+)$/.exec(w)))t.ch=m[1];else if((m=/^>(\d+(?:[.,]\d+)?)(kb|mb|gb)$/.exec(w)))t.min=parseFloat(m[1].replace(',','.'))*({kb:1e3,mb:1e6,gb:1e9})[m[2]];
 else if((m=/^<(\d+(?:[.,]\d+)?)(kb|mb|gb)$/.exec(w)))t.max=parseFloat(m[1].replace(',','.'))*({kb:1e3,mb:1e6,gb:1e9})[m[2]];else if(/^(19|20)\d\d$/.test(w))t.year=+w;else t.words.push(w)});return t}
function libMatch(x,T,raw){const m=metaMap[x.sd]||{},title=(m.t||x.title||'').toLowerCase(),ch=(m.ch||'').toLowerCase();
 if(T.ch&&!ch.includes(T.ch))return false;if(T.min&&!(x.size>T.min))return false;if(T.max&&!(x.size<T.max))return false;
 if(T.year&&!(m.rt&&new Date(m.rt*1000).getFullYear()===T.year))return false;
 if(raw&&/^[0-9a-f]{8,}$/.test(raw)&&x.sd.startsWith(raw))return true;
 const hay=title+' '+ch+' '+(fext(x.title)||'').toLowerCase();return T.words.every(w=>hay.includes(w))}
function hlText(node,text,words){if(!words.length){node.textContent=text;return}
 const low=text.toLowerCase(),rg=[];words.forEach(w=>{let i=0;while((i=low.indexOf(w,i))>=0){rg.push([i,i+w.length]);i+=w.length}});
 if(!rg.length){node.textContent=text;return}rg.sort((a,b)=>a[0]-b[0]);const mg=[];rg.forEach(r=>{const l=mg[mg.length-1];if(l&&r[0]<=l[1])l[1]=Math.max(l[1],r[1]);else mg.push(r.slice())});
 let o='',p=0;mg.forEach(r=>{o+=esc(text.slice(p,r[0]))+'<mark class="hl">'+esc(text.slice(r[0],r[1]))+'</mark>';p=r[1]});node.innerHTML=o+esc(text.slice(p))}
let libWords=[];
const FT=[['video','Videos',/\.(mp4|m4v|webm|mkv|mov|avi|ogv|mpe?g|ts)$/i],['image','Fotos',/\.(jpe?g|png|gif|webp|avif|bmp)$/i],['audio','Audio',/\.(mp3|flac|ogg|opus|m4a|aac|wav)$/i],
 ['doc','Bücher & Dokumente',/\.(pdf|epub|mobi|azw3?|txt|md|docx?|odt|cbz|cbr)$/i],['model','3D-Modelle',/\.(stl|obj|glb|gltf|3mf|fbx|blend)$/i],['ai','KI-Modelle',/\.(gguf|ggml|ggla|safetensors|ckpt|pt|pth|onnx|tflite|mlmodel|pkl|pickle|joblib|h5|hdf5|keras|npz|npy|llamafile|engine|nemo|pb|parquet|arrow|jsonl|ipynb)$/i],['app','Software & Sonstiges',null]];
function ftype(name){for(const f of FT)if(f[2]&&f[2].test(name||''))return f[0];return /\.([a-z0-9]{2,5}|appimage|flatpak|flatpakref|msixbundle|appxbundle)$/i.test(name||'')?'app':'video'}
function fext(name){const m=/\.([a-z0-9]{2,5}|appimage|flatpak)$/i.exec(name||'');return m?m[1].toUpperCase().replace('APPIMAGE','APP').replace('FLATPAK','FLAT'):''}
/* gemerkte Angaben zu Streams (Titel, Bild, Kanal), sobald sie irgendwo angezeigt wurden */
let metaMap={};try{metaMap=JSON.parse(localStorage.getItem('smeta')||'{}')||{}}catch(e){}
let metaTimer=null;
/* Der Browser hebt nur die letzten 500 auf, die übrigen kennt der Node. Aus `metaMap` selbst fällt nichts heraus: Die Bibliothek braucht alle. */
function metaSave(){try{const k=Object.keys(metaMap);localStorage.setItem('smeta',JSON.stringify(k.length>500?Object.fromEntries(k.slice(-500).map(z=>[z,metaMap[z]])):metaMap))}catch(e){}}
function metaPut(x){
 if(!x||!x.sd_hash)return;
 const m={t:x.title||x.name||'',th:x.thumbnail||'',ch:chanOfUrl(x.url)||cleanName(x._chan),cid:x.channel_id||x._chanId||'',rt:x.release_time||0,id:x.claim_id||'',am:x.amount||0,ea:x.effective_amount||0,nm:x.name||''};
 const o=metaMap[x.sd_hash];if(o&&JSON.stringify(o)===JSON.stringify(m))return;
 delete metaMap[x.sd_hash];metaMap[x.sd_hash]=m;/*ans Ende, zu den zuletzt gesehenen*/clearTimeout(metaTimer);metaTimer=setTimeout(metaSave,1500)}
/* Standbilder aus dem Video selbst (nur lokal, nichts verlässt den Node) */
const posterMem={},posterFail=new Set();let posterQ=[],posterBusy=0;
function posterGet(sd){if(posterMem[sd])return posterMem[sd];try{const v=localStorage.getItem('poster:'+sd);if(v){posterMem[sd]=v;return v}}catch(e){}return null}
function posterSet(sd,url){posterMem[sd]=url;try{let idx=JSON.parse(localStorage.getItem('posterIdx')||'[]');idx=idx.filter(x=>x!==sd);idx.push(sd);
 while(idx.length>120){try{localStorage.removeItem('poster:'+idx.shift())}catch(e){}}
 localStorage.setItem('poster:'+sd,url);localStorage.setItem('posterIdx',JSON.stringify(idx))}catch(e){}}
const posterIO=('IntersectionObserver' in window)?new IntersectionObserver(es=>es.forEach(e=>{if(e.isIntersecting){posterIO.unobserve(e.target);posterQ.push(e.target);posterPump()}}),{rootMargin:'250px'}):null;
function posterPump(){
 if(posterBusy>=1||!posterQ.length)return;
 const th=posterQ.shift();if(!th.isConnected||th._done){posterPump();return}
 posterBusy++;const sd=th._sd;const v=document.createElement('video');v.muted=true;v.playsInline=true;v.preload='metadata';
 let end=false;const tm=setTimeout(()=>fin(null),15000);
 function fin(url){if(end)return;end=true;clearTimeout(tm);v.removeAttribute('src');v.load();
  if(url){posterSet(sd,url);if(th.isConnected)paintPoster(th,url)}else posterFail.add(sd);posterBusy--;posterPump()}
 v.onloadedmetadata=()=>{try{v.currentTime=Math.min(1,(v.duration||2)/4)}catch(e){fin(null)}};
 v.onseeked=()=>{try{const w=320,h=Math.max(1,Math.round(w*(v.videoHeight||9)/(v.videoWidth||16))),c=document.createElement('canvas');c.width=w;c.height=h;
  c.getContext('2d').drawImage(v,0,0,w,h);fin(c.toDataURL('image/jpeg',.72))}catch(e){fin(null)}};
 v.onerror=()=>fin(null);v.src='/file/'+sd}
function paintPoster(th,url){if(th._done)return;th._done=true;const i=new Image();i.alt='';i.decoding='async';i.onload=()=>{const ph=th.querySelector('.ph');if(ph)ph.remove();th.insertBefore(i,th.firstChild)};i.src=url}
function lazyPoster(th,sd,type){
 if(posterFail.has(sd))return;const c=posterGet(sd);if(c){paintPoster(th,c);return}
 if(type==='image'){paintPoster(th,'/file/'+sd);return}
 if(type!=='video'||!posterIO)return;th._sd=sd;posterIO.observe(th)}
let menuEl=null;
function closeMenu(){if(menuEl){menuEl.remove();menuEl=null}}
function openMenu(btn,items){closeMenu();const m=el('div','menu');
 items.forEach(it=>{const b=el('button',it[2]||'',it[0]);b.onclick=e=>{e.stopPropagation();closeMenu();it[1]()};m.appendChild(b)});
 document.body.appendChild(m);const r=btn.getBoundingClientRect();
 m.style.top=Math.min(window.innerHeight-m.offsetHeight-80,r.bottom+4)+'px';m.style.left=Math.max(8,Math.min(window.innerWidth-m.offsetWidth-8,r.right-m.offsetWidth))+'px';menuEl=m}
document.addEventListener('click',e=>{if(menuEl&&!menuEl.contains(e.target))closeMenu()});window.addEventListener('scroll',closeMenu,{passive:true});
function copyText(t,msg){const done=()=>{$('scount').textContent=msg};try{navigator.clipboard.writeText(t).then(done,done)}catch(e){done()}}
async function delStreams(list,label){
 const pin=new Set((allStreams||[]).filter(x=>x.pin).map(x=>x.sd)),np=list.filter(h=>pin.has(h)).length;
 if(!confirm((list.length===1?'„'+label+'“':list.length+' Einträge')+' wirklich löschen? Die Dateien werden vom Server entfernt.'+(np?'\n\n'+(list.length===1?T0('Achtung: Es ist langfristig gesichert.'):T0('Achtung, davon langfristig gesichert:')+' '+np):'')))return;
 let freed=0;
 for(const h of list){try{const j=await (await fetch('/api/streams/del/'+h+(pin.has(h)?'?pinned=1':''),{method:'POST'})).json();if(j.ok)freed+=j.bytes;else if(j.pinned)rToast('<span class="x">'+T0(j.error)+'</span>');sel.delete(h)}catch(e){}}
 selMode=false;libSig='';$('scount').textContent=fmt(freed)+' freigegeben';loadStreams();load();
}
function selInfo(){const b=$('delsel');b.style.display=selMode?'':'none';b.textContent='Löschen ('+sel.size+')';b.disabled=!sel.size;{const p=$('pinsel');p.style.display=b.style.display;p.textContent=T0('Langfristig sichern')+' ('+sel.size+')';p.disabled=!sel.size}
 $('selmode').textContent=selMode?'Fertig':'Auswählen';$('streams').classList.toggle('selmode',selMode)}
let rTimer=0;
function esc(t){return String(t).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
/* Node neu starten (Rollen und Einstellungen, die nur beim Start gelesen werden). Wartet, bis er wieder antwortet, und lädt die Seite neu. */
let nrBusy=false;
async function nodeRestart(){if(nrBusy)return;nrBusy=true;const T=x=>window.tr?window.tr(x):x;rToast(T('Node startet neu …'),true);
 try{await fetch('/api/restart',{method:'POST'})}catch(e){}
 let down=false;
 for(let i=0;i<80;i++){await new Promise(r=>setTimeout(r,1500));
  try{const r=await fetch('/api/status',{cache:'no-store'});if(r.ok&&(down||i>=4)){location.reload();return}}catch(e){down=true}}
 nrBusy=false;rToast(T('Der Neustart dauert länger. Starte den Node von Hand, falls das Fenster zu ist.'))}
function rToast(html,keep){let t=$('rtoast');if(!t){t=el('div');t.id='rtoast';document.body.appendChild(t)}t.innerHTML=html;t.style.display='block';clearTimeout(rTimer);if(!keep)rTimer=setTimeout(()=>{t.style.display='none'},8000)}
async function reflectStart(sd,label){
 let j;try{j=await (await fetch('/api/reflect/'+sd,{method:'POST'})).json()}catch(e){j={ok:false,error:String(e)}}
 if(!j.ok){rToast('<span class="x">'+esc(j.error||'Fehler')+'</span>');return}
 if(j.note){rToast(esc(j.note));return}
 reflectWatch(sd,label)}
async function reflectWatch(sd,label){
 let j;try{j=await (await fetch('/api/reflect')).json()}catch(e){return}
 const x=(j.jobs||[]).find(v=>v.sd_hash===sd);if(!x)return;
 const n=esc(label||sd.slice(0,12)+'…');
 if(x.state==='läuft'){const pc=x.total?Math.floor(100*x.done/x.total):0;
  rToast('An Reflector <b>'+esc(j.upstream)+'</b>: '+n+' – '+x.done+' von '+x.total+' Blobs<div class="pgb"><i style="width:'+pc+'%"></i></div>',true);setTimeout(()=>reflectWatch(sd,label),1000)}
 else if(x.state==='fertig'){rToast(x.sent||x.sd_sent?'✓ '+n+' an den Reflector gesendet ('+x.sent+' Blobs, '+fmt(x.bytes)+')':'✓ '+n+': Der Reflector hatte schon alles')}
 else rToast('<span class="x">Reflector-Upload fehlgeschlagen:</span> '+esc(x.error||'unbekannt'))}
function libOpenItem(x,title,m){if(/\.(md|markdown|txt)$/i.test(x.title||'')){readOpen({sd_hash:x.sd,title:title,claim_id:m.id,size:x.size,name:m.nm||'',thumbnail:m.th||'',channel_id:m.cid||'',url:m.ch?'@'+m.ch+'/':'',file_name:x.title,release_time:m.rt});return}play(x.sd,title,m.id)}
function libTile(x){
 const m=metaMap[x.sd]||{};const type=ftype(x.title||m.t);
 const title=m.t||x.title||('Stream '+x.sd.slice(0,8));
 const d=el('div','vc lib'+(selMode?' sel':'')+(sel.has(x.sd)?' picked':''));d.dataset.sd=x.sd;
 const th=el('div','th');const ph=el('div','ph',type==='video'&&!fext(x.title)?([...title.trim()][0]||'?').toUpperCase():(fext(x.title)||[...title.trim()][0]||'?').toUpperCase());th.appendChild(ph);
 const tryPoster=()=>lazyPoster(th,x.sd,x.complete?type:'');
 if(thumbs&&m.th&&thumbSrc(m.th)){const i=new Image();i.alt='';i.decoding='async';
  i.onload=()=>{th._done=true;ph.remove();th.insertBefore(i,th.firstChild)};i.onerror=tryPoster;i.src=thumbSrc(m.th)}else tryPoster();
 const pct=x.total?Math.round(100*x.have/x.total):0;
 if(!x.complete){const pg=el('div','pg');const f=el('i');f.style.width=pct+'%';pg.appendChild(f);th.appendChild(pg)}
 const ck=el('div','ck','✓');th.appendChild(ck);if(x.pin){const p=el('div','pnbadge');p.innerHTML=PNS;p.title=T0('Langfristig gesichert');th.appendChild(p)}
 if(type!=='video'){const e=(fext(x.title)||({audio:'AUDIO',image:'FOTO',doc:'DOK',model:'3D',ai:'KI',app:'SOFTWARE'})[type]||'').toUpperCase();const tb=el('div','tb'+(type==='app'?' w':''),e);th.appendChild(tb)}
 {const ss=seenState(x.sd),sm=seenMap[x.sd];if(ss==='done'){d.classList.add('seen');th.appendChild(el('div','seenb','✓ gesehen'))}else if(ss==='part'&&sm&&sm.d>0){const w=el('div','wp'),i=el('i');i.style.width=Math.min(100,100*sm.p/sm.d)+'%';w.appendChild(i);th.appendChild(w)}}
 if(x.complete){const pl=el('div','play');pl.innerHTML='<svg viewBox="0 0 24 24"><path d="M6 4l14 8-14 8z"/></svg>';th.appendChild(pl)}
 else{const run=ldIs(x.sd,'run'),fb=el('button','fetch',(run?ldAn():ldIs(x.sd,'hold')?ldAuf():T0('Nachladen'))+' · '+pct+' %');fb.onclick=e=>{e.stopPropagation();run?ldHold(x.sd):start(x.sd)};th.appendChild(fb)}
 th.onclick=()=>{if(selMode){sel.has(x.sd)?sel.delete(x.sd):sel.add(x.sd);d.classList.toggle('picked',sel.has(x.sd));selInfo()}else if(x.complete)libOpenItem(x,title,m)};
 d.appendChild(th);
 const goCh=()=>{if(selMode||!m.ch)return;showTab('suchen');window.scrollTo(0,0);if(m.cid){$('chead').textContent='Kanal';loadChannel(m.cid,0,m.ch)}else doSearch('@'+m.ch,'channel')};
 const meta=el('div','meta');if(m.ch){const av=avatar(m.ch,'av',m.cid);av.style.cursor='pointer';av.title=m.ch;av.onclick=e=>{e.stopPropagation();goCh()};meta.appendChild(av)}
 const tx=el('div');tx.style.minWidth='0';const tt=el('div','tt');hlText(tt,title,libWords);tt.onclick=()=>{if(!selMode&&x.complete)libOpenItem(x,title,m)};tx.appendChild(tt);
 const sub=[];if(m.ch)sub.push(m.ch);sub.push(fmt(x.size));if(!x.complete)sub.push(x.have+' von '+x.total+' Blobs');if(x.seen)sub.push(T0('nur angesehen'));if(m.rt)sub.push(relDate(m.rt));
 const sl=subLine(sub,m.am?['Einsatz ',lbcS(m.am),m.ea>m.am?T0('Einsatz mit Support: ')+lbcS(m.ea):'']:null);
 if(m.ch&&sl.firstChild&&sl.firstChild.nodeType===3){const t0=sl.firstChild,txt=t0.textContent,k=txt.indexOf(m.ch);if(k===0){const a=el('a','chlink',m.ch);a.href='#';a.onclick=e=>{e.preventDefault();e.stopPropagation();goCh()};t0.textContent=txt.slice(m.ch.length);sl.insertBefore(a,t0)}}
 tx.appendChild(sl);
 {const acts=el('div','acts');acts.style.marginTop='8px';
  if(!GUEST&&m.id){const tb=el('button','alt','Tip');tb.onclick=e=>{e.stopPropagation();tipOpen(m.nm||'',m.id,title)};acts.appendChild(tb)}
  if(x.complete){const sh=el('button','alt','Teilen');sh.onclick=e=>{e.stopPropagation();shareOpen({sd:x.sd,title:title,claim_id:m.id,size:x.size,name:m.nm||'',thumb:m.th||''})};acts.appendChild(sh)}
  if(acts.children.length)tx.appendChild(acts)}
 meta.appendChild(tx);
 const dots=el('button','dots','⋯');dots.title='Mehr';
 dots.onclick=e=>{e.stopPropagation();const it=[];
  if(x.complete)it.push([/\.(md|markdown|txt)$/i.test(x.title||'')?'Lesen':'Abspielen',()=>libOpenItem(x,title,m)]);else if(ldIs(x.sd,'run'))it.push([ldAn(),()=>ldHold(x.sd)]);else it.push([ldIs(x.sd,'hold')?ldAuf():'Fehlende Blobs nachladen',()=>start(x.sd)]);
  if(x.seen)it.push([T0('Behalten'),()=>{delete x.seen;start(x.sd);libSig='';showStreams();rToast('<span class="x">'+T0('Bleibt auf deinem Node')+'</span>')}]);
  it.push(x.pin?[T0('Nicht mehr sichern'),()=>pnDel(x.sd)]:[T0('Langfristig sichern'),()=>pnAdd([x.sd])]);
  if(x.complete)it.push(['An Reflector senden',()=>reflectStart(x.sd,title)]);
  if(m.ch)it.push(['Zum Kanal '+m.ch,goCh]);
  if(m.id)it.push(['Tip / Unterstützen',()=>tipOpen('',m.id,title)]);
  it.push(['Hash kopieren',()=>copyText(x.sd,'Hash kopiert')]);
  it.push(['Löschen',()=>delStreams([x.sd],title),'d']);openMenu(dots,it)};
 meta.appendChild(dots);d.appendChild(meta);return d}
function showStreams(list){
 if(list){allStreams=list;ldKeep(list)}
 const q=$('q').value.trim().toLowerCase();
 const sig=JSON.stringify([allStreams.map(x=>x.sd+x.have+x.total+x.title+(x.pin||'')+(x.seen||'')+(x.complete?'':(LD.get(x.sd)||{}).s||'')),q,libFilter,libStat,libChan,libSort,selMode,thumbs,Object.keys(seenMap).length,Object.values(seenMap).map(s=>Math.round(s.p/20)).join()]);
 if(sig===libSig)return;libSig=sig;
 const box=$('streams');box.textContent='';box.classList.remove('mut');
 // Filterleiste mit Zahlen
 const cnt={all:allStreams.length};allStreams.forEach(x=>{const t=ftype(x.title||(metaMap[x.sd]||{}).t);cnt[t]=(cnt[t]||0)+1});
 const fc=$('fchips');fc.textContent='';
 if(libFilter!=='all'&&!cnt[libFilter])libFilter='all';
 {const nOther=allStreams.length-(cnt.video||0);const isOther=libFilter!=='all'&&libFilter!=='video';
  const add=(k,l,n,on,fn)=>{const b=el('button','fc'+(on?' on':''),l+' '+n);b.onclick=fn;fc.appendChild(b)};
  add('all',T0('Alle'),allStreams.length,libFilter==='all',()=>{libFilter='all';showStreams()});
  if(cnt.video)add('video','Videos',cnt.video,libFilter==='video',()=>{libFilter='video';showStreams()});
  if(nOther>0)add('other',T0('Andere'),nOther,isOther,()=>{libFilter=isOther?'all':(FT.map(f=>f[0]).find(k=>k!=='video'&&cnt[k])||'all');showStreams()});
  if(isOther)FT.forEach(f=>{if(f[0]==='video'||!cnt[f[0]])return;add(f[0],'· '+f[1],cnt[f[0]],libFilter===f[0],()=>{libFilter=f[0];showStreams()})})}
 fc.style.display=Object.keys(cnt).length>2?'':'none';
 const T=libTerms(q);libWords=T.words;const now=Date.now()/1000,metaOf=x=>metaMap[x.sd]||{};
 const base=allStreams.filter(x=>(libFilter==='all'||ftype(x.title||(metaMap[x.sd]||{}).t)===libFilter)&&(!q||libMatch(x,T,q)));
 // Status-Chips mit Zahlen
 const sc={all:base.length,unseen:0,seen:0,part:0,incomplete:0,fresh:0};base.forEach(x=>{const s=seenState(x.sd);if(s==='done')sc.seen++;else sc.unseen++;if(!x.complete)sc.incomplete++;if(metaOf(x).rt&&now-metaOf(x).rt<7*86400)sc.fresh++});
 const fs=$('fstat');fs.textContent='';[['all','Alle'],['unseen','Ungesehen'],['seen','Gesehen'],['incomplete','Unvollständig'],['fresh','Neu (7 Tage)']].forEach(f=>{if(f[0]!=='all'&&!sc[f[0]]&&libStat!==f[0])return;const b=el('button','fc'+(libStat===f[0]?' on':''),f[1]);const sm=el('small',null,String(sc[f[0]]));b.appendChild(sm);b.onclick=()=>{libStat=f[0];showStreams()};fs.appendChild(b)});
 fs.style.display=allStreams.length>3?'':'none';
 const st=base.filter(x=>libStat==='all'||(libStat==='unseen'&&seenState(x.sd)!=='done')||(libStat==='seen'&&seenState(x.sd)==='done')||(libStat==='incomplete'&&!x.complete)||(libStat==='fresh'&&metaOf(x).rt&&now-metaOf(x).rt<7*86400));
 // Kanal-Leiste
 const cc={};st.forEach(x=>{const c=metaOf(x).ch;if(c)cc[c]=(cc[c]||0)+1});const cl=Object.keys(cc).sort((a,b)=>cc[b]-cc[a]||a.localeCompare(b));
 const fch=$('fchan');fch.textContent='';if(libChan&&!cc[libChan]&&!allStreams.some(x=>metaOf(x).ch===libChan))libChan='';
 if(cl.length>1||libChan){cl.slice(0,40).forEach(c=>{const b=el('button','fc ch'+(libChan===c?' on':''),c);b.appendChild(el('small',null,String(cc[c])));b.onclick=()=>{libChan=libChan===c?'':c;showStreams()};fch.appendChild(b)});fch.style.display=''}else fch.style.display='none';
 const shown=st.filter(x=>!libChan||metaOf(x).ch===libChan);
 const ttl=x=>(metaOf(x).t||x.title||'').toLowerCase();
 shown.sort(libSort==='az'?(a,b)=>ttl(a).localeCompare(ttl(b),'de'):libSort==='chan'?(a,b)=>(metaOf(a).ch||'~').localeCompare(metaOf(b).ch||'~','de')||ttl(a).localeCompare(ttl(b),'de'):libSort==='big'?(a,b)=>b.size-a.size:libSort==='small'?(a,b)=>a.size-b.size:libSort==='seen'?(a,b)=>((seenMap[b.sd]||{}).t||0)-((seenMap[a.sd]||{}).t||0)||(metaOf(b).rt||0)-(metaOf(a).rt||0):(a,b)=>(metaOf(b).rt||0)-(metaOf(a).rt||0));
 // Weiterschauen (nur ohne Suche und Filter)
 {const lr=$('lresume');lr.textContent='';const rs=(!q&&libFilter==='all'&&libStat==='all'&&!libChan)?allStreams.filter(x=>x.complete&&seenState(x.sd)==='part').sort((a,b)=>seenMap[b.sd].t-seenMap[a.sd].t).slice(0,8):[];
  if(rs.length){lr.appendChild(el('h4',null,'Weiterschauen'));const row=el('div','rrow');rs.forEach(x=>{const m=metaOf(x),sm=seenMap[x.sd],c=el('div','rc'),th=el('div','rth');const u=(thumbs&&m.th&&thumbSrc(m.th))||posterGet(x.sd);if(u)th.style.backgroundImage='url("'+u+'")';
   const left=Math.max(1,Math.round((sm.d-sm.p)/60));th.appendChild(el('span',null,'noch '+left+' Min'));const bar=el('b');bar.style.width=Math.min(100,100*sm.p/sm.d)+'%';th.appendChild(bar);c.appendChild(th);c.appendChild(el('div','rt',m.t||x.title||''));
   c.onclick=()=>{resumeSd=x.sd;resumeT=sm.p;play(x.sd,m.t||x.title||'',m.id)};row.appendChild(c)});lr.appendChild(row);lr.style.display=''}else lr.style.display='none'}
 const done=shown.filter(x=>x.complete).length;
 $('scount').textContent=shown.length+(shown.length===1?' Eintrag':' Einträge')+(done<shown.length?' · '+(shown.length-done)+' unvollständig':'');
 if(!allStreams.length){box.classList.add('mut');box.textContent='Noch nichts in der Bibliothek. Lade ein Video über die Suche oder per Hash.';selInfo();return}
 if(!shown.length){box.classList.add('mut');box.textContent='Nichts gefunden.';selInfo();return}
 {const fk=JSON.stringify([q,libFilter,libStat,libChan,libSort]);if(fk!==libFk){libFk=fk;libShow=LIB_PAGE}
  libNow=shown.slice(0,libShow);libNow.forEach(x=>box.appendChild(libTile(x)));libFill();
  if(shown.length>libShow){const mb=el('button','alt','Mehr anzeigen ('+(shown.length-libShow)+' weitere)');mb.style.cssText='grid-column:1/-1;margin:8px 0';mb.onclick=()=>{libShow+=LIB_PAGE;libSig='';showStreams()};box.appendChild(mb)}}
 selInfo()}

