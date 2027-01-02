/* ---- Langfristig sichern: Schild am Player, Reiter „Gesichert“ in der Bibliothek, ganze Kanäle. Der Node dazu: pins.rs ---- */
const PNS='<svg class="pns" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3l7 3v5.5c0 4.4-3 7.8-7 9.5-4-1.7-7-5.1-7-9.5V6z"/><path class="hk" d="M8.8 12.2l2.3 2.3 4.2-4.6"/></svg>';
let pnT=0,pnLT=0,pnMeta=0,pnCT=0,pnChans=new Set(),pnInfo={};
const pnOk=h=>/^[0-9a-f]{96}$/.test(h||'');
/*heute, 14:20*/
function pnWhen(t){const d=new Date(t*1000),n=new Date(),day=x=>new Date(x.getFullYear(),x.getMonth(),x.getDate()).getTime(),k=Math.round((day(d)-day(n))/864e5),w={'-1':'gestern',0:'heute',1:'morgen'}[k];
 return(w?T0(w):d.toLocaleDateString(LOC))+', '+d.toLocaleTimeString(LOC,{hour:'2-digit',minute:'2-digit'})}
async function pnCall(p,body){let j;try{j=await (await fetch('/api/pins/'+p,{method:'POST',body:body?JSON.stringify(body):undefined})).json()}catch(e){j={error:'nicht erreichbar'}}if(!j.ok)rToast('<span class="x">'+esc(T0(j.error||'Fehler'))+'</span>');return!!j.ok}
/*In der Liste der Bibliothek sofort zeigen, die nächste Antwort des Nodes bestätigt es*/
function pnMark(l,on){const s=new Set(l);(allStreams||[]).forEach(x=>{if(s.has(x.sd))x.pin=on});libSig=libExSig='';if(!GUEST)showStreams();if(playInfo&&s.has(playInfo.sd))pnLoad();pnList()}
async function pnAdd(l,size){const sz=Object.fromEntries((allStreams||[]).map(x=>[x.sd,x.size])),pi=playInfo||{};
 try{metaPush(l)}catch(e){}
 const items=l.map(sd=>{const m=metaMap[sd]||{},p=pi.sd===sd?pi:{},c=p.chan||{};return{sd,size:sz[sd]||size||p.size||0,claim:m.id||p.claim_id||'',cid:m.cid||c.id||'',ch:m.ch||c.name||'',title:m.t||p.title||'',rt:m.rt||0}});
 if(!await pnCall('add',{items}))return false;if(window.tmpKeep)l.forEach(tmpKeep);pnMark(l,true);return true}
async function pnDel(sd){if(!confirm(T0('Nicht mehr sichern?')+'\n'+T0('Das Video bleibt liegen. Es gilt dann wieder als normales Video und kann bei vollem Speicher gelöscht werden.')))return;if(await pnCall('del?sd='+sd))pnMark([sd],false)}
/*Fünf Punkte und ein Satz: So viele andere haben es. Bis einer ist es selten*/
function pnOthers(p){const n=p.others,w=el('div','pnoth'+(n>=0&&n<2?' low':''));if(n>=0){const d=el('span','pndots');for(let i=0;i<5;i++)d.appendChild(el('i',i<n?'on':''));w.appendChild(d)}
 w.appendChild(document.createTextNode(n<0?T0(cur&&!cur.dht_contacts?'Das LBRY-Netz ist gerade nicht erreichbar':'Zählt gerade, wer es noch hat'):n===0?T0('Im LBRY-Netz nur bei dir'):n+' '+T0(n===1?'anderer Node hat es auch':'andere Nodes haben es auch')));return w}
/*Warum es gerade nicht weitergeht*/
function pnWhy(p,wait,now){return wait==='space'?T0('Dafür reicht der Platz gerade nicht. Erhöhe das Speicher-Limit oder lösche etwas, dann lädt der Node von selbst weiter.'):wait==='wifi'?T0('Lädt von selbst weiter, sobald du WLAN hast.'):wait==='off'?T0('Dein Node ist ausgeschaltet. Er lädt weiter, sobald er wieder läuft.'):p&&p.tries&&p.next>now?T0('Ein Teil ist gerade nirgends zu finden. Nächster Versuch:')+' '+pnWhen(p.next):''}
function pnBar(p){const b=el('div','pnbar'),i=el('i');i.style.width=(p.total?100*p.have/p.total:0)+'%';b.appendChild(i);return b}
const pnPart=p=>p.total?Math.floor(100*p.have/p.total)+' %':T0('wird gesucht');

