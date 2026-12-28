/* ---- Livestream von Odysee (aus, bis man ihn je Kanal einschaltet) ---- */
const liveOn=id=>lsGet('live:'+id,'0')==='1';let liveT=0;
function liveStop(){clearInterval(liveT);liveT=0}
const LIVEBAD={};
function liveChat(j,d){
 const box=el('div');box.style.cssText='width:min(96vw,900px);margin-top:8px;border:1px solid #2c3e55;border-radius:10px;overflow:hidden;color:#e8eef5;background:rgba(255,255,255,.05)';
 const hd=el('div','sm');hd.style.cssText='display:flex;align-items:center;gap:8px;padding:6px 10px;border-bottom:1px solid #2c3e55';
 const ti=el('b',null,T0('Chat'));const st=el('span','mut');st.style.cssText='flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:12px;opacity:.75';
 const tg=el('button','alt','▼');tg.type='button';tg.style.cssText='padding:2px 12px;min-height:0';hd.appendChild(ti);hd.appendChild(st);hd.appendChild(tg);box.appendChild(hd);
 const list=el('div');list.style.cssText='height:150px;overflow-y:auto;padding:6px 10px';box.appendChild(list);
 const ft=el('div','sm mut');ft.style.cssText='padding:5px 10px;font-size:12px;opacity:.7;border-top:1px solid #2c3e55';ft.textContent=T0('Nur Lesen · aktualisiert alle 6 s');box.appendChild(ft);
 let seen='',coll=false,timer=0,lastTxt='',first=true;
 if(!j.claim){list.appendChild(el('div','sm mut',T0('Kein Chat: Odysee nennt keine Stream-ID.')));d._chatStop=()=>{};return box}
 const poll=async()=>{if(document.hidden||coll||!box.isConnected)return;
  try{const r=await (await fetch('/api/comments?claim_id='+encodeURIComponent(j.claim)+'&page=1')).json();
   if(!r.ok){st.textContent=r.error||T0('Chat nicht erreichbar');return}
   const it=(r.items||[]).slice().reverse();const key=it.map(c=>c.id).join();st.textContent='';if(key===seen)return;seen=key;
   const near=first||list.scrollHeight-list.scrollTop-list.clientHeight<50;list.textContent='';
   if(!it.length)list.appendChild(el('div','sm mut',T0('Noch keine Nachrichten.')));
   it.forEach(c=>{const m=el('div','sm');m.style.cssText='margin:4px 0;line-height:1.35;word-break:break-word';const b=el('b',null,(c.channel_name||T0('anonym'))+' ');b.style.color='#5fe0cf';authorLink(b,c.channel_id,c.channel_name);m.appendChild(b);m.appendChild(document.createTextNode(c.text||''));list.appendChild(m);lastTxt=(c.channel_name||'')+' '+(c.text||'')});
   if(near)list.scrollTop=list.scrollHeight;first=false}catch(e){st.textContent=T0('Chat nicht erreichbar')}};
 tg.onclick=()=>{coll=!coll;list.hidden=coll;ft.hidden=coll;tg.textContent=coll?'▲':'▼';st.textContent=coll?lastTxt:'';if(!coll){first=true;seen='';poll()}};
 timer=setInterval(poll,6000);setTimeout(poll,0);d._chatStop=()=>clearInterval(timer);return box}
function livePlay(j,name,cid){const old=document.getElementById('livedlg');if(old)old.remove();
 const d=el('div');d.id='livedlg';d.style.cssText='position:fixed;inset:0;z-index:9999;background:rgba(0,0,0,.88);display:flex;flex-direction:column;align-items:center;justify-content:center;padding:12px';
 const top=el('div');top.style.cssText='width:min(96vw,900px);display:flex;justify-content:space-between;align-items:center;margin-bottom:8px;color:#fff';
 const tt=el('div');tt.style.cssText='display:flex;align-items:center;gap:8px;font-weight:700';const lv=el('span','','LIVE');lv.style.cssText='background:#e5253a;color:#fff;font-size:12px;font-weight:800;padding:3px 9px;border-radius:999px';tt.appendChild(lv);tt.appendChild(document.createTextNode(cleanName(name)||name||''));
 const x=el('button','alt','Schließen');x.type='button';x.onclick=()=>{try{if(d._chatStop)d._chatStop();if(v._h)v._h.destroy();v.pause();v.removeAttribute('src');v.load()}catch(e){}d.remove()};top.appendChild(tt);top.appendChild(x);d.appendChild(top);
 const v=document.createElement('video');v.controls=true;v.autoplay=false;v.playsInline=true;v.style.cssText='width:min(96vw,900px);max-height:70vh;background:#000;border-radius:12px';d.appendChild(v);d.appendChild(liveChat(j,d));
 const nt=el('div','sm');nt.style.cssText='color:#9fb2bd;margin-top:10px;text-align:center;max-width:min(96vw,900px)';
 const nat=v.canPlayType('application/vnd.apple.mpegurl');const src='/api/livehls?u='+encodeURIComponent(j.url);
 const er=el('div','sm');er.style.cssText='color:#ff9b8a;margin-top:8px;text-align:center;max-width:min(96vw,900px)';
 const codes={1:'abgebrochen',2:'Netzwerkfehler',3:'Dekodierfehler',4:'Format oder Adresse nicht abspielbar'};
 v.addEventListener('error',()=>{LIVEBAD[cid]=Date.now();const e=v.error;er.textContent=T0('Abspielen nicht möglich: ')+T0(codes[e&&e.code]||'unbekannter Fehler')+(e&&e.code?' (Code '+e.code+')':'')+T0('. Mögliche Ursache: Odysee gibt den Stream nur auf odysee.com frei. Nutze dann den Link unten.')});
 const dg=el('div','sm');dg.style.cssText='color:#9fb2bd;margin-top:6px;text-align:center;max-width:min(96vw,900px);word-break:break-all';
  let dgDone=0;v.addEventListener('error',async()=>{if(dgDone)return;dgDone=1;let u=null;try{u=new URL(j.url)}catch(e){}
   let t=u?u.host+u.pathname.slice(0,40):'?';
   try{const r=await fetch(src,{cache:'no-store'});const b=(await r.text()).slice(0,60).replace(/\s+/g,' ');t+=' · HTTP '+r.status+' · '+(r.headers.get('content-type')||'?')+' · "'+b+'"'}catch(e){t+=' · '+T0('Abruf vom Browser blockiert (CORS oder Netzwerk)')}
   dg.textContent=T0('Diagnose: ')+t});
  d.appendChild(dg);
  v.addEventListener('playing',()=>{er.textContent='';dg.textContent='';delete LIVEBAD[cid]});
 nt.textContent=T0('Der Stream läuft über deinen Node: Er holt ihn von Odysee und reicht ihn an dich weiter. Zum Starten auf Play tippen.');
  const a2=el('a','','In Odysee öffnen');a2.href='https://odysee.com/'+encodeURIComponent(name||'')+':'+String(cid||'').slice(0,1);a2.target='_blank';a2.rel='noopener noreferrer';a2.style.cssText='color:#5fe0cf;margin-left:8px';nt.appendChild(a2);d.appendChild(er);
  const loadHls=()=>window.Hls?Promise.resolve():new Promise((ok,no)=>{const sc=document.createElement('script');sc.src='/hls.min.js';sc.onload=ok;sc.onerror=()=>no(new Error('hls'));document.head.appendChild(sc)});
  loadHls().then(()=>{
   if(window.Hls&&window.Hls.isSupported()){const h=new window.Hls({maxBufferLength:30,liveSyncDurationCount:4,backBufferLength:30});v._h=h;
    h.on(window.Hls.Events.ERROR,(ev,dat)=>{if(dat&&dat.fatal){LIVEBAD[cid]=Date.now();er.textContent=T0('Abspielen nicht möglich: ')+(dat.type||'')+' / '+(dat.details||'')}});
    h.loadSource(src);h.attachMedia(v)}
   else if(nat)v.src=src;
   else er.textContent=T0('Dieser Browser spielt den Live-Stream nicht ab (HLS).')
  }).catch(()=>{if(nat)v.src=src;else er.textContent=T0('Der Player (hls.js) konnte nicht geladen werden. Dein Node muss ihn einmalig von cdn.jsdelivr.net holen können.')});
 d.appendChild(nt);d.onclick=e=>{if(e.target===d)x.click()};document.body.appendChild(d)}
