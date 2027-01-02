/* ---- Bibliothek: Kopf, Reiter, Übersicht, Kanäle, Lädt ---- */
let libTab='ov';try{libTab=localStorage.getItem('lib:tab')||'ov'}catch(e){}
function libSetTab(t){libTab=t;try{localStorage.setItem('lib:tab',t)}catch(e){}libExSig='';libExtra();if(t==='pn')pnList();if(t==='all')libFill()}
let libExSig='',pnAll=0;/*Zahl aller gesicherten Einträge, sobald der Reiter sie geholt hat*/
function libCard(x){const m=metaMap[x.sd]||{},type=ftype(x.title||m.t),title=m.t||x.title||('Stream '+x.sd.slice(0,8));
 const c=el('div','lc'),th=el('div','lth');th.appendChild(el('div','ph',(fext(x.title)&&type!=='video'?fext(x.title):[...title.trim()][0]||'?').toUpperCase()));
 const tryP=()=>lazyPoster(th,x.sd,x.complete?type:'');
 if(thumbs&&m.th&&thumbSrc(m.th)){const i=new Image();i.alt='';i.decoding='async';i.onload=()=>{th._done=true;const p=th.querySelector('.ph');if(p)p.remove();th.insertBefore(i,th.firstChild)};i.onerror=tryP;i.src=thumbSrc(m.th)}else tryP();
 const sm=seenMap[x.sd];if(sm&&sm.d>0&&seenState(x.sd)==='part'){const left=Math.max(1,Math.round((sm.d-sm.p)/60));th.appendChild(el('span','lb','noch '+left+' Min'));const p=el('i','lp');p.style.width=Math.min(100,100*sm.p/sm.d)+'%';th.appendChild(p)}
 else if(!x.complete){const p=(x.total?Math.round(100*x.have/x.total):0)+' %';th.appendChild(el('span','lb',ldIs(x.sd,'hold')?ldW('angehalten','paused')+' · '+p:ldIs(x.sd,'run')?'lädt '+p:T0('unvollständig')+' · '+p))}
 else if(seenState(x.sd)==='done')th.appendChild(el('span','lb','✓ gesehen'));
 c.appendChild(th);c.appendChild(el('div','ltt',title));c.appendChild(el('div','lss',[m.ch,fmt(x.size)].filter(Boolean).join(' · ')));
 c.onclick=()=>{if(x.complete)libOpenItem(x,title,m);else if(ldIs(x.sd,'run'))ldHold(x.sd);else start(x.sd)};if(!x.complete)c.title=ldIs(x.sd,'run')?ldAn():ldAuf();return c}
function libShelf(title,list,more){if(!list.length)return null;const w=el('div');const h=el('div','lsec');h.appendChild(el('b',null,title));
 if(more){const b=el('button',null,more[0]);b.onclick=more[1];h.appendChild(b)}w.appendChild(h);const r=el('div','lsh');list.forEach(x=>r.appendChild(libCard(x)));w.appendChild(r);return w}
function libChanStats(){const cc={};allStreams.forEach(x=>{const m=metaMap[x.sd]||{};if(!m.ch)return;const c=cc[m.ch]||(cc[m.ch]={n:m.ch,id:m.cid||'',k:0,b:0});c.k++;c.b+=x.size||0;if(!c.id&&m.cid)c.id=m.cid});
 return Object.values(cc).sort((a,b)=>b.k-a.k||a.n.localeCompare(b.n))}
function libGoChan(n){libChan=n;libStat='all';libFilter='all';libSig='';libSetTab('all');showStreams()}