/* Player: Schild in der Knopfreihe, Karte darunter */
async function pnLoad(){clearTimeout(pnT);const sd=playInfo&&playInfo.sd,b=$('ppin'),c=$('ppinc'),on=()=>!!playInfo&&playInfo.sd===sd&&$('playbox').style.display!=='none';
 if(GUEST||!pnOk(sd)||!on()){b.style.display='none';c.hidden=true;return}
 if(b._sd!==sd){b._sd=sd;pnCard({sd,pin:false})}b.style.display='';let j=null;try{j=await (await fetch('/api/pins/one?sd='+sd)).json()}catch(e){}
 if(!on()||playInfo.sd!==sd)return;if(j&&j.ok)pnCard(j);if(j&&j.pin)pnT=setTimeout(pnLoad,!j.done?2000:j.others<0?5000:60000)}
function pnCard(j){const b=$('ppin'),c=$('ppinc'),sg=JSON.stringify([j,0].map((x,i)=>i?LANG:Object.assign({},x,{now:0})));if(c._sg===sg)return;c._sg=sg;
 const t=T0(j.pin?'Langfristig gesichert':'Langfristig sichern');b.title=t;b.setAttribute('aria-label',t);b.setAttribute('aria-pressed',!!j.pin);b.classList.toggle('on',!!j.pin);b.classList.toggle('run',!!j.pin&&!j.done);
 c.hidden=!j.pin;c.textContent='';if(!j.pin)return;
 const top=el('div','pntop'),tx=el('div'),why=pnWhy(j,j.wait,j.now);top.innerHTML=PNS;tx.appendChild(el('b',null,T0(j.done?'Langfristig gesichert':'Wird gesichert')));
 tx.appendChild(el('div','pnsub',j.done?T0('Liegt ganz bei dir')+' ('+fmt(j.size)+') '+T0('und wird nie von selbst gelöscht.'):why||pnPart(j)+(j.size?' · '+fmt(j.size):'')));
 if(!j.done&&why&&j.total)tx.appendChild(el('div','pnsub',pnPart(j)));
 if(j.chan&&j.ch){const d=el('div','pnsub',T0('Gesichert mit dem Kanal')+' ');const s=el('span',null,'@'+j.ch);s.translate=false;d.appendChild(s);tx.appendChild(d)}
 top.appendChild(tx);c.appendChild(top);if(!j.done)c.appendChild(pnBar(j));
 c.appendChild(pnOthers(j));const f=el('div','pnfoot');f.appendChild(el('span',null,!j.done?'':j.checked?T0('Zuletzt geprüft')+': '+pnWhen(j.checked):''));const x=el('button','pnx',T0('Aufheben'));x.type='button';x.onclick=()=>pnDel(j.sd);f.appendChild(x);c.appendChild(f)}
$('ppin').innerHTML=PNS;$('ppin').onclick=async()=>{const b=$('ppin'),sd=playInfo&&playInfo.sd;if(!pnOk(sd))return;if(b.classList.contains('on')){$('ppinc').scrollIntoView({block:'center',behavior:'smooth'});return}b.disabled=true;await pnAdd([sd]);b.disabled=false};
{const op=window.play;window.play=function(){const r=op.apply(this,arguments);setTimeout(pnLoad,0);return r}}