async function liveCheck(id,bar,name){if(!liveOn(id)){bar.hidden=true;return}
 let j=null;try{j=await (await fetch('/api/live?id='+encodeURIComponent(id))).json()}catch(e){}
 if(!chanCtx||chanCtx.id!==id||!bar.isConnected)return;bar.textContent='';
 if(!j||!j.ok){bar.hidden=false;bar.style.cssText='margin:10px 0 0;padding:8px 14px;font-size:12px;opacity:.7';bar.appendChild(el('div','sm mut',T0('Live-Abfrage nicht möglich: ')+(j&&j.error?T0(j.error):T0('nicht erreichbar'))));return}
 if(!j.live){bar.hidden=true;return}
 const bad=LIVEBAD[id]&&Date.now()-LIVEBAD[id]<600000;bar.hidden=false;bar.style.cssText='margin:12px 0 0;padding:10px 14px;display:flex;gap:10px;align-items:center;'+(bad?'background:rgba(120,140,160,.12);border-top:1px solid rgba(120,140,160,.4);border-bottom:1px solid rgba(120,140,160,.4)':'background:rgba(229,37,58,.10);border-top:1px solid rgba(229,37,58,.35);border-bottom:1px solid rgba(229,37,58,.35)');
 const th=el('div');th.style.cssText='position:relative;width:96px;flex:none;aspect-ratio:16/9;border-radius:8px;background:#0b1220 center/cover no-repeat;overflow:hidden';
 if(j.thumb){try{const ts=thumbSrc(j.thumb);if(ts)th.style.backgroundImage='url("'+ts+'")'}catch(e){}}
 const lv=el('span','','LIVE');lv.style.cssText='position:absolute;left:5px;top:5px;background:#e5253a;color:#fff;font-size:10px;font-weight:800;padding:2px 7px;border-radius:999px';th.appendChild(lv);bar.appendChild(th);
 const tx=el('div');tx.style.cssText='flex:1;min-width:0';const tl=el('div','tt',T0('Livestream'));tl.style.cssText='font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap';tx.appendChild(tl);
 tx.appendChild(el('div','sm mut',(j.viewers!=null?nf(j.viewers)+' '+T0('Zuschauer'):T0('läuft gerade'))));if(bad){const bi=el('div','sm mut',T0('Abspielen hier nicht möglich. Das geht nur, wenn dein Node den Stream von Odysee holen kann: auf dem VPS oder an einem Heimanschluss mit Internet.'));bi.style.cssText='font-size:12px;margin-top:4px;white-space:normal';tx.appendChild(bi)}bar.appendChild(tx);
 const b=el('button','','Ansehen');b.type='button';b.onclick=()=>livePlay(j,name,id);bar.appendChild(b);
 if(j.claim){fetch('/api/claims?ids='+j.claim).then(r=>r.json()).then(k=>{const it=k&&k.items&&k.items[0];if(it&&(it.title||it.name)&&bar.isConnected)tl.textContent=it.title||it.name}).catch(()=>{})}}
function liveInit(id,name,bar,acts){liveStop();
 const lb=el('div','sm');lb.style.cssText='display:flex;align-items:center;gap:10px;margin:6px 0 0 4px;flex-wrap:wrap;width:100%';
 const sw=el('button');sw.type='button';sw.setAttribute('role','switch');
 const paintSw=()=>{const on=liveOn(id);sw.setAttribute('aria-checked',on?'true':'false');sw.style.cssText='width:44px;height:26px;border-radius:99px;border:0;padding:0;position:relative;flex:none;cursor:pointer;background:'+(on?'#1e9e8c':'#33425a');sw.textContent='';const k=el('span');k.style.cssText='position:absolute;top:3px;width:20px;height:20px;border-radius:50%;background:#fff;transition:left .15s;left:'+(on?'21px':'3px');sw.appendChild(k)};
 paintSw();lb.appendChild(sw);lb.appendChild(el('span',null,T0('Live von Odysee')));
 const ib=el('button','alt','i');ib.type='button';ib.style.cssText='width:24px;height:24px;min-height:0;padding:0;border-radius:50%;font-size:13px';lb.appendChild(ib);
 const ibox=el('div','sm mut');ibox.hidden=true;ibox.style.cssText='flex-basis:100%;padding:9px 11px;border:1px solid var(--bd);border-radius:10px;background:var(--card);white-space:normal;line-height:1.4';
 ibox.textContent=T0('Dein Node fragt alle 90 Sekunden bei Odysee, ob der Kanal live ist. Zum Ansehen holt er den Stream und reicht ihn an dich weiter, Odysee sieht die IP deines Servers. Das geht nur, wenn dein Node Odysee erreicht: auf dem VPS oder an einem Heimanschluss mit Internet. Der Schalter steuert nur die Anzeige im Kanal. Ein geöffnetes Video läuft weiter, bis du es schließt.');
 lb.appendChild(ibox);ib.onclick=()=>{ibox.hidden=!ibox.hidden};
 sw.onclick=()=>{const on=liveOn(id);if(!on){if(lsGet('liveok','0')!=='1'){if(!confirm(T0('Für die Live-Anzeige fragt dein Node bei Odysee (api.odysee.live) nach, ob der Kanal live ist. Zum Abspielen holt dein Node den Stream von Odysee und reicht ihn an dich weiter, Odysee sieht dann die IP deines Servers, nicht deine. Einschalten?')))return;lsSet('liveok','1')}lsSet('live:'+id,'1')}else lsSet('live:'+id,'0');paintSw();liveCheck(id,bar,name)};
 acts.appendChild(lb);liveCheck(id,bar,name);liveT=setInterval(()=>{if(document.hidden)return;if(!chanCtx||chanCtx.id!==id||!bar.isConnected){liveStop();return}liveCheck(id,bar,name)},90000)}