let libHdSig='';
function libHead(all,inc,bytes,chs){
 const top=all.filter(x=>x.complete).slice().sort((a,b)=>((metaMap[b.sd]||{}).rt||0)-((metaMap[a.sd]||{}).rt||0)).slice(0,4);
 const sig=JSON.stringify([all.length,bytes,chs.length,inc.length,top.map(x=>x.sd),thumbs,Object.keys(metaMap).length>0]);if(sig===libHdSig)return;libHdSig=sig;
 $('libsub').textContent=all.length?'Alles, was dein Node geladen hat':'Noch leer. Lade ein Video über die Suche oder per Hash.';
 const st=$('libst');st.textContent='';[[nf(all.length),'Einträge'],[fmt(bytes),'belegt'],[nf(chs.length),'Kanäle']].concat(inc.length?[[nf(inc.length),'lädt']]:[]).forEach(a=>{const d=el('span');d.appendChild(el('b',null,a[0]));d.appendChild(document.createTextNode(' '+T0(a[1])));st.appendChild(d)});
 const mo=$('libmos');mo.textContent='';
 for(let k=0;k<4;k++){const x=top[k],m=x?(metaMap[x.sd]||{}):{},c=el('i');const u=(thumbs&&m.th&&thumbSrc(m.th))||(x&&posterGet(x.sd))||'';
  if(u)c.style.backgroundImage='url("'+u+'")';else c.style.background='linear-gradient(135deg,'+avColor(m.ch||String(k))+'55,#0b1118)';mo.appendChild(c)}}
function libExtra(){
 const all=allStreams||[];const sig=JSON.stringify([all.length,all.reduce((a,x)=>a+(x.size||0),0),all.filter(x=>!x.complete).length,all.filter(x=>x.pin).length,pnAll,libTab,Object.keys(seenMap).length,Object.values(seenMap).map(s=>Math.round(s.p/20)).join(),Object.keys(metaMap).length,thumbs,all.filter(x=>!x.complete).map(x=>(libTab==='dl'?x.have:'')+((LD.get(x.sd)||{}).s||'')).join()]);
 if(sig===libExSig)return;libExSig=sig;
 const inc=all.filter(x=>!x.complete),bytes=all.reduce((a,x)=>a+(x.size||0),0),chs=libChanStats();
 libHead(all,inc,bytes,chs);
 const tb=$('libtabs');tb.textContent='';[['ov','Übersicht',0],['all','Alles',all.length],['ch','Kanäle',chs.length],['dl','Lädt',inc.length],...(GUEST?[]:[['pn',T0('Gesichert'),Math.max(pnAll,all.filter(x=>x.pin).length)]])].forEach(t=>{const b=el('button',(libTab===t[0]?'on':''),t[1]);b.type='button';if(t[2]){b.appendChild(el('small',null,String(t[2])))}b.onclick=()=>libSetTab(t[0]);tb.appendChild(b)});
 $('libov').hidden=libTab!=='ov';$('libal').hidden=libTab!=='all';$('libch').hidden=libTab!=='ch';$('libdl').hidden=libTab!=='dl';$('libpn').hidden=libTab!=='pn';
 if(libTab==='ov'){const sh=$('libshelves');sh.textContent='';const done=all.filter(x=>x.complete);
  const rt=x=>(metaMap[x.sd]||{}).rt||0;
  const neu=done.slice().sort((a,b)=>rt(b)-rt(a)).slice(0,12);
  const a=libShelf('Neueste',neu,['Alle ›',()=>{libSort='new';libSetTab('all')}]);if(a)sh.appendChild(a);
  if(chs.length){const w=el('div');const h=el('div','lsec');h.appendChild(el('b',null,'Meine Kanäle'));const b=el('button',null,'Alle ›');b.onclick=()=>libSetTab('ch');h.appendChild(b);w.appendChild(h);
   const r=el('div','lchr');chs.slice(0,14).forEach(c=>{const d=el('div','lchb');d.appendChild(avatar(c.n,'av',c.id));d.appendChild(el('span',null,c.n));d.onclick=()=>libGoChan(c.n);r.appendChild(d)});w.appendChild(r);sh.appendChild(w)}
  const big=done.slice().sort((a,b)=>b.size-a.size).slice(0,10);const g=libShelf('Größte Dateien',big,['Aufräumen ›',()=>{libSort='big';libSetTab('all')}]);if(g)sh.appendChild(g);
  if(!all.length)sh.appendChild(el('div','sm mut','Noch nichts in der Bibliothek.'))}
 if(libTab==='ch'){const b=$('libch');b.textContent='';const g=el('div','lchg');chs.forEach(c=>{const d=el('div','lchc');d.appendChild(avatar(c.n,'av',c.id));const t=el('div');t.style.minWidth='0';t.appendChild(el('b',null,c.n));t.appendChild(el('span',null,c.k+' · '+fmt(c.b)));d.appendChild(t);d.onclick=()=>libGoChan(c.n);g.appendChild(d)});
  b.appendChild(chs.length?g:el('div','sm mut','Noch keine Kanäle erkannt.'))}
 if(libTab==='dl'){const b=$('libdl');b.textContent='';if(!inc.length)b.appendChild(el('div','sm mut','Nichts in Arbeit. Alles ist vollständig geladen.'));else{const run=inc.filter(x=>ldIs(x.sd,'run')),hold=inc.filter(x=>ldIs(x.sd,'hold')),w=el('div','inl');w.style.cssText='gap:8px;flex-wrap:wrap;margin-bottom:12px';
   const k=(t,f)=>{const q=el('button','alt',t);q.type='button';q.onclick=async()=>{q.disabled=true;await f();load();loadStreams()};w.appendChild(q)};
   if(run.length>1)k(ldW('Alle anhalten','Pause all'),()=>fetch('/api/pause/all',{method:'POST'}).catch(()=>{}));if(hold.length>1)k(ldW('Alle fortsetzen','Resume all'),async()=>{for(const x of hold)await start(x.sd)});if(w.children.length)b.appendChild(w);
   const r=el('div','lchg');inc.forEach(x=>r.appendChild(libCard(x)));b.appendChild(r)}
  const jb=$('jobs');if(jb&&jb.parentNode!==b)b.appendChild(jb)}
 else{const jb=$('jobs');if(jb&&$('libal')&&jb.parentNode!==$('libal'))$('libal').insertBefore(jb,$('streams'))}}
{const _ss=showStreams;showStreams=function(l){_ss(l);try{libExtra()}catch(e){}}}
$('libmore').onclick=e=>{e.stopPropagation();openMenu($('libmore'),[['Stream per Hash laden',()=>{libSetTab('all');const d=document.querySelector('#libal details.more');if(d){d.open=true;d.scrollIntoView({block:'center'})}}],['Größte zuerst (Aufräumen)',()=>{libSort='big';$('lsort').value='big';libSetTab('all');libSig='';showStreams()}],['Neueste zuerst',()=>{libSort='new';$('lsort').value='new';libSetTab('all');libSig='';showStreams()}]])};