/* Bibliothek: Reiter „Gesichert“. Oben die Zahlen, darunter die ganze Liste. Sie lädt beim Scrollen nach. */
const PNP=60,pnV={sort:'rare',f:'',ch:'',art:''};let pnL=null,pnSeq=0;try{pnV.sort=localStorage.getItem('pn:sort')||'rare'}catch(e){}
const pnQ=()=>$('q').value.trim(),pnKey=()=>JSON.stringify([pnV,pnQ()]);
const pnGet=async(off,n)=>(await fetch('/api/pins/list?'+new URLSearchParams({off,n,q:pnQ(),sort:pnV.sort,f:pnV.f,ch:pnV.ch,art:pnV.art}))).json();
/*Das Gerüst bleibt stehen, damit Auswahlfelder beim Auffrischen nicht zuklappen*/
function pnFrame(box){if(box._ui&&box._lang===LANG)return box._ui;box.textContent='';box._lang=LANG;const u=box._ui={};['top','chips','bar','hits','list','foot','chans'].forEach(k=>box.appendChild(u[k]=el('div')));
 u.top.className='pntopb';u.chips.className='fchips';u.bar.className='pnflt';u.hits.className='pnhead';u.list.className=u.chans.className='pnlist';
 const S=(k,o)=>{const s=el('select');s.setAttribute('aria-label',T0({sort:'Sortieren',ch:'Kanal',art:'Art'}[k]));o.forEach(([v,t])=>{const x=el('option',null,t);x.value=v;s.appendChild(x)});s.value=pnV[k];s.onchange=()=>{pnV[k]=s.value;if(k==='sort')try{localStorage.setItem('pn:sort',s.value)}catch(e){}pnList()};u.bar.appendChild(s);return s};
 S('sort',[['rare',T0('Seltenste zuerst')],['new',T0('Neueste zuerst')],['added',T0('Zuletzt gesichert')],['big',T0('Größte zuerst')],['name',T0('Nach Titel')]]);
 u.ch=S('ch',[['',T0('Alle Kanäle')]]);u.ch.translate=false;S('art',[['',T0('Alle Arten')],['video',T0('Videos')],['image',T0('Fotos')],['audio',T0('Audio')],['doc',T0('Bücher & Dokumente')],['other',T0('Software & Sonstiges')]]);
 if(window.IntersectionObserver)new IntersectionObserver(e=>{if(e.some(x=>x.isIntersecting))pnMore()},{rootMargin:'800px'}).observe(u.foot);return u}
async function pnList(){clearTimeout(pnLT);const box=$('libpn');if(!box||GUEST||libTab!=='pn'||tabNow!=='videos'||document.hidden)return;
 const key=pnKey(),me=++pnSeq,neu=!pnL||pnL.key!==key;let h=null,l=null;
 try{[h,l]=await Promise.all([fetch('/api/pins?n=0').then(r=>r.json()),pnV.f==='chans'?null:pnGet(0,PNP)])}catch(e){}
 if(me!==pnSeq)return;if(!h||!h.ok||l&&!l.ok){if(!box.childElementCount)box.appendChild(el('div','sm mut',T0('nicht erreichbar')));pnLT=setTimeout(pnList,8000);return}
 if(!box._ui||box._lang!==LANG)pnL=null;
 const u=pnFrame(box);pnChans=new Set(h.channels.map(c=>c.id));pnHead(u,h);if(pnAll!==h.all){pnAll=h.all;libExtra()}
 if(!pnL||pnL.key!==key||neu){u.list.textContent='';pnL={key,rows:new Map(),off:0,end:false,again:false,busy:false}}
 if(l){pnNames(u,l.chans);await pnPage(u,l,0)}if(me!==pnSeq)return;
 u.hits.hidden=!l||!(pnQ()||pnV.f||pnV.ch||pnV.art);if(l&&!u.hits.hidden)u.hits.innerHTML='<span><b>'+nf(l.count)+'</b> '+T0(l.count===1?'Eintrag':'Einträge')+' · <b>'+fmt(l.bytes)+'</b></span>';
 /*Titel und Bilder, die der Node selbst dazugelegt hat (ganze Kanäle)*/
 if(l&&Date.now()-pnMeta>60000&&l.items.some(p=>!metaMap[p.sd])){pnMeta=Date.now();metaPull().then(()=>pnList())}
 clearTimeout(pnLT);pnLT=setTimeout(pnList,h.open&&!h.wait?4000:l&&l.items.some(p=>p.others<0&&!p.kept)||h.channels.some(c=>!c.looked)?6000:30000);pnMore()}