/* Jahresleiste für große Kanäle */
let chanYear=0;const CHY={},CHYF={};
function chYears(id){if(!CHYF[id])CHYF[id]=fetch('/api/chanyears?id='+encodeURIComponent(id)+'&type=media').then(r=>r.json()).then(j=>{if(j&&j.ok){CHY[id]=j;/*Mit den Jahren kennt der Node auch die ganze Zahl*/if(CHT[id]&&CHT[id].more!==false){delete CHTF[id];chTypes(id)}}else delete CHYF[id];return j}).catch(()=>{delete CHYF[id];return null});return CHYF[id]}
function yearPaint(bar,id){const c=CHY[id];if(!c||!c.years||c.years.length<2||c.total<100||!chanCtx||chanCtx.id!==id||chanTab==='i'||chanTab==='p'||chanTab==='r'||chanTab==='f'||chanTab==='sw'||chanTab==='d'){bar.hidden=true;return}
 bar.hidden=false;bar.textContent='';
 const f=v=>v.toLocaleString(LANG==='en'?'en':'de');
 [[0,T0('Alle')]].concat(c.years.map(y=>[y[0],y[0]+' ('+f(y[1])+')'])).forEach(o=>{const b=el('button','fc'+(o[0]===chanYear?' on':''),o[1]);b.type='button';
  b.onclick=()=>{chanYear=(o[0]&&o[0]===chanYear)?0:o[0];if(chanYear&&chanOrder!=='release_time'&&chanOrder!=='release_time_asc')chanOrder='release_time';loadChannel(id,0,chanCtx.name)};bar.appendChild(b)})}
let chanTab='v';
function chanHeader(j){
 const mine=!GUEST&&!loOn()&&(chans||[]).some(x=>x.claim_id===chanCtx.id);
 const h=el('div','card mc full');
 {const bar=el('div','chbar');const bb=el('button','chbk','←');bb.type='button';bb.title='Zurück';bb.setAttribute('aria-label','Zurück');bb.onclick=()=>$('cback').onclick();bar.appendChild(bb);bar.appendChild(el('span','chbt',cleanName(chanCtx.name)||chanCtx.name));
  if(!GUEST&&!loOn()){const mb=el('button','vmore');mb.type='button';mb.title='Mehr';mb.setAttribute('aria-label','Mehr');mb.innerHTML=LSI.more;const cid=chanCtx.id,cnm=chanCtx.name;mb.onclick=()=>chanMenu(cid,cnm);bar.appendChild(mb);window._gaCid=cid}
  h.appendChild(bar)}
 const ban=el('div','mban');h.appendChild(ban);
 const hd=el('div','mhd');hd.appendChild(avatar(chanCtx.name,'av',chanCtx.id));
 hd.appendChild(el('div','mnm',cleanName(chanCtx.name)||chanCtx.name));
 const st=el('div','mst');const tsp=el('span',null,'Kanal');tsp.dataset.chtot=chanCtx.id;tsp.dataset.srv='';{const n=chAll(chanCtx.id,j.total);if(n)chTotSet(tsp,chanCtx.id,n);else tsp.textContent='Kanal'}st.appendChild(tsp);chTypes(chanCtx.id);
 hd.appendChild(st);
 {const fo=el('span');fo.style.cssText='margin-left:6px';st.appendChild(fo);const fid=chanCtx.id;fetch('/api/followers?ch='+encodeURIComponent(fid)).then(r=>r.json()).then(f=>{if(f&&f.ok&&f.count>0)fo.textContent=' · '+f.count.toLocaleString(LANG==='en'?'en':'de')+' '+T0('Follower')}).catch(()=>{})}
 if(mine){const pb=el('button','alt mpen','✎ Bearbeiten');pb.type='button';pb.onclick=()=>{mySel=chanCtx.id;try{localStorage.setItem('mych',mySel)}catch(e){}myEdit=true;showTab('kanal');window.scrollTo(0,0);mychPaint()};hd.appendChild(pb)}
 h.appendChild(hd);
 {const idc=chanCtx.id;chanProfile(idc,chanCtx.name).then(p=>{if(!p||!chanCtx||chanCtx.id!==idc)return;paintBanner(ban,p.cover);profInfo(hd,chanTab==='i'?Object.assign({},p,{description:'',website:''}):p)})}
 const livebar=el('div');livebar.hidden=true;h.appendChild(livebar);
 const acts=el('div','acts');acts.style.cssText='padding:10px 14px 4px';
 const has=subIds.has(chanCtx.id);
 if(!GUEST&&!mine){const sb=el('button',has?'alt':'',has?'Abonniert ✓':'Abonnieren');sb.disabled=has;sb.onclick=()=>subAdd(chanCtx.id,chanCtx.name,true,true,0,sb);acts.appendChild(sb);const ub=el('button','alt','Unterstützen');ub.onclick=()=>tipOpen('',chanCtx.id,cleanName(chanCtx.name)||chanCtx.name,'support');acts.appendChild(ub)}
 const sel2=el('select');sel2.style.cssText='padding:9px;border:1px solid var(--bd);max-width:100%';
 [['release_time','Neueste zuerst'],['release_time_asc','Älteste zuerst'],['effective_amount','Höchster Einsatz (mit Support)'],['support_amount','Meister Support'],['creation_height','Nach Eintrag in der Kette']].forEach(o=>{const op=el('option',null,o[1]);op.value=o[0];if(o[0]===chanOrder)op.selected=true;sel2.appendChild(op)});
 sel2.onchange=()=>{chanOrder=sel2.value;loadChannel(chanCtx.id,0,chanCtx.name)};const ctl=el('div','acts');ctl.style.cssText='padding:2px 14px 8px';ctl.appendChild(sel2);ctl.appendChild(vsw());const lva=el('div','acts');chanLva=lva;if(!GUEST)liveInit(chanCtx.id,chanCtx.name,livebar,lva);
 h.appendChild(acts);
 const tb=el('div','fchips');tb.style.cssText='padding:4px 14px 12px';
 [['v','Videos'],['p','Artikel'],['sw','Projekte'],['r','Reposts'],['d','Diskussion'],['f','Feed'],['i','Info']].forEach(o=>{const b=el('button','fc'+(o[0]===chanTab?' on':''),o[1]);b.type='button';b.dataset.chtab=o[0];if(o[0]==='sw'&&chanTab!=='sw')b.style.display='none';b.onclick=()=>chanGo(o[0]);tb.appendChild(b)});
 h.appendChild(tb);chTabPaint(chanCtx.id);if(chanTab==='v'||chanTab==='p')h.appendChild(ctl);
 {const sz=el('div','mszrow');try{chanSize(chanCtx.id,chAll(chanCtx.id,j.total),sz)}catch(e){}
  if(!GUEST&&!loOn()){const cid=chanCtx.id;const ga=el('div','sm mut');ga.style.cssText='padding:0 14px 8px';ga.hidden=true;h.appendChild(ga);window._gaEl=ga;gaPoll(cid)}
  chanSzRow=sz}
 return h}
