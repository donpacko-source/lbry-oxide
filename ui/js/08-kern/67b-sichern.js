/* ---- Langfristig sichern: Schild am Player, Reiter „Gesichert“ in der Bibliothek, ganze Kanäle. Der Node dazu: pins.rs ---- */
const PNS='<svg class="pns" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3l7 3v5.5c0 4.4-3 7.8-7 9.5-4-1.7-7-5.1-7-9.5V6z"/><path class="hk" d="M8.8 12.2l2.3 2.3 4.2-4.6"/></svg>';
let pnT=0,pnLT=0,pnN=30,pnMeta=0,pnCT=0,pnChans=new Set(),pnInfo={};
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

/* Bibliothek: Reiter „Gesichert“, das Seltenste zuerst */
async function pnList(){clearTimeout(pnLT);const box=$('libpn');if(!box||GUEST||libTab!=='pn'||tabNow!=='videos'||document.hidden)return;
 let j=null;try{j=await (await fetch('/api/pins?n='+pnN)).json()}catch(e){}
 if(!j||!j.ok){if(!box.childElementCount)box.appendChild(el('div','sm mut',T0('nicht erreichbar')));pnLT=setTimeout(pnList,8000);return}
 pnChans=new Set(j.channels.map(c=>c.id));
 /*Titel und Bilder, die der Node selbst dazugelegt hat (ganze Kanäle)*/
 if(Date.now()-pnMeta>60000&&[...j.loading,...j.items].some(p=>!metaMap[p.sd])){pnMeta=Date.now();metaPull().then(()=>pnList())}
 pnDraw(box,j);clearTimeout(pnLT);pnLT=setTimeout(pnList,j.open&&!j.wait?4000:j.items.some(p=>p.others<0)||j.channels.some(c=>!c.looked)?6000:30000)}
function pnDraw(box,j){const all=[...j.loading,...j.items],sg=JSON.stringify([Object.assign({},j,{now:0}),all.map(p=>metaMap[p.sd]?1:0),LANG,thumbs,cur&&!cur.dht_contacts]);if(box._sg===sg)return;box._sg=sg;box.textContent='';
 const n=j.count,b=x=>'<b>'+x+'</b>';
 if(j.open){const w=el('div','pnopen'),h=el('div','pnhead');h.innerHTML='<span>'+T0('Noch zu laden')+': '+b(nf(j.open))+' · '+b(fmt(j.open_bytes))+'</span>';w.appendChild(h);const y=pnWhy(null,j.wait,j.now);if(y)w.appendChild(el('div','pnwhy',y));const g=el('div','pnlist');j.loading.forEach(p=>g.appendChild(pnRow(p,j)));w.appendChild(g);if(j.open>j.loading.length)w.appendChild(el('div','sm mut',T0('und')+' '+nf(j.open-j.loading.length)+' '+T0('weitere')));box.appendChild(w)}
 if(n){const h=el('div','pnhead');h.innerHTML='<span>'+b(nf(n))+' '+T0(n===1?'Eintrag':'Einträge')+' · '+b(fmt(j.bytes))+'</span><span>'+T0('Seltenste zuerst')+'</span>';box.appendChild(h);const g=el('div','pnlist');j.items.forEach(p=>g.appendChild(pnRow(p,j)));box.appendChild(g);
  if(n>j.items.length){const m=el('button','alt',T0('Mehr anzeigen')+' ('+nf(n-j.items.length)+')');m.type='button';m.style.margin='12px 0 0';m.onclick=()=>{pnN=Math.min(200,pnN+30);pnList()};if(pnN<200)box.appendChild(m)}
  box.appendChild(el('div','pnnote',T0('Gezählt sind Nodes, die sich im LBRY-Netz melden. Server wie die von Odysee fehlen.')))}
 if(!n&&!j.open&&!j.channels.length){const e=el('div','pnempty');e.innerHTML=PNS;e.appendChild(el('div','sm mut',T0('Tippe bei einem Video auf das Schild, dann behält dein Node es dauerhaft: Er löscht es nie von selbst, prüft es regelmäßig und zeigt dir, wie viele andere es noch haben.')));box.appendChild(e)}
 if(j.channels.length){const h=el('div','lsec');h.appendChild(el('b',null,T0('Gesicherte Kanäle')));box.appendChild(h);const g=el('div','pnlist');j.channels.forEach(c=>g.appendChild(pnChanRow(c,j.now)));box.appendChild(g)}
 if(!j.viewer){const a=el('button','pnadd');a.type='button';a.innerHTML=PNS;const t=el('span');t.appendChild(el('b',null,T0('Ganzen Kanal sichern')));t.appendChild(el('small',null,T0('Alle Videos eines Kanals, auch neue. Du siehst vorher, wie viel Platz das braucht.')));a.append(t,el('span','go','›'));a.onclick=pnPick;box.appendChild(a)}}
function pnRow(p,j){const s=(allStreams||[]).find(x=>x.sd===p.sd)||{},m=metaMap[p.sd]||{},file=s.title||'',type=ftype(file||m.t),title=m.t||p.title||file||('Stream '+p.sd.slice(0,8));
 const d=el('div','pnrow'),th=el('div','pnth');th.appendChild(el('div','ph',(type!=='video'&&fext(file)||[...title.trim()][0]||'?').toUpperCase()));const poster=()=>lazyPoster(th,p.sd,p.done?type:'');
 if(thumbs&&m.th&&thumbSrc(m.th)){const i=new Image();i.alt='';i.decoding='async';i.onload=()=>{th._done=true;const h=th.querySelector('.ph');if(h)h.remove();th.insertBefore(i,th.firstChild)};i.onerror=poster;i.src=thumbSrc(m.th)}else poster();
 const tx=el('div','pntx'),ch=cleanName(m.ch||p.ch);tx.appendChild(el('div','tt',title));const sub=el('div','pnsub');if(ch){const c=el('span',null,'@'+ch);c.translate=false;sub.append(c,' · ')}sub.append(fmt(p.size)+(p.done?'':' · '+pnPart(p)));tx.appendChild(sub);
 if(p.done)tx.appendChild(pnOthers(p));else{const y=j.wait?'':pnWhy(p,'',j.now);if(y)tx.appendChild(el('div','pnsub',y));tx.appendChild(pnBar(p))}
 const open=()=>p.done&&file?libOpenItem({sd:p.sd,title:file,size:p.size},title,Object.assign({id:p.claim},m)):play(p.sd,title,m.id||p.claim,p.size,!p.done);d.onclick=open;
 const k=el('button','dots','⋯');k.type='button';k.title=T0('Mehr');k.setAttribute('aria-label',T0('Mehr'));k.onclick=e=>{e.stopPropagation();openMenu(k,[[T0('Abspielen'),open],[T0('Nicht mehr sichern'),()=>pnDel(p.sd)],[T0('Löschen'),()=>delStreams([p.sd],title),'d']])};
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
