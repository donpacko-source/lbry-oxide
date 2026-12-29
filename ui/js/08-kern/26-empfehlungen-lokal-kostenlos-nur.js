/* ---- Empfehlungen (lokal, kostenlos, nur im Reiter Mein Kanal) ---- */
/* Kanalmenü: „Alle Videos laden“ läuft als Hintergrundauftrag auf dem Node (ein Video nach dem anderen). */
var gaTimer=0;
async function gaPoll(id){clearTimeout(gaTimer);let j=null;try{j=await (await fetch('/api/getall')).json()}catch(e){}
 const el_=window._gaEl;if(!j||!j.ok||!el_||!chanCtx||chanCtx.id!==id)return;const en=LANG==='en';
 if(j.id===id&&(j.running||j.seen>0)){el_.hidden=false;
  const t=(en?'Loading all videos: ':'Lade alle Videos: ')+j.done+(en?' loaded':' geladen')+(j.skipped?(en?', '+j.skipped+' skipped':', '+j.skipped+' übersprungen'):'')+(j.failed?(en?', '+j.failed+' failed':', '+j.failed+' fehlgeschlagen'):'')+(en?' · checked ':' · geprüft ')+j.seen+(j.running&&j.current?(en?' · now: ':' · jetzt: ')+j.current:'')+(j.note?' · '+j.note:'');
  el_.textContent=j.running?t:(en?'Finished. ':'Beendet. ')+t;
  if(j.running)gaTimer=setTimeout(()=>gaPoll(id),6000)}else el_.hidden=true}
async function chanMenu(id,name){
 lsClose();let g=null;try{g=(await Promise.all([(await fetch('/api/getall')).json(),GUEST?0:pnChanLoad()]))[0]}catch(e){}
 const m=el('div','lmenu');m.id='lmenu';const bg=el('div','lmbg');bg.onclick=lsClose;const box=el('div','lmbox');m.appendChild(bg);m.appendChild(box);document.body.appendChild(m);
 const mine=g&&g.ok&&g.running&&g.id===id,other=g&&g.ok&&g.running&&g.id!==id,en=LANG==='en';
 function item(svg,txt,fn,sub){const b=el('button','lmi');b.type='button';b.innerHTML=svg;if(sub){const t=el('span','pntx');t.append(el('span','tt',txt),el('small','pnsub',sub));b.appendChild(t)}else b.appendChild(el('span',null,txt));b.onclick=fn;return b}
 const DL='<svg viewBox="0 0 24 24"><path d="M12 4v11"/><path d="M7 11l5 5 5-5"/><path d="M5 20h14"/></svg>',ST='<svg viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="2"/></svg>';
 function main(){box.textContent='';box.appendChild(el('div','lmt',cleanName(name)||name));
  if(mine)box.appendChild(item(ST,'Laden anhalten',async()=>{try{await fetch('/api/getall/stop',{method:'POST'})}catch(e){}lsClose();gaPoll(id)}));
  else if(other)box.appendChild(el('div','sm mut','Es läuft schon ein Auftrag für einen anderen Kanal.'));
  /*Wird der Kanal gesichert, lädt der Node ohnehin alles daraus*/
  else if(!pnChans.has(id))box.appendChild(item(DL,T0('Alle Videos laden …'),confirm_,T0('Einmal, als normale Videos')));
  const pi=pnInfo[id];if(!GUEST)box.appendChild(pnChans.has(id)?item(PNS,T0('Kanal nicht mehr sichern'),()=>{lsClose();pnChanDel(id)},pi&&pi.count?T0('Wird gesichert')+': '+nf(pi.have)+' '+T0('von')+' '+nf(pi.count):''):item(PNS,T0('Ganzen Kanal sichern')+' …',()=>pnChan(id,name),T0('Dauerhaft, mit Artikeln und allem Neuen')));
  box.appendChild(item('<svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6"/></svg>','Schließen',lsClose))}
 async function confirm_(){let c=null,sz=0;try{[c,sz]=await Promise.all([chTypes(id).then(()=>CHT[id]),fetch('/api/chansize?ids='+id).then(r=>r.json()).then(j=>(j.sizes[id]||{}).bytes||0)])}catch(e){}if(!box.isConnected)return;box.textContent='';
  const cnt=c&&c.video?chNum(id,c.video):'';sz=sz?chSzFmt(sz):'';
  box.appendChild(el('div','lmt','Alle Videos laden?'));
  const t=el('div','sm');t.style.cssText='padding:4px 8px 10px;line-height:1.5';
  t.textContent=(en?'The node downloads every video of this channel one after another in the background'+(cnt?' ('+cnt+' videos'+(sz?', up to '+sz:'')+')':'')+'. You can stop it at any time. It keeps running when you close the app. They count as normal videos. If you want to keep them for good, choose “Preserve a whole channel”.':'Der Node lädt alle Videos dieses Kanals nacheinander im Hintergrund'+(cnt?' ('+cnt+' Videos'+(sz?', bis zu '+sz:'')+')':'')+'. Du kannst es jederzeit anhalten. Es läuft weiter, wenn du die App schließt. Sie gelten als normale Videos. Sollen sie für immer bleiben, nimm „Ganzen Kanal sichern“.');
  box.appendChild(t);
  box.appendChild(item(DL,'Jetzt starten',async()=>{let j=null;try{j=await (await fetch('/api/getall/start?'+lsQ({id:id,name:cleanName(name)||name}),{method:'POST'})).json()}catch(e){}lsClose();if(j&&j.ok===false)claimMsg(j.error||'Fehler');gaPoll(id)}));
  box.appendChild(item('<svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6"/></svg>','Abbrechen',main))}
 main()}