$('q').oninput=()=>showStreams();
$('lsort').value=libSort;$('lsort').onchange=e=>{libSort=e.target.value;try{localStorage.setItem('lib:sort',libSort)}catch(x){}showStreams()};
$('selmode').onclick=()=>{selMode=!selMode;if(!selMode)sel.clear();libSig='';showStreams()};
$('delsel').onclick=()=>delStreams([...sel],'');
$('pinsel').onclick=async()=>{const l=[...sel];if(!await pnAdd(l))return;selMode=false;sel.clear();libSig='';showStreams();rToast('<span class="x">✓</span> '+T0('Langfristig gesichert')+': '+l.length)};
let askFn=null;
/*Gibt der Nutzer weiter, was er schaut? Dann bleibt es nach dem Ansehen liegen, bis der Platz gebraucht wird*/
const shareOn=()=>!!(cur&&cur.way&&cur.way.share&&cur.way.share.set==='1');
function askLoadWatch(title,size,fn){askFn=fn;$('adt').textContent=title||'Video';$('adinfo').textContent=shareOn()?'Das Video wird abgespielt'+(size?' ('+fmt(size)+')':'')+'. Danach können es andere bei dir laden, bis dein Node den Platz braucht.':'Das Video wird abgespielt'+(size?' ('+fmt(size)+')':'')+' und danach wieder gelöscht. Mit „Behalten“ im Player bleibt es auf deinem Node.';$('adnever').checked=false;$('adyes').textContent='Abspielen';$('adnever').parentNode.style.display='none';$('askdlg').style.display='flex'}
function askLoad(title,size,fn,subscribed){let skip=!!subscribed;try{skip=skip||localStorage.getItem('askload')==='0'}catch(e){}
 const mx=parseFloat(lsGet('askmax',''));if(mx>0&&size>mx*1048576)skip=false;
 if(skip){fn();return}
 askFn=fn;$('adt').textContent=title||'Video';$('adinfo').textContent='Das Video wird auf deinen Node geladen'+(size?' ('+fmt(size)+')':'')+' und dort auch für andere angeboten. Das belegt Speicher.';$('adnever').checked=false;$('adyes').textContent='Laden';$('adnever').parentNode.style.display='';$('askdlg').style.display='flex'}