/*Eine Seite eintragen. Was schon dasteht, wird nur ersetzt, wenn sich etwas geändert hat*/
async function pnPage(u,j,off){const L=pnL;
 if(!off&&L.rows.size>PNP&&j.count<L.count){/*Es ist etwas weggefallen: so weit neu holen, wie schon geladen war*/const want=L.rows.size,a=[...j.items];while(a.length<Math.min(want,j.count)){let k=null;try{k=await pnGet(a.length,200)}catch(e){}if(L!==pnL)return;if(!k||!k.ok||!k.items.length)break;a.push(...k.items)}
  const s=new Set(a.map(p=>p.sd));L.rows.forEach((r,sd)=>{if(!s.has(sd)){r.d.remove();L.rows.delete(sd)}})}
 const few=!off&&L.rows.size<=PNP,s=few&&new Set(j.items.map(p=>p.sd));if(few)L.rows.forEach((r,sd)=>{if(!s.has(sd)){r.d.remove();L.rows.delete(sd)}});
 let at=few?u.list.firstChild:null;const first=u.list.firstChild;
 j.items.forEach(p=>{const sg=JSON.stringify([p,pnWhy(p,j.wait,j.now),metaMap[p.sd]?1:0,thumbs,cur&&!cur.dht_contacts].map((x,i)=>i?x:Object.assign({},x,{asked:0,checked:0})));let r=L.rows.get(p.sd);
  if(!r||r.sg!==sg){const d=pnRow(p,j);if(r){if(at===r.d)at=d;r.d.replaceWith(d)}else if(!few)u.list.insertBefore(d,off?null:first);L.rows.set(p.sd,r={d,sg})}
  if(few){if(at===r.d)at=at.nextSibling;else u.list.insertBefore(r.d,at)}});
 L.count=j.count;if(off||few)L.off=Math.max(L.off,off+j.items.length);if(L.rows.size<j.count&&L.end){L.end=false;L.again=false}
 if(L.off>=j.count){if(L.rows.size<j.count&&!L.again){L.again=true;L.off=0}else L.end=true}
 pnFoot(u)}
function pnFoot(u){const L=pnL;u.foot.textContent='';if(pnV.f==='chans')return;if(!L.end)u.foot.appendChild(el('div','sm mut',T0('lade …')));else if(!L.count&&(pnQ()||pnV.f||pnV.ch||pnV.art))u.foot.appendChild(el('div','sm mut',T0('Nichts gefunden.')));else if(L.count)u.foot.appendChild(el('div','pnnote',T0('Gezählt sind Nodes, die sich im LBRY-Netz melden. Server wie die von Odysee fehlen.')))}
async function pnMore(){const L=pnL,u=($('libpn')||{})._ui;if(!L||!u||L.busy||L.end||pnV.f==='chans'||libTab!=='pn'||tabNow!=='videos'||L.key!==pnKey())return;
 if(u.foot.getBoundingClientRect().top>innerHeight+900)return;L.busy=true;let j=null;try{j=await pnGet(L.off,PNP)}catch(e){}L.busy=false;if(L!==pnL||!j||!j.ok)return;
 if(!j.items.length)L.off=j.count;await pnPage(u,j,Math.max(L.off,1));requestAnimationFrame(pnMore)}
