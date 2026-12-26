/* ---- Speicher: Aufschlüsselung und Abgabe pro Peer ---- */
const SM_KEYS={done:['Fertige Videos und Dateien','#4f9e86','Vollständig geladene Streams. Das ist dein eigentlicher Bestand.'],part:['Unvollständige Downloads','#2f7df6','Blobs von Streams, die noch nicht ganz da sind.'],loose:['Lose Blobs','#c9a14f','Blobs ohne bekannten Stream, zum Beispiel von Reflector-Annahmen oder Streams, deren Beschreibung fehlt.'],sd:['Stream-Beschreibungen','#8a6fd1','Kleine Dateien, die sagen, aus welchen Blobs ein Stream besteht.'],export:['Export-Cache','#c9786f','Zusammengebaute Kopien fertiger Dateien. Werden bei Bedarf neu erzeugt.'],uploads:['Uploads','#5fb3d4','Dateien, die du veröffentlichen willst oder gerade hochlädst.'],geo:['Geo-Datenbank','#7a8794','Ortsangaben für die Weltkugel.'],streams:['Stream-Dateien','#a0a86b','Beschreibungen deiner eigenen Veröffentlichungen.'],headers:['Block-Header','#9a7fb5','Kettenindex für die Prüfung von Zahlungen und Kanälen.'],state:['Listen und Einstellungen','#6c757d','Kleine Arbeitsdateien des Nodes.']};
let smN=0;
function volBtn(label,fn,cls){const b=el('button',cls||'alt',T0(label));b.onclick=fn;return b}
async function volPost(url,msg){const m=$('vol_msg');m.textContent=T0(msg||'…');try{const j=await (await fetch(url,{method:'POST'})).json();m.textContent=j.ok?(j.msg||T0('gestartet')):(j.error||'Fehler');volLoad(true)}catch(e){m.textContent=T0('nicht erreichbar')}}
let volBusy=false;
async function volLoad(force){if(!$('vol_card')||volBusy)return;if(!force&&document.hidden)return;volBusy=true;
 try{const j=await (await fetch('/api/volumes')).json();if(!j.ok)return;const c=j.current||{};
  const cur=$('vol_cur');cur.textContent='';
  if(c.missing){const w=el('div',null,T0('Achtung: Der Blob-Speicher ist nicht erreichbar')+' ('+c.link_target+'). '+T0('Laufwerk angeschlossen und eingebunden? Solange es fehlt, speichert die Node nichts Neues.'));w.style.cssText='color:var(--bad,#e5484d);font-weight:600';cur.appendChild(w)}
  else{cur.appendChild(el('span','mut',T0('Blobs liegen auf')+': '));cur.appendChild(el('b',null,c.path||'blobs'));cur.appendChild(el('span','mut',' · '+nf(c.files)+' '+T0('Blobs')+' · '+fmt(c.bytes)))}
  const jb=j.job,jd=$('vol_job');
  if(jb&&(jb.running||jb.error||(jb.finished&&Date.now()/1000-jb.finished<300))){jd.hidden=false;jd.textContent='';
   const pct=jb.bytes_total?Math.min(100,Math.round(100*jb.bytes_done/jb.bytes_total)):(jb.running?0:100);
   jd.appendChild(el('div','sm',(jb.running?T0('Wechsel läuft')+': ':'')+T0(jb.phase||'')+(jb.running&&jb.files_total?' · '+nf(jb.files_done)+' / '+nf(jb.files_total)+' '+T0('Blobs')+' · '+pct+' %':'')+(jb.error?' · '+jb.error:'')));
   if(jb.running){const bar=el('div');bar.style.cssText='height:8px;border-radius:6px;background:var(--bd);overflow:hidden;margin-top:4px';const f=el('div');f.style.cssText='height:100%;background:var(--ac,#3ed39b);width:'+pct+'%';bar.appendChild(f);jd.appendChild(bar)}}
  else jd.hidden=true;
  const list=$('vol_list');list.textContent='';
  const devs=(j.devices||[]).filter(d=>!d.system||d.active);
  if(!devs.length)list.appendChild(el('div','sm mut',T0('Kein externes Laufwerk erkannt. Schließe eines an, es erscheint hier von selbst.')));
  devs.forEach(d=>{const box=el('div');box.style.cssText='border:1px solid var(--bd);border-radius:12px;padding:10px;margin-top:8px';
   const top=el('div');top.style.cssText='display:flex;gap:8px;justify-content:space-between;flex-wrap:wrap';
   top.appendChild(el('b',null,d.name||d.dev));
   const tags=[d.kind,d.fstype].filter(Boolean).join(' · ');top.appendChild(el('span','sm mut',tags));box.appendChild(top);
   const line=[fmt(d.size)];if(d.mount)line.push(T0('frei')+' '+fmt(d.avail));line.push(d.mount||T0('nicht eingebunden'));
   box.appendChild(el('div','sm mut',line.join(' · ')));
   const st=[];if(d.active)st.push('● '+T0('aktiv für Blobs'));if(d.system)st.push(T0('Systemlaufwerk'));if(d.readonly)st.push(T0('schreibgeschützt'));if(d.network)st.push(T0('Netzwerk, kann langsam sein'));
   if(st.length)box.appendChild(el('div','sm',st.join(' · ')));
   const act=el('div');act.style.cssText='display:flex;gap:8px;flex-wrap:wrap;margin-top:8px';
   if(d.mountable)act.appendChild(volBtn('Einbinden',()=>volPost('/api/volumes/mount?dev='+encodeURIComponent(d.dev),'binde ein …')));
   if(d.usable&&!d.active)act.appendChild(volBtn('Als Blob-Speicher nutzen',()=>{if(confirm(T0('Alle Blobs auf dieses Laufwerk kopieren und die Node darauf umstellen? Das kann bei vielen Blobs lange dauern, die Node läuft weiter.')))volPost('/api/volumes/use?mount='+encodeURIComponent(d.mount),'starte …')},''));
   if(d.active&&c.link)act.appendChild(volBtn('Zurück auf internen Speicher',()=>{if(confirm(T0('Alle Blobs zurück auf den internen Speicher kopieren?')))volPost('/api/volumes/intern','starte …')}));
   if(d.mount&&!d.system&&!d.active&&d.removable)act.appendChild(volBtn('Sicher entfernen',()=>volPost('/api/volumes/unmount?mount='+encodeURIComponent(d.mount),'löse …')));
   if(act.children.length)box.appendChild(act);list.appendChild(box)});
  if(j.detect==='proc'&&devs.length===0)list.appendChild(el('div','sm mut',T0('Hinweis: Das Werkzeug lsblk fehlt, es sind nur bereits eingebundene Laufwerke sichtbar.')));
  const od=$('vol_old');od.textContent='';
  (j.old_copies||[]).forEach(n=>{const r=el('div');r.style.cssText='display:flex;gap:8px;align-items:center;flex-wrap:wrap;margin-top:4px';r.appendChild(el('span','mut',T0('Alte Kopie')+': '+n));
   r.appendChild(volBtn('Löschen',()=>{if(confirm(T0('Die alte Kopie wirklich löschen? Die Blobs liegen dann nur noch auf dem neuen Speicher.')))volPost('/api/volumes/delold?name='+encodeURIComponent(n),'lösche …')}));od.appendChild(r)});
 }catch(e){}finally{volBusy=false}}