$('adno').onclick=()=>{$('askdlg').style.display='none';askFn=null};
$('askdlg').onclick=e=>{if(e.target===$('askdlg'))$('adno').onclick()};
$('adyes').onclick=()=>{if($('adnever').checked){try{localStorage.setItem('askload','0')}catch(e){}askmShow()}$('askdlg').style.display='none';const f=askFn;askFn=null;if(f)f()};
async function start(h,w){$('gomsg').textContent='';/*w: nur zum Ansehen*/
 metaPush([h]);const me=ldMine.has(h);if(me){ldPend.add(h);ldSet(h,{s:'run'})}
 try{const r=await fetch('/api/get/'+h+(w?'?watch=1':''),{method:'POST'});const j=await r.json();
  if(!j.ok){$('gomsg').textContent=j.error||'Fehler';if(me)ldFail(h,j.error||'Fehler');return}
  if(j.seen&&window.tmpMark)tmpMark(h);else if(!w&&window.tmpKeep)tmpKeep(h);
  if(me&&LD.has(h))LD.get(h).t=Date.now();
  $('gomsg').textContent=j.note||'gestartet';if(!GUEST){load();loadStreams()}}catch(e){$('gomsg').textContent='nicht erreichbar';if(me)ldFail(h,'nicht erreichbar')}finally{ldPend.delete(h)}}
$('go').onclick=()=>{const h=$('hash').value.trim().toLowerCase();
 if(!/^[0-9a-f]{96}$/.test(h)){$('gomsg').textContent='Der Hash muss 96 Hex-Zeichen haben';return}
 start(h);$('hash').value=''};