function pnHead(u,j){const sg=JSON.stringify([Object.assign({},j,{now:0,loading:0}),pnV.f]);if(u.sg===sg)return;u.sg=sg;const b=x=>'<b>'+x+'</b>',t=u.top;t.textContent='';
 if(!j.all&&!j.channels.length){const e=el('div','pnempty');e.innerHTML=PNS;e.appendChild(el('div','sm mut',T0('Tippe bei einem Video auf das Schild, dann behält dein Node es dauerhaft: Er löscht es nie von selbst, prüft es regelmäßig und zeigt dir, wie viele andere es noch haben.')));t.appendChild(e)}
 else{const a=el('div','pnsum');a.innerHTML=b(nf(j.all))+' '+T0(j.all===1?'Eintrag':'Einträge')+' · '+b(fmt(j.all_bytes));t.appendChild(a);
  if(j.count)t.appendChild(el('div','pnsub',T0('In den letzten 30 Tagen ganz geprüft')+': '+nf(j.checked)+' '+T0('von')+' '+nf(j.count)));
  if(j.kept)t.appendChild(el('div','pnsub',T0('Dazu von „Seltenes sichern“ geholt')+': '+nf(j.kept)));
  if(j.open){const w=el('div','pnsub');w.innerHTML=T0('Noch zu laden')+': '+b(nf(j.open))+' · '+b(fmt(j.open_bytes));t.appendChild(w);const y=pnWhy(null,j.wait,j.now);if(y)t.appendChild(el('div','pnwhy',y))}}
 const r=el('div','pnact');if(!j.viewer){const x=el('button','pnadd');x.type='button';x.innerHTML=PNS;x.appendChild(el('span',null,T0('Ganzen Kanal sichern')));x.onclick=pnPick;r.appendChild(x)}
 if(j.all){const x=el('button','alt',T0('Liste herunterladen'));x.type='button';x.onclick=()=>{const a=el('a');a.href='/api/pins.csv';a.download='lbry-gesichert-'+new Date().toISOString().slice(0,10)+'.csv';document.body.appendChild(a);a.click();a.remove()};r.appendChild(x)}
 if(!j.viewer){const f=el('input'),x=el('button','alt',T0('Liste einlesen'));f.type='file';f.accept='.csv,text/csv,text/plain';f.id='pnfile';f.hidden=true;f.onchange=()=>{const z=f.files[0];f.value='';if(z)pnRead(z)};x.type='button';x.onclick=()=>f.click();r.append(x,f)}t.appendChild(r);
 const c=u.chips;c.textContent='';[['','Alle',j.all],['only','Nur bei dir',j.only],['rare','Selten',j.rare],['open','Noch zu laden',j.open],['broken','Wird repariert',j.broken],['chans','Kanäle',j.channels.length]].forEach(([f,n,k])=>{if(f&&!k&&pnV.f!==f)return;const x=el('button','fc'+(pnV.f===f?' on':''),T0(n));x.type='button';x.appendChild(el('small',null,nf(k)));if(f==='rare')x.title=T0('Höchstens ein anderer Node hat es noch');x.onclick=()=>{pnV.f=f;u.sg='';pnList()};c.appendChild(x)});c.hidden=c.childElementCount<2;
 const ch=pnV.f==='chans';u.bar.hidden=ch||j.all<4;u.list.hidden=ch;u.chans.hidden=!ch;u.chans.textContent='';if(ch){u.foot.textContent='';j.channels.forEach(x=>u.chans.appendChild(pnChanRow(x,j.now)))}}
/*Kanäle zum Auswählen, die meisten Einträge zuerst*/
function pnNames(u,l){const sg=JSON.stringify(l);if(u.ch._sg===sg||document.activeElement===u.ch)return;u.ch._sg=sg;while(u.ch.options.length>1)u.ch.remove(1);
 l.forEach(c=>{const o=el('option',null,c.n+' ('+nf(c.k)+')');o.value=c.n;u.ch.appendChild(o)});if(pnV.ch&&!l.some(c=>c.n===pnV.ch)){pnV.ch='';setTimeout(pnList,0)}u.ch.value=pnV.ch}
/*Bestandsliste lesen: Hash -> Größe, Titel, Kanal und Kennungen. Halb Geladenes zählt nur mit, wenn `halb` gesetzt ist*/
function bestandsListe(t,halb){const R=csvRows(t),H=(R[0]||[]).map(x=>x.trim().toLowerCase()),at=k=>H.indexOf(k),sd=at('sd_hash');if(sd<0)throw new Error('Das ist keine Bestandsliste. Es fehlt die Spalte sd_hash.');
 const co=at('complete'),m=new Map(),g=(r,k)=>{const i=at(k);return i<0?'':(r[i]||'').trim()};
 R.slice(1).forEach(r=>{if(!halb&&co>=0&&g(r,'complete')==='0')return;const h=(r[sd]||'').trim().toLowerCase();if(/^[0-9a-f]{96}$/.test(h)&&!m.has(h))m.set(h,{h,size:+g(r,'size_bytes')||0,title:g(r,'title'),ch:g(r,'channel'),claim:g(r,'claim_id'),cid:g(r,'channel_id'),rt:+g(r,'release_time')||0})});return m}