/* Listen: „Später ansehen“ und eigene Playlists liegen auf dem Node (lists.tsv). Reposts sind die bisherigen Empfehlungen (picks). */
var LS={lists:[],ok:false};
const LSI={more:'<svg viewBox="0 0 24 24" fill="currentColor"><circle cx="5" cy="12" r="1.8"/><circle cx="12" cy="12" r="1.8"/><circle cx="19" cy="12" r="1.8"/></svg>',
 rp:'<svg viewBox="0 0 24 24"><path d="M17 2l4 4-4 4"/><path d="M3 11V9a3 3 0 013-3h15"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v2a3 3 0 01-3 3H3"/></svg>',later:'<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></svg>',add:'<svg viewBox="0 0 24 24"><path d="M4 6h11M4 11h7M4 16h7"/><path d="M17 12v8M13 16h8"/></svg>',sh:'<svg viewBox="0 0 24 24"><path d="M12 3v12"/><path d="M7 8l5-5 5 5"/><path d="M5 13v7h14v-7"/></svg>',ls:'<svg viewBox="0 0 24 24"><path d="M4 6h16M4 12h16M4 18h10"/></svg>'};
async function lsLoad(){if(GUEST)return;try{const j=await (await fetch('/api/lists')).json();if(j&&j.ok){LS.lists=j.lists||[];LS.ok=true}}catch(e){}}
async function lsCall(path){try{const j=await (await fetch(path,{method:'POST'})).json();if(j&&j.ok){LS.lists=j.lists||[];LS.ok=true}return j}catch(e){return{ok:false,error:'nicht erreichbar'}}}
function lsQ(o){return Object.keys(o).map(k=>k+'='+encodeURIComponent(o[k]==null?'':o[k])).join('&')}
function lsList(id){return LS.lists.find(x=>x.id===id)}
function lsHas(id,claim){const l=lsList(id);return !!(l&&l.items.some(i=>i.claim_id===claim))}
function lsItem(x){return{claim:x.claim_id,name:x.name||'',title:x.title||x.name||'',author:chanOfUrl(x.url)||cleanName(x._chan)||'',thumb:(typeof x.thumbnail==='string'&&/^https?:\/\//.test(x.thumbnail))?x.thumbnail:''}}
function lsToggle(id,x){const it=lsItem(x);return lsCall('/api/lists/'+(lsHas(id,it.claim)?'del':'add')+'?'+lsQ(Object.assign({id:id},it)))}
function lsClose(){const m=$('lmenu');if(m)m.remove()}
function lsOpenItem(i){if($('lsdlg'))$('lsdlg').hidden=true;lsClose();showTab('suchen');window.scrollTo(0,0);doSearch('lbry://'+i.name+'#'+i.claim_id,'resolve')}
/* CHDEL-V1: einzelnen Eintrag deines Kanals aus dem Netz löschen (ruft dieselbe Abgabe wie „Meine Inhalte“ auf, Wallet unverändert) */
function cdOwn(x){try{return !GUEST&&!loOn()&&!!x.claim_id&&(chans||[]).some(c=>c.claim_id===(x.channel_id||x._chanId))}catch(e){return false}}
async function cdOpen(x,box,back){
 const title=x.title||x.name||'';
 const btn=(t,fn,bad)=>{const b=el('button',bad?'':'alt',t);b.type='button';if(bad)b.style.cssText='background:var(--bad);color:#fff';b.onclick=fn;return b};
 const wrap=()=>{box.textContent='';box.appendChild(el('div','lmt',title));const i=el('div','sm');i.style.cssText='padding:4px 16px 10px;line-height:1.6;word-break:break-word';box.appendChild(i);return i};
 const backRow=(i)=>{const r=el('div','inl');r.style.cssText='padding:0 16px 12px;gap:8px';r.appendChild(btn('Zurück',back,false));box.appendChild(r)};
 let info=wrap();info.className='sm mut';info.style.cssText='padding:4px 16px 10px;line-height:1.6';info.textContent='prüfe deine Wallet … (das kann etwas dauern)';
 let c=null,pv=null,err='';
 try{const j=await (await fetch('/api/claims/mine')).json();
  if(!j.ok)err=j.error||'Fehler';else{c=(j.claims||[]).find(k=>k.claim_id===x.claim_id);if(!c)err='Dieser Eintrag gehört nicht zu deiner Wallet oder ist noch unbestätigt.'}
  if(c){pv=await mcPost('preview',{txid:c.txid,vout:c.vout});if(!pv.ok){err=pv.error||'Fehler';pv=null}}
 }catch(e){err='nicht erreichbar'}
 info=wrap();
 if(err||!pv){info.textContent=err||'Fehler';backRow(info);return}
 info.textContent='Aus dem Netz löschen?';info.style.fontWeight='700';
 const sum=el('div','sm');sum.style.cssText='padding:0 16px 8px;line-height:1.6;word-break:break-word';
 [['Adresse',pv.name],['Einsatz zurück',lbc(pv.amount)],['Gebühr',lbc(pv.fee)+' ('+pv.rate+' Dewies/Byte, '+pv.fee_source+')']].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(document.createTextNode(r[1]));sum.appendChild(d)});
 const w=el('div','mut');w.style.marginTop='6px';w.textContent='Der Eintrag verschwindet nach der Bestätigung (ca. 5 Minuten) aus dem Netz. Wer ihn schon geladen hat, behält seine Kopie.';sum.appendChild(w);{const w2=el('div','mut');w2.textContent='Das lässt sich nicht rückgängig machen.';sum.appendChild(w2)}box.appendChild(sum);
 const pw=document.createElement('input');pw.type='password';pw.placeholder='Passwort zur Bestätigung';pw.autocomplete='current-password';pw.style.cssText='margin:6px 16px 0;width:calc(100% - 32px);padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';box.appendChild(pw);
 const msg=el('div','sm mut');msg.style.cssText='padding:6px 16px 0;word-break:break-all';box.appendChild(msg);
 const row=el('div','inl');row.style.cssText='padding:10px 16px 14px;gap:8px';
 const go=btn('Endgültig löschen',async()=>{
  if(!pw.value){msg.textContent='Bitte das Passwort eingeben';return}
  go.disabled=true;msg.textContent='signiere und sende …';
  try{const j=await mcPost('send',{pw:pw.value,txid:c.txid,vout:c.vout,expect_amount:pv.amount,expect_fee:pv.fee});pw.value='';
   if(!j.ok){msg.textContent=j.error||'Fehler';go.disabled=false;return}
   msg.textContent='';msg.appendChild(document.createTextNode('Gesendet. Transaktion '));msg.appendChild(txLink(j.txid));msg.appendChild(document.createTextNode('. Der Eintrag verschwindet nach der Bestätigung.'));wShownXpub='';
   pw.remove();go.remove();cb.textContent='Schließen';cb.onclick=lsClose;
  }catch(e){msg.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.';go.disabled=false}
 },true);
 const cb=btn('Abbrechen',back,false);row.appendChild(go);row.appendChild(cb);box.appendChild(row);
}
async function lsMenu(x){
 lsClose();if(!LS.ok)await lsLoad();
 const m=el('div','lmenu');m.id='lmenu';const bg=el('div','lmbg');bg.onclick=lsClose;const box=el('div','lmbox');m.appendChild(bg);m.appendChild(box);document.body.appendChild(m);
 function item(svg,txt,fn,on){const b=el('button','lmi'+(on?' on':''));b.type='button';b.innerHTML=svg;b.appendChild(el('span',null,txt));if(on)b.appendChild(el('span','ck','✓'));b.onclick=fn;return b}
 function main(){box.textContent='';box.appendChild(el('div','lmt',x.title||x.name||''));
  if(ldIs(x.sd_hash,'run')||ldIs(x.sd_hash,'hold')){const r=ldIs(x.sd_hash,'run');box.appendChild(item(r?'<svg viewBox="0 0 24 24"><path d="M9 5v14M15 5v14"/></svg>':LDI.neu,r?ldAn():ldAuf(),()=>{lsClose();r?ldHold(x.sd_hash):start(x.sd_hash)}))}
  const on=pickIds.has(x.claim_id);
  box.appendChild(item(LSI.rp,on?'Auf meiner Seite empfohlen':'Auf meiner Seite empfehlen',async()=>{await pickToggle({kind:'stream',id:x.claim_id,claim_id:x.claim_id,name:x.name||'',author:chanOfUrl(x.url)||cleanName(x._chan)||'',title:x.title||x.name||''});main()},on));
  if(!GUEST&&x.sd_hash&&/^[0-9a-f]{40}$/i.test(x.claim_id||''))box.appendChild(item(LSI.rp,'Reposten (LBRY-Netz) …',()=>{lsClose();window.repostOpen(x)}));
  box.appendChild(item(LSI.later,'Später ansehen',async()=>{await lsToggle('later',x);main()},lsHas('later',x.claim_id)));
  box.appendChild(item(LSI.add,'Zu Liste hinzufügen …',()=>pick()));
  if(!GUEST&&x.sd_hash&&!x.fee){const p=(allStreams||[]).some(s=>s.sd===x.sd_hash&&s.pin);box.appendChild(item(PNS,T0(p?'Langfristig gesichert':'Langfristig sichern'),async()=>{lsClose();if(p){pnDel(x.sd_hash);return}metaPut(x);if(await pnAdd([x.sd_hash],x.size))rToast('<span class="x">✓</span> '+T0('Wird gesichert. Du findest es in der Bibliothek unter „Gesichert“.'))},p))}
  if(x.sd_hash)box.appendChild(item(LSI.sh,'Teilen',()=>{lsClose();shareOpen({sd:x.sd_hash,title:x.title||x.name,claim_id:x.claim_id,size:x.size,name:x.name,thumb:x.thumbnail||''})}));
  if(cdOwn(x))box.appendChild(item('<svg viewBox="0 0 24 24"><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"/></svg>','Aus dem Netz löschen …',()=>cdOpen(x,box,main)));
  if(x.claim_id&&window.fdVideo&&!(typeof GUEST!=='undefined'&&GUEST))box.appendChild(item('<svg viewBox="0 0 24 24"><path d="M4 5h16v11H9l-5 4z"/></svg>','Diskussion im Feed',()=>{lsClose();window.fdVideo({vid:x.claim_id,title:x.title||x.name||'',chan:chanOfUrl(x.url)||cleanName(x._chan)||'',thumb:x.thumbnail||''})}));
  if(x.sd_hash&&/^[0-9a-f]{40}$/i.test(x.channel_id||'')&&!(typeof GUEST!=='undefined'&&GUEST))box.appendChild(item('<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="6"/><path d="M16 16l5 5"/></svg>','Wer hat das noch?',()=>{lsClose();whoHas(x)}));
  box.appendChild(item(LSI.ls,'Meine Listen öffnen',()=>{lsClose();lsOpen()}))}
 function pick(){box.textContent='';box.appendChild(el('div','lmt','Zu Liste hinzufügen'));
  LS.lists.filter(l=>l.id!=='later').forEach(l=>box.appendChild(item(LSI.ls,l.title+' ('+l.items.length+')',async()=>{await lsToggle(l.id,x);pick()},lsHas(l.id,x.claim_id))));
  const nw=el('div','lmnew');const inp=document.createElement('input');inp.type='text';inp.placeholder='Neue Liste …';inp.maxLength=80;const ok=el('button',null,'Anlegen');ok.type='button';
  ok.onclick=async()=>{const t=inp.value.trim();if(!t)return;ok.disabled=true;const id='p'+Date.now().toString(36);const j=await lsCall('/api/lists/new?'+lsQ({id:id,title:t}));if(j&&j.ok)await lsToggle(id,x);else if(j&&j.error)claimMsg(j.error);pick()};
  inp.onkeydown=e=>{if(e.key==='Enter')ok.click()};nw.appendChild(inp);nw.appendChild(ok);box.appendChild(nw);
  box.appendChild(item('<svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6"/></svg>','Zurück',main))}
 main()}
let lsCur=null;
async function lsOpen(){const d=$('lsdlg');d.hidden=false;lsCur=null;await lsLoad();lsPaint()}
function lsPaint(){
 const b=$('lsbody'),t=$('lstitle');b.textContent='';t.translate=!lsCur||lsCur==='repost';
 if(lsCur==='repost'){t.textContent='Reposts';const back=el('button','alt','← Alle Listen');back.onclick=()=>{lsCur=null;lsPaint()};b.appendChild(back);const box=el('div');box.style.marginTop='8px';b.appendChild(box);picksRows(box,true);return}
 if(lsCur){const l=lsList(lsCur);if(!l){lsCur=null;return lsPaint()}t.textContent=l.id==='later'?T0(l.title):l.title;
  const bar=el('div','inl');bar.style.cssText='gap:6px;flex-wrap:wrap;margin-bottom:6px';const back=el('button','alt','← Alle Listen');back.onclick=()=>{lsCur=null;lsPaint()};bar.appendChild(back);
  if(l.id!=='later'){const rn=el('button','alt','Umbenennen');rn.onclick=async()=>{const n=prompt('Neuer Name',l.title);if(n&&n.trim()){await lsCall('/api/lists/rename?'+lsQ({id:l.id,title:n.trim()}));lsPaint()}};bar.appendChild(rn);
   const dl=el('button','alt','Liste löschen');dl.onclick=async()=>{if(confirm('Liste „'+l.title+'“ löschen? Die Videos selbst bleiben erhalten.')){await lsCall('/api/lists/drop?'+lsQ({id:l.id}));lsCur=null;lsPaint()}};bar.appendChild(dl)}
  b.appendChild(bar);
  if(!l.items.length)b.appendChild(el('div','sm mut','Noch leer. Tippe bei einem Video auf ⋯ und wähle „'+(l.id==='later'?'Später ansehen':'Zu Liste hinzufügen')+'“.'));
  l.items.slice().sort((a,c)=>c.t-a.t).forEach(i=>{const r=el('div','lrow');const u=i.thumb&&thumbSrc(i.thumb);if(u&&thumbs){const im=new Image();im.alt='';im.loading='lazy';im.src=u;r.appendChild(im)}
   const tx=el('div','lt');tx.appendChild(el('b',null,i.title||i.name));tx.appendChild(el('small',null,i.author||''));tx.translate=false;tx.onclick=()=>lsOpenItem(i);r.appendChild(tx);
   const x=el('button','alt','✕');x.title='Entfernen';x.onclick=async()=>{await lsCall('/api/lists/del?'+lsQ({id:l.id,claim:i.claim_id}));lsPaint()};r.appendChild(x);b.appendChild(r)});return}
 t.textContent='Listen';
 const mkrow=(title,n,fn)=>{const r=el('div','lrow');const tx=el('div','lt');tx.appendChild(el('b',null,title));tx.firstChild.translate=false;tx.appendChild(el('small',null,n+(n===1?' Eintrag':' Einträge')));tx.onclick=fn;r.appendChild(tx);b.appendChild(r)};
 mkrow('Reposts',(picks||[]).filter(p=>p.kind!=='comment').length,()=>{lsCur='repost';lsPaint()});
 LS.lists.forEach(l=>mkrow(l.id==='later'?T0(l.title):l.title,l.items.length,()=>{lsCur=l.id;lsPaint()}));
 const nw=el('div','lmnew');const inp=document.createElement('input');inp.type='text';inp.placeholder='Neue Liste …';inp.maxLength=80;const ok=el('button',null,'Anlegen');ok.type='button';
 ok.onclick=async()=>{const v=inp.value.trim();if(!v)return;const j=await lsCall('/api/lists/new?'+lsQ({id:'p'+Date.now().toString(36),title:v}));if(j&&j.ok)lsPaint();else claimMsg((j&&j.error)||'Fehler')};
 inp.onkeydown=e=>{if(e.key==='Enter')ok.click()};nw.appendChild(inp);nw.appendChild(ok);b.appendChild(nw)}
$('lsclose').onclick=()=>{$('lsdlg').hidden=true};
let picks=[],pickIds=new Set();
function picksSet(j){if(j&&j.ok){picks=j.picks||[];pickIds=new Set(picks.map(p=>p.id));picksPaint()}}
async function picksLoad(){try{picksSet(await (await fetch('/api/picks')).json())}catch(e){}}
async function pickToggle(o){
 const on=pickIds.has(o.id);
 const u=on?'/api/picks/del?id='+encodeURIComponent(o.id):'/api/picks/add?kind='+o.kind+'&id='+encodeURIComponent(o.id)+'&claim_id='+encodeURIComponent(o.claim_id||'')+'&name='+encodeURIComponent(o.name||'')+'&author='+encodeURIComponent(o.author||'')+'&title='+encodeURIComponent(o.title||'')+'&text='+encodeURIComponent((o.text||'').slice(0,300));
 try{const j=await (await fetch(u,{method:'POST'})).json();if(!j.ok){claimMsg(j.error||'Fehler');return}picksSet(j)}catch(e){claimMsg('nicht erreichbar')}}
function pkLabel(b,on){b.textContent='';if(typeof SHI!=='undefined'){const i=document.createElement('span');i.className='pkic';i.innerHTML=SHI.heart;b.appendChild(i)}b.appendChild(document.createTextNode(on?'Repost ✓':'Repost'))}
function pickBtn(o){const b=el('button','alt');pkLabel(b,pickIds.has(o.id));b.type='button';b.dataset.pk=o.id;
 b.onclick=async()=>{b.disabled=true;await pickToggle(o);b.disabled=false};return b}
function picksRows(box,own){
 box.textContent='';
 if(!picks.length){if(own)box.appendChild(el('div','sm mut','Noch nichts gepostet. Tippe bei Videos, Beiträgen oder Kommentaren auf „Reposten".'));return}
 picks.forEach(p=>{const r=el('div','mcm');const b=el('div');b.style.cssText='min-width:0;flex:1';
  if(p.kind==='comment'){const t=el('div','t');t.appendChild(el('b',null,p.author||'Kommentar'));t.appendChild(document.createTextNode(' · Kommentar'));b.appendChild(t);b.appendChild(el('div','x','„'+p.text+'“'))}
  else{const t=el('div','x',p.title||p.name);t.style.fontWeight='700';if(p.name){t.style.cursor='pointer';t.onclick=()=>{showTab('suchen');window.scrollTo(0,0);doSearch('lbry://'+p.name+'#'+p.claim_id,'resolve')}}b.appendChild(t);
   b.appendChild(el('div','t',(p.author?p.author+' · ':'')+relDate(p.time)))}
  r.appendChild(b);
  if(own){const x=el('button','alt','Entfernen');x.type='button';x.onclick=()=>pickToggle({id:p.id});r.appendChild(x)}
  box.appendChild(r)})}
function picksPaint(){
 const m=$('mypicks');if(m){picksRows(m,!GUEST);if(m.parentNode)m.parentNode.hidden=GUEST&&!picks.length}
 document.querySelectorAll('button[data-pk]').forEach(b=>{pkLabel(b,pickIds.has(b.dataset.pk));b.classList.toggle('on',pickIds.has(b.dataset.pk))})}
picksLoad();

