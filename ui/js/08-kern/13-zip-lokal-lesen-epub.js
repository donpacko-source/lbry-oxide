/* ---- ZIP lokal lesen (EPUB, CBZ) ---- */
function zipIndex(buf){const dv=new DataView(buf);let eo=-1;for(let i=buf.byteLength-22;i>=Math.max(0,buf.byteLength-65557);i--){if(dv.getUint32(i,true)===0x06054b50){eo=i;break}}if(eo<0)throw new Error('zip');
 const cnt=dv.getUint16(eo+10,true);let o=dv.getUint32(eo+16,true);const out=new Map(),dec=new TextDecoder();
 for(let k=0;k<cnt&&o+46<=buf.byteLength&&dv.getUint32(o,true)===0x02014b50;k++){const nl=dv.getUint16(o+28,true),xl=dv.getUint16(o+30,true),cl=dv.getUint16(o+32,true);
  const nm=dec.decode(new Uint8Array(buf,o+46,nl));out.set(nm,{name:nm,m:dv.getUint16(o+10,true),cs:dv.getUint32(o+20,true),us:dv.getUint32(o+24,true),lo:dv.getUint32(o+42,true)});o+=46+nl+xl+cl}
 return out}
async function zipGet(buf,e){const dv=new DataView(buf);const st=e.lo+30+dv.getUint16(e.lo+26,true)+dv.getUint16(e.lo+28,true);const raw=new Uint8Array(buf,st,e.cs);
 if(e.m===0)return raw;if(e.m!==8)throw new Error('method');
 const ds=new DecompressionStream('deflate-raw'),w=ds.writable.getWriter();w.write(raw).catch(()=>{});w.close().catch(()=>{});return new Uint8Array(await new Response(ds.readable).arrayBuffer())}