/*Eine Liste einlesen: erst zeigen, was dazukäme, dann sichern. Gelöscht wird dafür nie etwas*/
async function pnRead(file){let l,have;try{l=bestandsListe(await file.text(),true);have=bestandsListe(await (await fetch('/api/pins.csv')).text(),true)}catch(e){rToast('<span class="x">'+esc(T0(e.message||'Die Liste ließ sich nicht lesen'))+'</span>');return}
 const neu=[...l.values()].filter(x=>!have.has(x.h)),here=new Set((allStreams||[]).filter(x=>x.complete).map(x=>x.sd)),sum=a=>a.reduce((p,x)=>p+x.size,0),need=sum(neu.filter(x=>!here.has(x.h))),free=cur?Math.max(0,cur.limit_bytes-cur.used_bytes):0;
 const box=pnSheet(),t=el('div','pntext'),sz=el('div','pnsz'),row=(a,b)=>{const d=el('div');d.append(el('span',null,a),el('b',null,b));sz.appendChild(d)};box.appendChild(el('div','lmt',T0('Liste einlesen')));
 row(T0('In der Liste'),nf(l.size)+' · '+fmt(sum([...l.values()])));row(T0('Schon gesichert'),nf(l.size-neu.length));row(T0('Kommt dazu'),nf(neu.length));if(neu.length)row(T0('Davon zu laden'),fmt(need));if(cur&&neu.length)row(T0('Frei bis zum Speicher-Limit'),fmt(free));
 t.appendChild(sz);if(neu.length){if(cur&&need>free)t.appendChild(el('div','pnwhy',T0('Alles passt gerade nicht. Der Node beginnt mit dem Neuesten, lädt, solange Platz ist, und löscht dafür nichts anderes.')));t.appendChild(el('div','pnsub',T0('Nimm nur Listen von Leuten, denen du vertraust: Du bist dafür verantwortlich, was dein Gerät verbreitet.')))}box.appendChild(t);
 if(neu.length){const go=pnItem(PNS,T0('Liste sichern'),async()=>{go.disabled=true;let n=0;for(let i=0;i<neu.length;i+=500){let j=null;try{j=await (await fetch('/api/pins/add',{method:'POST',body:JSON.stringify({list:true,items:neu.slice(i,i+500).map(x=>({sd:x.h,size:x.size,claim:x.claim,cid:x.cid,ch:x.ch,title:x.title,rt:x.rt}))})})).json()}catch(e){j={error:'nicht erreichbar'}}
   if(!j.ok){rToast('<span class="x">'+esc(T0(j.error||'Fehler'))+'</span>');break}n+=j.added}lsClose();if(n)rToast('<span class="x">✓</span> '+T0('Neu gesichert')+': '+nf(n));loadStreams();pnList()});box.appendChild(go)}
 box.appendChild(pnItem(PNB,T0(neu.length?'Abbrechen':'Schließen'),lsClose))}
{let t=0;$('q').addEventListener('input',()=>{if(libTab!=='pn')return;clearTimeout(t);t=setTimeout(pnList,250)})}
function pnRow(p,j){const s=(allStreams||[]).find(x=>x.sd===p.sd)||{},m=metaMap[p.sd]||{},file=s.title||'',type=ftype(file||m.t),title=m.t||p.title||file||('Stream '+p.sd.slice(0,8));
 const d=el('div','pnrow'),th=el('div','pnth');th.appendChild(el('div','ph',(type!=='video'&&fext(file)||[...title.trim()][0]||'?').toUpperCase()));const poster=()=>lazyPoster(th,p.sd,p.done?type:'');
 if(thumbs&&m.th&&thumbSrc(m.th)){const i=new Image();i.alt='';i.decoding='async';i.onload=()=>{th._done=true;const h=th.querySelector('.ph');if(h)h.remove();th.insertBefore(i,th.firstChild)};i.onerror=poster;i.src=thumbSrc(m.th)}else poster();
 const tx=el('div','pntx'),ch=cleanName(m.ch||p.ch);tx.appendChild(el('div','tt',title));const sub=el('div','pnsub');if(ch){const c=el('span',null,'@'+ch);c.translate=false;sub.append(c,' · ')}sub.append(fmt(p.size)+(p.done?'':' · '+pnPart(p)));tx.appendChild(sub);
 if(p.kept)tx.appendChild(el('div','pnsub',T0('Von „Seltenes sichern“ geholt')));else if(p.done)tx.appendChild(pnOthers(p));else{const y=j.wait?'':pnWhy(p,'',j.now);if(y)tx.appendChild(el('div','pnsub',y));tx.appendChild(pnBar(p))}
 const open=()=>p.done&&file?libOpenItem({sd:p.sd,title:file,size:p.size},title,Object.assign({id:p.claim},m)):play(p.sd,title,m.id||p.claim,p.size,!p.done);d.onclick=open;
 const k=el('button','dots','⋯');k.type='button';k.title=T0('Mehr');k.setAttribute('aria-label',T0('Mehr'));k.onclick=e=>{e.stopPropagation();openMenu(k,[[T0('Abspielen'),open],p.kept?[T0('Langfristig sichern'),async()=>{if(await pnCall('add',{items:[{sd:p.sd,size:p.size,title:p.title,ch:p.ch}]}))pnMark([p.sd],true)}]:[T0('Nicht mehr sichern'),()=>pnDel(p.sd)],[T0('Löschen'),()=>delStreams([p.sd],title),'d']])};
 d.append(th,tx,k);return d}