let chanLast=null,chanLva=null,chanSzRow=null;
/*Reiter wechseln. Videos und Artikel sortiert der Suchserver, jede Liste wird deshalb eigens geholt. Der Kopf bleibt stehen*/
function chanGo(k){if(!chanCtx)return;chanTab=k;if((k==='v'||k==='p')&&!(chanLast&&chanLast._id===chanCtx.id&&chanLast._tab===k)){loadChannel(chanCtx.id,0,chanCtx.name);return}showClaims(chanLast)}
/* Zeile mit dem eigenen Stand: wie viel dieses Kanals auf dem Node liegt und ob neue Videos automatisch geladen werden */
function chanNode(id,nd){
 const sub=(subList||[]).find(x=>x.id===id);
 const put=loc=>{nd.textContent='';nd.append(el('span',null,loc?chSzFmt(loc)+' '+T0('auf deinem Node'):T0('Noch nichts auf deinem Node')));
  if(sub)nd.append(' · ',el('span',null,T0('Neue automatisch laden')+': '+(sub.auto?T0('an'):T0('aus'))));
  else if(!GUEST&&!loOn())nd.append(' · ',el('span',null,T0('nicht abonniert')))};
 put(0);if(GUEST)return;
 fetch('/api/chansize?ids='+id).then(r=>r.json()).then(j=>{const v=j&&j.ok&&j.sizes&&j.sizes[id];if(v&&v.local&&nd.isConnected)put(v.local)}).catch(()=>{})}
/* Reiter Diskussion: Kommentare unter dem Kanal selbst, Namen führen zum Verfasser */
async function chanDiscView(box){
 const id=chanCtx.id,c=el('div','card full');c.style.cssText='padding:14px';box.appendChild(c);
 const alive=()=>chanCtx&&chanCtx.id===id&&chanTab==='d'&&c.isConnected;
 let page=1,items=[];
 const list=el('div'),more=el('button','alt',T0('Mehr laden'));more.hidden=true;
 if(!GUEST&&!loOn()&&(chans||[]).length){
  const ta=el('textarea');ta.rows=2;ta.placeholder=T0('Kommentar schreiben');ta.style.cssText='width:100%;padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';
  const sel=el('select');(chans||[]).forEach(x=>{const o=el('option',null,x.name);o.value=x.name;sel.appendChild(o)});
  const row=el('div','inl');row.style.marginTop='6px';const sd=el('button',null,T0('Senden'));sd.type='button';const ms=el('span','sm mut');ms.style.alignSelf='center';
  row.appendChild(sel);row.appendChild(sd);row.appendChild(ms);c.appendChild(ta);c.appendChild(row);
  sd.onclick=async()=>{const t=ta.value.trim();if(!t)return;sd.disabled=true;ms.textContent='…';
   try{const j=await (await fetch('/api/comments/create',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({channel:sel.value,claim_id:id,text:t,parent_id:''})})).json();
    if(!j.ok){ms.textContent=/gesperrt/.test(j.error||'')?T0('Wallet gesperrt. Entsperre sie zuerst.'):(j.error||'Fehler');return}
    ta.value='';ms.textContent=T0('Gesendet');items=[];page=1;load()}catch(e){ms.textContent=T0('nicht erreichbar')}finally{sd.disabled=false}}}
 c.appendChild(list);c.appendChild(more);
 function paint(){list.textContent='';if(!items.length){list.appendChild(el('div','sm mut',T0('Noch keine Kommentare.')));return}
  const top=items.filter(x=>!x.parent_id),kids={};items.filter(x=>x.parent_id).forEach(x=>{(kids[x.parent_id]=kids[x.parent_id]||[]).push(x)});
  const row=(x,rep)=>{const d=el('div');d.style.cssText='margin:8px 0;padding:8px 10px;border-radius:8px;border:1px solid var(--bd);'+(rep?'margin-left:18px':'');
   const h=el('div','sm mut');h.style.cssText='display:flex;flex-wrap:wrap;gap:4px 8px;align-items:center';
   if(/^[0-9a-f]{40}$/i.test(x.channel_id||'')&&x.channel_name){const kb=el('button','cmname');kb.type='button';kb.title=T0('Kanal öffnen');kb.appendChild(document.createTextNode(x.channel_name+' '));kb.appendChild(el('span','chv','›'));kb.onclick=()=>goAuthor(x.channel_id,x.channel_name);h.appendChild(kb)}
   else h.appendChild(document.createTextNode(x.channel_name||'anonym'));
   if(x.time)h.appendChild(document.createTextNode(new Date(x.time*1000).toLocaleString()));d.appendChild(h);
   const t=el('div',null,x.text);t.style.cssText='white-space:pre-wrap;word-break:break-word;margin:4px 0 0';d.appendChild(t);return d};
  top.forEach(x=>{list.appendChild(row(x,false));(kids[x.id]||[]).slice().reverse().forEach(k=>list.appendChild(row(k,true)))});
  items.filter(x=>x.parent_id&&!items.some(p=>p.id===x.parent_id)).forEach(x=>list.appendChild(row(x,true)))}
 let tp=1;
 async function load(){list.textContent='';list.appendChild(el('div','sm mut',T0('lade …')));
  try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(id)+'&page='+page)).json();if(!alive())return;
   if(!j.ok){list.textContent=j.error||'Fehler';return}items=items.concat(j.items||[]);tp=j.total_pages||1;paint();more.hidden=page>=tp}
  catch(e){if(alive())list.textContent=T0('Kommentar-Server nicht erreichbar')}}
 more.onclick=()=>{page++;load()};load()}