const MIMEX={png:'image/png',jpg:'image/jpeg',jpeg:'image/jpeg',gif:'image/gif',webp:'image/webp',avif:'image/avif',svg:'image/svg+xml'};
let BK={urls:[],cleanup:null};
function bkClose(){$('bkdlg').hidden=true;$('bkbody').textContent='';$('bktool').textContent='';BK.urls.forEach(u=>URL.revokeObjectURL(u));BK.urls=[];if(BK.cleanup){BK.cleanup();BK.cleanup=null}}
$('bkclose').onclick=bkClose;$('bkdlg').onclick=e=>{if(e.target===$('bkdlg'))bkClose()};
async function bkFetch(x,max){if(x.size>max)throw new Error('big');await pcPrep(x);const r=await fetch('/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):''));if(!r.ok)throw new Error('http');return await r.arrayBuffer()}
function bkOpen(x){$('bktitle').textContent=x.title||x.name||'';$('bkbody').textContent='';$('bktool').textContent='';$('bkdlg').hidden=false}
/* EPUB */
const EP_OK=new Set(['p','div','span','em','strong','i','b','u','ul','ol','li','blockquote','br','hr','pre','code','sup','sub','small','h1','h2','h3','h4','h5','h6','table','thead','tbody','tr','td','th','section','article','figure','figcaption','cite']);
function epPath(base,href){let p=decodeURIComponent(href.split('#')[0]);if(!p.startsWith('/'))p=base+p;const out=[];for(const q of p.split('/')){if(q==='..')out.pop();else if(q&&q!=='.')out.push(q)}return out.join('/')}
async function epubOpen(x){bkOpen(x);const body=$('bkbody'),tool=$('bktool');body.appendChild(el('div','sm mut','lädt Buch …'));
 let buf,idx;try{buf=await bkFetch(x,60*1048576);idx=zipIndex(buf)}catch(e){body.textContent=e.message==='big'?'Dieses Buch ist zu groß für den Leser. Lade es herunter.':'Das Buch konnte nicht geladen werden.';return}
 try{const txt=async n=>{const e=idx.get(n);if(!e)throw new Error('fehlt '+n);return new TextDecoder().decode(await zipGet(buf,e))};
  const px=new DOMParser();const cont=px.parseFromString(await txt('META-INF/container.xml'),'application/xml');const rf=cont.getElementsByTagName('rootfile')[0].getAttribute('full-path');
  const opf=px.parseFromString(await txt(rf),'application/xml'),base=rf.includes('/')?rf.slice(0,rf.lastIndexOf('/')+1):'';
  const man={};for(const it of opf.getElementsByTagName('item'))man[it.getAttribute('id')]=it.getAttribute('href');
  const sp=[...opf.getElementsByTagName('itemref')].map(r=>man[r.getAttribute('idref')]).filter(Boolean).filter(h=>/\.(x?html?|xml)$/i.test(h));
  if(!sp.length)throw new Error('leer');
  const tt=opf.getElementsByTagNameNS('*','title')[0];if(tt&&tt.textContent.trim())$('bktitle').textContent=tt.textContent.trim().slice(0,120);
  const key='ep:'+x.sd_hash;let ci=0;try{ci=Math.min(sp.length-1,Math.max(0,parseInt(localStorage.getItem(key)||'0')||0))}catch(e){}
  let fs=100;try{fs=Math.min(180,Math.max(80,parseInt(localStorage.getItem('bkfs')||'100')||100))}catch(e){}
  const info=el('span','sm','');const prev=el('button','alt','‹ Zurück'),next=el('button','alt','Weiter ›'),fm=el('button','alt','A−'),fp=el('button','alt','A+');
  tool.append(prev,info,next,fm,fp);
  const build=async(n,par,dir)=>{for(const c of [...n.childNodes]){
   if(c.nodeType===3){par.appendChild(document.createTextNode(c.nodeValue));continue}if(c.nodeType!==1)continue;const t=c.tagName.toLowerCase();
   if(t==='script'||t==='style'||t==='head'||t==='nav')continue;
   if(t==='img'||t==='image'){const src=c.getAttribute('src')||c.getAttribute('href')||c.getAttribute('xlink:href');if(src&&!/^(https?:|data:)/i.test(src)){const e=idx.get(epPath(dir,src));if(e&&e.us<4e6){try{const b=await zipGet(buf,e),u=URL.createObjectURL(new Blob([b],{type:MIMEX[(e.name.split('.').pop()||'').toLowerCase()]||'image/jpeg'}));BK.urls.push(u);const im=new Image();im.src=u;im.alt=c.getAttribute('alt')||'';par.appendChild(im)}catch(er){}}}continue}
   if(EP_OK.has(t)){const e2=document.createElement(t);await build(c,e2,dir);par.appendChild(e2)}else await build(c,par,dir)}};
  const show=async()=>{body.textContent='';BK.urls.forEach(u=>URL.revokeObjectURL(u));BK.urls=[];body.style.fontSize=fs+'%';
   try{const href=sp[ci],e=idx.get(epPath(base,href));if(!e)throw 0;const html=new TextDecoder().decode(await zipGet(buf,e));const doc=px.parseFromString(html,'text/html');const w=el('div');w.translate=false;body.appendChild(w);await build(doc.body,w,epPath(base,href).replace(/[^/]*$/,''))}catch(er){body.textContent='Dieses Kapitel konnte nicht gelesen werden.'}
   info.textContent='Kapitel '+(ci+1)+' von '+sp.length;prev.disabled=ci<=0;next.disabled=ci>=sp.length-1;try{localStorage.setItem(key,String(ci))}catch(e){}$('bkdlg').querySelector('.fbox').scrollTop=0};
  prev.onclick=()=>{if(ci>0){ci--;show()}};next.onclick=()=>{if(ci<sp.length-1){ci++;show()}};
  const fz=d=>{fs=Math.min(180,Math.max(80,fs+d));try{localStorage.setItem('bkfs',String(fs))}catch(e){}body.style.fontSize=fs+'%'};fm.onclick=()=>fz(-10);fp.onclick=()=>fz(10);
  await show()}
 catch(e){body.textContent='Dieses EPUB kann der Leser nicht öffnen (kopiergeschützt oder ungewöhnlich aufgebaut). Du kannst es herunterladen.'}}
/* Comics (CBZ) */
async function cbzOpen(x){bkOpen(x);const body=$('bkbody'),tool=$('bktool');body.appendChild(el('div','sm mut','lädt Comic …'));
 let buf,idx;try{buf=await bkFetch(x,120*1048576);idx=zipIndex(buf)}catch(e){body.textContent=e.message==='big'?'Dieser Comic ist zu groß für den Leser. Lade ihn herunter.':'Der Comic konnte nicht geladen werden.';return}
 const pages=[...idx.values()].filter(e=>/\.(jpe?g|png|webp|gif|avif)$/i.test(e.name)&&!/(^|\/)(__MACOSX|\.)/.test(e.name)).sort((a,b)=>a.name.localeCompare(b.name,undefined,{numeric:true}));
 if(!pages.length){body.textContent='Keine Seiten gefunden.';return}
 const key='cb:'+x.sd_hash;let pi=0;try{pi=Math.min(pages.length-1,Math.max(0,parseInt(localStorage.getItem(key)||'0')||0))}catch(e){}
 const info=el('span','sm',''),prev=el('button','alt','‹'),next=el('button','alt','›');tool.append(prev,info,next);
 let cur=null;const show=async()=>{body.textContent='';if(cur){URL.revokeObjectURL(cur);BK.urls=BK.urls.filter(u=>u!==cur);cur=null}
  const box=el('div','bkpg');body.appendChild(box);try{const e=pages[pi],b=await zipGet(buf,e);cur=URL.createObjectURL(new Blob([b],{type:MIMEX[(e.name.split('.').pop()||'').toLowerCase()]||'image/jpeg'}));BK.urls.push(cur);const im=new Image();im.src=cur;im.alt='Seite '+(pi+1);box.appendChild(im)}catch(er){box.textContent='Diese Seite konnte nicht gelesen werden.'}
  info.textContent='Seite '+(pi+1)+' von '+pages.length;prev.disabled=pi<=0;next.disabled=pi>=pages.length-1;try{localStorage.setItem(key,String(pi))}catch(e){}$('bkdlg').querySelector('.fbox').scrollTop=0};
 const go=d=>{const n=pi+d;if(n<0||n>=pages.length)return;pi=n;show()};prev.onclick=()=>go(-1);next.onclick=()=>go(1);
 let sx=0;body.ontouchstart=e=>{sx=e.touches[0].clientX};body.ontouchend=e=>{const dx=e.changedTouches[0].clientX-sx;if(Math.abs(dx)>60)go(dx<0?1:-1)};
 BK.cleanup=()=>{body.ontouchstart=body.ontouchend=null};
 await show()}
/* Datei komplett auf den Node laden (mit Fortschritt), damit der Browser sie sofort und vollständig bekommt */
async function pcFetchFull(x,st){await pcPrep(x);const j0=await (await fetch('/api/get/'+x.sd_hash+'?watch=1',{method:'POST'})).json();if(!j0.ok)throw new Error(j0.error||'start');
 const t0=Date.now();st.textContent='lädt auf deinen Node …';
 for(;;){if($('pcdlg').hidden)throw new Error('abbruch');if(Date.now()-t0>10*60*1000)throw new Error('timeout');
  await new Promise(r=>setTimeout(r,1500));
  let l=[];try{const j=await (await fetch('/api/streams')).json();if(Array.isArray(j))l=j}catch(e){}
  const m=l.find(z=>z.sd===x.sd_hash);if(m){if(m.complete)return;if(m.total)st.textContent='lädt … '+Math.round(100*m.have/m.total)+' % ('+fmt(m.size)+')'}}}
const noTr=e=>{e.translate=false;return e};
function pcKV(k,v){const r=el('div','kv');r.appendChild(el('span','',k));const b=el('b','');if(v instanceof Node)b.appendChild(v);else b.textContent=v;r.appendChild(b);return r}
function pcClose(){$('pcdlg').hidden=true;$('pcbody').textContent='';if(window._stl)window._stl.stop&&window._stl.stop();window._stl=null}
$('pcclose').onclick=pcClose;$('pcdlg').onclick=e=>{if(e.target===$('pcdlg'))pcClose()};
function pcWarn(x,exe){const e=pcExt(x);return el('div','warn'+(exe?' bad':''),exe?T0('Das ist eine Programmdatei')+' (.'+e+'). '+T0('Sie kann dein Gerät beschädigen. Dieser Node öffnet oder startet nie etwas selbst. Lade sie nur, wenn du dem Kanal vertraust, und prüfe sie vor dem Start mit einem Virenscanner.'):T0('Dateien aus dem Netz kommen von Fremden. Dieser Node öffnet oder startet nie etwas selbst. Prüfe vor dem Öffnen, ob du dem Kanal vertraust.'))}
function pcOpen(x){const b=$('pcbody');b.textContent='';$('pctitle').textContent=x.title||x.name;$('pcdlg').hidden=false;
 const e=pcExt(x),exe=(PC_EXE.has(e)&&!pcIsAi(x))||e==='llamafile',url='/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):'');
 {const ts=thumbSrc(x.thumbnail);if(ts){const im=new Image();im.alt='';im.src=ts;im.style.cssText='width:100%;max-height:200px;object-fit:contain;border-radius:12px;background:#07131b;margin-bottom:8px;display:block';b.appendChild(im)}}
 const rl=relOf(x),ds=rl?rl.text:x.description;
 if(ds){const d=el('div','sm');d.style.cssText='white-space:pre-wrap;max-height:120px;overflow:auto;margin-bottom:6px';d.translate=false;d.textContent=ds;b.appendChild(d)}
 if(rl)b.appendChild(relCard(x,rl));
if(!x._calm||exe)b.appendChild(noTr(pcWarn(x,exe)));
 b.appendChild(noTr(pcKV(T0('Datei'),x.file_name||x.name)));b.appendChild(pcKV('Größe',x.size?fmt(x.size):'unbekannt'));b.appendChild(pcKV('Typ',x.media_type||'?'));
 if(pcIsAi(x)){const ai=pcAiInfo(x);if(ai.pickle)b.appendChild(el('div','warn bad',T0('Dieses Format (.ckpt, .pt, .pkl …) basiert auf Python-Pickle. Beim Laden in manchen Programmen kann darin versteckter Code ausgeführt werden. Bevorzuge .safetensors oder .gguf, oder öffne die Datei nur in einer geschützten Umgebung.')));b.appendChild(pcAiBox(x))}
 if(x.release_time)b.appendChild(pcKV('Veröffentlicht',new Date(x.release_time*1000).toLocaleDateString()));
 {const at=amtText(x);if(at)b.appendChild(pcKV('LBC auf dem Beitrag',at))}
 const cn=chanOfUrl(x.url),cid=x.channel_id;
 if(cn){const v=cid?el('button','chip'):el('span','',cn);if(cid){v.type='button';v.textContent=cn+' ›';v.onclick=()=>pcGoChan(cid,cn)}b.appendChild(pcKV('Kanal',v));if(cid)chanInfo(cid,cn,c=>{const t=[];if(c.v)t.push(c.v+' Beiträge');const a=c.ea||c.am;if(a)t.push('mit '+lbcS(a)+' unterstützt');v.textContent=cn+(t.length?' · '+t.join(' · '):' · ohne Unterstützung')+' ›'})}
 {const r=pcKV('Prüfsumme (SD-Hash)','');const h=el('div','hash',x.sd_hash||'');r.querySelector('b').appendChild(h);b.appendChild(r);
  b.appendChild(el('div','sm mut','Jeder Teil der Datei wird beim Laden gegen diesen Hash geprüft. Veränderte Daten werden abgelehnt.'))}
 const sh=el('div','sm');sh.style.marginTop='6px';b.appendChild(sh);
 const acts=el('div','acts');
 const a=el('a','btn','Herunterladen');a.href=url;a.setAttribute('download',x.file_name||x.name);a.onclick=async e=>{if(x.local||x._prep)return;e.preventDefault();await pcPrep(x);a.click()};acts.appendChild(a);
 const cp=el('button','alt','Hash kopieren');cp.onclick=()=>{try{navigator.clipboard.writeText(x.sd_hash);cp.textContent='Kopiert ✓'}catch(er){}};acts.appendChild(cp);tipBtns(x,acts);
 if(x.claim_id){const cb=el('button','alt',T0('Zu Sammlung'));cb.type='button';cb.onclick=()=>{cb.disabled=true;pcColPicker(x,acts)};acts.appendChild(cb)}
 if(!GUEST&&x.sd_hash)relCheckRow(x,rl,b,sh);
 if(GUEST&&x.size&&x.size<=150*1048576){const hb=el('button','alt','SHA-256 berechnen');hb.onclick=async()=>{hb.disabled=true;sh.textContent='lade und berechne …';try{await pcPrep(x);const buf=await (await fetch(url)).arrayBuffer();const d=await crypto.subtle.digest('SHA-256',buf);sh.textContent='SHA-256: '+Array.from(new Uint8Array(d)).map(z=>z.toString(16).padStart(2,'0')).join('');sh.style.cssText='font:11px ui-monospace,monospace;word-break:break-all;margin-top:6px'}catch(er){sh.textContent='Berechnung nicht möglich';hb.disabled=false}};acts.appendChild(hb)}
 if((e==='stl'||e==='obj')&&x.size&&x.size<=80*1048576){const vb=el('button','alt','3D ansehen');vb.onclick=async()=>{vb.disabled=true;await pcPrep(x);stlView(url,b,sh,vb,e)};acts.appendChild(vb)}
 if(PC_ZIP.has(e)&&x.size>22){const zb=el('button','alt','Inhalt ansehen');zb.onclick=async()=>{zb.disabled=true;await pcPrep(x);zipView(url,x.size,sh,zb)};acts.appendChild(zb)}
 if(PC_IMG.has(e)&&x.size&&x.size<=25*1048576){const ib=el('button','alt','Bild ansehen');ib.onclick=async()=>{ib.disabled=true;await pcPrep(x);const im=new Image();im.alt='';im.style.cssText='width:100%;border-radius:12px;margin-top:8px;display:block';im.onerror=()=>{sh.textContent='Bild nicht lesbar'};im.src=url;b.insertBefore(im,sh)};acts.appendChild(ib)}
 if(PC_TXT.has(e)&&x.size&&x.size<=2*1048576){const tb=el('button','alt','Text ansehen');tb.onclick=async()=>{tb.disabled=true;sh.textContent='lade …';try{await pcPrep(x);const t=await (await fetch(url,{headers:{Range:'bytes=0-8191'}})).text();const pr=el('pre','');pr.style.cssText='max-height:240px;overflow:auto;font:12px ui-monospace,monospace;white-space:pre-wrap;word-break:break-word;background:#07131b;border-radius:12px;padding:10px;margin-top:8px';pr.textContent=t.slice(0,6000)+(t.length>=6000||x.size>8192?'\n…':'');b.insertBefore(pr,sh);sh.textContent=''}catch(er){sh.textContent='Text nicht lesbar';tb.disabled=false}};acts.appendChild(tb)}
 if(e==='epub'&&x.size&&x.size<=60*1048576){const rb=el('button','','Lesen');rb.onclick=()=>{pcClose();epubOpen(x)};acts.insertBefore(rb,acts.firstChild)}
 if(e==='cbz'&&x.size&&x.size<=120*1048576){const rb=el('button','','Lesen');rb.onclick=()=>{pcClose();cbzOpen(x)};acts.insertBefore(rb,acts.firstChild)}
 if(e==='pdf'){const pb=el('button','alt','PDF öffnen');let ready=false;const purl='/file/'+x.sd_hash;
  pb.onclick=async()=>{if(ready){window.open(purl,'_blank');return}pb.disabled=true;
   try{await pcFetchFull(x,sh);ready=true;pb.disabled=false;pb.textContent='Jetzt öffnen';sh.textContent='✓ Fertig geladen. Tippe auf „Jetzt öffnen“.'}catch(er){pb.disabled=false;sh.textContent=er&&er.message==='timeout'?'Das dauert zu lange. Es fehlen wohl Peers. Versuche es später noch einmal.':'Laden fehlgeschlagen.'}};acts.appendChild(pb)}
 if(!GUEST){const st=el('div','sm');st.style.marginTop='10px';const hb=el('button','alt','Für andere bereithalten');
  const done=()=>{st.textContent='✓ Liegt auf deinem Node und wird anderen angeboten'+(cur&&cur.visible===false?' (aber: Sichtbarkeit ist aus, siehe Einstellungen)':'');hb.disabled=true;hb.textContent='Wird angeboten ✓'};
  const poll=async()=>{if($('pcdlg').hidden)return;try{const j=await (await fetch('/api/streams')).json();const l=Array.isArray(j)?j:(j.streams||j.items||[]);const m=l.find(z=>(z.sd||z.sd_hash)===x.sd_hash);if(m&&m.complete){done();loadStreams&&loadStreams();return}if(m&&m.size)st.textContent='lädt auf deinen Node … '+(m.have!=null?fmt(m.have)+' von '+fmt(m.size):'')}catch(er){}setTimeout(poll,3000)};
  hb.onclick=async()=>{hb.disabled=true;st.textContent='startet …';try{metaPush([x.sd_hash]);await fetch('/api/offer?sd='+x.sd_hash+'&on=1',{method:'POST'});const j=await (await fetch('/api/get/'+x.sd_hash,{method:'POST'})).json();if(!j.ok){st.textContent=j.error||'Fehler';hb.disabled=false;return}st.textContent='lädt auf deinen Node'+(x.size?' ('+fmt(x.size)+')':'')+'. Danach bietet dein Node die Datei anderen an, solange du sichtbar bist.';poll()}catch(er){st.textContent='nicht erreichbar';hb.disabled=false}};
  if(x.local)done();acts.appendChild(hb);b.appendChild(acts);b.appendChild(st);return}
 b.appendChild(acts)}

async function zipView(url,size,msg,btn){msg.textContent='lese Inhaltsverzeichnis …';
 const rng=async(a,b)=>{const ac=new AbortController();const r=await fetch(url,{headers:{Range:'bytes='+a+'-'+b},signal:ac.signal});if(r.status!==206){ac.abort();throw new Error('range')}return new DataView(await r.arrayBuffer())};
 try{const t0=Math.max(0,size-65557);let dv=await rng(t0,size-1),eo=-1;for(let i=dv.byteLength-22;i>=0;i--){if(dv.getUint32(i,true)===0x06054b50){eo=i;break}}
  if(eo<0)throw new Error('eocd');const cnt=dv.getUint16(eo+10,true),cds=dv.getUint32(eo+12,true),cdo=dv.getUint32(eo+16,true);
  if(cds===0xffffffff||cdo===0xffffffff||cnt===0xffff)throw new Error('zip64');
  if(cds>8*1048576)throw new Error('big');
  let cd;if(cdo>=t0){cd=new DataView(dv.buffer,cdo-t0,cds)}else cd=await rng(cdo,cdo+cds-1);
  const rows=[];let o=0,tot=0;const dec=new TextDecoder();
  while(o+46<=cd.byteLength&&cd.getUint32(o,true)===0x02014b50&&rows.length<5000){const fl=cd.getUint16(o+8,true),us=cd.getUint32(o+24,true),nl=cd.getUint16(o+28,true),el2=cd.getUint16(o+30,true),cl=cd.getUint16(o+32,true);
   const nm=dec.decode(new Uint8Array(cd.buffer,cd.byteOffset+o+46,nl));rows.push([nm,us]);tot+=us;o+=46+nl+el2+cl}
  const box=document.createElement('div');box.style.cssText='max-height:260px;overflow:auto;margin-top:8px;border:1px solid var(--bd);border-radius:12px;padding:6px 10px;font-size:12px';
  rows.slice(0,400).forEach(r=>{const d=document.createElement('div');d.style.cssText='display:flex;justify-content:space-between;gap:10px;padding:2px 0';const a=document.createElement('span');a.style.cssText='word-break:break-all';a.textContent=r[0];const z=document.createElement('span');z.style.cssText='color:var(--mut);white-space:nowrap';z.textContent=r[0].endsWith('/')?'':fmt(r[1]);d.appendChild(a);d.appendChild(z);box.appendChild(d)});
  msg.parentNode.insertBefore(box,msg);msg.textContent=nf(rows.length)+' Einträge, entpackt '+fmt(tot)+(rows.length>400?' (die ersten 400 gezeigt)':'')
 }catch(er){msg.textContent=er.message==='zip64'||er.message==='big'?'Dieses Archiv ist zu groß, um den Inhalt hier zu zeigen.':'Der Inhalt konnte nicht gelesen werden (kein ZIP oder Datei noch nicht erreichbar).';btn.disabled=false}}
/* kleiner STL-Betrachter (Software-Rendering, keine Bibliothek) */
async function stlView(url,box,msg,btn,ext){msg.textContent='lade Modell …';
 let tri;try{const buf=await (await fetch(url)).arrayBuffer();tri=ext==='obj'?objParse(buf):stlParse(buf)}catch(er){msg.textContent='Das Modell konnte nicht gelesen werden.';btn.disabled=false;return}
 if(!tri||!tri.length){msg.textContent='Keine Dreiecke gefunden.';btn.disabled=false;return}
 const n=tri.length/9;msg.textContent=nf(n)+' Dreiecke. Ziehen zum Drehen, zwei Finger oder Mausrad zum Zoomen.';
 const cv=document.createElement('canvas');box.insertBefore(cv,msg);
 let mn=[1e30,1e30,1e30],mx=[-1e30,-1e30,-1e30];for(let i=0;i<tri.length;i+=3)for(let k=0;k<3;k++){mn[k]=Math.min(mn[k],tri[i+k]);mx[k]=Math.max(mx[k],tri[i+k])}
 const ct=[0,1,2].map(k=>(mn[k]+mx[k])/2),sz=Math.max(mx[0]-mn[0],mx[1]-mn[1],mx[2]-mn[2])||1;
 const V=new Float32Array(tri.length);for(let i=0;i<tri.length;i+=3)for(let k=0;k<3;k++)V[i+k]=(tri[i+k]-ct[k])/sz;
 let yaw=.6,pit=.5,zoom=1,dirty=true,moving=false,raf=0,dead=false;
 const stride=()=>{const cap=moving?9000:45000;return Math.max(1,Math.ceil(n/cap))};
 function draw(){raf=0;if(dead)return;const dpr=Math.min(2,devicePixelRatio||1),w=cv.clientWidth,h=cv.clientHeight;if(cv.width!==Math.round(w*dpr)){cv.width=Math.round(w*dpr);cv.height=Math.round(h*dpr)}
  const c=cv.getContext('2d');c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,w,h);
  const cy=Math.cos(yaw),sy=Math.sin(yaw),cp=Math.cos(pit),sp=Math.sin(pit),S=Math.min(w,h)*.8*zoom,st=stride(),list=[];
  for(let t=0;t<n;t+=st){const o=t*9,p=[];for(let k=0;k<3;k++){const x=V[o+k*3],y=V[o+k*3+1],z=V[o+k*3+2];const x1=x*cy+y*sy,y1=-x*sy+y*cy;const y2=y1*cp-z*sp,z2=y1*sp+z*cp;p.push(x1,y2,z2)}
   const ux=p[3]-p[0],uy=p[4]-p[1],uz=p[5]-p[2],vx=p[6]-p[0],vy=p[7]-p[1],vz=p[8]-p[2];let nx=uy*vz-uz*vy,ny=uz*vx-ux*vz,nz=ux*vy-uy*vx;const l=Math.hypot(nx,ny,nz)||1;
   const sh=Math.abs((nx*.3+ny*-.5+nz*.8)/l);list.push([(p[2]+p[5]+p[8])/3,p,.25+.75*sh])}
  list.sort((a,b)=>b[0]-a[0]);
  for(const q of list){const p=q[1],g=Math.round(70+170*q[2]);c.fillStyle='rgb('+Math.round(g*.55)+','+Math.round(g*.85)+','+g+')';c.beginPath();c.moveTo(w/2+p[0]*S,h/2-p[1]*S);c.lineTo(w/2+p[3]*S,h/2-p[4]*S);c.lineTo(w/2+p[6]*S,h/2-p[7]*S);c.closePath();c.fill()}
 }
 const kick=()=>{if(!raf&&!dead)raf=requestAnimationFrame(draw)};
 const ptr=new Map();let pd=0,fin=0;
 cv.addEventListener('pointerdown',e=>{cv.setPointerCapture(e.pointerId);ptr.set(e.pointerId,[e.clientX,e.clientY]);moving=true;if(ptr.size===2){const [a,b]=[...ptr.values()];pd=Math.hypot(a[0]-b[0],a[1]-b[1])}});
 cv.addEventListener('pointermove',e=>{const o=ptr.get(e.pointerId);if(!o)return;const nx=[e.clientX,e.clientY];
  if(ptr.size===2){ptr.set(e.pointerId,nx);const [a,b]=[...ptr.values()],d=Math.hypot(a[0]-b[0],a[1]-b[1]);if(pd)zoom=Math.max(.3,Math.min(8,zoom*d/pd));pd=d}
  else{yaw+= (nx[0]-o[0])*.01;pit=Math.max(-1.55,Math.min(1.55,pit+(nx[1]-o[1])*.01));ptr.set(e.pointerId,nx)}kick()});
 const up=e=>{ptr.delete(e.pointerId);pd=0;if(!ptr.size){moving=false;clearTimeout(fin);fin=setTimeout(kick,60)}};cv.addEventListener('pointerup',up);cv.addEventListener('pointercancel',up);
 cv.addEventListener('wheel',e=>{e.preventDefault();zoom=Math.max(.3,Math.min(8,zoom*(e.deltaY<0?1.1:.9)));kick()},{passive:false});
 window._stl={stop(){dead=true;cancelAnimationFrame(raf)}};btn.style.display='none';kick()}
function objParse(buf){const txt=new TextDecoder().decode(new Uint8Array(buf,0,Math.min(buf.byteLength,80*1048576))),vs=[],out=[];
 for(const l of txt.split('\n')){if(l.charCodeAt(0)===118&&l.charCodeAt(1)===32){const q=l.trim().split(/\s+/);vs.push([+q[1],+q[2],+q[3]])}else if(l.charCodeAt(0)===102&&l.charCodeAt(1)===32){const q=l.trim().split(/\s+/).slice(1).map(t=>{let i=parseInt(t.split('/')[0]);return i<0?vs.length+i:i-1});for(let k=1;k+1<q.length;k++){const a=vs[q[0]],b=vs[q[k]],c=vs[q[k+1]];if(a&&b&&c)out.push(...a,...b,...c)}if(out.length>9*600000)break}}
 return new Float32Array(out)}
function stlParse(buf){const dv=new DataView(buf),len=buf.byteLength;
 if(len>=84){const cnt=dv.getUint32(80,true);if(84+cnt*50===len&&cnt>0){const out=new Float32Array(cnt*9);for(let i=0;i<cnt;i++){const o=84+i*50+12;for(let k=0;k<9;k++)out[i*9+k]=dv.getFloat32(o+k*4,true)}return out}}
 const txt=new TextDecoder().decode(new Uint8Array(buf,0,Math.min(len,200*1048576)));const re=/vertex\s+(\S+)\s+(\S+)\s+(\S+)/g,a=[];let m;while((m=re.exec(txt))){a.push(+m[1],+m[2],+m[3]);if(a.length>9*600000)break}
 const k=Math.floor(a.length/9)*9;return new Float32Array(a.slice(0,k))}