function pnChanRow(c,now){const d=el('div','pnrow'),tx=el('div','pntx'),nm=c.name||c.id.slice(0,8),open=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(c.id,0,nm)};d.appendChild(avatar(nm,'av',c.id));tx.appendChild(el('div','tt',nm));
 tx.appendChild(el('div','pnsub',!c.looked&&c.wait>now?T0('Der Suchserver antwortet nicht'):!c.looked&&!c.count?T0('wird durchgesehen …'):nf(c.have)+' '+T0('von')+' '+nf(c.count)+' · '+fmt(c.have_bytes)+(c.have<c.count?' '+T0('von')+' '+fmt(c.bytes):'')));if(c.have<c.count)tx.appendChild(pnBar({have:c.have_bytes,total:c.bytes}));d.onclick=open;
 const k=el('button','dots','⋯');k.type='button';k.title=T0('Mehr');k.setAttribute('aria-label',T0('Mehr'));k.onclick=e=>{e.stopPropagation();openMenu(k,[[T0('Kanal öffnen'),open],[T0('Nicht mehr sichern'),()=>pnChanDel(c.id)]])};d.append(tx,k);return d}

/* Ganze Kanäle */
/*Welche es sind, höchstens alle `max` ms neu gefragt. true: Es hat sich etwas geändert*/
async function pnChanLoad(max){if(max&&Date.now()-pnCT<max)return false;pnCT=Date.now();try{const j=await (await fetch('/api/pins?n=0')).json(),o=[...pnChans].join();if(j.ok){pnChans=new Set(j.channels.map(c=>c.id));pnInfo=Object.fromEntries(j.channels.map(c=>[c.id,c]))}return[...pnChans].join()!==o}catch(e){return false}}
async function pnChanDel(id){if(!confirm(T0('Den Kanal nicht mehr sichern?')+'\n'+T0('Die Videos bleiben liegen, gelten dann aber wieder als normale Videos. Einzeln Gesichertes bleibt gesichert.'))||!await pnCall('channel/del?id='+id))return false;pnChans.delete(id);libSig=libExSig='';loadStreams();pnList();return true}
function pnSheet(){lsClose();const m=el('div','lmenu');m.id='lmenu';const bg=el('div','lmbg');bg.onclick=lsClose;const box=el('div','lmbox');m.append(bg,box);document.body.appendChild(m);return box}
function pnItem(svg,t,fn){const b=el('button','lmi');b.type='button';b.innerHTML=svg;b.appendChild(el('span',null,t));b.onclick=fn;return b}
const PNB='<svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6"/></svg>';
/*Auswahl: gefolgte Kanäle und solche aus der Bibliothek*/
async function pnPick(){const box=pnSheet(),l=new Map();(subList||[]).forEach(s=>l.set(s.id,cleanName(s.name)||s.id.slice(0,8)));libChanStats().forEach(c=>{if(c.id&&!l.has(c.id))l.set(c.id,c.n)});pnChans.forEach(id=>l.delete(id));
 box.appendChild(el('div','lmt',T0('Welchen Kanal sichern?')));if(!l.size)box.appendChild(el('div','pntext',T0('Folge zuerst einem Kanal oder lade ein Video von ihm. Auf jeder Kanalseite geht es auch direkt über das Menü mit den drei Punkten.')));
 const at={};[...l].sort((a,b)=>a[1].localeCompare(b[1])).forEach(([id,n])=>{const b=el('button','lmi');b.type='button';b.appendChild(avatar(n,'av',id));const t=el('span','pntx');t.appendChild(el('span','tt',n));at[id]=el('small','pnsub');t.appendChild(at[id]);b.appendChild(t);b.onclick=()=>pnChan(id,n);box.appendChild(b)});
 box.appendChild(pnItem(PNB,T0('Schließen'),lsClose));
 const ids=[...l.keys()];for(let i=0;i<ids.length;i+=100){try{const j=await (await fetch('/api/chansize?ids='+ids.slice(i,i+100).join(','))).json();for(const id in j.sizes||{}){const s=j.sizes[id];if(s.cnt&&at[id])at[id].textContent=nf(s.cnt)+' '+T0(s.cnt===1?'Eintrag':'Einträge')+' · '+fmt(s.bytes)}}catch(e){}}}