function chanInfoView(box,j){
 const id=chanCtx.id,nm=chanCtx.name,c=el('div','card full');c.style.cssText='padding:14px;line-height:1.6';box.appendChild(c);
 c.appendChild(el('div','sm mut',T0('lade Kanalinfo …')));
 chanProfile(id,nm).then(p=>{if(!chanCtx||chanCtx.id!==id||chanTab!=='i')return;c.textContent='';
  if(chanSzRow)c.appendChild(chanSzRow);
  if(chanLva&&!GUEST)c.appendChild(chanLva);
  if(!GUEST&&!loOn()){const dt=el('details');dt.style.margin='6px 0';dt.appendChild(el('summary','sm mut',T0('Abo-Optionen')));dt.appendChild(subRow(id,nm));c.appendChild(dt)}
  if(!p){c.appendChild(el('div','mut',T0('Keine Kanalinfo gefunden.')));return}
  if(p.description){const d=el('div','mdesc');d.style.cssText='display:block;-webkit-line-clamp:unset;overflow:visible;font-size:14px;margin:0';mdLines(p.description,d);c.appendChild(d)}
  else c.appendChild(el('div','sm mut',T0('Der Kanal hat keine Beschreibung.')));
  const rows=[];
  if(/^https?:\/\//i.test(p.website||'')){const a=el('a',null,p.website.replace(/^https?:\/\//i,'').replace(/\/$/,''));a.href=p.website;a.target='_blank';a.rel='noopener noreferrer nofollow';rows.push(['Website',a])}
  if(p.email)rows.push(['E-Mail',p.email]);
  if(p.tags&&p.tags.length){const w=el('span');p.tags.forEach(t=>{const b=el('button','fc','#'+t);b.type='button';b.style.margin='0 4px 4px 0';b.onclick=()=>doSearch(t,'stream');w.appendChild(b)});rows.push(['Tags',w])}
  if(p.url||p.short_url)rows.push(['Adresse',p.short_url||p.url]);
  rows.push([chLabel(id),chNum(id,chAll(id,j.total)||p.videos||0)]);
  {const nd=el('span');chanNode(id,nd);rows.unshift(['Auf deinem Node',nd])}
  const am=chanAmt({ea:p.effective_amount,am:p.amount});if(am)rows.push(['Unterstützt mit',am[1]]);
  {const nd=el('span',null,'…');rows.push(['Zuletzt aktualisiert',nd]);chFetch(id,0,1).then(k=>{const t=k&&k.ok&&k.items&&k.items[0]&&k.items[0].release_time;nd.textContent=t?new Date(t*1000).toLocaleDateString(LOC):'–'})}
  if(p.release_time)rows.push(['Erstellt',new Date(p.release_time*1000).toLocaleDateString()]);
  if(p.height)rows.push(['Block',String(p.height)]);
  rows.push(['Kanal-ID',p.claim_id||id]);
  const g=el('div');g.style.cssText='display:grid;grid-template-columns:max-content 1fr;gap:6px 16px;margin-top:14px;font-size:14px;overflow-wrap:anywhere';
  rows.forEach(r=>{const k=el('div','mut',T0(r[0]));const v=el('div');if(typeof r[1]==='string')v.textContent=r[1];else v.appendChild(r[1]);g.appendChild(k);g.appendChild(v)});
  c.appendChild(g)})}
let resLen='',lastClaims=null;
function lenChips(){const w=el('div','fchips full');w.style.padding='4px 0 2px';w.appendChild(el('span','sm mut','Länge'));w.lastChild.style.cssText='align-self:center;margin-right:2px';
 [['','Alle'],['s','bis 5 Min'],['m','5–20 Min'],['l','20–60 Min'],['xl','über 1 Std']].forEach(o=>{const b=el('button','fc'+(o[0]===resLen?' on':''),o[1]);b.type='button';
  b.onclick=()=>{resLen=o[0];if(chanCtx)loadChannel(chanCtx.id,0,chanCtx.name);else if(lastClaims)showClaims(lastClaims)};w.appendChild(b)});return w}
/*Zuletzt geöffnete Listen: Wer zurückkommt, sieht sie sofort. Sind sie älter als eine Minute, schaut die Seite nebenher nach, ob es Neues gibt*/
const LST=new Map();let lstNo=0;
const lstGet=k=>{const e=LST.get(k);return e&&Date.now()-e.t<900000?e:null},lstPut=(k,j)=>{LST.delete(k);LST.set(k,{t:Date.now(),j:j});if(LST.size>20)LST.delete(LST.keys().next().value)},lstSame=(a,b)=>a.total===b.total&&a.items.map(cardKey).join()===b.items.map(cardKey).join();
function showClaims(j0){
 try{document.querySelector('section[data-tab=suchen]').classList.toggle('inch',!!chanCtx)}catch(e){}
 let j=j0;if(!chanCtx)lastClaims=j0;
 if(!chanCtx&&resLen&&j0.ok){j=Object.assign({},j0,{items:(j0.items||[]).filter(x=>x.kind==='channel'||lenMatch(resLen,x))})}
 const box=$('cres-list');
 /*Derselbe Kanal, derselbe Reiter: den Kopf stehen lassen, sonst flackert er bei jeder Seite*/
 let hd=chanCtx&&box.querySelector(':scope>.mc');if(hd&&(hd._id!==chanCtx.id||hd._tab!==chanTab))hd=null;const oldC=cardOld(box);box.textContent='';
 /*Der Kopf stand schon, bevor die Zahl bekannt war*/
 if(hd&&j.total){const t=hd.querySelector('[data-chtot]');if(t&&!t.dataset.srv)chTotSet(t,chanCtx.id,chAll(chanCtx.id,j.total))}
 if(chanCtx){if(j.ok)chanLast=j0;if(!hd){hd=chanHeader(j);hd._id=chanCtx.id;hd._tab=chanTab}box.appendChild(hd)}
 if(!j.ok){claimMsg(j.error||'Fehler');if(chanCtx){const e=el('div','full mut',j.error||'Fehler'),b=el('button','alt','Nochmal versuchen');b.type='button';b.style.marginTop='10px';b.onclick=()=>loadChannel(chanCtx.id,0,chanCtx.name);e.append(document.createElement('br'),b);box.appendChild(e)}return}
 let m=(j.items.length?j.items.length+' Treffer':'nichts gefunden')+' von '+j.server;
 if(chanCtx&&j.total)m=chanMsg(j);
 if(j.rejected)m+=' · '+j.rejected+' wegen Prüffehler verworfen';
 if(j.notes&&j.notes.length)m+=' · '+j.notes.join(', ');
 claimMsg(m);
 if(chanCtx&&chanTab==='d'){chanDiscView(box);return}
 if(chanCtx&&chanTab==='f'){const fc=el('div','card full');fc.style.cssText='padding:14px';box.appendChild(fc);if(window.fdChanFeed)window.fdChanFeed(chanCtx.id,fc);return}
 if(chanCtx&&chanTab==='r'){window.chanReposts(box,chanCtx.id,0);return}
 if(chanCtx&&chanTab==='sw'){chanProjView(box,chanCtx.id,chanCtx.name);return}
 if(chanCtx&&chanTab==='i'){chanInfoView(box,j);return}
 let fbox=box;if(chanCtx&&chanTab==='v'){const fd=el('details','full');fd.appendChild(el('summary','sm mut',T0('Filter')));box.appendChild(fd);fbox=fd}
 if(chanCtx){const yb=el('div','fchips full');yb.style.cssText='padding:4px 0 6px;flex-wrap:nowrap;overflow-x:auto;scrollbar-width:thin';yb.hidden=true;fbox.appendChild(yb);const yid=chanCtx.id;yearPaint(yb,yid);if(!CHY[yid])chYears(yid).then(()=>{if(yb.isConnected)yearPaint(yb,yid)})}
 if(j0.ok&&(chanCtx?chanTab==='v':(j0.items||[]).some(x=>x.kind!=='channel')))fbox.appendChild(lenChips());
 if(j._wait){skel(box);return}
 if(!j.items.length){const e=el('div','full mut',resLen&&chanTab!=='p'?'Nichts in dieser Länge gefunden.':!chanCtx||chanYear?'Nichts gefunden.':chanTab==='p'?'Noch keine Artikel.':'Noch keine Videos.');box.appendChild(e)}
 const only=j.items;
 let softN=0;
 only.forEach(x=>{if(!chanCtx&&isHidden(x))return;if(!chanCtx&&!showSoft&&x.kind!=='channel'&&isSoftItem(x)){softN++;return}if(chanCtx){x._chan=chanCtx.name;x._chanId=chanCtx.id}box.appendChild(cardFor(oldC,x))});
 if(softN){const n=el('div','full softnote');n.appendChild(el('span','sm','⚠ '+softN+' '+T0(softN===1?'Programm ausgeblendet. Programme können Schadcode enthalten.':'Programme ausgeblendet. Programme können Schadcode enthalten.')));const b=el('button','alt',T0('Anzeigen'));b.onclick=()=>{showSoft=true;showClaims(j0)};n.appendChild(b);box.insertBefore(n,box.firstChild)}
 else if(showSoft&&!chanCtx){const n=el('div','full sm mut');n.appendChild(document.createTextNode(T0('Programme werden angezeigt.')+' '));const b=el('button','alt',T0('Ausblenden'));b.onclick=()=>{showSoft=false;showClaims(j0)};n.appendChild(b);if(only.some(isSoftItem))box.insertBefore(n,box.firstChild)}
 pager(box,j);
}
/* Kanalbanner: Gesamtgröße aller Inhalte. Gezählt wird auf dem Node. Bis er fertig ist, steht eine Schätzung aus sechs Stichproben da (≈). */
function chSzFmt(b){const f=(v,d)=>v.toFixed(d).replace('.',DEC);return b>=1099511627776?f(b/1099511627776,2)+' TB':b>=1073741824?f(b/1073741824,b>=10737418240?0:1)+' GB':b>=1048576?f(b/1048576,0)+' MB':b>=1024?Math.round(b/1024)+' KB':b+' B'}
const chSzRun={},chSzUI={},chSzST={};const chSleep=ms=>new Promise(r=>setTimeout(r,ms));
function chRetry(id,o,n,before,tries,typ){return (async()=>{for(let k=0;k<(tries||4);k++){const r=await chFetch(id,o,n,before,'',typ);if(r&&r.ok)return r;await chSleep(900*(k+1))}return null})()}
/*typ: nur diese Art („media“ = alles außer Artikeln und anderen Dokumenten), leer = alles*/
function chFetch(id,o,n,before,ord,typ){return fetch('/api/channel?id='+encodeURIComponent(id)+'&offset='+o+'&n='+n+'&order='+(ord||'release_time')+(typ?'&type='+typ:'')+(before?'&before='+before:'')).then(r=>r.json()).catch(()=>null)}
function chanSize(id,total,ban){
 const bd=el('div','mbadge'),big=el('big'),s1=el('small'),s2=el('small','loc');bd.appendChild(big);bd.appendChild(s1);bd.appendChild(s2);ban.appendChild(bd);
 if(GUEST||(!total&&CHT[id]&&!CHT[id].total)){bd.hidden=true;return}
 chSzUI[id]={big:big,s1:s1,s2:s2};/* der laufende Zähler schreibt immer in das aktuell sichtbare Banner */
 const en=LANG==='en',nf=v=>v.toLocaleString(en?'en':'de');
 let st=chSzST[id];if(!st)st=chSzST[id]={est:0,cnt:0,srv:null};
 function ago(t){const d=Math.max(0,(st.now||Date.now()/1000)-t);return d<90?(en?'just now':'gerade eben'):d<5400?(en?Math.round(d/60)+' min ago':'vor '+Math.round(d/60)+' Min.'):d<172800?(en?Math.round(d/3600)+' h ago':'vor '+Math.round(d/3600)+' Std.'):(en?Math.round(d/86400)+' days ago':'vor '+Math.round(d/86400)+' Tagen')}
 function paint(){const u=chSzUI[id]||{big:big,s1:s1,s2:s2},sv=st.srv;
  /*Fertig gezählt: jetzt kennt der Node auch bei großen Kanälen die ganze Zahl*/
  if(sv&&sv.upd){if(sv.cnt&&!st.re&&CHT[id]&&CHT[id].more!==false){st.re=1;delete CHTF[id];chTypes(id)}
   u.big.textContent=(sv.approx?'≈ ':'')+chSzFmt(sv.bytes);
   u.s1.textContent=(en?'of all content · '+nf(sv.cnt)+' '+({Videos:'videos',Artikel:'articles','Beiträge':'posts'})[chLabel(id)]:'aller Inhalte · '+nf(sv.cnt)+' '+chLabel(id))+(sv.zero?(en?' · '+nf(sv.zero)+' without size in claim (e.g. live streams)':' · '+nf(sv.zero)+' ohne Größenangabe im Claim (z. B. Livestreams)'):'')+(sv.approx?(en?' · extrapolated, the hub did not return every entry':' · hochgerechnet, der Hub liefert nicht alle Einträge'):'')+(sv.counting?(en?' · updating …':' · aktualisiere …'):(en?' · as of '+ago(sv.upd):' · Stand: '+ago(sv.upd)));
   u.s2.textContent=sv.local?chSzFmt(sv.local)+(en?' on your node':' auf deinem Node'):'';return}
  if(sv&&sv.part&&sv.part.cnt){u.big.textContent='≥ '+chSzFmt(sv.part.bytes);u.s1.textContent=(en?'counted so far: ':'bisher gezählt: ')+nf(sv.part.cnt)+(en?' posts · the node keeps counting':' Beiträge · der Node zählt weiter');u.s2.textContent='';return}
  if(st.cnt){u.big.textContent='≈ '+chSzFmt(st.est);u.s1.textContent='≈ '+nf(st.cnt)+(en?' posts · node is counting exactly …':' Beiträge · der Node zählt genau …');u.s2.textContent='';return}
  u.big.textContent='…';u.s1.textContent=en?'estimating …':'schätze …';u.s2.textContent=''}
 paint();
 if(chSzRun[id])return;chSzRun[id]=1;
 const alive=()=>chanCtx&&chanCtx.id===id,sizeOf=k=>(k&&k.ok)?(k.items||[]).filter(x=>x.kind!=='channel'):null;
 async function pull(){try{const j=await (await fetch('/api/chansize?ids='+id+'&want=1')).json();if(j&&j.ok&&j.sizes&&j.sizes[id]){st.srv=j.sizes[id];st.now=j.now;if(!st.srv.upd&&!(st.srv.part&&st.srv.part.cnt)&&false)st.srv=null}}catch(e){}if(alive())paint();return st.srv}
 (async()=>{try{
  let sv=await pull();
  /* Kein gespeicherter Stand: schnelle Schätzung aus einer Stichprobe, solange der Node noch zählt */
  if(!(sv&&sv.upd)&&!(sv&&sv.part&&sv.part.cnt)){
   const ct=await chTypes(id).then(()=>CHT[id]).catch(()=>null),ty=ct&&ct.doc?'media':'';/*Artikel wiegen fast nichts und verfälschten die Stichprobe*/
   const first=await chRetry(id,0,20,0,3,ty),t=!first?0:capped(first.total)?((await chYears(id))||{}).total||0:first.total;
   if(t&&alive()){const offs=new Set(t>20?[1,2,3,4,5].map(k=>Math.floor(t*k/6/20)*20).filter(o=>o>0):[]),rs=[first].concat(await Promise.all([...offs].map(o=>chFetch(id,o,20,0,'',ty))));
    let sn=0,sb=0;rs.forEach(k=>{const a=sizeOf(k);if(a)a.forEach(x=>{sn++;sb+=+x.size||0})});st.est=sn?t*sb/sn:0;st.cnt=ty?t+ct.doc:t;if(alive())paint()}
  }
  /* Der Node zählt und speichert. Hier nur den Stand abfragen, solange gezählt wird. */
  for(let k=0;k<2000&&alive();k++){sv=await pull();if(sv&&sv.upd&&!sv.counting)break;await chSleep(sv&&sv.counting?4000:8000)}
 }finally{chSzRun[id]=0}})()}
async function loadChannel(id,offset,name){
 try{document.querySelector('section[data-tab=suchen]').classList.add('inch')}catch(e){}
 const same=chanCtx&&chanCtx.id===id;if(!same){chanTab='v';chanYear=0}
 /*Jahresauswahl: Die Liste beginnt am Ende des Jahres (älteste zuerst: am Anfang), was nicht hineingehört, fällt weg*/
 const yi=chanYear&&chanTab!=='p'&&CHY[id]?CHY[id].years.find(y=>y[0]===chanYear):null,ya=Date.UTC(chanYear,0,1)/1000,yb=Date.UTC(chanYear+1,0,1)/1000;
 const cut=yi?chanOrder==='release_time_asc'?ya:yb:0;
 chanCtx={id:id,name:name};{const h=$('chead');if(h&&!/^Kanal/.test(h.textContent))h.textContent='Kanal'}
 const tab=chanTab,typ=chType(),no=++lstNo,key=[id,offset,tab,chanOrder,chanYear,resLen,cut].join('|'),old=lstGet(key);
 const show=j=>{j._id=id;j._tab=tab;showClaims(j)};
 if(old){show(old.j);if(Date.now()-old.t<60000)return}
 try{const get=async o=>{const k=await chFetch(id,o,PAGE,cut,chanOrder,typ);if(!k)throw 0;
   if(yi&&k.ok){k.ytotal=yi[1];k.items=(k.items||[]).filter(x=>x.release_time>=ya&&x.release_time<yb)}return k};
  /*Erst fragen, dann den Kopf zeichnen: Er fragt selbst einiges, die Liste hat Vorrang*/
  const first=get(offset);first.catch(()=>{});if(!old){showClaims({ok:true,items:[],total:0,offset:0,_wait:1});claimMsg('lade Kanal …')}
  const j=await first;
  if(resLen&&typ==='media'&&j.ok){let all=(j.items||[]).slice(),o=offset+PAGE,n=0;
   while(o<Math.min(j.ytotal||Infinity,capped(j.total)?Infinity:j.total)&&n<9&&chanCtx&&chanCtx.id===id){claimMsg('lade Kanal … '+Math.min(o,j.total)+' von '+j.total);let k;try{k=await get(o)}catch(e){break}if(!k.ok)break;all=all.concat(k.items||[]);o+=PAGE;n++}
   j.items=all.filter(x=>lenMatch(resLen,x));j.noPager=true}
  if(j.ok&&j.total)lstPut(key,j);
  if(no!==lstNo||!chanCtx||chanCtx.id!==id||chanTab!==tab&&(chanTab==='v'||chanTab==='p'))return;
  if(old&&(!j.ok||lstSame(old.j,j)))return;
  /*Nur Artikel im Kanal: gleich die zeigen*/
  if(!same&&tab==='v'&&j.ok&&!j.total){const c=await chTypes(id).then(()=>CHT[id]);if(chanCtx&&chanCtx.id===id&&chanTab==='v'&&c&&c.doc){chanTab='p';return loadChannel(id,0,name)}}
  show(j)}catch(e){if(!old&&no===lstNo&&chanCtx&&chanCtx.id===id)showClaims({ok:false,error:'nicht erreichbar'})}
}
let lastQ='',lastMode='stream';
async function claimGo(path,v){
 try{document.querySelector('section[data-tab=suchen]').classList.remove('inch')}catch(e){}
 v=(v||lastQ||'').trim();if(!v){claimMsg('Bitte etwas eingeben');return}
 lastQ=v;chanCtx=null;const no=++lstNo,key=path+v,old=lstGet(key);
 if(old){showClaims(old.j);if(Date.now()-old.t<60000)return}else{claimMsg('frage Server …');$('cres-list').textContent='';skel($('cres-list'))}
 try{const j=await (await fetch(path+encodeURIComponent(v))).json();if(j.ok&&j.items.length)lstPut(key,j);if(no!==lstNo||old&&(!j.ok||lstSame(old.j,j)))return;showClaims(j)}catch(e){if(!old&&no===lstNo)claimMsg('nicht erreichbar')}}
function qKind(v){v=v.trim();return /^(lbry:\/\/|@|https?:\/\/(www\.)?odysee\.com\/[^$])/.test(v)?'resolve':'stream'}
function doSearch(v,mode){v=(v||'').trim();if(!v)return;mode=mode||qKind(v);lastQ=v;lastMode=mode;
 showTab('suchen');window.scrollTo(0,0);$('chead').textContent='Ergebnisse für „'+v+'“';$('rq').value=v;cmodePaint();
 const o=$('csort').value;
 claimGo(mode==='resolve'?'/api/resolve?u=':'/api/search?type='+mode+'&order='+o+'&q=',v)}
function cmodePaint(){document.querySelectorAll('#cmode .fc').forEach(b=>b.classList.toggle('on',b.dataset.m===lastMode))}
document.querySelectorAll('#cmode .fc').forEach(b=>b.onclick=()=>doSearch(lastQ,b.dataset.m));
$('csort').addEventListener('change',()=>{if(lastQ)doSearch(lastQ,lastMode)});
$('cback').onclick=()=>{chanCtx=null;showTab('abos')};
$('thumbtog').checked=thumbs;$('thumbtog').onchange=e=>{thumbs=e.target.checked;try{localStorage.setItem('thumbs2',thumbs?'1':'0')}catch(x){}};

function subRow(id,name){
 const r=el('div','stream');
 const l1=el('label','sm');const c1=el('input');c1.type='checkbox';c1.checked=lsGet('subauto','1')!=='0';l1.appendChild(c1);l1.appendChild(document.createTextNode(' neue Videos automatisch laden '));
 const l2=el('label','sm');const c2=el('input');c2.type='checkbox';c2.checked=lsGet('subann','1')!=='0';l2.appendChild(c2);l2.appendChild(document.createTextNode(' im Netz anbieten '));
 const l3=el('label','sm');const n=el('input');n.type='number';n.min=0;n.max=12;n.value=0;n.style.width='52px';l3.appendChild(document.createTextNode(' die neuesten '));l3.appendChild(n);l3.appendChild(document.createTextNode(' jetzt laden '));
 const b=el('button','','Kanal abonnieren');b.onclick=()=>subAdd(id,name,c1.checked,c2.checked,parseInt(n.value)||0,b);
 const a=el('div','acts');a.appendChild(l1);a.appendChild(l2);a.appendChild(l3);a.appendChild(b);r.appendChild(a);return r;
}
async function subAdd(id,name,auto,ann,back,btn){
 btn.disabled=true;
 try{const j=await (await fetch('/api/subs/add?id='+encodeURIComponent(id)+'&name='+encodeURIComponent(name)+'&auto='+(auto?1:0)+'&announce='+(ann?1:0)+'&backfill='+back,{method:'POST'})).json();
  if(!j.ok){claimMsg(j.error||'Fehler');btn.disabled=false;return}
  btn.textContent='abonniert';showSubs(j)}catch(e){claimMsg('nicht erreichbar');btn.disabled=false}
}
/*Noch nicht bekannt: undefined. Erst wenn alles feststeht, erscheinen die ersten Schritte, sonst blitzten sie bei jedem Öffnen auf*/
const wiz={};let wizSig='',chipSig='',subBoxSig='';
function renderWiz(){
 const box=$('wiz');let hide=false;try{hide=localStorage.getItem('wizHide')==='1'}catch(e){}
 const all=wiz.w&&wiz.c&&wiz.p&&wiz.s;if(hide||all||['w','c','p','s'].some(k=>wiz[k]===undefined)){box.style.display='none';wizSig='';return}
 const wsg=[wiz.w,wiz.c,wiz.p,wiz.s,document.documentElement.lang].join();if(wsg===wizSig&&box.style.display===''&&$('wizsteps').childElementCount)return;wizSig=wsg;
 box.style.display='';const L=$('wizsteps');L.textContent='';
 [[wiz.w,'Wallet anlegen','12 Wörter und Passwort, damit du senden und veröffentlichen kannst','wallet'],
  [wiz.c,'Kanal anlegen','Dein Name im Netz, unter dem alles erscheint','kanal'],
  [wiz.p,'Erstes Video veröffentlichen','Datei hochladen, vorbereiten, veröffentlichen','upload'],
  [wiz.s,'Einen Kanal abonnieren',(DROID?'Neue Videos automatisch laden':'Videos von anderen automatisch laden und weitergeben'),'abos']].forEach((st,i)=>{
  const d=el('div','step'+(st[0]?' done':''));d.appendChild(el('div','n',st[0]?'✓':String(i+1)));
  const x=el('div','x');x.appendChild(el('b',null,st[1]));x.appendChild(el('span',null,st[2]));d.appendChild(x);
  if(!st[0]){const b=el('button','alt','Los');b.style.padding='6px 12px';b.onclick=()=>{showTab(st[3]);window.scrollTo(0,0)};d.appendChild(b)}
  L.appendChild(d)})}
$('wizx').onclick=()=>{try{localStorage.setItem('wizHide','1')}catch(e){}renderWiz()};
let subIds=new Set(),subList=[],subsKnown=false,feedAt=0,feedBusy=false,feedItems=[],tabNow='abos';
function renderChips(){
 for(const cid of ['chips','chips2']){const c=$(cid);if(!c)continue;c.textContent='';
  subList.forEach(x=>{const d=el('div','chip');d.dataset.cid=x.id;d.appendChild(avatar(x.name||x.id,'av',x.id));d.appendChild(el('span',null,cleanName(x.name)||x.id.slice(0,6)));
   d.onclick=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(x.id,0,x.name||x.id.slice(0,8))};c.appendChild(d)})}
 try{if(window.chipBadges)chipBadges()}catch(e){}
 const fo=$('fol');if(fo)fo.hidden=!subList.length}