const smAge=s=>s>=86400?Math.floor(s/86400)+' T':s>=3600?Math.floor(s/3600)+' h':Math.max(1,Math.floor(s/60))+' min';
async function smLoose(box){box.textContent=T0('lade …');let j;try{j=await (await fetch('/api/storage/loose?limit=300')).json()}catch(e){j={}}box.textContent='';
 if(!j.ok||!j.count){box.appendChild(el('div','sm mut',T0('Nichts vorhanden.')));return}
 const tools=el('div','inl');tools.style.cssText='gap:6px;flex-wrap:wrap;margin:4px 0 6px';
 const run=async(body,ask,btn)=>{if(!confirm(ask))return;btn.disabled=true;try{const r=await (await fetch('/api/storage/loose/del',{method:'POST',body:JSON.stringify(body)})).json();$('sm_msg').textContent=r.ok?(nf(r.blobs)+' '+T0('Blobs gelöscht')+' · '+fmt(r.bytes)):(r.error||'Fehler')}catch(e){$('sm_msg').textContent=T0('nicht erreichbar')}smLoad()};
 const own=j.count-j.reflected;
 if(own>0){const b=el('button','alt',T0('Lose Blobs löschen, nicht vom Reflector')+' ('+nf(own)+')');b.type='button';b.onclick=e=>{e.stopPropagation();run({all:true,keep_reflected:true},T0('Alle losen Blobs löschen, die nicht vom Reflector stammen?')+' '+nf(own)+' · '+fmt(j.bytes-j.reflected_bytes),b)};tools.appendChild(b)}
 if(j.reflected>0){const b=el('button','alt',T0('Alle löschen, auch vom Reflector')+' ('+nf(j.count)+')');b.type='button';b.onclick=e=>{e.stopPropagation();run({all:true},T0('Alle losen Blobs löschen?')+' '+nf(j.count)+' · '+fmt(j.bytes)+'\n'+T0('Darunter sind')+' '+nf(j.reflected)+' '+T0('Blobs, die andere über den Reflector bei dir abgelegt haben. Sie fehlen danach im Angebot deines Nodes.'),b)};tools.appendChild(b)}
 else{const b=el('button','alt',T0('Alle löschen')+' ('+nf(j.count)+')');b.type='button';b.onclick=e=>{e.stopPropagation();run({all:true},T0('Alle losen Blobs löschen?')+' '+nf(j.count)+' · '+fmt(j.bytes),b)};tools.appendChild(b)}
 box.appendChild(tools);
 if(j.reflected>0)box.appendChild(el('div','sm mut',T0('Mit „Reflector“ gekennzeichnet: Blobs, die andere bei dir abgelegt haben. Ältere Reflector-Blobs aus der Zeit vor dieser Kennzeichnung erkennt der Node nicht.')));
 const wrap=el('div');wrap.style.cssText='max-height:360px;overflow:auto';
 (j.items||[]).forEach(x=>{const r=el('div','lrow');const t=el('div','lt');t.appendChild(el('b',null,x.h.slice(0,16)+'…'));t.appendChild(el('small',null,fmt(x.size)+' · '+T0('seit')+' '+smAge(x.age)+(x.r?' · '+T0('Reflector'):'')));r.appendChild(t);
  const d=el('button','alt',T0('Löschen'));d.type='button';d.onclick=async e=>{e.stopPropagation();if(x.r&&!confirm(T0('Dieser Blob kam über den Reflector. Wirklich löschen?')))return;d.disabled=true;const rr=await (await fetch('/api/storage/loose/del',{method:'POST',body:JSON.stringify({hashes:[x.h]})})).json();if(rr.ok&&rr.blobs){r.remove()}else d.textContent='Fehler'};r.appendChild(d);wrap.appendChild(r)});
 if(j.count>(j.items||[]).length)wrap.appendChild(el('div','sm mut','… '+T0('und')+' '+nf(j.count-j.items.length)+' '+T0('weitere. Mit den Knöpfen oben löschst du alle auf einmal.')));
 box.appendChild(wrap)}