/*Vorher zeigen, wie viel Platz es braucht*/
function pnChan(id,name,done){const box=pnSheet(),nm=cleanName(name)||name;box.appendChild(el('div','lmt',T0('Ganzen Kanal sichern')));const t=el('div','pntext'),h=el('b',null,'@'+nm);h.translate=false;t.appendChild(h);
 t.appendChild(el('div',null,T0('Dein Node lädt alles aus diesem Kanal, auch was neu dazukommt. Er löscht es nie von selbst und prüft es regelmäßig.')));const sz=el('div','pnsz',T0('wird gezählt …')),w=el('div','pnwhy');w.hidden=true;t.append(sz,w);box.appendChild(t);
 const go=pnItem(PNS,T0('Kanal sichern'),async()=>{go.disabled=true;if(await pnCall('channel/add?id='+id+'&name='+encodeURIComponent(nm))){pnChans.add(id);lsClose();rToast('<span class="x">✓</span> '+T0('Der Kanal wird gesichert. Du findest ihn in der Bibliothek unter „Gesichert“.'));if(done)done();pnList()}else go.disabled=false});box.append(go,pnItem(PNB,T0('Abbrechen'),lsClose));
 (async function ask(){let s=null;try{s=((await (await fetch('/api/chansize?ids='+id+'&want=1')).json()).sizes||{})[id]}catch(e){}if(!sz.isConnected)return;
  const p=s&&(s.cnt?s:s.part);if(p&&p.cnt){const need=Math.max(0,p.bytes-(p.local||0)),free=cur?Math.max(0,cur.limit_bytes-cur.used_bytes):0,row=(a,b)=>{const d=el('div');d.append(el('span',null,a),el('b',null,b));sz.appendChild(d)};sz.textContent='';
   row(T0('Kanal'),(s.cnt?'':'≥ ')+nf(p.cnt)+' '+T0(p.cnt===1?'Eintrag':'Einträge')+', '+fmt(p.bytes));if(p.local)row(T0('Schon auf deinem Node'),fmt(p.local));if(cur)row(T0('Frei bis zum Speicher-Limit'),fmt(free));
   w.hidden=!cur||need<=free;w.textContent=T0('Alles passt gerade nicht. Der Node beginnt mit dem Neuesten, lädt, solange Platz ist, und löscht dafür nichts anderes.')}
  if(!s||!s.cnt)setTimeout(ask,3000)})()}

{const st=window.showTab;window.showTab=function(n){const r=st.apply(this,arguments);if(tabNow==='videos'){pnList();libFill()}return r}}
document.addEventListener('visibilitychange',()=>{if(!document.hidden){pnList();pnLoad()}});