/* Zwischenspeicher: letzte Liste sofort zeigen, im Hintergrund neu laden. Nur klein halten (localStorage). */
function snapGet(k){try{const j=JSON.parse(localStorage.getItem('snap:'+k)||'null');if(j&&Array.isArray(j.items)&&Date.now()-(j.t||0)<7*86400000)return j.items}catch(e){}return null}
function snapPut(k,items){try{if(!items||!items.length)return;const slim=items.slice(0,30).map(x=>{const o={};for(const f in x){if(f==='description'||f==='_prep')continue;o[f]=x[f]}return o});const t=JSON.stringify({t:Date.now(),items:slim});if(t.length<400000)localStorage.setItem('snap:'+k,t)}catch(e){}}
function discSnapKey(){return 'disc:'+[disc.order,disc.days,disc.lang?1:0,disc.lp,disc.len||'',disc.tags||'',GUEST?1:0].join('|')}
function renderFeed(){
 const box=$('feed');
 const seen=new Set();const items=feedItems.filter(x=>{if(!x.claim_id||seen.has(x.claim_id))return false;seen.add(x.claim_id);return true})
  .sort((a,b)=>(b.release_time||0)-(a.release_time||0)).slice(0,36);
 if(items.length||!feedBusy)vCards(box,items);else{box.textContent='';skel(box,3)}}