function smExport(box,x){box.textContent='';const b=el('button','alt',T0('Cache leeren')+' ('+fmt(x.bytes)+')');b.type='button';b.onclick=async e=>{e.stopPropagation();if(!confirm(T0('Export-Cache leeren? Die Dateien werden bei Bedarf neu zusammengebaut.')))return;b.disabled=true;try{const r=await (await fetch('/api/storage/export/clear',{method:'POST'})).json();$('sm_msg').textContent=r.ok?(nf(r.files)+' '+T0('Dateien gelöscht')+' · '+fmt(r.bytes)):'Fehler'}catch(e){$('sm_msg').textContent=T0('nicht erreichbar')}smLoad()};box.appendChild(b)}
let smStreams=null;
async function smGetStreams(force){if(!smStreams||force){try{smStreams=await (await fetch('/api/streams')).json()}catch(e){smStreams=[]}}return Array.isArray(smStreams)?smStreams:[]}
async function smDel(sd,pin){try{return!!(await (await fetch('/api/streams/del/'+sd+(pin?'?pinned=1':''),{method:'POST'})).json()).ok}catch(e){return false}}
async function smFill(kind,box){box.textContent=T0('lade …');const all=await smGetStreams(true);box.textContent='';
 const list=all.filter(x=>kind==='done'?x.complete:!x.complete).sort((a,b)=>b.size-a.size);
 if(!list.length){box.appendChild(el('div','sm mut',T0('Nichts vorhanden.')));return}
 const tools=el('div','inl');tools.style.cssText='gap:6px;flex-wrap:wrap;margin:4px 0 6px';
 if(kind==='done'){const lb=el('button','alt',T0('Bibliothek öffnen'));lb.type='button';lb.onclick=e=>{e.stopPropagation();showTab('videos');window.scrollTo(0,0)};tools.appendChild(lb)}
 else{const da=el('button','alt',T0('Alle unvollständigen löschen')+' ('+nf(list.length)+')');da.type='button';
  da.onclick=async e=>{e.stopPropagation();if(!confirm(T0('Alle unvollständigen Downloads löschen?')+' '+nf(list.length)+' '+T0('Streams, bereits geladene Teile gehen verloren.')))return;da.disabled=true;let n=0;for(const x of list){if(!x.pin)await smDel(x.sd);n++;da.textContent=T0('lösche')+' … '+n+'/'+list.length}smStreams=null;smLoad()};tools.appendChild(da)}
 box.appendChild(tools);
 const wrap=el('div');wrap.style.cssText='max-height:360px;overflow:auto';
 list.slice(0,200).forEach(x=>{const r=el('div','lrow');const t=el('div','lt');t.appendChild(el('b',null,x.title||x.sd.slice(0,16)));
  t.appendChild(el('small',null,fmt(x.size)+(kind==='part'&&x.total?' · '+Math.round(100*x.have/x.total)+' % '+T0('geladen'):'')));r.appendChild(t);
  const d=el('button','alt',T0('Löschen'));d.type='button';d.onclick=async e=>{e.stopPropagation();if(!confirm(T0('Diesen Stream löschen?')+'\n'+(x.title||x.sd.slice(0,16))+(x.pin?'\n\n'+T0('Achtung: Es ist langfristig gesichert.'):'')))return;d.disabled=true;const ok=await smDel(x.sd,x.pin);if(ok){r.remove();smStreams=null}else d.textContent='Fehler'};r.appendChild(d);wrap.appendChild(r)});
 if(list.length>200)wrap.appendChild(el('div','sm mut',T0('… und')+' '+nf(list.length-200)+' '+T0('weitere. Nutze die Bibliothek.')));
 box.appendChild(wrap)}
