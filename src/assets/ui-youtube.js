/*YOUTUBE-V1: eigene Videos aus dem Google-Export übernehmen. Die ZIP-Datei wird hier auf dem Gerät gelesen, übertragen werden nur die ausgewählten Videos.*/
(function(){
const box=document.getElementById('yt_body');if(!box||GUEST)return;
const T=x=>window.tr?window.tr(x):x,N=n=>(typeof nf==='function'?nf(n):String(n));
const mk=(t,c,x,st)=>{const e=document.createElement(t);if(c)e.className=c;if(x!==undefined)e.textContent=T(x);if(st)e.style.cssText=st;return e};
const raw=(x,css)=>window.rawEl(x,css||'');
const post=async(u,o)=>{const j=await (await fetch(u,{method:'POST',headers:{'Content-Type':'application/json'},body:o===undefined?'':JSON.stringify(o)})).json();if(!j.ok)throw new Error(j.error||T('Fehler'));return j};
const dec=(v,d)=>v.toFixed(d).replace('.',DEC);
const size=b=>b>=1e9?dec(b/1e9,1)+' GB':Math.max(1,Math.round(b/1e6))+' MB';
const VID=/\.(mp4|m4v|mov|webm|mkv|avi|mpe?g|3gp|wmv|flv)$/i;

/* ---------- ZIP vom Gerät lesen. zipList (Inhaltsverzeichnis) steht in 24p ---------- */
const view=async(f,a,b)=>new DataView(await f.slice(a,b).arrayBuffer());
/*Rohdaten eines Eintrags; gespeicherte Einträge lassen sich ab jeder Stelle lesen, gepackte nur von vorn*/
async function body(r){if(r.plain)return r.f;const h=await view(r.f,r.lo,r.lo+30);if(h.getUint32(0,true)!==0x04034b50||r.enc)throw new Error(T('Die ZIP-Datei ist beschädigt'));
 const s=r.lo+30+h.getUint16(26,true)+h.getUint16(28,true);return r.f.slice(s,s+r.cs)}
async function text(r){const b=await body(r);return r.m===8?await new Response(b.stream().pipeThrough(new DecompressionStream('deflate-raw'))).text():await b.text()}

/* ---------- Tabellen des Exports: Spalten am Namen (deutsch, englisch) oder am Inhalt erkennen ---------- */
function csv(t){const rows=[];let r=[],c='',q=false;t=t.replace(/^\ufeff/,'');
 for(let i=0;i<t.length;i++){const x=t[i];if(q){if(x==='"'){if(t[i+1]==='"'){c+='"';i++}else q=false}else c+=x}
  else if(x==='"')q=true;else if(x===','){r.push(c);c=''}else if(x==='\n'){r.push(c.replace(/\r$/,''));rows.push(r);r=[];c=''}else c+=x}
 if(c||r.length){r.push(c);rows.push(r)}return rows}
function meta(t){const R=csv(t);if(R.length<2)return [];const H=R[0].map(h=>h.trim().toLowerCase()),D=R.slice(1).filter(r=>r.length>1);
 const col=(re,no)=>H.findIndex(h=>re.test(h)&&!(no&&no.test(h)));
 const most=re=>H.findIndex((_,i)=>D.filter(r=>re.test((r[i]||'').trim())).length>=Math.max(1,D.length*.8));
 const lang=/sprache|language|segment/;
 let id=col(/^video[- ]?id$/);if(id<0)id=most(/^[\w-]{11}$/);
 const ti=col(/titel|title/,lang),de=col(/beschreibung|description/,lang),pr=col(/datenschutz|privacy|sichtbarkeit/),la=col(/(titel|title).*(sprache|language)|(sprache|language).*(titel|title)/);
 let da=col(/(veröffentlich|publish).*(zeit|time)|publish/);if(da<0||!D.some(r=>r[da]))da=col(/(erstell|creat).*(zeit|time)/);if(da<0)da=most(/^\d{4}-\d\d-\d\dT/);
 const tg=H.map((h,i)=>/(^|\W)(tag|schlagwort|keyword)/.test(h)?i:-1).filter(i=>i>=0);
 if(id<0||ti<0)return [];
 return D.map(r=>({id:(r[id]||'').trim(),title:(r[ti]||'').trim(),desc:de<0?'':(r[de]||'').trim(),priv:pr<0?'':(r[pr]||'').trim(),lang:la<0?'':(r[la]||'').slice(0,2).toLowerCase(),date:da<0?0:(Date.parse(r[da])||0),tags:tg.map(i=>(r[i]||'').trim()).filter(Boolean).slice(0,5).join(', ')})).filter(x=>/^[\w-]{11}$/.test(x.id)&&x.title)}
const norm=s=>s.normalize('NFKC').toLowerCase().replace(/[^\p{L}\p{N}]/gu,'');
let FEE=null,FERR='';
/*Gebühren vom Node rechnen lassen, sobald die Liste steht*/
async function fees(){FEE=null;FERR='';const l=L;
 try{let b={base:''};try{b=await pubBase()}catch(e){}
  const j=await post('/api/yt/cost',{base:b.base||'',items:l.filter(x=>!x.done).map(x=>({id:x.id,title:x.title,desc:x.desc.slice(0,1500),tags:x.tags,lang:x.lang,ext:x.ext,size:x.size}))});if(l===L)FEE=j}
 catch(e){if(l===L)FERR=e.message||T('Fehler')}
 if(l===L&&L.length&&paint.sum)paint.sum()}
const paint={sum:null};
const pub=p=>/^(public|öffentlich)$/i.test(p);
/*Dateien und Angaben zusammenführen. Google kürzt lange Dateinamen, deshalb zählt auch ein langer gemeinsamer Anfang.*/
function match(files,ms){const seen={},M=ms.filter(m=>seen[m.id]?false:(seen[m.id]=1)).map(m=>Object.assign({k:norm(m.title)},m)),used=new Set();
 return files.map(r=>{const base=r.name.split('/').pop(),stem=base.replace(/\.[^.]+$/,''),plain=stem.replace(/\s*\(\d+\)$/,''),k1=norm(stem),k2=norm(plain);
  let c=M.filter(m=>m.k===k1);if(!c.length)c=M.filter(m=>m.k===k2);if(!c.length&&k2.length>=20)c=M.filter(m=>m.k.startsWith(k2));
  const m=c.length===1&&!used.has(c[0].id)?c[0]:null;if(m)used.add(m.id);
  const x={r,ext:base.split('.').pop().toLowerCase(),size:r.size};
  if(m)return Object.assign(x,{id:m.id,title:m.title,desc:m.desc,tags:m.tags,lang:m.lang,date:m.date,open:pub(m.priv),note:pub(m.priv)?'':m.priv?'Auf YouTube nicht öffentlich':'Sichtbarkeit unbekannt'});
  let h=5381;for(const q of base+r.size)h=(h*33^q.codePointAt(0))>>>0;
  return Object.assign(x,{id:'datei-'+h.toString(36)+'-'+r.size.toString(36),title:plain,desc:'',tags:'',lang:'',date:0,open:false,note:c.length?'Mehrere Videos mit diesem Titel, ohne Beschreibung':'Ohne Angaben im Export'})})}

/* ---------- Ansicht ---------- */
let L=[],SEL={},J={items:[]},feeding=false,quit=false,cur='',err='',timer=0,mineT=null;
const head=mk('div'),run=mk('div'),pick=mk('div');box.append(head,run,pick);
const inp=document.createElement('input');inp.type='file';inp.multiple=true;inp.accept='.zip,.csv,video/*';inp.style.display='none';box.appendChild(inp);
inp.onchange=()=>{const f=[...inp.files];inp.value='';if(f.length)read(f)};window.ytRead=f=>read(f);
function paintHead(){head.textContent='';
 const b=mk('button',L.length?'alt':'','Export auswählen');b.type='button';b.id='yt_pick';b.disabled=feeding;b.onclick=()=>inp.click();
 if(!L.length){head.appendChild(mk('div','sm','Hol deine YouTube-Videos samt Titel und Beschreibung auf deinen Kanal.','margin:8px 0 12px'));
  const d=mk('details','sm'),s=mk('summary',null,'So bekommst du den Export');d.append(s);const o=mk('ol',null,undefined,'margin:8px 0 0;padding-left:20px;line-height:1.6');
  const l1=mk('li');const a=mk('a',null,'Google Takeout öffnen');a.href='https://takeout.google.com/';a.target='_blank';a.rel='noopener noreferrer';l1.appendChild(a);
  o.append(l1,mk('li',null,'Erst „Auswahl aufheben“, dann nur YouTube ankreuzen. Bei den YouTube-Daten nur „Videos“ angehakt lassen.'),mk('li',null,'Als Dateityp ZIP wählen und den Export erstellen'),mk('li',null,'Google schickt dir eine E-Mail. Lade alle ZIP-Dateien herunter und wähle sie hier aus.'));d.appendChild(o);head.appendChild(d);b.style.marginTop='14px'}
 head.appendChild(b);head.appendChild(mk('div','sm',undefined,'margin-top:8px')).id='yt_msg'}
const say=t=>{const m=document.getElementById('yt_msg');if(m)m.textContent=t?T(t):''};
async function read(files){pick.textContent='';say('lese den Export …');
 try{const all=[],ms=[];
  for(const f of files){if(/\.zip$/i.test(f.name)){for(const r of await zipList(f))all.push(r)}else if(/\.(tgz|gz|tar)$/i.test(f.name))throw new Error(T('Bitte den Export als ZIP erstellen, nicht als TGZ'));else all.push({f,plain:true,m:0,size:f.size,name:f.name})}
  for(const r of all)if(/\.csv$/i.test(r.name)&&r.size<5e7){try{ms.push(...meta(await text(r)))}catch(e){}}
  const vs=all.filter(r=>VID.test(r.name)&&r.size>0);
  if(!vs.length){L=[];paintHead();say('In dieser Auswahl sind keine Videos. Hast du alle ZIP-Dateien des Exports ausgewählt und „Videos“ angehakt?');return}
  L=match(vs,ms).sort((a,b)=>b.date-a.date);
  await status();
  /*schon veröffentlicht? Titel mit den eigenen Einträgen vergleichen*/
  let own=null;try{own=new Set((await window.myClaims()).map(c=>norm(c.title||'')))}catch(e){}
  const by={};J.items.forEach(i=>{by[i.id]=i});SEL={};
  L.forEach(x=>{const i=by[x.id];x.done=!!i&&i.state==='fertig';if(!x.done&&own&&own.has(norm(x.title)))x.note='Vermutlich schon auf deinem Kanal';else if(!x.done&&x.open)SEL[x.id]=1;if(i&&!x.done)SEL[x.id]=1});
  paintHead();if(!own)say('Dein Kanal ließ sich nicht abfragen. Achte selbst darauf, was schon veröffentlicht ist.');fees();paintPick()
 }catch(e){L=[];paintHead();say(e.message||T('Fehler'))}}
async function paintPick(){pick.textContent='';if(!L.length||feeding)return;
 const bar=mk('div','inl',undefined,'margin-top:14px;align-items:center;gap:8px'),cnt=mk('b',null,'','flex:1');cnt.id='yt_cnt';
 const al=mk('button','alt','Alle'),no=mk('button','alt','Keine');al.type=no.type='button';al.onclick=()=>{L.forEach(x=>{if(!x.done)SEL[x.id]=1});paintPick()};no.onclick=()=>{SEL={};paintPick()};bar.append(cnt,al,no);pick.appendChild(bar);
 const li=mk('div',null,undefined,'max-height:420px;overflow:auto;margin-top:8px');li.id='yt_list';
 L.forEach(x=>{const r=mk('label',null,undefined,'display:flex;gap:12px;align-items:center;padding:11px 2px;border-top:1px solid var(--bd)'+(x.done?';opacity:.55':''));
  const c=document.createElement('input');c.type='checkbox';c.checked=!!SEL[x.id]&&!x.done;c.disabled=x.done;c.onchange=()=>{if(c.checked)SEL[x.id]=1;else delete SEL[x.id];sum()};r.appendChild(c);
  const t=mk('div',null,undefined,'flex:1;min-width:0'),n=mk('div',null,undefined,'overflow:hidden;text-overflow:ellipsis;white-space:nowrap');n.appendChild(raw(x.title,'white-space:nowrap'));
  const s=mk('div','sm mut');s.textContent=[x.date?new Date(x.date).toLocaleDateString(LOC):'',size(x.size),x.done?T('übernommen'):x.note?T(x.note):''].filter(Boolean).join(' · ');t.append(n,s);r.appendChild(t);li.appendChild(r)});
 pick.appendChild(li);
 const kb=mk('div',null,undefined,'margin-top:16px;padding:14px 0;border-top:1px solid var(--bd);border-bottom:1px solid var(--bd);display:grid;gap:6px');kb.id='yt_cost';pick.appendChild(kb);
 const kr=(l,v,big,css)=>{const r=mk('div',null,undefined,'display:flex;justify-content:space-between;gap:12px;align-items:baseline'+(css?';'+css:''));r.append(mk('span',big?'':'sm mut',l),mk(big?'b':'span',big?'':'sm',v));kb.appendChild(r)};
 const lbc=n=>dec(n,4)+' LBC';
 const f=mk('div',null,undefined,'margin-top:16px;display:grid;gap:12px'),css='width:100%;padding:12px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);margin-top:4px';
 const row=(l,e)=>{const w=mk('label','sm',l);e.style.cssText=css;w.appendChild(e);f.appendChild(w);return e};
 const ch=row('Kanal',document.createElement('select'));ch.id='yt_ch';
 const lim=row('Höchstens ausgeben, mit Einsatz (LBC)',document.createElement('input'));lim.id='yt_lim';lim.inputMode='decimal';
 const pw=row('Wallet-Passwort',document.createElement('input'));pw.id='yt_pw';pw.type='password';pw.autocomplete='current-password';
 const info=mk('div','sm mut',undefined,'line-height:1.5');info.id='yt_info';f.appendChild(info);
 const more=mk('details','sm mut'),bd=document.createElement('input');bd.id='yt_bid';bd.value='0.001';bd.inputMode='decimal';bd.style.cssText=css;more.appendChild(mk('summary',null,'Einsatz je Video ändern'));more.appendChild(bd);f.appendChild(more);
 const dl=mk('label','sm',undefined,'display:flex;gap:10px;align-items:center'),dc=document.createElement('input');dc.type='checkbox';dc.id='yt_date';dc.checked=keep;dc.onchange=()=>{keep=dc.checked;try{localStorage.setItem('yt_date',keep?'1':'0')}catch(e){}};dl.append(dc,mk('span',null,'Datum von YouTube behalten'));if(L.some(x=>x.date))f.appendChild(dl);
 const go=mk('button',null,'Videos übernehmen');go.type='button';go.id='yt_go';const ms=mk('div','sm');ms.id='yt_err';f.append(go,ms);pick.appendChild(f);
 let touched=false;lim.oninput=()=>{touched=true};bd.oninput=()=>sum();
 function sum(){const v=L.filter(x=>SEL[x.id]&&!x.done),n=v.length,b=v.reduce((a,x)=>a+x.size,0),bid=parseFloat(bd.value.replace(',','.'))||0;
  cnt.textContent=N(n)+' '+T('von')+' '+N(L.length)+' '+T('ausgewählt')+(n?' · '+size(b):'');go.disabled=!n;
  const fee=FEE?v.reduce((a,x)=>a+(FEE.fees[x.id]||0),0)/1e8:0;kb.textContent='';kb.style.display=n?'grid':'none';
  if(FEE){kr('Kosten','≈ '+lbc(fee),1);kr('Einsatz, bleibt dein Geld',lbc(n*bid));kr('Dein Guthaben',lbc(FEE.balance/1e8));
   if(n&&FEE.balance/1e8<fee+n*bid)kb.appendChild(mk('div','sm','Das Guthaben reicht nicht für alle ausgewählten Videos.','color:var(--bad)'))}
  else kb.appendChild(mk('div','sm mut',FERR?T('Kosten gerade nicht berechenbar')+': '+T(FERR):'Kosten werden berechnet …'));
  /*Vorschlag: berechnete Kosten plus etwas Luft, falls die Gebühr zwischendurch steigt*/
  if(!touched)lim.value=!n?'':String(FEE?Math.ceil((fee*1.25+n*bid)*1000)/1000:+(n*(bid+.02)).toFixed(3));
  info.textContent=n?T('Den Einsatz bekommst du zurück, wenn du ein Video wieder löschst. Mehr als der Höchstbetrag wird nie ausgegeben.')+' '+T('Dauer mindestens')+' '+(n*3<90?n*3+' '+T('Minuten'):Math.round(n/20)+' '+T('Stunden'))+'.':''}
 paint.sum=sum;sum();
 try{const j=await (await fetch('/api/channel/list')).json();(j.channels||[]).forEach(c=>{const o=mk('option');o.label=o.textContent=c.name;o.value=c.name;ch.appendChild(o)});chDefault(ch)}catch(e){}
 if(!ch.options.length){go.disabled=true;ms.textContent=T('Du brauchst zuerst einen Kanal und ein Wallet.')}
 if(J.on)[ch,lim,pw].forEach(e=>{e.parentNode.style.display='none'}),more.style.display='none';
 go.onclick=async()=>{const todo=()=>L.filter(x=>SEL[x.id]&&!x.done).sort((a,b)=>a.date-b.date);await status();if(J.on){feed(todo());return}
  if(ch.parentNode.style.display==='none'){paintPick();return}
  if(!pw.value){ms.textContent=T('Bitte das Wallet-Passwort eingeben');pw.focus();return}
  go.disabled=true;ms.textContent=T('prüfe …');
  try{await begin({pw:pw.value,channel:ch.value,bid:bd.value.trim().replace(',','.'),limit:lim.value.trim().replace(',','.')});pw.value='';
   feed(todo())}
  catch(e){ms.textContent=T(e.message||'Fehler');go.disabled=false}}}
async function begin(o){if(J.other)throw new Error('Gerade läuft eine andere Veröffentlichung. Warte, bis sie fertig ist.');let b={base:''};try{b=await pubBase()}catch(e){}o.base=b.base||'';J=await post('/api/yt/start',o);paintRun();poll()}

/* ---------- Übertragen: ein Video nach dem anderen, bei Abbruch geht es an derselben Stelle weiter ---------- */
const CH=4*1024*1024;let keep=false;try{keep=localStorage.getItem('yt_date')==='1'}catch(e){}
const info=x=>({id:x.id,title:x.title,desc:x.desc,tags:x.tags,lang:x.lang,ext:x.ext,size:x.size,date:keep&&x.date?Math.floor(x.date/1000):0});
async function push(x){
 const a=await post('/api/yt/add',info(x));if(a.state==='fehler'){await post('/api/yt/retry?id='+x.id);const i=(await (await fetch('/api/yt')).json()).items.find(i=>i.id===x.id);if(!i||i.state!=='neu')return;a.have=i.have}else if(a.state!=='neu')return;
 let off=a.have;const b=await body(x.r);
 const put=async d=>{for(let t=0;;t++){if(quit)throw new Error('stop');
   try{const j=await (await fetch('/api/yt/chunk?id='+x.id+'&off='+off,{method:'POST',body:d})).json();if(!j.ok)throw Object.assign(new Error(j.error),{hard:1});
    if(j.have!==off+d.size&&j.have!==off)throw Object.assign(new Error(T('Übertragung passt nicht zusammen, bitte noch einmal starten')),{hard:1});
    if(j.have===off)throw new Error('');off=j.have;x.up=off/x.size;paintFeed();return}
   catch(e){if(e.hard||t>=8)throw new Error(e.message||T('Der Node ist nicht erreichbar'));await new Promise(r=>setTimeout(r,Math.min(15000,1000*2**t)));
    /*kam das Stück doch an? Dann nicht noch einmal senden*/
    try{const i=(await (await fetch('/api/yt')).json()).items.find(i=>i.id===x.id);if(i&&i.have===off+d.size){off=i.have;return}}catch(_){}}}};
 if(x.r.m!==8){while(off<x.size)await put(b.slice(off,Math.min(x.size,off+CH)));return}
 const rd=b.stream().pipeThrough(new DecompressionStream('deflate-raw')).getReader();let skip=off,q=[],n=0;
 for(;;){const {done,value}=await rd.read();if(value){let v=value;if(skip){const k=Math.min(skip,v.length);skip-=k;v=v.subarray(k)}if(v.length){q.push(v);n+=v.length}}
  if(n>=CH||(done&&n)){const d=new Blob(q);q=[];n=0;await put(d)}
  if(done)break}
 if(off!==x.size)throw new Error(T('Die ZIP-Datei ist beschädigt'))}
async function feed(l){feeding=true;quit=false;err='';paintHead();pick.textContent='';let lock=null;try{lock=await navigator.wakeLock.request('screen')}catch(e){}
 const warn=e=>{e.preventDefault();e.returnValue=''};addEventListener('beforeunload',warn);
 const reg=x=>post('/api/yt/add',info(x));
 try{const ok=[];for(const x of l){if(quit)break;try{await reg(x);ok.push(x)}catch(e){err=x.title+': '+T(e.message)}}
  l=ok;await status();paintRun();let k=0;for(const x of l){k++;cur=k+' '+T('von')+' '+l.length;x.up=0;feed.x=x;paintFeed();if(quit||!J.on){quit=true;break}
   try{await push(x)}catch(e){if(quit)break;err=x.title+': '+T(e.message)}}}
 finally{feeding=false;feed.x=null;removeEventListener('beforeunload',warn);try{if(lock)lock.release()}catch(e){}L=[];paintHead();await status();paintRun()}}

/* ---------- Stand ---------- */
const ST={neu:'wird übertragen',da:'wird vorbereitet',bereit:'wartet auf Veröffentlichung',fertig:'veröffentlicht',fehler:'Fehler'};
function paintFeed(){const e=document.getElementById('yt_feed');if(!e)return;const x=feed.x;e.textContent=x?T('Überträgt')+' '+cur+' · '+Math.round((x.up||0)*100)+' % · '+T('Seite offen lassen'):!J.on||feeding?'':J.items.some(i=>i.state==='neu')?T('Es fehlen noch Videos. Wähle oben denselben Export noch einmal aus, dann geht es weiter.'):J.items.some(i=>i.state==='da'||i.state==='bereit')?T('Alles übertragen. Du kannst die Seite schließen, der Node macht allein weiter.'):''}
function paintRun(){run.textContent='';const it=J.items;if(!it.length&&!J.on)return;
 const n=it.filter(i=>i.state==='fertig').length,open=it.filter(i=>i.state!=='fertig'&&i.state!=='fehler').length;
 const h=mk('div',null,undefined,'margin-top:16px;padding-top:14px;border-top:1px solid var(--bd)'),t=mk('div',null,undefined,'display:flex;justify-content:space-between;align-items:baseline;gap:12px');
 t.append(mk('b',null,N(n)+' '+T('von')+' '+N(it.length)+' '+T('übernommen')),mk('span','sm mut',J.on?dec(J.spent/1e8,3)+' / '+dec(J.limit/1e8,3)+' LBC':''));h.appendChild(t);
 const pb=mk('div',null,undefined,'height:4px;border-radius:2px;background:var(--bd);margin:10px 0;overflow:hidden'),pi=mk('i',null,undefined,'display:block;height:100%;background:#2e9e5b;width:'+(it.length?n/it.length*100:0)+'%');pb.appendChild(pi);h.appendChild(pb);
 const fe=mk('div','sm');fe.id='yt_feed';h.appendChild(fe);if(J.msg)h.appendChild(mk('div','sm mut',J.msg,'margin-top:4px'));if(err){const er=mk('div','sm',undefined,'margin-top:4px;color:var(--bad)');er.appendChild(raw(err));h.appendChild(er)}
 if(J.on){const b=mk('button','alt',J.stopping?'hält an …':'Anhalten',undefined);b.type='button';b.id='yt_stop';b.disabled=J.stopping;b.style.marginTop='10px';b.onclick=async()=>{quit=true;try{J=await post('/api/yt/stop')}catch(e){}paintRun()};h.appendChild(b)}
 else if(open&&!feeding){const nf0=it.some(i=>i.state==='neu');h.appendChild(mk('div','sm',nf0?'Zum Fortsetzen wähle oben denselben Export noch einmal aus. Schon Übertragenes bleibt erhalten.':'Alles ist übertragen. Gib dein Passwort ein, dann macht der Node weiter.','margin-top:8px'));
  if(it.some(i=>i.state==='da'||i.state==='bereit'))h.appendChild(resume(open))}
 const vis=it.filter(i=>i.state!=='fertig'),d=mk('details','sm');if(vis.length){d.open=paintRun.o===undefined?vis.some(i=>i.state==='fehler'):paintRun.o;d.ontoggle=()=>{paintRun.o=d.open};d.style.marginTop='12px';d.appendChild(mk('summary',null,T('Noch offen')+': '+N(vis.length)));
  vis.slice(0,60).forEach(i=>{const r=mk('div',null,undefined,'padding:9px 0;border-top:1px solid var(--bd)'),a=mk('div',null,undefined,'overflow:hidden;text-overflow:ellipsis;white-space:nowrap');a.appendChild(raw(i.title,'white-space:nowrap'));r.append(a,mk('div','mut',i.err||ST[i.state]));
   if(!J.on||i.state==='fehler'){const z=mk('div','inl',undefined,'gap:8px;margin-top:4px');if(i.state==='fehler'){const b=mk('button','alt','Nochmal');b.type='button';b.onclick=()=>act('retry',i.id);z.appendChild(b)}if(!J.on){const b=mk('button','alt','Entfernen');b.type='button';b.onclick=()=>act('drop',i.id);z.appendChild(b)}if(z.children.length)r.appendChild(z)}
   d.appendChild(r)});h.appendChild(d)}
 run.appendChild(h);paintFeed()}
const act=async(a,id)=>{try{J=await post('/api/yt/'+a+'?id='+id);err=''}catch(e){err=T(e.message)}paintRun()};
function resume(n){const w=mk('div','inl',undefined,'margin-top:8px;gap:8px;flex-wrap:wrap'),p=document.createElement('input');p.type='password';p.placeholder=T('Wallet-Passwort');p.autocomplete='current-password';p.id='yt_rpw';p.style.cssText='flex:1;min-width:150px;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';
 const s=document.createElement('select');s.style.cssText=p.style.cssText;const l=document.createElement('input');l.inputMode='decimal';l.value=String(+(n*.021).toFixed(3));l.style.cssText=p.style.cssText;l.setAttribute('aria-label',T('Höchstens ausgeben, mit Einsatz (LBC)'));l.title=T('Höchstens ausgeben, mit Einsatz (LBC)');
 fetch('/api/channel/list').then(r=>r.json()).then(j=>{(j.channels||[]).forEach(c=>{const o=mk('option');o.label=o.textContent=c.name;o.value=c.name;s.appendChild(o)});chDefault(s)}).catch(()=>{});
 const b=mk('button',null,'Fortsetzen'),m=mk('div','sm',undefined,'width:100%');b.type='button';b.id='yt_res';b.onclick=async()=>{b.disabled=true;try{await begin({pw:p.value,channel:s.value,bid:'0.001',limit:l.value.trim().replace(',','.')})}catch(e){m.textContent=T(e.message);b.disabled=false}};
 w.append(s,mk('label','sm mut','Höchstens ausgeben, mit Einsatz (LBC)','width:100%'),l,p,b,m);return w}
let sig='';
async function status(){try{const j=await (await fetch('/api/yt')).json();if(j.ok)J=j}catch(e){}}
/*nur neu zeichnen, wenn sich etwas geändert hat und niemand gerade tippt*/
async function poll(){clearTimeout(timer);const sec=document.querySelector('section[data-tab=upload]');
 if(!document.hidden&&!sec.hidden&&sec.dataset.cp==='yt'){await status();const s=JSON.stringify([J.on,J.stopping,J.msg,J.spent,err,J.items.map(i=>i.state+i.err)]);if(s!==sig&&!(run.contains(document.activeElement)&&document.activeElement.tagName==='INPUT')){sig=s;paintRun()}}
 timer=setTimeout(poll,J.on||feeding?4000:15000)}
window.ytShow=()=>{sig='';poll()};
paintHead();poll();
})();