async function loadFeed(force){
 if(feedBusy)return;
 if(!subsKnown){await loadSubs();if(!subsKnown||feedBusy||feedItems.length)return}
 const msg=$('feedmsg'),box=$('feed');
 if(!subList.length){box.textContent='';msg.textContent='Noch keine Abos. Suche einen Kanal und tippe auf „Abonnieren“.';return}
 if(!force&&feedItems.length&&Date.now()-feedAt<600000){renderFeed();return}
 feedBusy=true;const snap=snapGet('feed'),fresh=[];let shown=false;
 if(snap&&snap.length&&!feedItems.length){feedItems=snap;shown=true;renderFeed();msg.textContent='aktualisiere …'}else{feedItems=[];box.textContent='';skel(box,3);msg.textContent='lade neueste Videos …'}
 const q=subList.slice(0,10);let done=0;
 const worker=async()=>{while(q.length){const sb=q.shift();
  try{const j=await (await fetch('/api/channel?id='+encodeURIComponent(sb.id)+'&offset=0&order=release_time')).json();
   if(j.ok)j.items.forEach(x=>{if(x.kind!=='channel'){x._chan=sb.name||'';x._chanId=sb.id;fresh.push(x);if(!shown)feedItems.push(x)}})}catch(e){}
  done++;msg.textContent='lade … '+done+' von '+Math.min(10,subList.length);if(!shown)renderFeed()}};
 await Promise.all([worker(),worker()]);
 if(shown&&fresh.length)feedItems=fresh;if(fresh.length)snapPut('feed',fresh.slice().sort((a,b)=>(b.release_time||0)-(a.release_time||0)));
 feedAt=Date.now();feedBusy=false;msg.textContent=feedItems.length?'':'Keine Videos gefunden.';renderFeed()}
$('feedreload').onclick=()=>loadFeed(true);