async function smLoad(){const bar=$('sm_bar'),list=$('sm_list');if(!bar)return;$('sm_msg').textContent='';
 try{const j=await (await fetch('/api/storage/map')).json();if(!j.ok)return;
  const it=(j.items||[]).filter(x=>x.bytes>0||x.count>0).sort((a,b)=>(a.k==='done'?-1:b.k==='done'?1:b.bytes-a.bytes));const tot=j.total||1;
  bar.textContent='';list.textContent='';
  it.forEach(x=>{const m=SM_KEYS[x.k]||[x.k,'#888',''];if(x.bytes>0){const s=document.createElement('i');s.style.width=(100*x.bytes/tot)+'%';s.style.background=m[1];s.title=m[0]+': '+fmt(x.bytes);bar.appendChild(s)}
   const wrap=el('div','smitem');const r=el('div','smrow');r.setAttribute('role','button');r.tabIndex=0;const d=el('span','smdot');d.style.background=m[1];r.appendChild(d);r.appendChild(el('span',null,m[0]));const b=el('b',null,fmt(x.bytes)+' · '+Math.round(1000*x.bytes/tot)/10+' %');r.appendChild(b);r.appendChild(el('span','smchev','›'));
   const det=el('div','smdet');det.hidden=true;det.appendChild(el('div','smsub',m[2]+(x.count?' ('+nf(x.count)+(x.count===1?' Datei)':' Dateien)'):'')));
   const lst=(x.k==='part'||x.k==='loose'||x.k==='export')?el('div'):null;if(lst)det.appendChild(lst);
   const tog=()=>{det.hidden=!det.hidden;wrap.classList.toggle('open',!det.hidden);if(!det.hidden&&lst&&!lst.dataset.f){lst.dataset.f='1';if(x.k==='loose')smLoose(lst);else if(x.k==='export')smExport(lst,x);else smFill(x.k,lst)}};
   if(x.k==='done'){r.onclick=()=>{showTab('videos');window.scrollTo(0,0)};r.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();showTab('videos');window.scrollTo(0,0)}};wrap.appendChild(r);wrap.appendChild(det);list.appendChild(wrap);return}
   r.onclick=tog;r.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();tog()}};
   wrap.appendChild(r);wrap.appendChild(det);list.appendChild(wrap)});
  const t=el('div','smrow');t.appendChild(el('span'));t.appendChild(el('span',null,'Gesamt'));t.appendChild(el('b',null,fmt(j.total)));list.appendChild(t)
 }catch(e){$('sm_msg').textContent='nicht erreichbar'}}