function claimMsg(t){$('cmsg').textContent=t}
const PAGE=12;let chanCtx=null;let chanOrder='release_time';
let thumbs=true;try{if(localStorage.getItem('thumbs2')==='0')thumbs=false}catch(e){}
const AVC=['#19c9b8','#3b82f6','#a78bfa','#f472b6','#fbbf24','#34d399','#fb923c','#60a5fa'];
function avColor(s){let h=0;for(const c of String(s||''))h=(h*31+c.charCodeAt(0))>>>0;return AVC[h%AVC.length]}
function chanOfUrl(u){u=String(u||'').replace(/^lbry:\/\//,'');return u.indexOf('/')>0?cleanName(u.split('/')[0]):''}
function cleanName(n){return String(n||'').replace(/^lbry:\/\//,'').replace(/^@/,'').split('#')[0].split(':')[0]}
function avatar(name,cls,id,known){const n=cleanName(name);const a=el('div',cls||'av',([...n][0]||'?').toUpperCase());a.style.background=avColor(n);
 /*known: das Bild steht schon in der Antwort (leer: Der Kanal hat keins)*/
 if(id){if(known!==undefined&&chCache[id]!==known){chCache[id]=known;chSave()}chanAvatar(a,id,n)}return a}
/* Kanalbilder: kommen aus dem Kanal-Claim, laufen über den Bild-Proxy des Nodes und werden gemerkt */
let chCache={};try{chCache=JSON.parse(localStorage.getItem('chthumb')||'{}')||{}}catch(e){}
const chWait={},chQ=[];let chBusy=0;
function chSave(){try{const k=Object.keys(chCache);if(k.length>400)k.slice(0,k.length-400).forEach(x=>delete chCache[x]);localStorage.setItem('chthumb',JSON.stringify(chCache))}catch(e){}}
function paintAv(a,url){const src=thumbSrc(url);if(!src)return;const i=new Image();i.alt='';i.decoding='async';
 const show=()=>{a.textContent='';a.style.background='none';a.appendChild(i)};i.src=src;if(i.complete&&i.naturalWidth)show();else i.onload=show}
function chanAvatar(a,id,name){
 if(!thumbs)return;const c=chCache[id];
 if(c!==undefined){if(c)paintAv(a,c);return}
 const w=chWait[id]=chWait[id]||[];w.push(a);if(w.length>1)return;chQ.push({id:id,name:name});chPump()}
function chPump(){
 while(chBusy<2&&chQ.length){const j=chQ.shift();chBusy++;
  (async()=>{let url=null;
   try{const r=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://@'+j.name+'#'+j.id))).json();
    if(r.ok){const it=(r.items||[]).find(x=>x.kind==='channel');url=it&&it.thumbnail?it.thumbnail:''}}catch(e){}
   const w=chWait[j.id]||[];delete chWait[j.id];
   if(url!==null){chCache[j.id]=url;chSave();if(url)w.forEach(a=>paintAv(a,url))}
   chBusy--;chPump()})()}}
let chInfo={};try{chInfo=JSON.parse(localStorage.getItem('chinfo')||'{}')||{}}catch(e){}
const ciQ=[];let ciBusy=0;
function chanInfo(id,name,cb){const c=chInfo[id];if(c){cb(c);if(Date.now()-(c.t||0)<6*3600e3)return}ciQ.push({id:id,name:name,cb:cb});ciPump()}
function ciPump(){while(ciBusy<2&&ciQ.length){const j=ciQ.shift();ciBusy++;
 (async()=>{try{const r=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://@'+j.name+'#'+j.id))).json();
  if(r.ok){const it=(r.items||[]).find(x=>x.kind==='channel');if(it){const c={am:it.amount||0,ea:it.effective_amount||0,v:it.videos||0,t:Date.now()};chInfo[j.id]=c;
   try{const k=Object.keys(chInfo);if(k.length>300)k.slice(0,k.length-300).forEach(z=>delete chInfo[z]);localStorage.setItem('chinfo',JSON.stringify(chInfo))}catch(e){}
   if(chCache[j.id]===undefined&&typeof it.thumbnail==='string'){chCache[j.id]=it.thumbnail;chSave()}j.cb(c)}}}catch(e){}
  ciBusy--;ciPump()})()}}
function chanAmt(c){const t=c&&(c.ea||c.am);return t?['Unterstützt mit ',lbcS(t)]:null}
function thumbSrc(u){return(typeof u==='string'&&/^https:\/\//.test(u))?'/api/thumb?u='+encodeURIComponent(u):null}
function thumbBox(x,onclick){
 const th=el('div','th');const ph=el('div','ph',([...(x.title||x.name||'').trim()][0]||'?').toUpperCase());th.appendChild(ph);
 const src=thumbs?thumbSrc(x.thumbnail):null;
 if(src){const i=el('img');i.alt='';i.loading='lazy';i.decoding='async';i.onload=()=>ph.remove();i.onerror=()=>i.remove();i.src=src;if(i.complete&&i.naturalWidth)ph.remove();th.appendChild(i)}
 const pl=el('div','play');pl.innerHTML='<svg viewBox="0 0 24 24"><path d="M6 4l14 8-14 8z"/></svg>';th.appendChild(pl);
 th.onclick=onclick;return th}
function skel(box,n){for(let i=0;i<(n||6);i++){const d=el('div','vc skel');d.appendChild(el('div','th'));d.appendChild(el('div','l'));d.appendChild(el('div','l s'));box.appendChild(d)}}
function relDate(t){if(!t)return'';const d=Math.floor(Date.now()/1000-t);if(d<0){const D=new Date(t*1000);return (window.tr||function(x){return x})('Premiere am')+' '+D.toLocaleDateString(LOC)+' '+D.toLocaleTimeString(LOC,{hour:'2-digit',minute:'2-digit'})}
 /* Englisch gleich fertig bauen: „vor 5 Tagen“ mitten in einer Zeile würde sonst zu „ago 5 days“ */
 const en=/^en/.test(LOC),ag=(n,u,v)=>en?n+' '+(v||u)+' ago':'vor '+n+' '+u,dy=Math.round(d/86400);
 if(d<3600)return ag(Math.max(1,Math.round(d/60)),'min');if(d<86400)return ag(Math.round(d/3600),'h');if(d<86400*30)return ag(dy,dy===1?'Tag':'Tagen',dy===1?'day':'days');
 return new Date(t*1000).toLocaleDateString(LOC)}
function fmtDur(n){n=Math.round(n);if(!(n>0))return'';const h=Math.floor(n/3600),m=Math.floor(n%3600/60),sc=n%60,z=v=>String(v).padStart(2,'0');return h?h+':'+z(m)+':'+z(sc):m+':'+z(sc)}
function subLine(parts,amt){const d=el('div','sub');d.appendChild(document.createTextNode(parts.join(' · ')));if(amt){if(parts.length)d.appendChild(document.createTextNode(' · '));const w=el('span','amt');if(amt[2])w.title=amt[2];{const a0=el('span','al',amt[0]);w.appendChild(a0);w.appendChild(document.createTextNode(amt[1]))}d.appendChild(w)}return d}
function vTile(x){
 if(x.kind==='channel'){
  const d=el('div','vc chan');d.appendChild(avatar(x.name,'av',x.claim_id,x.thumbnail));const b=el('div','body');
  b.appendChild(el('div','tt',x.title||x.name));b.appendChild(subLine([(x.url||x.name)+(x.videos?' · '+x.videos+' '+T0('Beiträge'):'')],chanAmt({am:x.amount,ea:x.effective_amount})));
  const acts=el('div','acts');acts.style.marginTop='8px';
  const vb=el('button','','Videos ansehen');vb.onclick=()=>loadChannel(x.claim_id,0,x.url||x.name);acts.appendChild(vb);
  if(!GUEST){const sb=el('button','alt',subIds.has(x.claim_id)?'Abonniert ✓':'Abonnieren');sb.disabled=subIds.has(x.claim_id);sb.onclick=()=>subAdd(x.claim_id,x.url||x.name,true,true,0,sb);acts.appendChild(sb);const tc=el('button','alt','Unterstützen');tc.onclick=()=>tipOpen(x.name,x.claim_id,x.title||x.name,'support');acts.appendChild(tc)}
  b.appendChild(acts);d.appendChild(b);return d}
 metaPut(x);
 const d=el('div','vc');if(x.sd_hash){d.dataset.sd=x.sd_hash;d.dataset.sz=x.size||0;if(x.local)d.dataset.loc='1'}
 const open=()=>{if(!x.sd_hash)return;if(x.release_time>Date.now()/1000+60){claimMsg(T0('Dieses Video hat noch keine Premiere gehabt')+': '+relDate(x.release_time));return}watch(x)};
 const th=thumbBox(x,open);
 if(x.local)th.appendChild(el('div','badge','lokal'));
 if(x.fee)th.appendChild(window.feeBadge(x));
 if(isSoftItem(x)){const pl=th.querySelector('.play');if(pl)pl.innerHTML='<svg viewBox="0 0 24 24"><path d="M12 3v11m0 0l-4-4m4 4l4-4M5 19h14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>';const b=el('div','dur','Software · '+softExt(x));th.appendChild(b)}
 {const dt=fmtDur(x.duration);if(dt)th.appendChild(el('div','dur',dt))}
 {const tb=typeBadge(x);if(tb)th.appendChild(tb)}
 d.appendChild(th);
 const cn=chanOfUrl(x.url)||cleanName(x._chan);
 const cid=x.channel_id||x._chanId;
 const meta=el('div','meta');const av=avatar(cn||'?','av',cid,x.channel_thumb);if(cid){av.onclick=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(cid,0,cn)}}meta.appendChild(av);
 const tx=el('div');tx.style.minWidth='0';const tt=el('div','tt',x.title||x.name);tt.onclick=open;if(x.description)tt.title=x.description.slice(0,300);tx.appendChild(tt);
 const sub=[];if(cn&&!cid)sub.push(cn);if(x.release_time)sub.push(relDate(x.release_time));if(x.size)sub.push(fmt(x.size));
 if(cid&&cn){const kb=el('button','chip');kb.type='button';kb.title='Kanal öffnen';kb.appendChild(document.createTextNode(cn+' '));kb.appendChild(el('span','chv','›'));kb.onclick=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(cid,0,cn)};tx.appendChild(kb)}
 tx.appendChild(subLine(sub,x.amount?['Einsatz ',lbcS(x.amount),x.effective_amount>x.amount?T0('Einsatz mit Support: ')+lbcS(x.effective_amount):'']:null));
 {const acts=el('div','acts');acts.style.marginTop='8px';if(!GUEST&&x.sd_hash&&(!x.local||LD.has(x.sd_hash)))acts.appendChild(ldBtn(x));
  if(!GUEST&&x.claim_id&&x.name){const tb=el('button','alt','Tip');tb.onclick=()=>tipOpen(x.name,x.claim_id,x.title||x.name);acts.appendChild(tb)}
  if(x.sd_hash){const sh=el('button','alt','Teilen');sh.onclick=()=>shareOpen({sd:x.sd_hash,title:x.title||x.name,claim_id:x.claim_id,size:x.size,name:x.name,thumb:x.thumbnail||''});acts.appendChild(sh)}
  if(!GUEST&&x.claim_id&&x.name)acts.appendChild(pickBtn({kind:'stream',id:x.claim_id,name:x.name,author:cn,title:x.title||x.name}));
  if(acts.children.length)tx.appendChild(acts)}
 meta.appendChild(tx);if(!GUEST&&x.claim_id&&x.name){const mb=el('button','vmore');mb.type='button';mb.title='Mehr';mb.setAttribute('aria-label','Mehr');mb.innerHTML=LSI.more;mb.onclick=e=>{e.stopPropagation();lsMenu(x)};meta.appendChild(mb)}d.appendChild(meta);if(LD.has(x.sd_hash))ldTile(d,LD.get(x.sd_hash));return d}
/*Karten einer Liste setzen. Was schon dasteht und sich nicht geändert hat, bleibt stehen: Sonst laden alle Bilder neu, und die Seite blitzt*/
const CARDKEY=['claim_id','title','thumbnail','sd_hash','size','local','duration','amount','effective_amount','channel_thumb','release_time'];
const cardKey=x=>LANG+JSON.stringify(CARDKEY.map(f=>x[f])),cardOld=box=>{const m=new Map();[...box.children].forEach(e=>{if(e._k)m.set(e._k,e)});return m};
function cardFor(old,x,make){const k=cardKey(x),e=old.get(k);if(e){old.delete(k);return e}const n=(make||vTile)(x);n._k=k;return n}
function vCards(box,items,make){const old=cardOld(box),l=items.map(x=>cardFor(old,x,make));
 if(l.length!==box.children.length||l.some((e,i)=>box.children[i]!==e))box.replaceChildren(...l)}
/*Weiter zählt kein Suchserver: ältere bis 10.000, neuere bis 1.000. Steht eine dieser Zahlen da, können es mehr sein*/
const capped=t=>t>=10000||t===1000;
/*Blättern. So weit hinten eine Seite auch liegt, der Node findet sie. Nur nach Datum: in anderer Reihenfolge endet die Liste beim Suchserver*/
function pager(box,j){
 if(!chanCtx||j.noPager)return;
 const all=j.ytotal||(/^release_time/.test(chanOrder)&&capped(j.total)?chTabNum(chanCtx.id):j.total),last=Math.ceil(all/PAGE),cur=Math.floor(j.offset/PAGE)+1;
 if(last===1&&cur===1)return;
 const r=el('div','acts full');r.style.cssText='margin:10px 0;align-items:center;flex-wrap:wrap';
 const to=p=>loadChannel(chanCtx.id,(p-1)*PAGE,chanCtx.name),pn=el('span','mut sm');
 const prev=el('button','alt','← Neuere');prev.disabled=cur<=1;prev.onclick=()=>to(cur-1);
 const next=el('button','alt','Ältere →');next.disabled=!!last&&cur>=last;next.onclick=()=>to(cur+1);
 pn.dataset.pn=cur;chPageNum(pn,last);r.append(prev,pn,next);
 const jw=el('span');jw.style.cssText='display:inline-flex;gap:6px;align-items:center;flex-basis:100%;margin-top:6px';const inp=el('input');inp.type='number';inp.min=1;inp.inputMode='numeric';inp.placeholder=T0('Seite');inp.style.cssText='width:84px;padding:9px;border:1px solid var(--bd);border-radius:10px';
 const go=el('button','alt','Gehe zu Seite');go.type='button';go.onclick=()=>{const p=parseInt(inp.value)||0,l=+pn.dataset.last;if(p>0)to(l?Math.min(p,l):p)};inp.onkeydown=e=>{if(e.key==='Enter')go.click()};jw.append(inp,go);r.appendChild(jw);box.appendChild(r)}
/*last: letzte Seite, 0 = noch nicht gezählt*/
function chPageNum(e,last){e.dataset.last=last;e.textContent='Seite '+(+e.dataset.pn).toLocaleString(LOC)+(last?' von '+last.toLocaleString(LOC):'')}
/* Anzahl je Typ im Kanal: Kopfzeile sagt Videos, Beiträge (gemischt) oder Artikel */
const CHT=(()=>{try{return JSON.parse(localStorage.getItem('chtyp')||'{}')}catch(e){return{}}})(),CHTF={};
/*Einträge im ganzen Kanal. `n` aus einer Liste zählt nur deren Art*/
function chAll(id,n){const c=CHT[id];return Math.max(c&&c.total||0,n|0)}
const chType=()=>chanTab==='p'?'document':'media';
/*Zahl eines Kanals zum Hinschreiben. Ab 10.000 weiß sie erst die eigene Zählung des Nodes, bis dahin steht ein „+“ dahinter*/
const chNum=(id,n)=>{const c=CHT[id],open=!c||c.more!==false;return(c&&c.approx&&n>=10000?'≈ ':'')+(+n).toLocaleString(LANG==='en'?'en':'de')+(open&&capped(n)?'+':'')};
/*Einträge, die der gewählte Reiter zeigt. 0: noch nicht gezählt*/
function chTabNum(id){const c=CHT[id];return !c||c.more!==false?0:chanTab==='p'?c.doc:c.list||0}
/*Zeile über der Liste: wie viele davon, und wovon*/
function chanMsg(j){const id=chanCtx.id,c=CHT[id];return chanCtx.name+': '+chNum(id,capped(j.total)&&chTabNum(id)||j.total)+' '+T0(chanTab==='p'?'Artikel':c&&c.doc?'Videos':chLabel(id))}
function chLabel(id){const c=CHT[id];if(!c||!c.total)return'Videos';const o=c.doc+c.audio+c.image;return!o&&c.video>=c.total?'Videos':c.doc>=c.total?'Artikel':'Beiträge'}
function chTotText(id,n){const c=CHT[id],lab=chLabel(id);let s=chNum(id,n)+' '+T0(lab);
 if(lab==='Beiträge'){const p=[],f=v=>chNum(id,v).replace('≈ ','');if(c.doc)p.push(f(c.doc)+' '+T0('Artikel'));if(c.video)p.push(f(c.video)+' Videos');if(c.audio)p.push(f(c.audio)+' Audio');if(c.image)p.push(f(c.image)+' '+T0('Bilder'));const o=c.total-c.doc-c.video-c.audio-c.image;if(o>0)p.push(f(o)+' '+T0('Sonstige'));if(p.length)s+=' · '+p.join(' · ')}return s}
function chTotSet(e,id,n){e.textContent=chTotText(id,n)+(e.dataset.srv||'')}
function chTabPaint(id){const c=CHT[id];document.querySelectorAll('[data-chtab]').forEach(b=>{const k=b.dataset.chtab;if(k==='i'||k==='f'||k==='r')return;if(k==='sw'){/*nur fragen, wenn der Kanal mehr als Videos hat*/if(c&&c.total>c.video&&b.style.display==='none')relChan(id).then(a=>{if(b.isConnected&&chanCtx&&chanCtx.id===id&&a.some(relShow))b.style.display=''}).catch(()=>{});return}const n=c?(k==='p'?c.doc:c.video):0;if(k==='d')return;b.textContent=T0(k==='p'?'Artikel':'Videos')+(c&&c.total&&c.doc&&c.video?' '+chNum(id,n):'');if(k==='p')b.style.display=(c&&c.total&&!c.doc&&chanTab!=='p')?'none':''})}
function chTypes(id){if(!CHTF[id])CHTF[id]=fetch('/api/chantypes?id='+encodeURIComponent(id)).then(r=>r.json()).then(j=>{if(j&&j.ok){CHT[id]=j;try{localStorage.setItem('chtyp',JSON.stringify(CHT))}catch(e){}}return j}).catch(()=>{delete CHTF[id];return null});
 return CHTF[id].then(j=>{if(j&&j.ok){document.querySelectorAll('[data-chtot="'+id+'"]').forEach(e=>{if(j.total)chTotSet(e,id,j.total)});chTabPaint(id);{const e=document.querySelector('#cres-list [data-pn]'),n=chTabNum(id);if(e&&!+e.dataset.last&&n&&chanCtx&&chanCtx.id===id)chPageNum(e,Math.ceil(n/PAGE))}if(chanCtx&&chanCtx.id===id&&chanLast&&chanLast._id===id&&chanLast._tab===chanTab&&chanLast.total&&$('cmsg').textContent.startsWith(chanCtx.name+': '))claimMsg(chanMsg(chanLast))}})}