$('sm_ex').onclick=()=>{const ds=document.querySelectorAll('#sm_list .smdet'),open=[...ds].some(x=>x.hidden);ds.forEach(x=>{x.hidden=!open;x.parentNode.classList.toggle('open',open)})};
$('sm_go').onclick=async()=>{$('sm_msg').textContent='messe … (bei großen Speichern einen Moment)';await smLoad()};
function plPaint(){const inf=$('pl_mode').value==='inf';$('pl_wrap').style.display=inf?'none':'inline-flex';const g=parseInt($('pl_gb').value,10);
 $('pl_note').textContent=inf?'Aktuell gibt es keine Grenze pro Peer. Ein einzelner Peer kann so deine Bandbreite stark belegen.':'Aktuell darf jeder Peer bis zu '+(g>0?g:'?')+' GB pro Tag holen. Das gilt für die Blobs, die andere von dir laden, nicht für das, was du lädst.'}
async function plLoad(){try{const j=await (await fetch('/api/settings')).json();if(!j.ok)return;const s=(j.settings||[]).find(x=>x.key==='peer_daily_gb');if(!s)return;const v=s.value!==''&&s.value!=null?s.value:s.default;
  if(String(v)==='0'){$('pl_mode').value='inf';$('pl_gb').value=$('pl_gb').value||s.default}else{$('pl_mode').value='lim';$('pl_gb').value=v}plPaint()}catch(e){}}
(function(){const sug=$('pl_sug');[['4 GB',4],['10 GB',10],['25 GB',25],['100 GB',100]].forEach(p=>{const b=el('button','alt',p[0]);b.style.padding='4px 10px';b.onclick=()=>{$('pl_mode').value='lim';$('pl_gb').value=p[1];plPaint()};sug.appendChild(b)});
 $('pl_mode').onchange=plPaint;$('pl_gb').oninput=plPaint;
 $('pl_go').onclick=async()=>{const m=$('pl_msg'),inf=$('pl_mode').value==='inf',g=parseInt($('pl_gb').value,10);if(!inf&&!(g>=1)){m.textContent='Zahl ab 1 eingeben';return}
  m.textContent='speichere …';$('pl_go').disabled=true;try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({peer_daily_gb:inf?'0':String(g)})})).json();m.textContent=j.ok?'gespeichert':(j.error||'Fehler');if(j.ok)setTimeout(()=>{if(m.textContent==='gespeichert')m.textContent=''},3000)}catch(e){m.textContent='nicht erreichbar'}finally{$('pl_go').disabled=false}};
 plLoad();smLoad()})();
/*Gleichzeitige Verbindungen: „Automatisch“ ist vorgewählt, den Wert rechnet der Node aus dem freien Speicher dieses Geräts*/
async function msLoad(){const s=$('ms_sel');if(!s)return;let j=null;try{j=await (await fetch('/api/limits')).json()}catch(e){}if(!j||!j.ok)return;
 const n=x=>(+x||0).toLocaleString(LANG==='en'?'en':'de'),cur=+j.set_sessions||0,L=[0,64,256,1024,4096,10000];if(!L.includes(cur))L.push(cur);
 if(document.activeElement!==s||!s.dataset.ok){s.dataset.ok='1';s.textContent='';L.sort((a,b)=>a-b).forEach(v=>{const o=el('option',null,v?n(v):T0('Automatisch')+' ('+n(j.auto_sessions)+')');o.value=String(v);s.appendChild(o)});s.value=String(cur)}
 $('ms_note').textContent=T0('Gerade offen')+': '+n(j.open_sessions)+' '+T0('von höchstens')+' '+n(j.max_sessions)+'.'+(cur>j.auto_sessions?' '+T0('Das ist mehr, als der freie Speicher sicher hergibt.'):'')}
(function(){const s=$('ms_sel');if(!s||GUEST)return;s.onchange=async()=>{const m=$('ms_msg');m.textContent=T0('speichere …');s.disabled=true;try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({max_sessions:s.value})})).json();m.textContent=j.ok?T0('gespeichert'):(j.error||'Fehler');if(j.ok)setTimeout(()=>{m.textContent=''},3000)}catch(e){m.textContent=T0('nicht erreichbar')}s.disabled=false;s.blur();setTimeout(msLoad,5200)};
 msLoad();setInterval(qi(()=>{if(tabNow==='netz')msLoad()}),10000)})();
