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
/*Bestandsprüfung: Karte unter Speicher. Stand, Fortschritt, Schäden, Jetzt prüfen*/
(function(){
const box=$('sc_body');if(!box||GUEST)return;box.translate=false;/*Texte werden hier zusammengesetzt und selbst übersetzt*/
const EN=()=>document.documentElement.lang==='en',day=t=>new Date(t*1000).toLocaleDateString(EN()?'en-US':'de-DE',{day:'numeric',month:'long',year:'numeric'});
const n0=n=>Number(n).toLocaleString(EN()?'en-US':'de-DE');
let sig='',busy=false,msg='',all=false;
const pl=(n,a,b)=>n0(n)+' '+T0(n===1?a:b);
async function send(url,opt){if(busy)return;busy=true;msg='';try{const j=await (await fetch(url,Object.assign({method:'POST'},opt||{}))).json();if(!j.ok)msg=j.error||T0('Fehler')}catch(e){msg=T0('nicht erreichbar')}busy=false;sig='';await window.scLoad()}
function state(j){
 if(j.halted)return['Angehalten: viele Schäden kurz hintereinander','Das spricht für ein defektes Laufwerk oder Kabel. Sichere wichtige Daten, prüfe das Laufwerk und starte dann neu.','--bad'];
 if(j.open)return[pl(j.open,'Blob beschädigt','Blobs beschädigt'),j.repairing?'Der Node sucht gerade Ersatz.':'Der Node sucht Ersatz im Netz und versucht es von selbst wieder.','--bad'];
 if(j.viewer)return['Ausgeschaltet','Dieser Node läuft als reiner Zuschauer, Blobs liegen hier nur kurz.',''];
 if(!j.days&&!j.fast)return['Ausgeschaltet','Schäden auf der Festplatte bleiben unbemerkt.',''];
 if(!j.prev_done&&!j.checked)return['Noch nicht geprüft',j.fast?'':'Die Prüfung beginnt eine Viertelstunde nach dem Start des Nodes.',''];
 return['Keine Schäden bekannt','','--ac']}
function draw(j){box.textContent='';
 const [h,sub,c]=state(j),hd=el('div');hd.style.cssText='display:flex;align-items:center;gap:8px;margin-top:4px';
 const dot=el('i');dot.style.cssText='width:9px;height:9px;border-radius:50%;flex:none;background:'+(c?'var('+c+(c==='--bad'?',#e5484d)':')'):'var(--bd)');hd.append(dot,el('b',null,T0(h)));box.appendChild(hd);
 if(sub)box.appendChild(el('div','sm mut',T0(sub)));
 if(j.started){const p=j.total?Math.min(100,100*j.checked/j.total):0,run=j.fast||(j.days&&!j.halted);
  const b=el('div');b.style.cssText='height:8px;border-radius:6px;background:var(--soft);overflow:hidden;margin-top:12px';const f=el('div');f.style.cssText='height:100%;border-radius:6px;background:var(--ac);width:'+Math.max(1,p)+'%';b.appendChild(f);box.appendChild(b);
  box.appendChild(el('div','sm mut',T0(!run?'Pausiert':j.fast?'Prüft zügig':'Prüft langsam im Hintergrund')+' · '+n0(j.checked)+' '+T0('von')+' '+n0(j.total)+' '+T0('Blobs')+' · '+fmt(j.bytes))).style.marginTop='6px'}
 if(j.prev_done)box.appendChild(el('div','sm mut',T0('Letzter Durchgang')+': '+day(j.prev_done)+' · '+n0(j.prev_checked)+' '+T0('Blobs')+' · '+(j.prev_found?pl(j.prev_found,'Schaden','Schäden'):T0('keine Schäden'))+(j.next?' · '+T0('nächster ab')+' '+day(j.next):''))).style.marginTop='6px';
 if(j.flaky)box.appendChild(el('div','sm mut',pl(j.flaky,'Blob war','Blobs waren')+' '+T0('erst beim zweiten Lesen in Ordnung. Häuft sich das, können Kabel oder Arbeitsspeicher die Ursache sein.'))).style.marginTop='6px';
 const a=el('div','inl');a.style.cssText='gap:8px;flex-wrap:wrap;align-items:center;margin-top:12px';
 const go=el('button',j.fast?'alt':'',T0(j.fast?'Zügiges Prüfen beenden':j.halted?'Weiter prüfen':'Jetzt prüfen'));go.type='button';go.onclick=()=>send('/api/scrub?act='+(j.fast?'stop':'start'));a.appendChild(go);
 if(!j.viewer){const s=el('select');s.setAttribute('aria-label',T0('Wie oft prüfen'));s.style.cssText='padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);width:auto';
  const o=[[30,'Einmal im Monat'],[90,'Alle 3 Monate'],[180,'Alle 6 Monate'],[0,'Nicht von selbst']];if(!o.some(x=>x[0]===j.days))o.unshift([j.days,null]);
  o.forEach(([v,t])=>{const x=el('option',null,t?T0(t):v+' '+T0('Tage'));x.value=v;x.selected=v===j.days;s.appendChild(x)});
  s.onchange=()=>send('/api/settings',{body:JSON.stringify({scrub_days:s.value})});a.appendChild(s)}
 box.appendChild(a);if(msg)box.appendChild(el('div','sm',msg)).style.cssText='margin-top:8px;color:var(--bad,#e5484d)';
 if(j.items.length){const w=el('div');w.style.marginTop='12px';
  (all?j.items:j.items.slice(0,5)).forEach(x=>{const r=el('div','lrow'),t=el('div','lt');t.appendChild(el('b',null,x.title||T0('Blob ohne Video')));
   const st=x.fixed?T0('ersetzt am')+' '+day(x.fixed):x.tries?T0('kein Ersatz gefunden')+' · '+T0('nächster Versuch')+' '+day(x.next):T0('Ersatz wird gesucht');
   t.appendChild(el('small',null,T0(x.io?'nicht lesbar':x.size?'Inhalt verändert':'Datei leer')+' · '+st+' · '+x.h.slice(0,12)+'…'));r.appendChild(t);
   const d=el('span',null,x.fixed?'✓':'!');d.style.cssText='font-weight:700;padding:0 6px;color:var('+(x.fixed?'--ac)':'--bad,#e5484d)');r.appendChild(d);w.appendChild(r)});
  box.appendChild(w);const z=el('div','inl');z.style.cssText='gap:8px;flex-wrap:wrap;margin-top:8px';
  if(j.items.length>5){const m=el('button','alt',all?T0('Weniger zeigen'):T0('Alle zeigen')+' ('+n0(j.items.length)+')');m.type='button';m.onclick=()=>{all=!all;draw(j)};z.appendChild(m)}
  if(j.items.some(x=>!x.fixed&&x.tries)){const m=el('button','alt',T0('Ersatz jetzt noch einmal suchen'));m.type='button';m.onclick=()=>send('/api/scrub?act=retry');z.appendChild(m)}
  if(z.children.length)box.appendChild(z)}}
window.scLoad=async()=>{if(document.activeElement&&document.activeElement.tagName==='SELECT'&&box.contains(document.activeElement)&&sig)return;
 try{const j=await (await fetch('/api/scrub')).json();if(!j.ok)return;const s=JSON.stringify(j)+EN()+msg;if(s!==sig){sig=s;draw(j)}}catch(e){if(!sig){box.textContent=T0('nicht erreichbar')}}};
if(tabNow==='speicher')window.scLoad()})();
/*Seltenes sichern und Zuletzt gelöscht: zwei Karten unter Speicher*/
(function(){
const box=$('kp_body'),dl=$('dl_card');if(!box||GUEST)return;box.translate=false;
const EN=()=>document.documentElement.lang==='en',n0=n=>Number(n).toLocaleString(EN()?'en-US':'de-DE'),day=t=>new Date(t*1000).toLocaleDateString(EN()?'en-US':'de-DE',{day:'numeric',month:'short'});
const CSS='padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';
let sig='',msg='';
async function set(o){msg='';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify(o)})).json();if(!j.ok)msg=T0(j.error||'Fehler')}catch(e){msg=T0('nicht erreichbar')}sig='';kpLoad(true)}
function sel(label,opts,val,fn){const l=el('label','sm');l.style.cssText='display:flex;align-items:center;justify-content:space-between;gap:12px;margin-top:10px';l.appendChild(el('span',null,T0(label)));
 const s=el('select');s.style.cssText=CSS+';width:auto;max-width:60%';if(!opts.some(o=>o[0]===val))opts.unshift([val,n0(val)]);opts.forEach(([v,t])=>{const o=el('option',null,t);o.value=v;o.selected=v===val;s.appendChild(o)});s.onchange=()=>fn(s.value);l.appendChild(s);return l}
const gb=(a)=>a.map(v=>[v,v>=1000?n0(v/1000)+' TB':n0(v)+' GB']);
function draw(j){box.textContent='';const on=j.gb>0;
 const hd=el('div');hd.style.cssText='display:flex;align-items:center;gap:8px;margin-top:4px';const dot=el('i');dot.style.cssText='width:9px;height:9px;border-radius:50%;flex:none;background:'+(on&&!j.off?'var(--ac)':'var(--bd)');
 hd.append(dot,el('b',null,!on?T0('Ausgeschaltet'):j.off?T0('Pausiert, der Node ist unsichtbar'):T0(j.note||'Startet')+(j.note&&j.current?' …':'')));box.appendChild(hd);
 if(on&&j.current)box.appendChild(el('div','sm mut',j.current));
 if(on||j.count){const p=j.gb?Math.min(100,100*j.bytes/(j.gb*1073741824)):0;const b=el('div');b.style.cssText='height:8px;border-radius:6px;background:var(--soft);overflow:hidden;margin-top:12px';const f=el('div');f.style.cssText='height:100%;border-radius:6px;background:var(--ac);width:'+(j.bytes?Math.max(1,p):0)+'%';b.appendChild(f);if(on)box.appendChild(b);
  box.appendChild(el('div','sm mut',n0(j.count)+' '+T0(j.count===1?'Video gesichert':'Videos gesichert')+' · '+fmt(j.bytes)+(on?' '+T0('von')+' '+n0(j.gb)+' GB':'')+(on?' · '+T0('heute')+' '+fmt(j.day_bytes):''))).style.marginTop='6px';
  if(on&&j.asked)box.appendChild(el('div','sm mut',n0(j.asked)+' '+T0('geprüft')+' · '+n0(j.common)+' '+T0('sind schon gut verteilt')+(j.failed?' · '+n0(j.failed)+' '+T0('nicht mehr ladbar'):'')))}
 box.appendChild(sel('Dein Anteil',[[0,T0('Aus')]].concat(gb([10,50,100,250,500,1000,2000,5000,10000,20000])),j.gb,v=>set({rescue_gb:v})));
 if(on){box.appendChild(sel('Höchstens am Tag',gb([5,20,50,100,250,1000]),j.day_gb,v=>set({rescue_day_gb:v})));
  box.appendChild(sel('Nur wenn es höchstens so viele andere haben',[0,1,2,5,10].map(v=>[v,v?n0(v):T0('niemand')]),j.max,v=>set({rescue_max:v})));
  const src=j.src.split(',').filter(Boolean),q=el('div','sm');q.style.marginTop='12px';q.appendChild(el('div',null,T0('Woher')));
  [['subs','Kanäle, denen du folgst'],['top','Die beliebtesten Inhalte im ganzen Netz'],...(j.list||src.includes('list')?[['list','Eigene Liste (rescue_list.csv)']]:[])].forEach(([k,t])=>{const l=el('label');l.style.cssText='display:flex;gap:8px;align-items:center;margin-top:8px;min-height:28px';const c=el('input');c.type='checkbox';c.checked=src.includes(k);
   c.onchange=()=>{const a=src.filter(z=>z!==k);if(c.checked)a.push(k);if(!a.length){c.checked=true;return}
    if(k==='top'&&c.checked&&!confirm(T0('Dein Node lädt dann Inhalte fremder Kanäle, die du nicht ausgesucht hast, und bietet sie anderen an. Du bist dafür verantwortlich, was dein Gerät verbreitet. Gesperrte Kanäle und Inhalte für Erwachsene bleiben außen vor. Einschalten?'))){c.checked=false;return}
    set({rescue_src:a.join(',')})};l.append(c,el('span',null,T0(t)));q.appendChild(l)});box.appendChild(q)}
 if(msg)box.appendChild(el('div','sm',msg)).style.cssText='margin-top:8px;color:var(--bad,#e5484d)';
 if(j.items.length){const d=el('details','mdet');d.open=draw.open;d.ontoggle=()=>{draw.open=d.open};d.appendChild(el('summary','sm',T0('Zuletzt gesichert')));j.items.slice(0,20).forEach(x=>{const r=el('div','lrow'),t=el('div','lt');t.appendChild(el('b',null,x.title||x.sd.slice(0,16)+'…'));t.appendChild(el('small',null,day(x.t)+' · '+fmt(x.bytes)+' · '+(x.holders?n0(x.holders)+' '+T0(x.holders===1?'anderer Anbieter':'andere Anbieter'):T0('kein anderer Anbieter gefunden'))));r.appendChild(t);d.appendChild(r)});box.appendChild(d)}}
/*Zuletzt gelöscht*/
const WHY={hand:'von Hand',limit:'Speicher-Limit erreicht',viewer:'Zuschauer-Modus'};let dn=0;
function del(j){const l=j.items.filter(x=>!x.have);dl.hidden=!l.length;const b=$('dl_body');if(!l.length||b.dataset.s===l[0].sd+l.length)return;b.dataset.s=l[0].sd+l.length;b.translate=false;b.textContent='';
 const show=n=>{b.textContent='';l.slice(0,n).forEach(x=>{const r=el('div','lrow'),t=el('div','lt');t.appendChild(el('b',null,x.title||x.sd.slice(0,16)+'…'));t.appendChild(el('small',null,day(x.t)+' · '+fmt(x.bytes)+' · '+T0(WHY[x.why]||x.why)));r.appendChild(t);
   const g=el('button','alt',T0('Wieder laden'));g.type='button';g.onclick=async()=>{g.disabled=true;try{const k=await (await fetch('/api/get/'+x.sd,{method:'POST'})).json();g.textContent=k.ok?T0('lädt')+' …':T0('Fehler')}catch(e){g.disabled=false}};r.appendChild(g);b.appendChild(r)});
  if(l.length>n){const m=el('button','alt',T0('Mehr zeigen')+' ('+n0(l.length)+')');m.type='button';m.style.marginTop='8px';m.onclick=()=>show(n+30);b.appendChild(m)}};show(5)}
window.kpLoad=async f=>{const a=document.activeElement;if(!f&&a&&a.tagName==='SELECT'&&box.contains(a)&&sig)return;
 try{const j=await (await fetch('/api/keeper')).json();const s=JSON.stringify(j)+EN()+msg;if(j.ok&&s!==sig){sig=s;draw(j)}}catch(e){if(!sig)box.textContent=T0('nicht erreichbar')}
 if(f||dn++%6===0)try{del(await (await fetch('/api/deleted')).json())}catch(e){}};
if(tabNow==='speicher')window.kpLoad(true)})();
/*Bestandsliste: herunterladen, mit einer anderen Liste vergleichen, Fehlendes holen*/
(function(){
const box=$('iv_body');if(!box||GUEST)return;box.translate=false;
const n0=n=>Number(n).toLocaleString(document.documentElement.lang==='en'?'en-US':'de-DE');
function list(t){const R=csvRows(t),H=(R[0]||[]).map(x=>x.trim().toLowerCase()),at=k=>H.indexOf(k),sd=at('sd_hash');if(sd<0)throw new Error('Das ist keine Bestandsliste. Es fehlt die Spalte sd_hash.');
 const sz=at('size_bytes'),ti=at('title'),ch=at('channel'),co=at('complete'),m=new Map();R.slice(1).forEach(r=>{if(co>=0&&(r[co]||'').trim()==='0')return;/*halb geladen zählt nicht als vorhanden*/const h=(r[sd]||'').trim().toLowerCase();if(/^[0-9a-f]{96}$/.test(h)&&!m.has(h))m.set(h,{h,size:+r[sz]||0,title:(r[ti]||'').trim(),ch:ch<0?'':(r[ch]||'').trim()})});return m}
const save=(name,text)=>{const a=el('a');a.href=URL.createObjectURL(new Blob([text],{type:'text/csv'}));a.download=name;document.body.appendChild(a);a.click();a.remove();setTimeout(()=>URL.revokeObjectURL(a.href),60000)};
const q=s=>'"'+String(s).replace(/"/g,'""')+'"',csv=l=>'rank,support_lbc,own_plus_support_lbc,size_bytes,cum_gb,release_time,claim_id,channel_id,sd_hash,channel,title\n'+l.map((x,i)=>[i+1,0,0,x.size,0,0,'','',x.h,q(x.ch),q(x.title)].join(',')).join('\n')+'\n';
const w=el('div','inl');w.style.cssText='gap:8px;flex-wrap:wrap';const a=el('a','btn',T0('Liste herunterladen'));a.href='/api/inventory.csv';a.setAttribute('download','lbry-bestand-'+new Date().toISOString().slice(0,10)+'.csv');a.id='iv_get';
const inp=el('input');inp.type='file';inp.accept='.csv,text/csv,text/plain';inp.style.display='none';inp.id='iv_file';const b=el('button','alt',T0('Mit einer Liste vergleichen'));b.type='button';b.onclick=()=>inp.click();const out=el('div','sm');out.id='iv_out';out.style.marginTop='12px';w.append(a,b,inp);box.append(w,out);
inp.onchange=async()=>{const f=inp.files[0];inp.value='';if(!f)return;out.textContent=T0('vergleiche …');
 try{const o=list(await f.text()),m=list(await (await fetch('/api/inventory.csv')).text()),miss=[...o.values()].filter(x=>!m.has(x.h)),only=[...m.values()].filter(x=>!o.has(x.h)),both=o.size-miss.length,sum=l=>fmt(l.reduce((p,x)=>p+x.size,0));out.textContent='';
  [['Auf beiden Seiten',n0(both)],['Fehlt bei dir',n0(miss.length)+' · '+sum(miss)],['Nur bei dir',n0(only.length)+' · '+sum(only)]].forEach(([k,v])=>{const r=el('div');r.style.cssText='display:flex;justify-content:space-between;gap:12px;padding:8px 0;border-top:1px solid var(--bd)';r.append(el('span',null,T0(k)),el('b',null,v));out.appendChild(r)});
  if(miss.length){const d=el('details','mdet');d.appendChild(el('summary','sm',T0('Was fehlt bei mir?')));miss.slice(0,50).forEach(x=>{const r=el('div','lrow'),t=el('div','lt');t.appendChild(el('b',null,x.title||x.h.slice(0,16)+'…'));t.appendChild(el('small',null,[x.ch,fmt(x.size)].filter(Boolean).join(' · ')));r.appendChild(t);d.appendChild(r)});if(miss.length>50)d.appendChild(el('div','sm mut','… '+T0('und')+' '+n0(miss.length-50)+' '+T0('weitere')));out.appendChild(d)}
  const z=el('div','inl'),say=el('div','sm mut');say.style.marginTop='8px';z.style.cssText='gap:8px;flex-wrap:wrap;margin-top:10px';
  if(miss.length){const g=el('button','',T0('Fehlendes sichern'));g.type='button';g.id='iv_save';g.onclick=async()=>{const need=miss.reduce((p,x)=>p+x.size,0);if(!confirm(n0(miss.length)+' '+T0('Videos')+' · '+fmt(need)+'\n'+T0('Dein Node lädt sie im Hintergrund, die seltensten zuerst, und bietet sie anderen an. Nimm nur Listen von Leuten, denen du vertraust: Du bist dafür verantwortlich, was dein Gerät verbreitet. Weiter?')))return;g.disabled=true;
    try{let j=await (await fetch('/api/keeper/list',{method:'POST',body:csv(miss)})).json();if(!j.ok)throw new Error(j.error);const k=await (await fetch('/api/keeper')).json(),gb=Math.max(k.gb||0,Math.ceil((k.bytes+need)/1073741824*1.02)+1),src=(k.gb?k.src.split(',').filter(x=>x&&x!=='list'):[]).concat('list').join(',');
     j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({rescue_gb:String(Math.min(100000,gb)),rescue_src:src})})).json();if(!j.ok)throw new Error(j.error);say.textContent=T0('Läuft. Den Stand siehst du oben bei „Seltenes sichern“. Es gelten deine Tagesmenge und dein Speicher-Limit.');if(window.kpLoad)kpLoad(true)}catch(e){say.textContent=T0(e.message||'Fehler');g.disabled=false}};z.appendChild(g);
   const h=el('button','alt',T0('Als Liste speichern'));h.type='button';h.onclick=()=>save('lbry-fehlt.csv',csv(miss));z.appendChild(h)}
  if(only.length){const h=el('button','alt',T0('Nur-bei-mir-Liste speichern'));h.type='button';h.onclick=()=>save('lbry-nur-bei-mir.csv',csv(only));z.appendChild(h)}out.append(z,say)
 }catch(e){out.textContent=T0(e.message||'Die Liste ließ sich nicht lesen')}}})();
/* ---- Node-Seite: oben ein Satz, ob alles läuft, darunter eine Zeile je Thema. Einzelheiten klappen an Ort und Stelle auf ---- */
var NODEON=true;
const npN=n=>Number(n||0).toLocaleString(LOC);
/*Kurze Größen für die Zeilen: „343 GB“ statt „342,90 GB“, „343 von 500 GB“ statt zweimal GB*/
const npSz=b=>{const u=['B','KB','MB','GB','TB'];let i=0;while(b>=1000&&i<4){b/=1024;i++}const t=!i||b>=100?String(Math.round(b)):b.toFixed(b>=10?1:2).replace(/\.?0+$/,'');return t.replace('.',DEC)+' '+u[i]};
const npOf=(a,b)=>{const x=npSz(a),y=npSz(b);return(x.split(' ')[1]===y.split(' ')[1]?x.split(' ')[0]:x)+' von '+y};
const npIc=(id,c)=>{$(id).querySelector('.noi').className='noi '+c};
/*Der Satz oben. Stimmt etwas nicht, steht dort der Grund*/
function nodeHead(){const s=cur;if(!s||!s.rr)return;const r=s.rr,up='Läuft seit '+fmtUp(s.uptime);
 let t='Alles in Ordnung',x=up,c='';
 if(!NODEON){t='Node ist aus';x='Er nimmt keine Verbindungen an und kündigt nichts an. Die Oberfläche bleibt erreichbar.';c='off'}
 /*Die ersten zwei Minuten hat jeder Node noch kaum Kontakte*/
 else if(s.uptime<120&&(!s.dht_running||s.dht_contacts<5)){t='Node startet …';if(s.dht_contacts)x=s.dht_contacts+' Kontakte, Netz wird noch erkundet'}
 else if(!s.dht_running){t='DHT aus';c='warn'}
 else if(!s.dht_contacts){t='Keine Verbindung zum Netz';x='Dein Node findet gerade keinen anderen Node. Prüfe die Internetverbindung.';c='bad'}
 else if(s.dht_contacts<5){t='Verbindet sich noch';x=s.dht_contacts+' Kontakte, Netz wird noch erkundet';c='warn'}
 else if(r.state==='bruecke')x=up+', erreichbar über eine Brücke';
 else if(r.state==='mesh')x=up+', erreichbar ohne offenen Port';
 else if(r.state==='suche'){t='Noch keine Brücke verbunden';x='Bis dahin kann niemand bei dir laden, dein Node sucht weiter';c='warn'}
 else if(r.state!=='handy'&&(!s.visible||r.state==='aus')){t='Läuft, bietet nichts an';x='Sichtbarkeit ist aus, es wird nichts angekündigt'}
 else if(r.state==='zu'){t='Von außen nicht erreichbar';x='Dein Node gibt nichts ab. Port '+s.tcp_port+' öffnen oder unter „Netz“ die Rolle „Seeder“ wählen';c='bad'}
 else if(r.state==='fehlt'){t='Nicht auffindbar';x=r.detail;c='bad'}
 else if(r.state==='keine_sd')t='Noch nichts anzubieten';
 else if(r.state==='ok')x=up+(s.way&&s.way.reach==='unknown'?', im Netz eingetragen':', von außen erreichbar');
 else if(r.state!=='handy')t='Erreichbarkeit wird geprüft';
 if(!c&&lastRes&&lastRes.disk_warning){t='Speicher prüfen';x='Das Speicher-Limit passt nicht auf die Platte.';c='warn'}
 $('n_state').textContent=t;$('n_state').className=c;$('n_sub').textContent=x}
/*Die Zeilen, nach jedem Status*/
function nodePaint(){const s=cur;if(!s||!s.rr)return;const r=s.rr,t=s.traffic,dy=t.day,a=s.announce,rf=s.reflector||{},dot=(id,c)=>{$(id).className='nd '+c},unk=s.way&&s.way.reach==='unknown';
 const rc=r.state==='ok'&&!unk||r.state==='bruecke'||r.state==='mesh'||r.state==='handy'?'ok':r.state==='fehlt'||r.state==='zu'?'bad':'warn',
  rt=r.state==='ok'?(unk?'eingetragen, ungeprüft':'von außen ok'):r.state==='bruecke'?'über die Brücke':r.state==='mesh'?'ohne offenen Port':r.state==='suche'?'sucht eine Brücke':r.state==='fehlt'?'nicht auffindbar':r.state==='zu'?'nicht erreichbar':r.state==='aus'?'unsichtbar':'wird geprüft';
 $('no_ret').textContent=r.state==='handy'?'Verbunden':rc==='ok'?'Erreichbar':'Erreichbarkeit';
 $('no_res').textContent=(r.state==='handy'?'':rt+', ')+npN(s.dht_contacts)+' Kontakte';npIc('no_re',s.dht_running?rc:'warn');
 dot('nd_dht',s.dht_running?'ok':'bad');$('nv_dht').textContent=s.dht_running?(s.dht_contacts>=5?'verbunden':s.dht_contacts>0?'schwach':'keine Kontakte'):'aus';$('nw_c').textContent=npN(s.dht_contacts);
 dot('nd_blob',rc);$('ns_blob').textContent='TCP '+s.tcp_port;$('nv_blob').textContent=rt;
 dot('nd_refl',rf.listening?'ok':'warn');$('ns_refl').textContent=rf.port?'TCP '+rf.port:'';
 $('nv_refl').textContent=rf.listening?(rf.quota_bytes?npOf(rf.used_bytes,rf.quota_bytes):'bereit'):'nicht aktiv';
 $('no_outv').textContent=npSz(dy.bytes);
 $('no_outs').textContent=dy.blobs?npN(dy.blobs)+' Blobs in 24 Std, '+npN(dy.peers)+' Anfragen':t.last_delivery_ago>=0?'in 24 Std nichts, zuletzt '+ago(t.last_delivery_ago):'noch nichts abgeholt';
 $('t_blobs').textContent=npN(dy.blobs);$('t_bytes').textContent=fmt(dy.bytes);$('nw_p').textContent=npN(dy.peers);nodeOut();
 const pc=s.limit_bytes>0?Math.round(100*s.used_bytes/s.limit_bytes):-1,of=pc<0?npSz(s.used_bytes):npOf(s.used_bytes,s.limit_bytes);
 $('no_stv').textContent=pc<0?'':pc+' %';$('fill').style.width=Math.max(0,Math.min(100,pc))+'%';
 $('n_stor').textContent=of+(pc<0?'':' · '+pc+' % voll');$('n_blobs').textContent=npN(s.blobs);
 const dw=lastRes&&lastRes.disk_warning;$('no_sts').textContent=dw?'Limit passt nicht auf die Platte':of+', '+npN(s.blobs)+' Blobs';npIc('no_st',dw?'warn':'ok');
 $('a_total').textContent=npN(a.ok_total);$('a_open').textContent=npN(a.wanted)+' / '+npN(a.open);$('a_last').textContent=a.ago<0?'noch keiner':npN(a.last_ok)+' von '+npN(a.last_batch)+' ('+ago(a.ago)+')';
 $('no_anv').textContent=a.wanted?npN(a.wanted):'';
 $('no_ans').textContent=!s.visible||r.state==='aus'?'ausgeschaltet':a.open?'noch '+npN(a.open)+' offen':a.ago<0?'noch nichts gemeldet':'alles gemeldet, zuletzt '+ago(a.ago);
 npIc('no_an',s.visible&&r.state!=='aus'?'ok':'off');
 nodeMesh(s.way);nodeHead();nodeDev()}
/*Abgeben an andere LBRY Oxide, auch wenn der Router zu ist (mesh.rs)*/
function nodeMesh(w){const m=w&&w.mesh,on=!!m&&m.on,ro=$('nr_mesh'),sd=!!w&&w.role==='seed';ro.hidden=!m||!sd&&!(w.role==='plain'&&shareOn());if(ro.hidden)return;
 $('nd_mesh').className='nd '+(on&&m.entered>=m.videos?'ok':on?'warn':'off');$('nv_mesh').textContent=on?(m.entered>=m.videos?'an':'trägt ein …'):!sd?(w.mobile?'erst im WLAN':m.allowed?'nicht nötig':'aus'):!m.asked?'noch nicht gewählt':m.allowed?'nicht nötig':'aus';
 $('ns_mesh').textContent=on?npN(m.entered)+' von '+npN(m.videos)+' Videos eingetragen'+(m.guests?', '+npN(m.guests)+' verbunden':'')+(m.given?', '+npSz(m.given)+' abgegeben':''):''}
/*Stunden und Gegenstellen: nur, solange sie aufgeklappt sind*/
function nodeOut(){const s=cur;if(!s||!$('no_out').open)return;const t=s.traffic;
 const ch=$('chart');ch.textContent='';const mx=Math.max(1,...t.hours.map(h=>h[0]));
 t.hours.forEach((h,i)=>{const b=el('i',h[0]?'':'z');b.style.height=Math.max(3,Math.round(60*h[0]/mx))+'px';b.title=(24-i-1)+' h zurück: '+h[0]+' Blobs, '+fmt(h[1]);ch.appendChild(b)});
 const pl=$('plist');pl.textContent='';
 if(!t.peer_list.length){const tr=el('tr');const td=el('td','mut','noch keine Verbindungen');td.colSpan=5;tr.appendChild(td);pl.appendChild(tr)}
 t.peer_list.forEach(p=>{const tr=el('tr');tr.appendChild(el('td',null,p.ip));
  const tg=el('td'),tn=el('span','tag'+(p.oxide?' o':p.role==='peer'?' p':''),p.oxide?'LBRY Oxide':p.role==='peer'?'Peer':'Scanner');tn.translate=false;tg.appendChild(tn);tr.appendChild(tg);
  if(p.blobs){tr.appendChild(el('td',null,npN(p.blobs)));tr.appendChild(el('td',null,fmt(p.bytes)))}
  else{/*Nichts geholt: sagen, warum*/const w=el('td','mut',p.cut?'abgebrochen':p.missed?'nicht da':p.role==='peer'?'nur gefragt':p.oxide==='feed'?'Feed-Einstieg':p.oxide?'Zensus':'–');w.colSpan=2;tr.appendChild(w)}
  tr.appendChild(el('td',null,ago(p.ago)));pl.appendChild(tr)})}
$('no_out').addEventListener('toggle',nodeOut);
/*„Dieses Gerät“, nach jeder Messung*/
function nodeDev(){const j=lastRes;if(!j)return;const nv=typeof NV!=='undefined'&&NV&&NV.newer,cpu=$('rs_cpu').textContent;
 $('rs_disk').textContent=npOf(j.disk_used,j.disk_total)+', '+npSz(j.disk_avail)+' frei';
 $('no_gev').textContent=npSz(j.rss);$('no_ges').className=nv?'ac':'';
 $('no_ges').textContent=nv?'Neue Version '+NV.version:(/\d/.test(cpu)?'CPU '+cpu+', ':'')+'Version '+j.ver}
nodePaint();
/* ---- Brücke (iroh) ---- */
function brSync(){const sd=$('br_o_seed').checked,sv=$('br_o_dir').checked||$('br_o_onr').checked;const m=!sd&&!sv?'aus':sd&&!sv?'seed':!sd&&sv?'serve':'mix';const e=$('br_mode');if(!e)return;if(document.activeElement!==e)e.value=m;e.querySelector('option[value=mix]').hidden=m!=='mix';
 const n={aus:'Dein Node gibt nur direkt ab, ohne Brücke.',seed:'Dein Node gibt ab, auch ohne offenen Port.',serve:'Seeder melden sich bei dir, deine Brücke liefert ihre Blobs an LBRY-Apps aus.',mix:'Die Einzelschalter passen zu keiner der drei Rollen. Du kannst sie unter „Einzelne Funktionen“ ändern.'};const t=$('br_modenote');if(t)t.textContent=T0(n[m])}
function brPaint(){$('br_seed').hidden=!$('br_o_seed').checked;$('br_onr').hidden=!$('br_o_onr').checked;$('br_srv').hidden=!($('br_o_dir').checked||$('br_o_onr').checked);$('br_adv2').hidden=false;{const no=$('br_srv').hidden&&$('br_onr').hidden;$('br_opno').hidden=!no;$('brtb_op').hidden=no;if(no&&typeof brPane==='function')brPane()}brSync();try{brVis();brTiles()}catch(e){}}
function mbit(k){return k>=1000?(k/1000).toFixed(k>=10000?0:1)+' Mbit/s':k+' kbit/s'}
async function brLine(){const e=$('br_line');if(!e)return;try{const j=await (await fetch('/api/line')).json();
 const b=$('br_meas');b.disabled=!!j.running;
 if(j.running){e.textContent=T0('misst')+' '+T0(j.phase||'')+' …';return}
 if(j.up_kbit||j.down_kbit){e.textContent=T0('Upload')+' '+mbit(j.up_kbit)+' · '+T0('Download')+' '+mbit(j.down_kbit)+(j.at?' ('+new Date(j.at*1000).toLocaleDateString()+')':'')}else e.textContent=T0('noch nicht gemessen');
 if(j.error)e.textContent+=' · '+j.error}catch(x){}}
async function brTab(){const box=$('br_tab');if(!box||box.contains(document.activeElement))return;
 try{const j=await (await fetch('/api/bridge/seeders')).json();const jk=JSON.stringify(j.seeders||[]);if(box.__j===jk)return;box.__j=jk;box.textContent='';
  if(!(j.seeders||[]).length){box.appendChild(el('div','sm mut',T0('Noch kein Seeder verbunden.')));return}
  const t=el('table');t.style.cssText='border-collapse:collapse;font-size:13px;width:100%';
  const hr=el('tr');['ID','Name','Blobs','Heute','Max. Blobs','kbit/s','Sperren',''].forEach(h=>{const c=el('th',null,T0(h));c.style.cssText='text-align:left;padding:4px 6px;white-space:nowrap';hr.appendChild(c)});t.appendChild(hr);
  j.seeders.forEach(x=>{const r=el('tr');const td=n=>{const c=el('td');c.style.cssText='padding:4px 6px;white-space:nowrap';if(n)c.appendChild(n);r.appendChild(c);return c};
   const idc=td(el('span',null,(x.connected?'● ':'○ ')+x.id.slice(0,10)+'…'));idc.title=x.id;idc.style.fontFamily='monospace';
   const mk=(v,w)=>{const i=document.createElement('input');i.value=v==null?'':v;i.style.cssText='width:'+w+';padding:4px;border-radius:8px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';return i};
   const nm=mk(x.name,'110px'),cp=mk(x.cap,'80px'),bw=mk(x.bw,'70px');bw.placeholder=x.eff?String(x.eff):'';bw.title=T0('Gemessen')+': '+mbit(x.peak||0)+' · '+T0('gilt jetzt')+': '+(x.eff?mbit(x.eff):T0('unbegrenzt'));const bl=document.createElement('input');bl.type='checkbox';bl.checked=!!x.blocked;
   td(nm);td(el('span',null,String(x.hashes)));td(el('span',null,fmt(x.bytes_today||0)));td(cp);td(bw);td(bl);
   const b=el('button',null,T0('Seeder speichern'));b.onclick=async()=>{b.disabled=true;try{const q=new URLSearchParams({id:x.id,name:nm.value,cap:cp.value,bw:bw.value,blocked:bl.checked?'1':'0'});const jj=await (await fetch('/api/bridge/seeder?'+q.toString(),{method:'POST'})).json();b.textContent=jj.ok?T0('gespeichert'):(jj.error||'Fehler')}catch(e){b.textContent=T0('Fehler')}finally{b.disabled=false}};td(b);
   t.appendChild(r)});box.appendChild(t)}catch(e){}}
/* Was ist gerade möglich? Eine Zeile je Gerät mit Ampel, Rolle und Klartext. */
async function brCan(st,g,has,lm){const box0=$('br_can');if(!box0)return;const box=document.createElement('div');
 const pm=window.BRPM||null,P=brPoss();let se=[];
 if(st.mode==='serve'){try{se=(await (await fetch('/api/bridge/seeders')).json()).seeders||[]}catch(e){}}
 const on=(k,leg)=>has?g(k)==='1':leg;
 const det=document.createElement('details');det.className='mdet';det.style.marginTop='12px';{const sm=document.createElement('summary');sm.className='sm';const sb=el('b',null,T0('Alle Angaben und Geräte'));sm.appendChild(sb);det.appendChild(sm)}
 const dot=k=>{const d=el('span');d.style.cssText='width:10px;height:10px;border-radius:50%;flex:none;display:inline-block;'+(k==='ok'?'background:var(--ok,#2fb8b0)':k==='warn'?'background:#e3a93f':'border:2px solid var(--mut);box-sizing:border-box');d.setAttribute('aria-hidden','true');return d};

 const row=(ok,who,role,can,why)=>{const r=el('div');r.style.cssText='display:flex;gap:8px;align-items:baseline;flex-wrap:wrap;margin-top:6px;padding:8px 10px;border:1px solid var(--bd);border-radius:10px;background:var(--soft)';
  const d=el('span',null,ok===1?'●':ok===0?'○':'◌');d.style.color=ok===1?'var(--ok,#2fb8b0)':'var(--mut)';r.appendChild(d);
  const w=el('b',null,who);w.style.cssText='font-family:monospace';r.appendChild(w);r.appendChild(el('span','mut',role));
  const c=el('div','sm',can);c.style.cssText='flex-basis:100%';r.appendChild(c);if(why){const y=el('div','sm mut',why);y.style.cssText='flex-basis:100%';r.appendChild(y)}det.appendChild(r)};
 const links=st.links||[];let hk='off',ht,hs='';
 if(st.mode==='serve'){hk='ok';ht=T0('Die Brücke läuft');hs=T0('Verbundene Seeder: ')+(st.seeders||0)}
 else if(st.mode==='seed'){if(st.connected){hk='ok';ht=T0('Alles in Ordnung: LBRY-Apps können deine Blobs holen');hs=T0('Verbunden mit')+' '+links.filter(x=>x.connected).length+' '+T0('von')+' '+links.length+' '+T0('Brücken')}
  else{hk='warn';ht=T0('Noch keine Verbindung zu einer Brücke');hs=T0('Der Node versucht es alle 60 Sekunden.')}}
 else{ht=T0('iroh ist aus');hs=T0('Dein Node nimmt wie bisher am LBRY-Netz teil.')}
 const hero=el('div');hero.style.cssText='display:flex;gap:14px;align-items:center;padding:14px 16px;border-radius:12px;border:1px solid var(--bd);background:'+(hk==='ok'?'rgba(47,184,176,.12)':hk==='warn'?'rgba(227,169,63,.12)':'var(--soft)');
 hero.appendChild(dot(hk));const hc=el('div');hc.appendChild(el('div',null,ht)).style.cssText='font-weight:650';if(hs)hc.appendChild(el('div','sm mut',hs));hero.appendChild(hc);box.appendChild(hero);
 const tl=[];
 if(st.mode==='seed'){
  const up=!!st.connected;
  tl.push([T0('Brücke'),up?'ok':'warn',up?T0('Verbunden'):T0('Verbinde …'),up?T0('Sie kann Blobs bei dir abholen.'):T0('Bis dahin kann niemand über eine Brücke bei dir holen.')]);
  if(st.reach){const r=st.reach;let d;
   if(r.ok)d=T0('Die Brücke erreicht dich von außen auf Port')+' '+r.port+'.';
   else if(r.why==='privat')d=T0('Deine Adresse ist nicht öffentlich (Router mit NAT oder CGNAT)')+'. '+T0('Du bleibst Seeder.');
   else if(r.why==='zu')d=T0('Die Brücke kam nicht durch: Router oder Firewall blockiert Port')+' '+r.port+'. '+T0('Du bleibst Seeder.');
   else d=T0('Prüfung nicht möglich')+': '+(r.why||'');
   tl.push([T0('Von außen erreichbar'),r.ok?'ok':'off',r.ok?T0('Ja'):T0('Nein'),d])}}
 else if(st.mode==='serve'){
  const onr=on('offer_onramp',true),dir=on('offer_dir',true);
  tl.push([T0('Seeder annehmen'),'ok',String(st.seeders||0),T0('Verbundene Seeder: ')+(st.seeders||0)]);
  tl.push([T0('LBRY-Apps bedienen (Onramp)'),onr?'ok':'off',onr?T0('an'):T0('aus'),onr?T0('Blobs der Seeder gehen an LBRY-Apps.'):T0('aus: LBRY-Apps bekommen von dieser Brücke nichts. Schalte „Onramp sein“ ein.')]);
  tl.push([T0('Verzeichnis sein'),dir?'ok':'off',dir?T0('an'):T0('aus'),dir?T0('Andere Nodes können hier nach Brücken und Seedern fragen.'):T0('aus: diese Brücke beantwortet keine Fragen nach Seedern.')])}
 if(pm&&P.router){const pt=[];let pok=false;
  if(pm.v4==='ok'){pok=true;pt.push(T0('IPv4: Der Router hat den Port freigegeben.'))}
  else if(pm.v4==='unwirksam')pt.push(T0('IPv4: Der Router hat die Freigabe angenommen, aber seine Adresse ist nicht öffentlich (DS-Lite oder CGNAT). Über IPv4 kommt von außen nichts an.'));
  else if(pm.v4==='abgelehnt')pt.push(T0('IPv4: Der Router hat die Freigabe abgelehnt.')+(pm.v4_msg?' ('+pm.v4_msg+')':''));
  if(pm.v6==='ok'){pok=true;pt.push(T0('IPv6: Der Router lässt eingehende Verbindungen zu.'))}
  else if(pm.v6==='kein_pinhole')pt.push(T0('IPv6: Der Router kann keine IPv6-Freigabe per Programm. Trage sie im Router von Hand ein (zum Beispiel unter „IPv6 Host Exposure“).'));
  else if(pm.v6==='abgelehnt')pt.push(T0('IPv6: Der Router hat die Freigabe abgelehnt.')+(pm.v6_msg?' ('+pm.v6_msg+')':''));
  tl.push([T0('Port-Freigabe am Router'),pok?'ok':'warn',pok?T0('Freigegeben'):T0('Keine Freigabe'),pt.join(' ')])}
 if(tl.length){const gr=el('div');gr.style.cssText='display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:10px;margin-top:10px';
  tl.forEach(x=>{const c=el('div');c.style.cssText='padding:12px 14px;border:1px solid var(--bd);border-radius:12px;background:var(--soft)';
   const l=el('div','sm mut',x[0]);l.style.cssText='font-size:12px';c.appendChild(l);
   const v=el('div');v.style.cssText='display:flex;align-items:center;gap:8px;font-weight:650;margin-top:4px';v.appendChild(dot(x[1]));v.appendChild(el('span',null,x[2]));c.appendChild(v);
   const d=el('div','sm mut',x[3]);d.style.cssText='margin-top:4px;font-size:13px';c.appendChild(d);gr.appendChild(c)});det.appendChild(gr)}
 if(st.mode==='serve'||st.mode==='seed'){const head=el('div','sm mut',T0('Geräte'));head.style.cssText='margin-top:14px;font-weight:600';det.appendChild(head)}
 if(st.mode==='serve'){
  if(!se.length)det.appendChild(el('div','sm mut',T0('Noch kein Seeder verbunden.')));
  se.forEach(x=>{const why=[];let ok=x.connected?1:0;let can=x.connected?T0('Liefert Blobs an die Brücke (') + x.hashes+T0(' gemeldet).'):T0('Nicht verbunden: die Brücke kann von hier nichts holen.');
   if(x.blocked){ok=0;can=T0('Gesperrt: die Brücke holt nichts von diesem Seeder.');why.push(T0('Von dir gesperrt oder wegen Fehlern ausgeschlossen.'))}
   if(x.strikes>0)why.push(T0('Fehlpunkte: ')+x.strikes+' / 5 ('+T0('nur falsche Daten zählen')+')');
   if(x.cap!=null)why.push(T0('Höchstens ')+x.cap+T0(' Blobs erlaubt.'));
   if(x.eff)why.push(T0('Geschwindigkeit begrenzt auf ')+mbit(x.eff)+'.');
   row(ok,x.id.slice(0,12)+'…',x.name?'('+x.name+')':T0('Seeder'),can,why.join(' '))})}
 else if(st.mode==='seed'){
  const ls=st.links||[];if(!ls.length)det.appendChild(el('div','sm mut',T0('Noch keine Brücke gefunden.')));
  ls.forEach(x=>row(x.connected?1:0,x.id.slice(0,12)+'…',T0('Brücke'),x.connected?T0('Verbunden: sie kann Blobs bei mir abholen und an LBRY-Apps ausliefern.'):T0('Verbinde …: bis dahin kann niemand über diese Brücke bei mir holen.'),''))}
 
 if(st.mode==='serve'||st.mode==='seed'){const w=el('div','sm mut',T0('Ob eine Verbindung direkt oder über ein Relay läuft, zeigt diese Version noch nicht an.'));w.style.cssText='margin-top:8px';det.appendChild(w)}


 // ---- A: Weg der Daten, C: Checkliste + Wochenbilanz ----
 {const stt=st.stats||{},up=!!st.connected;const agoS=s=>s<90?s+' s':s<5400?Math.round(s/60)+' Min':s<172800?Math.round(s/3600)+' Std':Math.round(s/86400)+' T';
  const lastTxt=stt.last_get>=0?T0('vor')+' '+agoS(stt.last_get):T0('noch keiner seit dem Start');
  const nd=(ic,t,sub,on)=>{const n=el('div');n.style.cssText='flex:1 1 130px;min-width:120px;padding:12px;border-radius:14px;text-align:center;border:2px solid '+(on?'var(--ok,#2fb8b0)':'var(--bd)')+';background:'+(on?'rgba(47,184,176,.12)':'var(--soft)');
   const i=el('div',null,ic);i.style.cssText='font-size:28px';n.appendChild(i);const b=el('div',null,t);b.style.cssText='font-weight:650';n.appendChild(b);const u=el('div','sm mut',sub);u.style.cssText='font-size:12px;margin-top:2px';n.appendChild(u);return n};
  const ln=(t,sub,solid,on)=>{const l=el('div');l.style.cssText='flex:1 1 70px;min-width:64px;text-align:center;align-self:center;font-size:12px';
   const a1=el('div',null,t);a1.style.cssText='font-weight:650;color:'+(on?'var(--ok,#2fb8b0)':'var(--mut)');l.appendChild(a1);
   const bar=el('div');bar.style.cssText='border-top:4px '+(solid?'solid':'dashed')+' '+(on?'var(--ok,#2fb8b0)':'var(--bd)')+';margin:5px 0';l.appendChild(bar);
   const c1=el('div','mut',sub);l.appendChild(c1);return l};
  const stile=(k,v,sub)=>{const c=el('div');c.style.cssText='flex:1 1 150px;padding:10px 12px;border-radius:12px;background:var(--soft);border:1px solid var(--bd)';const a1=el('div','sm mut',k);a1.style.cssText='font-size:12px';c.appendChild(a1);const b1=el('div',null,v);b1.style.cssText='font-weight:700;font-size:18px';c.appendChild(b1);if(sub){const d1=el('div','sm mut',sub);d1.style.cssText='font-size:12px';c.appendChild(d1)}return c};
  if(st.mode==='seed'||st.mode==='serve'){
   const fl=el('div');fl.style.cssText='display:flex;align-items:stretch;flex-wrap:wrap;gap:6px;margin-top:14px';
   const tiles=el('div');tiles.style.cssText='display:flex;gap:10px;flex-wrap:wrap;margin-top:12px';
   if(st.mode==='seed'){
    fl.appendChild(nd('📱',T0('Du (Seeder)'),(stt.offered||0)+' '+T0('Blobs im Angebot'),true));
    fl.appendChild(ln(up?T0('verbunden'):T0('verbinde …'),(links.filter(x=>x.connected).length)+' / '+links.length,up,up));
    fl.appendChild(nd('🌉',T0('Brücke'),up&&st.bridge?st.bridge.slice(0,10)+'…':T0('wird gesucht'),up));
    fl.appendChild(ln(T0('LBRY-Apps'),stt.last_get>=0?T0('zuletzt')+' '+lastTxt.replace(T0('vor')+' ',''):'',false,stt.last_get>=0&&stt.last_get<600));
    fl.appendChild(nd('🖥️',T0('LBRY-Nutzer'),T0('Desktop-App, LBRY-Netz'),false));
    tiles.appendChild(stile(T0('Heute weitergegeben'),fmt(stt.today||0),stt.limit?T0('von')+' '+fmt(stt.limit)+' '+T0('Tageslimit'):T0('ohne Tageslimit')));
    tiles.appendChild(stile(T0('Letzter Abruf'),lastTxt,''));
    tiles.appendChild(stile(T0('Blobs im Angebot'),String(stt.offered||0),T0('der Brücke gemeldet')))}
   else{
    const onr=on('offer_onramp',true);
    fl.appendChild(nd('📱',T0('Seeder'),(st.seeders||0)+' '+T0('verbunden'),(st.seeders||0)>0));
    fl.appendChild(ln(T0('melden Blobs'),String(st.hashes||0)+' Hashes',true,(st.seeders||0)>0));
    fl.appendChild(nd('🌉',T0('Du (Brücke)'),T0('öffentliche Adresse'),true));
    fl.appendChild(ln(T0('LBRY-Apps'),onr?T0('werden bedient'):T0('aus'),false,onr));
    fl.appendChild(nd('🖥️',T0('LBRY-Nutzer'),T0('Desktop-App, LBRY-Netz'),false));
    tiles.appendChild(stile(T0('Seeder'),String(st.seeders||0),T0('gerade verbunden')));
    tiles.appendChild(stile(T0('Im LBRY-Netz angekündigt'),String(st.hashes||0),T0('Beschreibung + erster Blob je Stream')));
    tiles.appendChild(stile(T0('LBRY-Apps'),onr?T0('an'):T0('aus'),''))}
   box.appendChild(fl);box.appendChild(tiles);
   // C: Checkliste
   const cl=el('div');cl.style.cssText='margin-top:14px';const ch=el('div','sm mut',T0('So weit bist du'));ch.style.cssText='font-weight:600';cl.appendChild(ch);
   const step=(k,t,d,r)=>{const w=el('div');w.style.cssText='display:flex;gap:10px;align-items:flex-start;margin-top:6px;padding:9px 11px;border-radius:12px;background:var(--soft);border:1px solid var(--bd)';
    const c=el('div',null,k==='ok'?'✓':k==='warn'?'!':'–');c.style.cssText='flex:none;width:26px;height:26px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-weight:700;color:#fff;background:'+(k==='ok'?'var(--ok,#2fb8b0)':k==='warn'?'#e3a93f':'var(--mut)');w.appendChild(c);
    const m=el('div');m.style.cssText='flex:1';const a1=el('div',null,t);a1.style.cssText='font-weight:650';m.appendChild(a1);const b1=el('div','sm mut',d);b1.style.cssText='font-size:13px';m.appendChild(b1);w.appendChild(m);
    const rr=el('div',null,r);rr.style.cssText='font-size:13px;font-weight:700;white-space:nowrap;color:'+(k==='ok'?'var(--ok,#2fb8b0)':k==='warn'?'#c98515':'var(--mut)');w.appendChild(rr);cl.appendChild(w)};
   if(st.mode==='seed'){
    step(up?'ok':'warn',T0('Mit einer Brücke verbunden'),up?T0('Sie holt Blobs bei dir ab.'):T0('Der Node versucht es alle 60 Sekunden.'),up?T0('fertig'):T0('läuft'));
    step(up&&(stt.offered||0)>0?'ok':(up?'warn':'off'),T0('Brücke kennt dein Angebot'),(stt.offered||0)>0?(stt.offered+' '+T0('Blobs gemeldet. Im LBRY-Netz stehen nur Beschreibung und erster Blob jedes Streams.')):T0('Dein Angebot ist leer: es gibt nichts zu melden.'),up&&(stt.offered||0)>0?T0('fertig'):(up?T0('leer'):'–'));
    step(up?'ok':'off',T0('Direkter Weg über iroh'),up?T0('iroh baut die Verbindung selbst auf, auch hinter NAT und CGNAT (Hole-Punching, sonst über ein Relay). Ob direkt oder Relay, zeigt diese Version noch nicht an.'):T0('Sobald die Brücke verbunden ist, sucht iroh den besten Weg selbst.'),up?T0('ja'):'–');
    step(stt.last_get>=0&&stt.last_get<600?'ok':'off',T0('LBRY-Apps laden bei dir'),stt.last_get>=0?T0('Letzter Abruf')+' '+lastTxt+'.':T0('Seit dem Start hat noch niemand bei dir geholt.'),stt.last_get>=0&&stt.last_get<600?T0('aktiv'):T0('wartet'))}
   else{
    const onr=on('offer_onramp',true),dir=on('offer_dir',true);
    step('ok',T0('Läuft als Brücke'),T0('Deine Adresse ist öffentlich, Seeder können sich verbinden.'),T0('fertig'));
    step((st.seeders||0)>0?'ok':'warn',T0('Seeder verbunden'),(st.seeders||0)>0?(st.seeders+' '+T0('Seeder verbunden')+', '+(st.hashes||0)+' '+T0('Hashes im LBRY-Netz angekündigt.')):T0('Noch kein Seeder hat sich gemeldet.'),(st.seeders||0)>0?T0('fertig'):T0('wartet'));
    step(onr?'ok':'warn',T0('LBRY-Apps bedienen'),onr?T0('Blobs der Seeder gehen an LBRY-Apps.'):T0('Aus: LBRY-Apps bekommen nichts. Schalte „Onramp sein“ ein.'),onr?T0('an'):T0('aus'));
    step(dir?'ok':'off',T0('Verzeichnis sein'),dir?T0('Andere Nodes können hier nach Seedern fragen.'):T0('Aus: diese Brücke beantwortet keine Fragen nach Seedern.'),dir?T0('an'):T0('aus'))}
   box.appendChild(cl);
   if(st.mode==='seed'&&Array.isArray(stt.week)){const mx=Math.max(1,...stt.week),wk=stt.week.reduce((a,b)=>a+b,0);
    const sp=el('div');sp.style.cssText='margin-top:14px';const sh=el('div','sm mut',T0('Weitergegeben in 7 Tagen')+': '+fmt(wk));sh.style.cssText='font-weight:600';sp.appendChild(sh);
    const bars=el('div');bars.style.cssText='display:flex;align-items:flex-end;gap:6px;height:64px;margin-top:6px';
    stt.week.forEach((v,ix)=>{const bb=el('div');bb.title=fmt(v);bb.style.cssText='flex:1;border-radius:4px 4px 0 0;min-height:3px;height:'+Math.max(4,Math.round(v/mx*100))+'%;background:'+(ix===6?'var(--accent,#2f7fe0)':'var(--ok,#2fb8b0)');bars.appendChild(bb)});sp.appendChild(bars);
    const dl=el('div');dl.style.cssText='display:flex;gap:6px;font-size:11px;margin-top:2px';const dn=['So','Mo','Di','Mi','Do','Fr','Sa'];stt.week.forEach((v,ix)=>{const d=new Date(Date.now()-(6-ix)*86400000);const x=el('span','mut',ix===6?T0('Heute'):dn[d.getDay()]);x.style.cssText='flex:1;text-align:center';dl.appendChild(x)});sp.appendChild(dl);box.appendChild(sp)}}
  // Was ist möglich? (automatisch erkannt)
  {const P=brPoss();const rec=el('div','sm');rec.style.cssText='margin-top:12px;padding:10px 12px;border-radius:12px;background:rgba(227,169,63,.10);border:1px solid rgba(227,169,63,.35);font-size:13px';
   const want=P.serve?T0('Dein Node ist von außen erreichbar: Er kann direkt abgeben.'):T0('Von außen kommt niemand zu dir durch. Als Seeder gibst du trotzdem ab.');
   const cur=st.mode==='serve'?'Brücke':st.mode==='seed'?'Seeder':'aus';
   rec.textContent='💡 '+want+' '+T0('Aktuell')+': '+T0(cur)+'.'+((st.mode==='off'||!st.mode)?' '+T0('Empfehlung')+': '+T0('Seeder')+' '+T0('(unter Einstellungen wählen)')+'.':'');
   box.appendChild(rec)}
  box.appendChild(det)}
 {const od=box0.querySelector('details.mdet');if(od&&od.open)det.open=true}
 const hh=box.innerHTML;if(box0.__h!==hh){box0.__h=hh;box0.replaceChildren(...box.childNodes)}}
function brPoss(){const st=window.BRST||{},pm=window.BRPM||null,cp=window.BRCAP;
 return{serve:st.mode==='serve'||(cp?!!cp.serve.ok:st.mode==='serve'||!!(pm&&(pm.local_public||pm.v4==='ok'))||!!(st.reach&&st.reach.ok)),
  router:!!pm&&pm.v4!=='aus'&&pm.v4!=='suche'&&((!!pm.v4&&pm.v4!=='kein_router')||(!!pm.v6&&pm.v6!=='kein_router'))}}
function brVis(){const e=$('br_mode');if(!e)return;const v=e.value,P=brPoss();const sh=(i,b)=>{$(i).style.display=b?'block':'none'};
 sh('brl_pm',P.router);sh('brl_seed',v==='mix');sh('brl_dir',v==='serve'||v==='mix');sh('brl_onr',v==='serve'||v==='mix');
 $('br_adv1').hidden=!['brl_pm','brl_seed','brl_dir','brl_onr'].some(i=>$(i).style.display!=='none')}
function brTiles(){const box=$('br_roles'),e=$('br_mode');if(!box||!e)return;const v=e.value,P=brPoss();
 const defs=[['aus',T0('Nur direkt'),T0('Ohne Brücke. Geht nur mit offenem Port.')],['seed',T0('Seeder'),T0('Geht auch ohne offenen Port.')]];
 if(P.serve||v==='serve')defs.push(['serve',T0('Brücke'),T0('Freiwillig: Ich reiche auch Daten anderer weiter.')]);
 const sig=v+'|'+defs.length;if(box.__s===sig)return;box.__s=sig;
 box.textContent='';const lb=el('div','sm mut',T0('Deine Rolle'));lb.style.cssText='font-weight:600;margin-bottom:6px';box.appendChild(lb);
 const gr=el('div');gr.style.cssText='display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:10px';
 defs.forEach(([k,t,d])=>{const b=document.createElement('button');b.type='button';const sel=v===k;
  b.style.cssText='text-align:left;padding:12px 14px;border-radius:12px;cursor:pointer;color:var(--fg);font:inherit;min-height:44px;'+(sel?'border:2px solid var(--ok,#2fb8b0);background:rgba(47,184,176,.12)':'border:1px solid var(--bd);background:var(--soft)');
  b.setAttribute('aria-pressed',sel?'true':'false');
  const h=el('div',null,t);h.style.cssText='font-weight:650';b.appendChild(h);const x=el('div','sm mut',d);x.style.cssText='margin-top:4px;font-size:13px';b.appendChild(x);
  b.onclick=()=>{e.value=k;e.onchange&&e.onchange();window.brRoleApply&&brRoleApply(k)};gr.appendChild(b)});
 box.appendChild(gr);
 if(v==='mix'){const n=el('div','sm mut',T0('Deine Einzelschalter passen zu keiner Rolle. Du kannst sie unter „Weitere Optionen“ ändern.'));n.style.cssText='margin-top:6px';box.appendChild(n)}
 else if(!P.serve){const n=el('div','sm mut',T0('Der Betrieb als Brücke braucht eine öffentliche Adresse und ist hier nicht möglich.'));n.style.cssText='margin-top:6px;font-size:13px';box.appendChild(n)}}
/*ROLEAPPLY-V1*/window.brRoleApply=function(k){const m=document.getElementById('br_msg'),T=x=>window.tr?window.tr(x):x;
 const b=k==='serve'?{offer_seed:'0',offer_dir:'1',offer_onramp:'1'}:k==='seed'?{offer_seed:'1',offer_dir:'0',offer_onramp:'0'}:{offer_seed:'0',offer_dir:'0',offer_onramp:'0'};
 if(m)m.textContent=T('Rolle wird umgeschaltet …');
 fetch('/api/settings',{method:'POST',body:JSON.stringify(b)}).then(x=>x.json()).then(()=>{window.BRDIRTY=0;[2500,6000].forEach(t=>setTimeout(()=>{try{brLoad()}catch(e){}if(m&&t===6000)m.textContent=T('Jetzt aktiv')+': '+({serve:T('Brücke'),seed:T('Seeder')}[k]||T('Nur direkt'))},t))}).catch(()=>{if(m)m.textContent=T('Umschalten fehlgeschlagen.')})};
async function brLoad(){if(!$('br_card'))return;
 try{const [st,se,pm,cp]=await Promise.all([fetch('/api/bridge').then(r=>r.json()),fetch('/api/settings').then(r=>r.json()),fetch('/api/portmap').then(r=>r.json()).catch(()=>null),fetch('/api/capabilities').then(r=>r.json()).catch(()=>null)]);
  window.BRST=st;window.BRPM=pm;window.BRCAP=cp;
  if(!st.available){$('br_na').hidden=false;$('br_body').hidden=true;return}
  $('br_na').hidden=true;$('br_body').hidden=false;
  const g=k=>{const x=((se&&se.settings)||[]).find(y=>y.key===k);return x?(x.value!==''&&x.value!=null?x.value:x.default):''};
  const lm=g('bridge_mode'),has=['offer_seed','offer_dir','offer_onramp'].some(k=>g(k)!=='');
  const on=(k,leg)=>has?g(k)==='1':leg;
  [['br_o_seed','offer_seed',lm==='seed'],['br_o_dir','offer_dir',lm==='serve'],['br_o_onr','offer_onramp',lm==='serve']].forEach(([i,k,l])=>{if(!window.BRDIRTY&&document.activeElement!==$(i))$(i).checked=on(k,l)});
  if(!window.BRDIRTY&&document.activeElement!==$('br_o_pm'))$('br_o_pm').checked=g('portmap')!=='0';
  if(!window.BRDIRTY&&document.activeElement!==$('br_omb'))$('br_omb').value=g('onramp_mb_day')||'20480';
  [['br_bwp','bridge_bw_pct','0'],['br_sbwp','bridge_seed_bw_pct','0'],['br_ms','bridge_max_seeders','256'],['br_cap','bridge_cap_hashes','1000000'],['br_bw','bridge_bw_kbit','0'],['br_sbw','bridge_seed_bw_kbit','0']].forEach(([i,k,d])=>{if(!window.BRDIRTY&&document.activeElement!==$(i)){const v=g(k)||d;/*20000 war die alte Voreinstellung*/$(i).value=k==='bridge_cap_hashes'&&v==='20000'?d:v}});
  [['br_keep','onramp_keep','0'],['br_cdays','onramp_cache_days','7'],['br_cgb','onramp_cache_gb','20']].forEach(([i,k,d])=>{if(!window.BRDIRTY&&document.activeElement!==$(i))$(i).value=g(k)!==''?g(k):d});
  if(st.cache&&$('br_cinfo'))$('br_cinfo').textContent='Im Zwischenspeicher: '+st.cache.files+' Blobs, '+fmt(st.cache.bytes);
  if(st.mode==='serve')brTab();
  if(!window.BRDIRTY&&document.activeElement!==$('br_id'))$('br_id').value=g('bridge_id')||'';
  if(document.activeElement!==$('br_mb'))$('br_mb').value=g('seed_mb_day')||'2048';
  if(document.activeElement!==$('br_scope'))$('br_scope').value=g('seed_scope')||'angeboten';
  brCan(st,g,has,lm)
  brPaint();
  const box0=$('br_stat'),box=document.createElement('div');
  const row=(k,v,cls)=>{const d=el('div');d.appendChild(el('span','mut',T0(k)+': '));const b=el('b',cls||null,v);d.appendChild(b);box.appendChild(d);return b};
  if(st.mode==='serve'){row('Status',T0('läuft als Brücke'));row('Angemeldete Seeder',String(st.seeders));if(st.videos)row('Angebotene Videos',String(st.videos));if(st.hashes||!st.videos)row('Angebotene Blobs',String(st.hashes));
   const b=row('Brücken-ID',st.id);b.style.cssText='font-family:monospace;word-break:break-all;user-select:all'}
  else if(st.mode==='seed'){row('Status',st.connected?T0('mit der Brücke verbunden'):T0('verbinde …'));const b=row('Eigene ID',st.id);b.style.cssText='font-family:monospace;word-break:break-all'}
  else row('Status',T0('aus'))
  if(st.mode==='seed'&&Array.isArray(st.links)&&st.links.length){row('Verbindungen',st.links.filter(x=>x.connected).length+' / '+st.links.length)}
  if(Array.isArray(st.found)&&st.found.length){box.appendChild(el('div','mut',T0('Gefundene Brücken')+':'));st.found.forEach(f=>{const d=el('div');d.style.cssText='font-family:monospace;word-break:break-all;font-size:12px';d.textContent=f.id.slice(0,16)+'… '+(f.addr||T0('manuell'))+(f.ms?' · '+f.ms+' ms':'')+((st.links||[]).some(l=>l.id===f.id&&l.connected)?' ●':'');box.appendChild(d)})}
  const hs=box.innerHTML;if(box0.__h!==hs){box0.__h=hs;box0.replaceChildren(...box.childNodes)}
 }catch(e){}}
(function(){const bar=$('rf_tabs');if(!bar)return;
 function show(p){let l=p||'ue';try{if(!p)l=localStorage.getItem('rf_pane')||'ue'}catch(e){}
  bar.querySelectorAll('.brtb').forEach(b=>b.classList.toggle('on',b.dataset.rp===l));
  document.querySelectorAll('#rn [data-rp]:not(.brtb)').forEach(d=>{d.hidden=d.dataset.rp!==l});
  if(p){try{localStorage.setItem('rf_pane',p)}catch(e){}}}
 bar.onclick=e=>{const b=e.target.closest('.brtb');if(b)show(b.dataset.rp)};show()})();
(function(){const bar=$('br_tabs');if(!bar)return;
 function show(p){let l='nz';try{l=p||localStorage.getItem('br_pane')||'nz'}catch(e){}if(l==='ue')l='nz';
  if(l==='op'&&$('brtb_op').hidden)l='ue';
  bar.querySelectorAll('.brtb').forEach(b=>b.classList.toggle('on',b.dataset.bp===l));
  document.querySelectorAll('#br_body [data-bp]:not(.brtb)').forEach(d=>{d.hidden=d.dataset.bp!==l});
  $('br_savebar').style.display=(l==='ei'||l==='op')?'flex':'none';
  if(p){try{localStorage.setItem('br_pane',p)}catch(e){}}}
 bar.onclick=e=>{const b=e.target.closest('.brtb');if(b)show(b.dataset.bp)};
 window.brPane=()=>show();show();})();
/* Reiter „Netz“: Brückensuche und Zähler. Die Szene darüber (SCENE-V1) zeigt die Live-Werte. */
(function(){if(!$('nz_found'))return;const wd=()=>/^direct/.test((window.szWay?szWay():{}).giving||'');
 let live=true,last={mode:'?'};
 try{if(!localStorage.getItem('nz_info_seen')){$('nz_info').classList.remove('shut');$('nz_ih').setAttribute('aria-expanded','true');localStorage.setItem('nz_info_seen','1')}}catch(e){}
 const ih=$('nz_ih');const tg=()=>{const o=$('nz_info').classList.toggle('shut');ih.setAttribute('aria-expanded',o?'false':'true')};
 ih.onclick=tg;ih.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();tg()}};
 async function load(){
  let st=null,se=[];
  try{st=await (await fetch('/api/bridge')).json()}catch(e){}
  if(st&&st.available&&(!st.mode||st.mode==='off')&&window.szHeld&&window.szHeld())return;
  if(!st||!st.available||!st.mode||st.mode==='off'){$('nz_strip').hidden=true;$('nz_found').hidden=true;$('nz_s1').textContent='';$('nz_s2').textContent='';return}
  if(st.mode==='serve'){try{se=(await (await fetch('/api/bridge/seeders')).json()).seeders||[]}catch(e){}}
  last={mode:st.mode,st,se};paint()}
 function paint(){
  const {mode,st,se}=last;
  const pk=JSON.stringify([mode,(se||[]).map(x=>[x.id,x.connected,x.hashes]),st&&st.links,st&&st.found,st&&st.stats&&st.stats.offered]);if(paint._k===pk&&!$('nz_found').hidden)return;paint._k=pk;
  $('nz_found').hidden=false;$('nz_strip').hidden=false;
  if(mode==='serve'){
   const con=se.filter(x=>x.connected).length,hs=se.filter(x=>x.connected).reduce((n,x)=>n+(x.videos!=null?x.videos:x.hashes||0),0),vd=se.some(x=>x.connected&&x.videos!=null);
   $('nz_s1').innerHTML='';$('nz_s1').append(el('b',null,con+' '+T0('von')+' '+se.length),document.createTextNode(' '+T0('Seedern verbunden')));
   $('nz_s2').innerHTML='';$('nz_s2').append(el('b',null,String(hs)),document.createTextNode(' '+T0(vd?'Videos':'Teile')));
  }else{
   const links=st.links||[],con=links.filter(x=>x.connected).length,s=st.stats||{};
   $('nz_s1').innerHTML='';if(wd())$('nz_s1').append(el('b',null,T0('Direkt')),document.createTextNode(', '+T0('ohne Brücke')));else $('nz_s1').append(el('b',null,con+' '+T0('von')+' '+links.length),document.createTextNode(' '+T0('Brücken verbunden')));
   $('nz_s2').innerHTML='';$('nz_s2').append(el('b',null,String(s.videos||s.offered||0)),document.createTextNode(' '+T0(s.videos?'Videos angeboten':'Teile angeboten')));
  }
  fillFound(st)}
 function fillFound(st){const f=$('nz_found');const seedm=last.mode!=='serve';
  if(!f.dataset.init){f.dataset.init='1';f.textContent='';
   const hd=el('div','nz-fh');hd.appendChild(el('b',null,T0('Brücke finden')));const go=el('button','alt',T0('Jetzt suchen'));go.type='button';go.id='nz_fgo';hd.appendChild(go);f.appendChild(hd);
   f.appendChild(el('div','sm mut','')).id='nz_fs';f.appendChild(el('div',null,'')).id='nz_fl';
   const fm=el('div','nz-fm');fm.id='nz_fm';fm.appendChild(el('div','sm mut',T0('Du kennst eine Brücke? Trage ihre ID ein (64 Zeichen).')));fm.appendChild(el('div','sm mut',T0('Mit @IP:Port dahinter klappt es auch ohne die n0-Server, zum Beispiel ID@203.0.113.5:7843.')));
   const inp=el('input');inp.id='nz_fid';inp.type='text';inp.maxLength=120;inp.autocomplete='off';inp.spellcheck=false;inp.placeholder=T0('Brücken-ID oder ID@IP:Port');fm.appendChild(inp);
   const ad=el('button','alt',T0('Fest eintragen'));ad.type='button';ad.id='nz_fadd';ad.style.marginTop='6px';fm.appendChild(ad);fm.appendChild(el('div','sm mut','')).id='nz_fmsg';f.appendChild(fm);
   const setId=async id=>{if(!live)return;const m=$('nz_fmsg');m.textContent='…';try{const j=await (await fetch('/api/settings',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({bridge_id:id,seed_way:id?'bridge':'auto'})})).json();m.textContent=j.ok===false||j.error?(j.error||T0('Fehler')):T0('Gespeichert. Gilt in wenigen Sekunden.')}catch(e){m.textContent=T0('nicht erreichbar')}};
   ad.onclick=()=>setId($('nz_fid').value.trim().toLowerCase());f._set=setId;
   go.onclick=async()=>{if(!live)return;go.disabled=true;const t0=go.textContent;go.textContent=T0('Suche …');try{await fetch('/api/bridge/rescan',{method:'POST'})}catch(e){}
    setTimeout(load,4000);setTimeout(load,12000);setTimeout(()=>{go.disabled=false;go.textContent=t0},8000)}}
  $('nz_fgo').hidden=!seedm;$('nz_fm').hidden=!seedm;
  const links=(st&&st.links)||[],arr=(st&&st.found)||[],con=links.filter(x=>x.connected).length;
  $('nz_fs').textContent=seedm&&wd()?T0('Du gibst direkt ab und brauchst gerade keine Brücke.'):seedm?(con+' '+T0('von')+' 3 '+T0('Brücken verbunden')+' · '+T0('Der Node sucht von selbst, etwa jede Minute.')):T0('Andere Brücken, die dein Node im Netz gefunden hat.');
  const L=$('nz_fl');L.textContent='';
  if(!arr.length){L.appendChild(el('div','sm mut',T0('Noch keine Brücke gefunden.')));return}
  arr.slice(0,10).forEach(x=>{const r=el('div','r');const c=links.some(l=>l.id===x.id&&l.connected);r.appendChild(el('span',null,c?'●':'○'));const n=el('span',null,x.id.slice(0,12)+'…');n.style.fontFamily='monospace';r.appendChild(n);
   r.appendChild(el('span','mut',(x.addr?T0('gefunden'):T0('manuell'))+(x.ms?' · '+x.ms+' ms':'')));
   if(seedm&&!c){const pk=el('button','alt',T0('Fest wählen'));pk.type='button';pk.onclick=()=>{$('nz_fid').value=x.id;$('nz_found')._set(x.id)};r.appendChild(pk)}
   L.appendChild(r)})}
 load();setInterval(()=>{if(document.visibilityState==='visible'&&$('nz_strip').parentNode.offsetParent)load()},4000);
 const b=document.querySelector('#br_tabs [data-bp=nz]');if(b)b.addEventListener('click',()=>setTimeout(load,50));
})();
(function(){if(!$('br_card'))return;$('br_meas').onclick=async()=>{await fetch('/api/line/measure',{method:'POST'});brLine();const t=setInterval(async()=>{await brLine();if(!$('br_meas').disabled)clearInterval(t)},3000)};brLine();['br_o_seed','br_o_dir','br_o_onr'].forEach(i=>$(i).onchange=brPaint);$('br_mode').onchange=()=>{const v=$('br_mode').value;if(v==='mix')return;window.BRDIRTY=1;const set=(i,b)=>{$(i).checked=b};set('br_o_seed',v==='seed');set('br_o_dir',v==='serve');set('br_o_onr',v==='serve');brPaint();if(v==='seed'||v==='aus'){const cur=(window.BRST&&window.BRST.mode)||'off';if((v==='aus'?'off':v)===cur){window.BRDIRTY=0;return}const g=$('br_go');if(g&&!g.disabled&&g.onclick)g.onclick()}};
 $('br_card').addEventListener('input',()=>{window.BRDIRTY=1});$('br_card').addEventListener('change',()=>{window.BRDIRTY=1});
 $('br_go').onclick=async()=>{const m=$('br_msg'),sd=$('br_o_seed').checked;const B=x=>x?'1':'0';const body={offer_seed:B(sd),offer_dir:B($('br_o_dir').checked),offer_onramp:B($('br_o_onr').checked),portmap:B($('br_o_pm').checked),onramp_mb_day:String(Math.max(0,parseInt($('br_omb').value,10)||0)),onramp_keep:$('br_keep').value,onramp_cache_days:String(Math.max(0,parseInt($('br_cdays').value,10)||0)),onramp_cache_gb:String(Math.max(0,parseInt($('br_cgb').value,10)||0)),bridge_max_seeders:String(Math.max(1,parseInt($('br_ms').value,10)||256)),bridge_cap_hashes:String(Math.max(1,parseInt($('br_cap').value,10)||20000)),bridge_bw_pct:$('br_bwp').value,bridge_seed_bw_pct:$('br_sbwp').value,bridge_bw_kbit:String(Math.max(0,parseInt($('br_bw').value,10)||0)),bridge_seed_bw_kbit:String(Math.max(0,parseInt($('br_sbw').value,10)||0))};
  body.seed_scope=$('br_scope').value;
  if(sd){const id=$('br_id').value.trim().toLowerCase();if(id&&!/^[0-9a-f]{64}$/.test(id)){m.textContent=T0('Die ID hat 64 Zeichen (0-9, a-f)');return}body.bridge_id=id;body.seed_mb_day=String(Math.max(0,parseInt($('br_mb').value,10)||0))}
  m.textContent=T0('speichere …');$('br_go').disabled=true;
  try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify(body)})).json();m.textContent=j.ok?T0('gespeichert, wird umgeschaltet'):(j.error||'Fehler');if(j.ok){window.BRDIRTY=0;[1500,4000,8000].forEach(t=>setTimeout(()=>{try{brLoad()}catch(e){}},t))}}catch(e){m.textContent=T0('nicht erreichbar')}finally{$('br_go').disabled=false}};
 brLoad();setInterval(()=>{if(document.visibilityState==='visible'&&$('br_card').offsetParent)brLoad()},8000)})();
/* Kopfzeile: Abmelden / Anmelden. Abmelden sperrt das Wallet und blendet Kanal, Abos, Hochladen und Wallet in dieser Oberfläche aus. Der Node läuft weiter. */
(function(){const b=$('top_lg');if(!b||(typeof GUEST!=='undefined'&&GUEST))return;let ex=false;
 function paint(){if(!ex){b.hidden=true;return}b.hidden=false;const lo=loOn();b.textContent=T0(lo?'Anmelden':'Abmelden');b.title=T0(lo?'Mit dem Passwort anmelden':'Abmelden: Kanal ausblenden und Wallet sperren, der Node läuft weiter')}
 async function pull(){try{const w=await (await fetch('/api/wallet/state')).json();ex=!!(w&&w.exists);paint()}catch(e){}}
 window.topLgPull=pull;
 b.onclick=e=>{e.stopPropagation();if(loOn())loLogin();else loOut()};
 pull();setInterval(qi(()=>{if(document.visibilityState==='visible')pull()}),10000)})();
/* Start-Seite: iroh an/aus. Schreibt nur die Einstellungen; wirkt nach dem Neustart des Nodes. */
(function(){const sw=$('node_sw');if(!sw)return;const tsw=$('top_sw');
 if(typeof GUEST!=='undefined'&&GUEST){sw.hidden=true;return}
 let on=true,busy=false;
 function paint(){sw.textContent=T0(on?'An':'Aus');sw.setAttribute('aria-checked',on?'true':'false');NODEON=on;nodeHead();if(tsw){tsw.setAttribute('aria-checked',on?'true':'false');tsw.classList.remove('arm');tsw.title=T0(on?'Node ist an, zum Ausschalten tippen':'Node ist aus, zum Einschalten tippen')}}
 async function pull(){if(busy)return;try{const se=await (await fetch('/api/settings')).json();const x=((se&&se.settings)||[]).find(y=>y.key==='node_on');const v=x?(x.value!==''&&x.value!=null?x.value:x.default):'1';const n=v!=='0';if(n!==on||sw.textContent==='…'){on=n;paint()}}catch(e){}}
 const flip=async()=>{if(busy)return;busy=true;sw.disabled=true;if(tsw)tsw.disabled=true;const want=!on;
  try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({node_on:want?'1':'0'})})).json();if(j.ok){on=want;try{localStorage.setItem('node_on',want?'1':'0')}catch(e){}}}catch(e){}
  busy=false;sw.disabled=false;if(tsw)tsw.disabled=false;paint()};
 sw.onclick=flip;let arm=0;
 if(tsw){tsw.dataset.arm=T0('Aus?');tsw.onclick=async e=>{e.stopPropagation();if(on&&!arm){arm=1;tsw.classList.add('arm');setTimeout(()=>{arm=0;tsw.classList.remove('arm')},3000);return}arm=0;await flip()}}
 pull();setInterval(qi(()=>{if(document.visibilityState==='visible')pull()}),8000)})();
(function(){const sw=$('iroh_sw');if(!sw)return;
 const val=(se,k)=>{const x=((se&&se.settings)||[]).find(y=>y.key===k);return x?(x.value!==''&&x.value!=null?x.value:x.default):''};
 const cfg=se=>{const has=['offer_seed','offer_dir','offer_onramp'].some(k=>val(se,k)!=='');
  if(has){return val(se,'offer_dir')==='1'||val(se,'offer_onramp')==='1'?'serve':val(se,'offer_seed')==='1'?'seed':'aus'}
  const m=val(se,'bridge_mode');return m==='serve'?'serve':m==='seed'?'seed':'aus'};
 const name=m=>m==='serve'?T0('Brücke'):m==='seed'?T0('Seeder'):T0('aus');
 let busy=false,note='';
 async function pull(){if(busy)return;try{const [st,se]=await Promise.all([fetch('/api/bridge').then(r=>r.json()),fetch('/api/settings').then(r=>r.json())]);
  const row=$('nr_iroh');if(!st.available||(typeof GUEST!=='undefined'&&GUEST)){row.hidden=true;return}row.hidden=false;
  const run=st.mode==='serve'?'serve':st.mode==='seed'?'seed':'aus',want=cfg(se),on=want!=='aus';
  const diff=run!==want,gv=((typeof cur!=='undefined'&&cur&&cur.way)||{}).giving||'',dir=/^direct/.test(gv),me=!!((cur&&cur.way&&cur.way.mesh)||{}).on,zu=run==='serve'&&gv==='serve_closed';$('no_bri').className='noi '+(run==='aus'&&!diff?'off':diff||zu||run==='seed'&&!st.connected&&!dir&&!me?'warn':'ok');
  $('ns_iroh').textContent=note||(diff?T0('schaltet um: gewählt ist')+' '+name(want):zu?'dein Port ist zu, so hilft sie niemandem':run==='serve'?'hilft Nodes ohne offenen Port':run==='seed'?(dir?'gerade nicht nötig, du gibst direkt ab':st.connected?'gibt deine Videos über eine Brücke ab':me?'keine verbunden, andere LBRY Oxide laden direkt bei dir':'sucht eine Brücke'):'aus');
  sw.textContent=on?T0('An'):T0('Aus');sw.setAttribute('aria-checked',on?'true':'false');sw.dataset.want=want;sw.dataset.run=name(run);
 }catch(e){}}
 sw.onclick=async()=>{busy=true;sw.disabled=true;try{const se=await (await fetch('/api/settings')).json();const cur=cfg(se);let body;
  if(cur!=='aus'){try{localStorage.setItem('br_last',cur)}catch(e){}body={offer_seed:'0',offer_dir:'0',offer_onramp:'0'}}
  else{let last='seed';try{last=localStorage.getItem('br_last')||'seed'}catch(e){}
   body=last==='serve'?{offer_seed:'0',offer_dir:'1',offer_onramp:'1'}:{offer_seed:'1',offer_dir:'0',offer_onramp:'0'}}
  const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify(body)})).json();
  note=j.ok?T0('gespeichert, wird umgeschaltet'):(j.error||'Fehler')}catch(e){note=T0('nicht erreichbar')}finally{busy=false;sw.disabled=false;await pull();[2500,5000,9000].forEach(t=>setTimeout(()=>{note='';pull()},t))}};
 pull();setInterval(()=>{if(!document.hidden&&tabNow==='node')pull()},8000)})();
/* ---- Reflector-Netz ---- */
let rnData=null,rnBusy=false;
const gbTxt=g=>g>=1024?(g/1024).toFixed(g>=10240?0:1).replace('.',DEC)+' TB':g+' GB';
async function rnLoad(){try{const j=await (await fetch('/api/reflectors')).json();if(!j.ok)return;rnData=j;rnPaint()}catch(e){}}
function rnPaint(){const j=rnData;if(!j)return;
 const own=j.own_gb||0;
 const t=(j.online+(own?1:0))+' von '+(j.count+(own?1:0))+' · '+gbTxt(j.total_gb);
 if($('rn_on')){$('rn_on').textContent=(j.online+(own?1:0))+' von '+(j.count+(own?1:0));$('rn_tot').textContent='≈ '+gbTxt(j.total_gb);$('rn_free').textContent=j.free_gb?'≈ '+gbTxt(j.free_gb):'–';
  $('rn_hint').textContent=j.count?'Zählt dein eigener Reflector ('+(own?gbTxt(own):'aus')+') und alle erreichbaren Einträge. Zahlen mit * sind Angaben aus Claim oder Handeingabe, die anderen meldet der Reflector selbst beim Prüfen. „Noch frei“ zählt nur Reflectors mit eigener Meldung.':'Noch keine Einträge. Mit „Im Netz suchen“ findest du Reflectors anderer Betreiber.';
  const box=$('rn_list');box.textContent='';
  const row=(cls,a,b,c,del)=>{const r=el('div','rnr');r.style.cssText='display:flex;align-items:center;gap:8px;padding:6px 0;border-top:1px solid var(--bd)';
   const d=el('span','dot '+cls);d.style.cssText='flex:none;margin:0';const m=el('div');m.style.cssText='flex:1;min-width:0';const x=el('div','',a);x.style.cssText='overflow:hidden;text-overflow:ellipsis;white-space:nowrap';const y=el('div','sm mut',b);
   m.appendChild(x);m.appendChild(y);r.appendChild(d);r.appendChild(m);const cc=el('b','',c);cc.style.flex='none';r.appendChild(cc);if(del)r.appendChild(del);box.appendChild(r)};
  if(own)row('ok','Dieser Node','nimmt an auf Port 5566'+(j.own_public?' · '+j.own_public:''),gbTxt(own));
  const nowS=Math.floor(Date.now()/1000);
  j.items.forEach(e=>{const cls=e.state==='online'?'ok':e.state==='offline'?'bad':'warn';
   const sub=(e.state==='online'?e.ms+' ms'+(e.live?' · '+gbTxt(e.used_gb)+' von '+gbTxt(e.cap_gb)+' belegt':''):e.state==='offline'?'nicht erreichbar ('+e.fails+'×)':'noch nicht geprüft')+(e.last_try?' · geprüft '+ago(Math.max(0,nowS-e.last_try)):'')+(e.source==='manual'?' · von Hand':e.source==='dht'?' · DHT':' · Claim');
   const del=el('button','fc','✕');del.type='button';del.title='Entfernen';del.style.cssText='flex:none;padding:4px 9px';
   del.onclick=async()=>{await fetch('/api/reflectors/del?addr='+encodeURIComponent(e.addr),{method:'POST'});rnLoad()};
   row(cls,e.name||e.addr,(e.name?e.addr+' · ':'')+sub,e.cap_gb?gbTxt(e.cap_gb)+(e.live?'':'*'):'? GB',del)})}
 if($('rnb_t')){$('rnb_t').textContent=t;$('rnb_s').textContent='≈ '+gbTxt(j.total_gb)+' Kapazität insgesamt (Schätzung). Prüfung alle 15 Minuten.'}
 if($('rn_auto')&&!RN_BUSY)rnAutoShow(!!j.auto);
 if($('rn_pub')&&!$('rn_pub').value&&j.own_public&&document.activeElement!==$('rn_pub'))$('rn_pub').value=j.own_public}
var RN_BUSY=false;
function rnAutoShow(on){const c=$('rn_auto');if(!c)return;c.setAttribute('aria-checked',on?'true':'false');const t=$('rn_autot');if(t)t.textContent=on?'An: Dein Node sucht alle 15 Minuten und trägt neue Reflectors von selbst ein.':'Aus: Nichts wird von selbst eingetragen. Nur Einträge von Hand oder aus „Im Netz suchen“.'}
async function rnSearch(){const m=$('rn_msg'),box=$('rn_res');m.textContent='suche …';box.textContent='';
 try{const j=await (await fetch('/api/reflectors/search')).json();
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent=j.items.length?'':'Keine Reflector-Claims gefunden.';
  j.items.forEach(x=>{const r=el('div','');r.style.cssText='display:flex;align-items:center;gap:8px;padding:6px 0;border-top:1px solid var(--bd)';
   const mm=el('div');mm.style.cssText='flex:1;min-width:0';const a=el('div','',x.title||x.addr);a.style.cssText='overflow:hidden;text-overflow:ellipsis;white-space:nowrap';mm.appendChild(a);mm.appendChild(el('div','sm mut',x.addr+' · '+(x.cap_gb?gbTxt(x.cap_gb)+' (Angabe des Betreibers)':'Kapazität unbekannt')));
   const b=el('button','fc',x.added?'✓ geladen':'Laden');b.type='button';b.disabled=!!x.added;
   b.onclick=async()=>{b.disabled=true;b.textContent='…';
    const q='addr='+encodeURIComponent(x.addr)+'&cap='+x.cap_gb+'&src='+encodeURIComponent(x.claim_id)+'&name='+encodeURIComponent(x.title||'');
    try{const k=await (await fetch('/api/reflectors/add?'+q,{method:'POST'})).json();
     if(k.ok){b.textContent='✓ geladen';rnLoad();setTimeout(rnLoad,6000)}else{b.disabled=false;b.textContent='Laden';m.textContent=k.error||'Fehler'}}
    catch(e){b.disabled=false;b.textContent='Laden';m.textContent='nicht erreichbar'}};
   r.appendChild(mm);r.appendChild(b);box.appendChild(r)});
  if(j.skipped)box.appendChild(el('div','sm mut',j.skipped+' Claim(s) ohne gültige Adresse übersprungen.'))
 }catch(e){m.textContent='nicht erreichbar'}}
if($('rn')){
 $('rn_find').onclick=rnSearch;
 $('rn_auto').onclick=async()=>{const c=$('rn_auto'),m=$('rn_msg'),want=c.getAttribute('aria-checked')!=='true';RN_BUSY=true;rnAutoShow(want);c.disabled=true;m.textContent='speichere …';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({reflector_auto:want?'1':'0'})})).json();m.textContent=j.ok?'gespeichert':(j.error||'Fehler');if(!j.ok)rnAutoShow(!want)}catch(e){m.textContent='nicht erreichbar';rnAutoShow(!want)}c.disabled=false;RN_BUSY=false;setTimeout(()=>{m.textContent=''},3000)};
 $('rn_ping').onclick=async()=>{$('rn_msg').textContent='prüfe …';await fetch('/api/reflectors/ping',{method:'POST'});setTimeout(()=>{rnLoad();$('rn_msg').textContent=''},8000)};
 $('rn_hadd').onclick=async()=>{const a=$('rn_ha').value.trim(),c=parseInt($('rn_hc').value,10)||0,m=$('rn_msg');if(!a){m.textContent='Bitte Host:Port eintragen';return}
  const k=await (await fetch('/api/reflectors/add?addr='+encodeURIComponent(a)+'&cap='+c,{method:'POST'})).json();
  if(k.ok){$('rn_ha').value='';$('rn_hc').value='';m.textContent='hinzugefügt';rnLoad();setTimeout(rnLoad,6000)}else m.textContent=k.error||'Fehler'};
 $('rn_claim').onclick=async()=>{const m=$('rn_cmsg'),pub=$('rn_pub').value.trim(),cap=rnData?rnData.own_gb:0;
  if(!/^[A-Za-z0-9.-]+:\d{1,5}$/.test(pub)){m.textContent='Bitte Host:Port, z. B. 203.0.113.5:5566';return}
  if(!cap){m.textContent='Zuerst oben die Reflector-Quota einstellen';return}
  $('rn_claim').disabled=true;
  try{await fetch('/api/settings',{method:'POST',body:JSON.stringify({reflector_public:pub})});
   const suf=Date.now().toString(36).slice(-4),file='reflector-'+suf+'.txt';
   const text='reflector='+pub+' cap='+cap+'GB\n\nÖffentlicher Reflector eines LBRY Oxide. Nimmt Blobs von Publishern an, damit Inhalte auch bei ausgeschaltetem Rechner abrufbar bleiben.';
   m.textContent='lege Datei an …';
   const put=await (await fetch('/api/upload/put?name='+encodeURIComponent(file),{method:'POST',body:new Blob([text],{type:'text/plain'})})).json();
   if(!put.ok)throw new Error(put.error||'Datei konnte nicht angelegt werden');
   const name=put.name||file;
   const pr=await upPost('/api/upload/prepare?name='+encodeURIComponent(name)+'&del=1');
   if(pr&&pr.ok===false)throw new Error(pr.error||'Vorbereitung fehlgeschlagen');
   let sd='';
   for(let i=0;i<40&&!sd;i++){await new Promise(r=>setTimeout(r,750));
    const j=await (await fetch('/api/upload')).json();const job=(j.jobs||[]).find(x=>x.name===name);
    if(job&&job.state==='fertig')sd=job.sd_hash;else if(job&&job.state==='Fehler')throw new Error(job.error||'Vorbereitung fehlgeschlagen')}
   if(!sd)throw new Error('Das dauert zu lange, bitte später noch einmal');
   m.textContent='';crUp();window.scrollTo(0,0);
   await pubOpen({sd_hash:sd,name:name,size:new Blob([text]).size});
   $('pubtitle').value='LBRY Oxide Reflector '+pub;$('pubname').value='lbrynode-reflector-'+suf;pubNameTouched=true;$('pubdesc').value=text;
   if($('pubcat'))$('pubcat').value='';$('pubtags').value='lbrynode-reflector';
   $('pubwho').textContent='Reflector-Claim: '+pub+' ('+cap+' GB)'
  }catch(e){m.textContent=String(e&&e.message||e)}finally{$('rn_claim').disabled=false}}}

let dtTimer=0;
async function dtLoad(){clearTimeout(dtTimer);if(!$('dt_out'))return;
 try{const j=await (await fetch('/api/reflectors/dhttest')).json();const o=$('dt_out');o.textContent='';
  if(!j.ok||j.state==='idle'){$('dt_go').disabled=false;return}
  $('dt_go').disabled=j.state==='running';
  const L=(t,c)=>{const d=el('div',c||'',t);d.style.margin='2px 0';o.appendChild(d)};
  L('Angekündigt von '+j.ip+': '+j.stored+' von '+j.closest+' nächsten Nodes haben gespeichert'+(j.no_token?' ('+j.no_token+' ohne Token)':'')+'.'+(j.first_err&&!j.stored?' Fehler: '+j.first_err:''),'mut');
  (j.checks||[]).forEach(c=>L('Nach '+c.min+' Min: '+(c.hits>0?'✓ gefunden bei '+c.hits+' von '+c.asked:'✗ nicht gefunden (befragt '+c.asked+')'),c.hits>0?'':'mut'));
  const v=el('div','',j.verdict);v.style.cssText='margin-top:6px;font-weight:600';o.appendChild(v);
  if(j.state==='running')dtTimer=setTimeout(dtLoad,30000)
 }catch(e){}}
if($('dt_go')){$('dt_go').onclick=async()=>{$('dt_msg').textContent='starte …';
  try{const j=await (await fetch('/api/reflectors/dhttest',{method:'POST'})).json();$('dt_msg').textContent=j.ok?(j.note||''):(j.error||'Fehler');dtLoad()}catch(e){$('dt_msg').textContent='nicht erreichbar'}};
 $('dt').addEventListener('toggle',()=>{if($('dt').open)dtLoad()})}

let nlDays=7,nlTimer=0;
function nlDate(t){return new Date(t*1000).toLocaleDateString(LOC,{day:'2-digit',month:'2-digit'})+' '+new Date(t*1000).toLocaleTimeString(LOC,{hour:'2-digit',minute:'2-digit'})}
async function nlLoad(){clearTimeout(nlTimer);if(!$('nl_chart'))return;
 try{const j=await (await fetch('/api/netsize/history?days='+nlDays)).json();const box=$('nl_chart');box.textContent='';const T0=x=>window.tr?window.tr(x):x;
  if(!j.ok||!j.count){$('nl_cap').textContent=T0('Noch keine Messwerte. Die erste Stundenzeile kommt kurz nach dem Start.');$('nl_now').textContent='–';nlTimer=setTimeout(nlLoad,300000);return}
  const A=v=>'≈ '+nf(Math.round(v)),LN=()=>NSLIVE!=null?NSLIVE:j.now,nowTxt=A(LN());window.nlPaintNow=()=>{if(window.nlScrub)return;const e=$('nl_now');if(e&&e.offsetParent)e.textContent=A(LN())};window.nlScrub=false;
  $('nl_now').textContent=nowTxt;$('nl_when').textContent=T0('jetzt');$('nl_7').textContent=nf(Math.round(j.max7));$('nl_peak').textContent=nf(Math.round(j.peak));$('nl_peak').title=new Date(j.peak_ts*1000).toLocaleDateString(LOC);
  $('nl_cap').textContent=T0('Seit')+' '+new Date(j.first*1000).toLocaleDateString(LOC)+' · '+nf(j.count)+' '+T0('Messwerte, eine pro Stunde. Es ist eine Schätzung und schwankt.');
  const p=j.points;
  if(NSLIVE!=null&&p.length&&p[p.length-1][1]!==NSLIVE){const tn=Math.floor(Date.now()/1000);if(tn-p[p.length-1][0]>60)p.push([tn,NSLIVE])}
  const tr=$('nl_trend');tr.hidden=true;
  if(p.length>=2){const t1=p[p.length-1][0];let q=null;for(let i=p.length-1;i>=0;i--){if(p[i][0]<=t1-86400+1800){q=p[i];break}}
   if(q&&q[1]>0){const pc=(LN()-q[1])/q[1]*100;tr.hidden=false;tr.className='nltr'+(Math.abs(pc)<0.5?' eq':pc<0?' dn':'');tr.textContent=Math.abs(pc)<0.5?'≈ '+T0('wie gestern'):(pc>0?'▲ ':'▼ ')+Math.abs(pc).toFixed(Math.abs(pc)<10?1:0).replace('.',DEC)+' % '+T0('zu gestern')}}
  if(p.length>=2){
   // Der Server liefert höchstens 600 Punkte (Spitzen bleiben erhalten). Hier nicht noch einmal mitteln, sonst werden Spitzen flach.
   let d=p;if(p.length>600){const g=Math.ceil(p.length/600);d=[];for(let i=0;i<p.length;i+=g){const c=p.slice(i,i+g);let mxp=c[0];c.forEach(x=>{if(x[1]>mxp[1])mxp=x});d.push(c.length>1&&mxp[1]>c.reduce((a,x)=>a+x[1],0)/c.length*1.15?mxp:[c[c.length-1][0],c.reduce((a,x)=>a+x[1],0)/c.length])}}
   const W=Math.max(260,Math.round(box.clientWidth||320)),H=W>560?170:150,FS=W>560?11:10,P=6,t0=d[0][0],t1=d[d.length-1][0],vals=d.map(a=>a[1]),mx=Math.max(...vals),mn=Math.min(...vals),avg=p.reduce((a,x)=>a+x[1],0)/p.length;
   const lo=Math.max(0,Math.min(mn,avg)*0.97),hi=Math.max(lo+1,Math.max(mx,avg)*1.03);
   const X=t=>P+(W-2*P)*(t-t0)/Math.max(1,t1-t0),Y=v=>H-P-(H-2*P-12)*(v-lo)/(hi-lo);
   const xs=d.map(a=>X(a[0])),ys=d.map(a=>Y(a[1]));
   let ln='M'+xs[0].toFixed(1)+','+ys[0].toFixed(1);for(let i=1;i<d.length;i++){const c=(xs[i-1]+xs[i])/2;ln+=' C'+c.toFixed(1)+','+ys[i-1].toFixed(1)+' '+c.toFixed(1)+','+ys[i].toFixed(1)+' '+xs[i].toFixed(1)+','+ys[i].toFixed(1)}
   $('nl_avg').textContent=nf(Math.round(avg));$('nl_avgl').textContent=T0('Schnitt')+' '+(nlDays===1?T0('24 Std'):nlDays===7?T0('7 Tage'):nlDays===30?T0('30 Tage'):T0('Alles'));
   const ns='http://www.w3.org/2000/svg',svg=document.createElementNS(ns,'svg');svg.setAttribute('viewBox','0 0 '+W+' '+H);
   const add=(tag,at,txt)=>{const e=document.createElementNS(ns,tag);for(const k in at)e.setAttribute(k,at[k]);if(txt!==undefined)e.textContent=txt;svg.appendChild(e);return e};
   const df=add('defs',{});const lg=document.createElementNS(ns,'linearGradient');lg.setAttribute('id','nlg');lg.setAttribute('x1','0');lg.setAttribute('y1','0');lg.setAttribute('x2','0');lg.setAttribute('y2','1');
   [['0','.38'],['1','0']].forEach(o=>{const st=document.createElementNS(ns,'stop');st.setAttribute('offset',o[0]);st.setAttribute('stop-color','var(--ac)');st.setAttribute('stop-opacity',o[1]);lg.appendChild(st)});df.appendChild(lg);
   add('path',{d:ln+' L'+xs[xs.length-1].toFixed(1)+','+(H-P)+' L'+xs[0].toFixed(1)+','+(H-P)+'Z',fill:'url(#nlg)'});
   const ay=Y(avg);add('line',{x1:P,x2:W-P,y1:ay.toFixed(1),y2:ay.toFixed(1),stroke:'var(--mut)','stroke-opacity':'.7','stroke-dasharray':'4 4','stroke-width':'1'});
   add('text',{x:W-P,y:(ay-4).toFixed(1),'text-anchor':'end','font-size':String(FS),fill:'var(--mut)'},T0('Schnitt')+' '+nf(Math.round(avg)));
   add('path',{d:ln,fill:'none',stroke:'var(--ac)','stroke-width':'2.2','stroke-linecap':'round','stroke-linejoin':'round'});
   // Rekord im Zeitraum
   let mi=0;for(let i=1;i<vals.length;i++)if(vals[i]>vals[mi])mi=i;
   add('circle',{cx:xs[mi].toFixed(1),cy:ys[mi].toFixed(1),r:'3.3',fill:'#f4b740'});
   const last=d.length-1,cur=add('circle',{cx:xs[last].toFixed(1),cy:ys[last].toFixed(1),r:'4.5',fill:'var(--card)',stroke:'var(--ac)','stroke-width':'2.5'});
   add('text',{x:P,y:H-1,'font-size':String(FS),fill:'var(--mut)'},nlDate(t0));add('text',{x:W-P,y:H-1,'font-size':String(FS),'text-anchor':'end',fill:'var(--mut)'},T0('jetzt'));
   const cl=add('line',{x1:0,x2:0,y1:4,y2:H-P,stroke:'var(--fg)','stroke-opacity':'.35','stroke-width':'1'});cl.style.display='none';
   const dot=add('circle',{r:'5',fill:'var(--card)',stroke:'var(--ac)','stroke-width':'2.5'});dot.style.display='none';
   const rst=()=>{window.nlScrub=false;cl.style.display='none';dot.style.display='none';cur.style.display='';$('nl_now').textContent=A(LN());$('nl_when').textContent=T0('jetzt')};
   const mv=e=>{window.nlScrub=true;const r=svg.getBoundingClientRect();if(!r.width)return;const fx=(e.clientX-r.left)/r.width*W;let b=0,bd=1e9;for(let i=0;i<xs.length;i++){const dd=Math.abs(xs[i]-fx);if(dd<bd){bd=dd;b=i}}
    cl.setAttribute('x1',xs[b].toFixed(1));cl.setAttribute('x2',xs[b].toFixed(1));cl.style.display='';dot.setAttribute('cx',xs[b].toFixed(1));dot.setAttribute('cy',ys[b].toFixed(1));dot.style.display='';cur.style.display='none';
    $('nl_now').textContent=A(vals[b]);$('nl_when').textContent=nlDate(d[b][0])};
   svg.addEventListener('pointerdown',e=>{try{svg.setPointerCapture(e.pointerId)}catch(x){}mv(e)});svg.addEventListener('pointermove',e=>{if(e.pointerType!=='mouse'||e.buttons||true)mv(e)});
   svg.addEventListener('pointerleave',rst);svg.addEventListener('pointerup',e=>{if(e.pointerType!=='mouse')rst()});svg.addEventListener('pointercancel',rst);
   box.appendChild(svg)}
  else{$('nl_avg').textContent=A(j.avg24).replace('≈ ','');$('nl_avgl').textContent=T0('Schnitt 24 Std')}
  nlTimer=setTimeout(nlLoad,300000)
 }catch(e){}}
{let nlw=0,nlt=0;addEventListener('resize',()=>{clearTimeout(nlt);nlt=setTimeout(()=>{const b=$('nl_chart');if(b&&b.clientWidth&&Math.abs(b.clientWidth-nlw)>40&&b.offsetParent){nlw=b.clientWidth;nlLoad()}},300)})}
if($('nl_rng'))document.querySelectorAll('#nl_rng .fc').forEach(b=>{b.classList.toggle('on',+b.dataset.d===nlDays);b.onclick=()=>{nlDays=+b.dataset.d;document.querySelectorAll('#nl_rng .fc').forEach(x=>x.classList.toggle('on',x===b));nlLoad()}});
if($('rnb_go'))$('rnb_go').onclick=()=>{showTab('netz');window.scrollTo(0,0)};
setInterval(()=>{if(!document.hidden&&(tabNow==='netz'||tabNow==='blobs'))rnLoad()},30000);
/*Die Diagnose entsteht als Text, nicht auf der Seite. Der Übersetzer der Seite sieht sie nicht, deshalb hier*/
const NDEN=[["Zustand: ","State: "],["Brücke: ","Bridge: "],["LBRY Oxide Diagnose ·","LBRY Oxide diagnosis ·"],["Wallet-Server: ","Wallet server: "],["noch keiner benutzt","none used yet"],[" · Ersatz keiner"," · spare none"],[" · Ersatz aus"," · spare off"],[" · Ersatz "," · spare "],[", noch nicht gesucht",", not searched yet"],[", gesucht ",", searched "],["Windows-Firewall: offen","Windows Firewall: open"],["Windows-Firewall: zu","Windows Firewall: closed"],["Windows-Firewall: gesperrt","Windows Firewall: blocked"],["Windows-Firewall: alles blockiert","Windows Firewall: blocks everything"],["Windows-Firewall: aus","Windows Firewall: off"],["Android-App: verbunden, Akku-Ausnahme ","Android app: connected, battery exemption "],["Android-App: nein","Android app: no"],[", Mitteilung ",", notification "],[", Mobilnetz ",", mobile data "],[" · Stufe "," · level "],["exemption ja","exemption yes"],["exemption nein","exemption no"],["notification ja","notification yes"],["notification nein","notification no"],["mobile data ja","mobile data yes"],["mobile data nein","mobile data no"],["Speicher je Menge (Anzahl · geschaetzt):","Memory per set (count · estimated):"],["CPU-Zeit je Aufgabe (Name, Threads, gesamt s, zuletzt s in ","CPU time per task (name, threads, total s, recent s in "],["Threads nach Name (mehr als einer): ","Threads by name (more than one): "],["CPU-Zeit Prozess gesamt (s) · davon laufende Threads · davon bereits beendete Threads: ","CPU time of the process (s) · running threads · finished threads: "],["Beendete Threads nach Name (Name, Anzahl, CPU s; erfasst ","Finished threads by name (name, count, CPU s; recorded "],[" s von "," s of "],["Ankündigungen seit Start: neu ","Announcements since start: new "],[" · erneut "," · repeated "],[" · aus Merkzettel gestrichen "," · removed from the list "],["Blob-Index (Schwelle ab ","Blob index (from "],["): aktiv, ","): active, "],[" SD-Blobs, Alter "," SD blobs, age "],[" s, offene Änderungen "," s, pending changes "],["): wird aufgebaut","): being built"],["): nicht aktiv","): not active"],["Signaturprüfung, verschiedene Claims seit Start: gültig ","Signature check, distinct claims since start: valid "],[" · ungültig "," · invalid "],[" · nicht prüfbar "," · not checkable "],[" · Treffer je Form 1/2/3/4/5/6 (gültig zählt nur Form 5): "," · hits per form 1/2/3/4/5/6 (only form 5 counts as valid): "],["Anfragen an den Node nach Adresse, Server-Zeit (Adresse · Anzahl · Dauer gesamt s · CPU s):","Requests to the node by address, server time (address · count · total s · CPU s):"],["Arbeitsspeicher nach Bereich (gesamt ","Memory by area (total "],[" MB, davon Heap/anonym "," MB, heap/anonymous "],[" MB, Dateien "," MB, files "],["Anfragen der Oberfläche seit Seitenstart (","Requests of the interface since page start ("],[" min offen"," min open"],[", ZU KURZ: die ersten Sekunden nach dem Laden sind ein Stoß, bitte 10 min warten",", TOO SHORT: the first seconds after loading are a burst, please wait 10 min"],["): gesamt ","): total "],[" pro min, davon aus dem Zwischenspeicher "," per min, from the cache "],["Häufigste Adressen (Adresse · Aufrufe · aus Zwischenspeicher · pro min):","Most frequent addresses (address · calls · from cache · per min):"]];
$('ndiag').onclick=async()=>{const L=['LBRY Oxide Diagnose · '+new Date().toLocaleString(LOC)];if(lastRes&&lastRes.ver)L.push('Version '+verText(lastRes));
 /*Erst der Satz oben, dann jede Zeile der Seite, auch die zugeklappten. Knöpfe und leere Werte bleiben weg*/
 L.push('Zustand: '+$('n_state').textContent+' · '+$('n_sub').textContent);if(!$('nr_iroh').hidden)L.push('Brücke: '+($('iroh_sw').dataset.run||'')+' '+$('iroh_sw').textContent+' · '+$('ns_iroh').textContent);
 document.querySelectorAll('#ncard .nr').forEach(r=>{if(r.hidden)return;const a=[...r.children[0].childNodes].map(n=>n.textContent.trim()).filter(Boolean).join(' '),w=r.children[1].cloneNode(true);w.querySelectorAll('button').forEach(x=>x.remove());const b=w.textContent.replace(/\s+/g,' ').trim();if(b&&b!=='–')L.push(a+': '+b)});
 const hb=lastRes&&lastRes.hubs;if(hb)L.push('Wallet-Server: '+(hb.used||'noch keiner benutzt')+' · Ersatz '+(hb.on?(hb.list.filter(x=>!x.own).map(x=>x.a+' '+x.ms+' ms').join(', ')||'keiner')+(hb.at?', gesucht '+new Date(hb.at*1000).toLocaleString(LOC):', noch nicht gesucht'):'aus'));
 const fw=lastRes&&lastRes.fw;if(fw)L.push('Windows-Firewall: '+({open:'offen',closed:'zu',blocked:'gesperrt',locked:'alles blockiert',off:'aus'}[fw]||fw));
 const th=lastRes&&lastRes.thr;if(DROID)L.push('Android-App: '+(droid.app?'verbunden, Akku-Ausnahme '+(droid.bat?'ja':'nein')+', Mitteilung '+(droid.notif?'ja':'nein')+', Mobilnetz '+(droid.metered?'ja':'nein'):'nein')+' · Stufe '+enNow());const ds=lastRes&&lastRes.ds;if(ds&&ds.length){L.push('Speicher je Menge (Anzahl · geschaetzt):');ds.forEach(x=>L.push(' '+x[0]+' · '+x[1]+' · '+(x[2]/1048576).toFixed(1)+' MB'))}if(th&&th.top&&th.top.length){L.push('CPU-Zeit je Aufgabe (Name, Threads, gesamt s, zuletzt s in '+th.win+' s):');th.top.forEach(x=>L.push(' '+x[0]+' · '+x[1]+' · '+x[2]+' · '+x[3]));if(th.cnt&&th.cnt.length)L.push('Threads nach Name (mehr als einer): '+th.cnt.map(x=>x[0]+' ×'+x[1]).join(', '));if(th.proc>=0)L.push('CPU-Zeit Prozess gesamt (s) · davon laufende Threads · davon bereits beendete Threads: '+th.proc+' · '+th.live+' · '+Math.max(0,th.proc-th.live).toFixed(1));if(th.exited&&th.exited.length)L.push('Beendete Threads nach Name (Name, Anzahl, CPU s; erfasst '+th.exited_s+' s von '+Math.max(0,th.proc-th.live).toFixed(1)+' s):\n'+th.exited.map(x=>' '+x[0]+' · '+x[1]+' · '+x[2]).join('\n'));if(th.ann)L.push('Ankündigungen seit Start: neu '+th.ann[0]+' · erneut '+th.ann[1]+' · aus Merkzettel gestrichen '+th.ann[2]);if(th.bi)L.push('Blob-Index (Schwelle ab '+(th.bi[7]?nf(th.bi[7]):'?')+' Blobs): '+(th.bi[0]?'aktiv, '+th.bi[2]+' Blobs, '+(th.bi[3]/1073741824).toFixed(1)+' GB, '+th.bi[4]+' SD-Blobs, Alter '+th.bi[5]+' s, offene Änderungen '+th.bi[6]:(th.bi[1]?'wird aufgebaut':'nicht aktiv')));if(th.sig)L.push('Signaturprüfung, verschiedene Claims seit Start: gültig '+th.sig[0]+' · ungültig '+th.sig[1]+' · nicht prüfbar '+th.sig[2]+(th.sigf?' · Treffer je Form 1/2/3/4/5/6 (gültig zählt nur Form 5): '+th.sigf.join('/'):''));if(th.reqs&&th.reqs.length)L.push('Anfragen an den Node nach Adresse, Server-Zeit (Adresse · Anzahl · Dauer gesamt s · CPU s):\n'+th.reqs.map(x=>' '+x[0]+' · '+x[1]+' · '+x[2]+' · '+x[3]).join('\n'))}
 const mm=lastRes&&lastRes.mem;if(mm&&mm.top&&mm.top.length){L.push('Arbeitsspeicher nach Bereich (gesamt '+Math.round(mm.rss/1024)+' MB, davon Heap/anonym '+Math.round(mm.anon/1024)+' MB, Dateien '+Math.round(mm.file/1024)+' MB):');mm.top.forEach(x=>L.push(' '+x[0]+' · '+(x[1]/1024).toFixed(1)+' MB'))}
 try{const q=window.__fq;if(q){const mi=Math.max(.5,(Date.now()-q.t0)/60000),ks=Object.keys(q.m);let tot=0,cac=0;ks.forEach(k=>{tot+=q.m[k][0];cac+=q.m[k][1]});L.push('Anfragen der Oberfläche seit Seitenstart ('+mi.toFixed(1)+' min offen'+(mi<3?', ZU KURZ: die ersten Sekunden nach dem Laden sind ein Stoß, bitte 10 min warten':'')+'): gesamt '+tot+' = '+(tot/mi).toFixed(1)+' pro min, davon aus dem Zwischenspeicher '+cac);L.push('Häufigste Adressen (Adresse · Aufrufe · aus Zwischenspeicher · pro min):');ks.map(k=>[k,q.m[k][0],q.m[k][1]]).sort((a,b)=>b[1]-a[1]).slice(0,14).forEach(x=>L.push(' '+x[0]+' · '+x[1]+' · '+x[2]+' · '+(x[1]/mi).toFixed(1)))}}catch(e){}
 let t=L.join('\n');if(LANG==='en')NDEN.forEach(p=>{t=t.split(p[0]).join(p[1])});try{await navigator.clipboard.writeText(t);$('nmsg').textContent='kopiert'}catch(e){$('nraw').hidden=false;$('nraw').textContent=t;$('nmsg').textContent='bitte von Hand kopieren'}};
$('nrawb').onclick=()=>{const r=$('nrawj');if(!r.hidden){r.hidden=true;return}r.hidden=false;r.textContent=JSON.stringify({status:cur,resources:lastRes},null,1)};
$('lim_in').oninput=()=>{limDirty=true;$('lim_msg').textContent=''};
$('lim_go').onclick=async()=>{const m=$('lim_msg'),v=Math.floor(+$('lim_in').value);
 if(!(v>=1)){m.textContent='Bitte eine Zahl ab 1 eingeben';return}
 $('lim_go').disabled=true;m.textContent='…';
 try{const r=await fetch('/api/limit/'+v,{method:'POST'});const j=await r.json();
  if(!r.ok||!j.ok){m.textContent=j.error||'Nicht gespeichert'}else{limDirty=false;m.textContent='Gespeichert: '+j.limit_gb+' GB';loadRes()}
 }catch(e){m.textContent='nicht erreichbar'}finally{$('lim_go').disabled=false}};

let biBusy=false;
async function biLoad(){if(!$('bi_card')||biBusy)return;biBusy=true;try{const j=await (await fetch('/api/blobindex')).json();if(!j.ok)return;const st=j.stat||[0,0,0,0,0,-1,0];const d=$('bi_stat');d.textContent='';
 const inp=$('bi_min');if(document.activeElement!==inp)inp.value=j.min;
 let t;if(st[1])t='● '+T0('wird gerade aufgebaut');else if(st[0])t='● '+T0('aktiv')+' · '+nf(st[2])+' '+T0('Blobs')+' · '+fmt(st[3])+' · '+nf(st[4])+' '+T0('Stream-Beschreibungen')+' · '+T0('Stand vor')+' '+(st[5]<0?'?':st[5]>=3600?Math.floor(st[5]/3600)+' h':Math.max(1,Math.floor(st[5]/60))+' min')+(st[6]?' · '+nf(st[6])+' '+T0('offene Änderungen'):'');
 else t=T0('inaktiv')+' · '+nf(j.files)+' '+T0('Blobs')+' · '+T0('schaltet sich ein ab')+' '+nf(j.min);
 d.appendChild(el('div',null,t));if(st[0])d.appendChild(el('div','mut',T0('Arbeitsspeicher für den Index')+': ~'+fmt(st[2]*20)))}catch(e){}finally{biBusy=false}}
window.biLoad=biLoad;
if($('bi_save')){$('bi_save').onclick=async()=>{const m=$('bi_msg');m.textContent='…';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({blob_index_min:String($('bi_min').value||'')})})).json();m.textContent=j.ok?T0('gespeichert'):(j.error||'Fehler');biLoad()}catch(e){m.textContent=T0('nicht erreichbar')}};
 $('bi_scan').onclick=async()=>{const m=$('bi_msg');m.textContent='…';try{const j=await (await fetch('/api/blobindex/rescan',{method:'POST'})).json();m.textContent=j.ok?(j.msg||'ok'):(j.error||'Fehler');setTimeout(biLoad,1500)}catch(e){m.textContent=T0('nicht erreichbar')}}}
function resTick(){clearTimeout(rsTimer);if(!document.hidden&&(tabNow==='node'||tabNow==='speicher'||tabNow==='netz'))loadRes();if(!document.hidden&&tabNow==='speicher'&&++smN%12===0)smLoad();if(!document.hidden&&tabNow==='speicher'){volLoad();if(window.scLoad)scLoad();if(window.kpLoad)kpLoad()}if(!document.hidden&&tabNow==='blobs')biLoad();if(!document.hidden&&tabNow==='wallet'&&document.querySelector('section[data-tab=wallet]').dataset.wg==='trade')kdLoad();rsTimer=setTimeout(resTick,{low:15000,mid:10000,high:5000}[enNow()]||5000)}
resTick();
/* ---- Datenverkehr: Summen, Tage/Monate/Jahre, offene Verbindungen, Peers (Einstellungen) ---- */
(function(){
 if(GUEST)return;const box=$('trf');if(!box)return;
 const T=x=>window.tr?window.tr(x):x;
 let mode=lsGet('trmode','days'),data=null,last=0,busy=false;
 const KIND={in:'Eingehend',out:'Wir laden',web:'Browser'};
 const dur=s=>s<60?s+' s':s<3600?Math.floor(s/60)+' min':s<86400?Math.floor(s/3600)+' h '+Math.floor(s%3600/60)+' min':Math.floor(s/86400)+' d';
 const c=(tag,cls,txt)=>{const e=document.createElement(tag);if(cls)e.className=cls;if(txt!=null)e.textContent=txt;return e};
 const sum=t=>(t.tx||0)+(t.rx||0)+(t.web||0);
 const trow=(cells,head)=>{const r=c('tr');cells.forEach(x=>{const d=c(head?'th':'td');if(x&&x.nodeType)d.appendChild(x);else d.textContent=x==null?'':String(x);r.appendChild(d)});return r};
 const tbl=(heads,rows)=>{const t=c('table');const h=c('thead');h.appendChild(trow(heads.map(T),true));t.appendChild(h);const b=c('tbody');rows.forEach(r=>b.appendChild(r));t.appendChild(b);const w=c('div','trscroll');w.appendChild(t);return w};
 const tile=(label,t,extra)=>{const d=c('div','trt');d.appendChild(c('span','sm mut',T(label)));d.appendChild(c('b',null,fmt(sum(t))));d.appendChild(c('span','sm mut','↑ '+fmt(t.tx||0)+' · ↓ '+fmt(t.rx||0)+' · '+T('Web')+' '+fmt(t.web||0)));if(extra)d.appendChild(c('span','sm mut',extra));return d};
 const bar=(v,max)=>{const b=c('div','trbar'),i=c('i');i.style.width=(max>0?Math.max(2,Math.round(100*v/max)):0)+'%';b.appendChild(i);return b};
 const hours=d=>{
  const NS='http://www.w3.org/2000/svg',W=480,H=78,mid=H/2,hi=Math.floor(d.now/3600),n=48;
  const map={};(d.hours||[]).forEach(h=>map[h[0]]=h);
  let max=1;for(let k=0;k<n;k++){const h=map[hi-n+1+k];if(h)max=Math.max(max,h[1],h[2])}
  const svg=document.createElementNS(NS,'svg');svg.setAttribute('viewBox','0 0 '+W+' '+H);svg.setAttribute('class','trh');svg.setAttribute('preserveAspectRatio','none');
  const bw=W/n;
  const ln=document.createElementNS(NS,'line');ln.setAttribute('x1',0);ln.setAttribute('x2',W);ln.setAttribute('y1',mid);ln.setAttribute('y2',mid);ln.setAttribute('stroke','currentColor');ln.setAttribute('opacity','.25');svg.appendChild(ln);
  for(let k=0;k<n;k++){const h=map[hi-n+1+k];if(!h)continue;
   [[h[1],-1,'var(--ac)'],[h[2],1,'var(--ac2)']].forEach(([v,dir,col])=>{if(!v)return;const hh=Math.max(1,(mid-3)*v/max),r=document.createElementNS(NS,'rect');r.setAttribute('x',k*bw+1);r.setAttribute('width',Math.max(1,bw-2));r.setAttribute('height',hh);r.setAttribute('y',dir<0?mid-hh:mid);r.setAttribute('fill',col);svg.appendChild(r)})}
  return svg};
 /* Ausgeliefert (Blobs an andere Nodes): Stunden, Tage, Monate, aus dem dauerhaften Verlauf des Nodes */
 let sMode=lsGet('srvmode','d'),sData={},sAt={};
 const sNeed=()=>sMode==='h'?{res:'h',n:72}:{res:'d',n:800};
 async function sLoad(force){const q=sNeed(),key=q.res;if(!force&&sAt[key]&&Date.now()-sAt[key]<20000)return;sAt[key]=Date.now();try{sData[key]=await (await fetch('/api/served?res='+q.res+'&n='+q.n)).json()}catch(e){}if(tabNow==='traffic'&&data)paint()}
 function servedBox(){
  const det=c('details');det.open=true;det.id='srvbox';const key=sMode==='h'?'h':'d',j=sData[key];
  const tot=j&&j.total?j.total:[0,0,0,0,0];
  det.appendChild(c('summary','sm',T('Ausgeliefert an andere Nodes')+(j?': '+tot[0].toLocaleString()+' Blobs · '+fmt(tot[1])+' '+T('seit')+' '+(j.since?new Date(j.since*1000).toLocaleDateString():'–'):'')));
  const seg=c('div','trseg');[['h','Stunden'],['d','Tage'],['m','Monate']].forEach(([k,l])=>{const b=c('button',sMode===k?'on':'alt',T(l));b.type='button';b.onclick=()=>{sMode=k;lsSet('srvmode',k);sLoad(true);paint()};seg.appendChild(b)});det.appendChild(seg);
  if(!j||!j.ok){det.appendChild(c('div','sm mut',T('lade …')));if(!sAt[key])sLoad(true);return det}
  /* Zeilen je Zeitraum, leere Zeiträume mit 0 auffüllen */
  const map={};j.rows.forEach(r=>map[r[0]]=r);
  const rows=[];const now=j.now;
  if(sMode==='h'){const h0=Math.floor(now/3600)*3600;for(let k=0;k<72;k++){const t0=h0-k*3600;rows.push(map[t0]||[t0,0,0,0,0,0])}}
  else if(sMode==='d'){const d0=Math.floor(now/86400)*86400;for(let k=0;k<60;k++){const t0=d0-k*86400;rows.push(map[t0]||[t0,0,0,0,0,0])}}
  else{const mm={};j.rows.forEach(r=>{const dt=new Date(r[0]*1000),k=dt.getUTCFullYear()+'-'+String(dt.getUTCMonth()+1).padStart(2,'0');const e=mm[k]||(mm[k]=[k,0,0,0,0,0]);for(let i=1;i<6;i++)e[i]+=r[i]});Object.keys(mm).sort().reverse().forEach(k=>rows.push(mm[k]))}
  /* Säulen: Blobs je Zeitraum, älteste links */
  const NS='http://www.w3.org/2000/svg',N=sMode==='m'?Math.min(rows.length,24):sMode==='d'?30:48,use=rows.slice(0,N).reverse();let mx=1;use.forEach(r=>mx=Math.max(mx,r[1]));
  const svg=document.createElementNS(NS,'svg');svg.setAttribute('viewBox','0 0 480 70');svg.setAttribute('class','trh');svg.setAttribute('preserveAspectRatio','none');
  const bw=480/Math.max(1,use.length);use.forEach((r,i)=>{const hh=r[1]?Math.max(2,66*r[1]/mx):1,e=document.createElementNS(NS,'rect');e.setAttribute('x',i*bw+1);e.setAttribute('width',Math.max(1,bw-2));e.setAttribute('height',hh);e.setAttribute('y',69-hh);e.setAttribute('fill',r[1]?'var(--ac)':'currentColor');e.setAttribute('opacity',r[1]?'1':'.2');const tt=document.createElementNS(NS,'title');tt.textContent=r[1]+' Blobs · '+fmt(r[2]);e.appendChild(tt);svg.appendChild(e)});
  det.appendChild(svg);
  det.appendChild(c('div','sm mut',T(sMode==='h'?'Blobs je Stunde, rechts = jetzt':sMode==='d'?'Blobs je Tag, rechts = heute':'Blobs je Monat, rechts = dieser Monat')));
  const lab=r=>{const dt=new Date(r[0]*1000);return sMode==='h'?dt.toLocaleString([], {day:'2-digit',month:'2-digit',hour:'2-digit',minute:'2-digit'}):sMode==='d'?dt.toLocaleDateString([], {day:'2-digit',month:'2-digit',year:'2-digit',timeZone:'UTC'}):String(r[0])};
  det.appendChild(tbl([sMode==='h'?'Stunde':sMode==='d'?'Tag (UTC)':'Monat (UTC)','Blobs','Menge','Peers','Scanner','fehlt'],rows.map(r=>trow([lab(r),r[1],fmt(r[2]),r[3],r[4],r[5]]))));
  det.appendChild(c('div','sm mut',T('Peers = echte Verbindungen mit Anfrage, Scanner = Verbindungen ohne Anfrage, fehlt = als nicht vorhanden gemeldet. Der Verlauf wird dauerhaft gespeichert (Datei served.tsv, bis zu 800 Tage).')));
  return det}

 function paint(){
  const d=data;if(!d||!d.ok){box.textContent=T('keine Daten');return}
  const y=String(new Date(d.now*1000).getUTCFullYear()),yr=(d.years||[]).find(r=>r[0]===y),yt=yr?{tx:yr[1],rx:yr[2],web:yr[3]}:{};
  const keep=box.querySelector('details')?[...box.querySelectorAll('details')].map(x=>x.open):null;
  box.textContent='';
  /* Jetzt: Durchschnitt der letzten 10 s, pro Sekunde */
  const rt=d.rate||{},mb=v=>(v*8/1e6).toFixed(v*8>=1e7?0:1)+' Mbit/s';
  const live=c('div','trg');live.style.gridTemplateColumns='repeat(3,1fr)';live.style.gap='6px';live.style.margin='2px 0 8px';
  [['↑',rt.tx,'gesendet'],['↓',rt.rx,'geladen'],['Web',rt.web,'Browser']].forEach(([a,v,l])=>{const t=c('div','trt');t.style.padding='6px 10px';t.appendChild(c('span','sm mut',a+' '+T(l)));const bb=c('b',null,fmt(v||0)+'/s');bb.style.fontSize='15px';bb.style.margin='0';t.appendChild(bb);t.appendChild(c('span','sm mut',mb(v||0)));live.appendChild(t)});
  box.appendChild(c('div','sm mut',T('Jetzt')+' ('+T('Durchschnitt der letzten 10 Sekunden')+')'));box.appendChild(live);
  const per=[['Heute',d.today],['Dieser Monat',d.month],['Dieses Jahr',yt],['Gesamt',d.total]];
  const pt=tbl(['Zeitraum','↑','↓','Web','Summe'],per.map(([l,x])=>{const r=trow([T(l),fmt(x.tx||0),fmt(x.rx||0),fmt(x.web||0),fmt(sum(x))]);r.lastChild.style.fontWeight='700';return r}));pt.style.maxHeight='none';box.appendChild(pt);
  box.appendChild(c('div','sm mut','↑ '+T('gesendet an andere Nodes')+' · ↓ '+T('von anderen Nodes geladen')+' · '+T('Web')+' = '+T('an Browser und Gäste ausgeliefert')+' · '+T('seit')+' '+new Date(d.since*1000).toLocaleDateString()));
  /* Zeitraum */
  const seg=c('div','trseg');[['days','Pro Tag'],['months','Pro Monat'],['years','Pro Jahr']].forEach(([k,l])=>{const b=c('button',mode===k?'on':'alt',T(l));b.type='button';b.onclick=()=>{mode=k;lsSet('trmode',k);paint()};seg.appendChild(b)});box.appendChild(seg);
  const list=(d[mode]||[]).slice().reverse();let max=0;list.forEach(r=>max=Math.max(max,r[1]+r[2]+r[3]));
  box.appendChild(tbl([mode==='days'?'Tag (UTC)':mode==='months'?'Monat (UTC)':'Jahr (UTC)','↑','↓','Web',''],list.map(r=>trow([r[0],fmt(r[1]),fmt(r[2]),fmt(r[3]),bar(r[1]+r[2]+r[3],max)]))));
  /* Stunden */
  box.appendChild(c('div','sm mut',T('Letzte 48 Stunden')+' (↑ '+T('oben')+', ↓ '+T('unten')+')'));box.appendChild(hours(d));
  /* Ausgeliefert: dauerhafter Verlauf */
  box.appendChild(servedBox());
  /* Verbindungen */
  const cn=d.conns||[],cnt=k=>cn.filter(x=>x.k===k).length;
  const dc=c('details');dc.open=true;dc.appendChild(c('summary','sm',T('Offene Verbindungen')+': '+cn.length+' ('+T('Eingehend')+' '+cnt('in')+' · '+T('Wir laden')+' '+cnt('out')+' · '+T('Browser')+' '+cnt('web')+')'));
  dc.appendChild(cn.length?tbl(['Art','Adresse','Dauer','↑','↓'],cn.map(x=>trow([T(KIND[x.k]||x.k),x.a,dur(x.age),fmt(x.tx),fmt(x.rx)]))):c('div','sm mut',T('keine offen')));
  box.appendChild(dc);
  /* Peers */
  const dp=c('details');dp.appendChild(c('summary','sm',T('Peers')+' ('+d.peer_n+', '+T('die größten 50')+')'));
  dp.appendChild(tbl(['Adresse','↑ gesendet','↓ geladen','Blobs ↑/↓','zuletzt'],(d.peers||[]).map(p=>trow([p.ip,fmt(p.tx),fmt(p.rx),p.tb+' / '+p.rb,dur(Math.max(0,d.now-p.last))]))));
  box.appendChild(dp);
  if(keep)[...box.querySelectorAll('details')].forEach((x,i)=>{if(keep[i]!==undefined)x.open=keep[i]});
  box.appendChild(c('div','sm mut',T('Gezählt werden Blob-Nutzdaten. Tage und Monate nach UTC. DHT, Wallet-Server und Protokollköpfe sind nicht eingerechnet. Die Werte bleiben über Neustarts erhalten (Datei traffic.dat).')))}
 async function load(){if(busy)return;busy=true;try{const r=await fetch('/api/traffic');data=await r.json();last=Date.now();paint();sLoad(false)}catch(e){if(!data)box.textContent=T('nicht erreichbar')}busy=false}
 window.trafficLoad=load;
 setInterval(()=>{if(document.hidden||tabNow!=='traffic')return;if(Date.now()-last>2000)load()},1500);
})();
/*FIREWALL-V1*/
/* Windows-Firewall (firewall.rs): Zustand, Texte und Schalter für „Netz“ und „Wege“. Auf anderen Systemen fragt die Seite nur einmal nach. */
(function(){
const T=x=>window.tr?window.tr(x):x;
const TX={
 open:['Die Firewall lässt andere zu deinem Node durch.','Freigegeben'],
 closed:['Windows lässt von sich aus niemanden zu deinem Node durch. Der Schalter gibt nur dieses Programm frei.','Noch nicht freigegeben'],
 blocked:['Windows sperrt dieses Programm. Das passiert, wenn man die Frage beim ersten Start abbricht. Der Schalter hebt die Sperre auf.','Von Windows gesperrt'],
 locked:['Windows blockiert gerade alle eingehenden Verbindungen, auch freigegebene. Ändern kannst du das in der Windows-Sicherheit unter „Firewall- und Netzwerkschutz“.','Alles blockiert'],
 off:['Die Windows-Firewall ist aus. Hat ein anderes Schutzprogramm die Aufgabe übernommen, erlaube LBRY Oxide dort.','Ausgeschaltet'],
 unknown:['Der Node konnte die Einstellungen der Firewall nicht lesen.','Unbekannt']};
const ASKED='Windows fragt jetzt nach. Siehst du kein Fenster, blinkt unten in der Taskleiste ein Schild.';
let s=null,at=0,run=null,ok=0;const by=()=>s.by?': '+s.by:'';
const st=()=>s&&TX[s.state]?s.state:'unknown',shut=()=>st()==='closed'||st()==='blocked';
function load(now){
 if(run)return run;if(s&&(s.os!=='windows'||(!now&&Date.now()-at<4000)))return Promise.resolve();
 return run=fetch('/api/firewall').then(r=>r.json()).then(take,()=>{}).then(()=>{at=Date.now();run=null})}
function take(j){if(!j||!j.ok)return;const n=JSON.stringify(j)!==JSON.stringify(s);s=j;if(n)document.dispatchEvent(new Event('fw'))}
function wait(open){load(1).then(()=>{if(s.busy)return setTimeout(()=>wait(open),1000);if(open&&st()==='open'&&!s.msg){ok=Date.now();document.dispatchEvent(new Event('fw'))}})}
window.FW={load,
 get win(){return !!s&&s.os==='windows'},get on(){return st()==='open'},get sig(){return JSON.stringify(s)},
 get can(){return !s.busy&&(shut()||st()==='open'&&s.mine)},
 text(){return T(TX[st()][0])+(st()==='open'&&s.mine?' '+T('Das gilt nur für dieses Programm.'):'')+(shut()?' '+T('Windows fragt dabei nach deiner Erlaubnis und nennt den Herausgeber „Unbekannt“, weil das Programm nicht signiert ist.'):'')},
 note(){return s.busy?T(ASKED):s.msg==='denied'?T('Nicht geändert: Windows hat keine Erlaubnis bekommen.'):s.msg==='failed'?T('Das hat nicht geklappt.')+' ('+s.code+')':s.msg==='other'?T('Eine andere Regel in Windows sperrt weiter')+by():st()==='open'&&!s.mine?T('Offen durch eine andere Regel in Windows')+by():T(TX[st()][1])},
 set(open){if(!this.can)return;fetch('/api/firewall',{method:'POST',body:JSON.stringify({open})}).then(r=>r.json()).then(j=>{take(j);wait(open)}).catch(()=>{})},
 /* Hinweis im Reiter „Netz“: [Text, mit Knopf?] oder nichts */
 hint(){return s.busy?[T(ASKED)]:shut()?[s.msg?this.note():T('Die Windows-Firewall lässt noch niemanden zu dir durch.'),1]:Date.now()-ok<60000?[T('Freigegeben. Der Node prüft jetzt, ob dich jemand von außen erreicht.')]:null}};
})();
/*WEGE-V1*/
(function(){
const $=id=>document.getElementById(id),T=x=>window.tr?window.tr(x):x;
const ROWS=[
 {k:'load_direct',n:'Direkt holen',t:'Gibt ein anderes LBRY Oxide ein Video von zu Hause ab, lädt dein Node direkt bei ihm, auch wenn beide Router zu sind.',w:'Der Seeder sieht deine IP-Adresse',roles:['aus','seed','serve'],def:'1'},
 {k:'seed_direct',n:'Direkt abgeben',t:'Andere LBRY Oxide laden direkt bei dir, auch wenn dein Port zu ist. Dein Node trägt dafür deine vollständigen Videos ins LBRY-Netz ein.',w:'Deine IP-Adresse steht dort dabei',roles:['seed'],def:'0',why:'Nur in der Rolle Seeder'},
 {k:'share_watched',n:'Weitergeben, was ich schaue',t:'Gesehenes bleibt auf deinem Node, bis er den Platz braucht, und andere LBRY Oxide laden es direkt bei dir, auch ohne offenen Port.',w:'Deine IP-Adresse steht öffentlich bei diesen Videos',roles:['aus','seed','serve'],def:'0'},
 {k:'portmap',n:'Ports automatisch freigeben',t:'Dein Node bittet den Router, den Port zu öffnen (UPnP, NAT-PMP, IPv6). Klappt das, gibst du direkt ab, ohne Brücke. Von Hand geöffnete Ports gehen genauso.',w:'',roles:['aus','seed','serve'],def:'1',why:'Wähle zuerst im Reiter „Netz“ eine Rolle.'}];
let role='aus',roleAt=0,cfg={},pm=null;
function sw(on,dis,fn,label){const b=document.createElement('button');b.type='button';b.className='wg-sw';b.setAttribute('role','switch');b.setAttribute('aria-checked',on?'true':'false');b.setAttribute('aria-label',label);b.disabled=!!dis;if(!dis)b.onclick=fn;return b}
function val(k,def){const v=cfg[k];return (v===undefined||v==='')?def:v}
function row(n,t,w,on,dis,why,fn){const d=document.createElement('div');d.className='wg-row'+(dis?' off':'');const x=document.createElement('div');x.className='wg-tx';
 const b=document.createElement('b');b.textContent=T(n);x.appendChild(b);const s=document.createElement('small');s.textContent=T(t);x.appendChild(s);
 if(dis){const e=document.createElement('em');e.textContent=T(why);x.appendChild(e)}else if(w){const e=document.createElement('em');e.textContent=T(w);x.appendChild(e)}
 d.appendChild(x);if(fn)d.appendChild(sw(on,dis,fn,T(n)));return d}
/*Was der Router zuletzt geantwortet hat. Ein Server mit eigener öffentlicher Adresse hat keinen*/
function router(){return !pm||pm.local_public||pm.v4==='aus'?'':pm.v4==='ok'||pm.v6==='ok'?'Freigegeben':pm.v4==='suche'?'Der Node fragt deinen Router …':'Keine Freigabe'}
function paint(){
 const box=$('wg_rows'),dir=$('wg_dir');if(!box||!dir)return;
 const sig=role+!!(window.szWay?szWay():{}).always+document.documentElement.classList.contains('phone')+JSON.stringify(cfg)+router()+FW.sig;if(paint.s===sig)return;paint.s=sig;
 box.textContent='';dir.textContent='';
 ROWS.forEach(R=>{if(R.k==='portmap'&&document.documentElement.classList.contains('phone')||R.k==='seed_direct'&&role!=='seed')return;const br=R.k==='seed_direct'&&role==='seed'&&!!(window.szWay?szWay():{}).always,ok=R.roles.indexOf(role)>=0&&!br,on=val(R.k,R.def)==='1'&&!br;
  box.appendChild(row(R.n,R.t,R.k==='portmap'&&on?router():R.w,on,!ok,br?'Du nutzt immer eine Brücke.':role==='aus'?'Wähle zuerst im Reiter „Netz“ eine Rolle.':R.why,()=>{const b={};b[R.k]=on?'0':'1';fetch('/api/settings',{method:'POST',body:JSON.stringify(b)}).then(()=>{cfg[R.k]=on?'0':'1';paint.s='';paint()})}))});
 if(FW.win)box.appendChild(row('Windows-Firewall',FW.text(),FW.note(),FW.on,!FW.can,FW.note(),()=>FW.set(!FW.on)));
 const isb=role==='serve';
 dir.appendChild(row('Verzeichnis','Du merkst dir, welcher Seeder welche Blobs hat, und sagst anderen, wo sie fragen sollen. Bei einer Brücke ist das immer an.','',true,!isb,'Nur in der Rolle Brücke',null));
}
async function tick(){
 try{const b=await (await fetch('/api/bridge')).json();const m=b&&b.mode;if(m==='seed'||m==='serve'){role=m;roleAt=Date.now()}else if(Date.now()-roleAt>15000)role='aus'}catch(e){}
 try{pm=await (await fetch('/api/portmap')).json()}catch(e){}
 await FW.load();
 try{const j=await (await fetch('/api/settings')).json();const c={};(j.settings||[]).forEach(x=>{c[x.key]=x.value===''?'':x.value});cfg=c}catch(e){}
 paint();
}
document.addEventListener('fw',paint);tick();setInterval(()=>{if(document.visibilityState==='visible'&&$('wg_rows')&&$('wg_rows').offsetParent)tick()},3000);
const b=document.querySelector('#br_tabs [data-bp=wg]');if(b)b.addEventListener('click',()=>setTimeout(tick,50));
})();
/*ZENSUS: wie viele LBRY Oxide es gibt, wer in den letzten 24 Stunden wann da war und was sie zusammen halten. Gezählt wird im Node (census.rs), der Verlauf liegt in census_days.rs*/
(function(){
const s=document.querySelector('section[data-tab=netz]');if(!s||GUEST)return;
const T=T0,L=(de,en)=>LANG==='en'?en:de,DAY=86400,HOUR=3600;
{const e=document.createElement('style');e.textContent=`
#cz_card{border-bottom:0;font-variant-numeric:tabular-nums}.czh{display:flex;justify-content:space-between;align-items:flex-start;gap:14px}.czh h3{font-size:20px;line-height:1.25;font-weight:600;margin:0;letter-spacing:-.01em}.czh .sm{margin-top:4px}
#cz_run{flex:none;display:flex;align-items:center;gap:7px;border:0;background:none;padding:6px 0;color:var(--mut);font-size:13.5px;font-weight:500;white-space:nowrap;box-shadow:none}#cz_run:hover{color:var(--fg)}#cz_run svg{width:14px;height:14px;stroke:currentColor;fill:none;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}#cz_run.run svg{animation:czd 1.1s linear infinite}@keyframes czd{to{transform:rotate(360deg)}}@media(prefers-reduced-motion:reduce){#cz_run.run svg{animation:none}}
.czz{display:flex;gap:18px;margin:14px 0 0}.czz[hidden]{display:none}.czz button{border:0;background:none;box-shadow:none;color:var(--mut);padding:5px 0;font-size:13.5px;font-weight:450}.czz button.on{color:var(--fg)}
#cz_c svg{display:block;width:100%;touch-action:pan-y;overflow:visible}#cz_c text{font-family:inherit;font-size:11px;fill:var(--mut)}
.czl{display:flex;flex-wrap:wrap;gap:4px 18px;color:var(--mut);font-size:13px;margin:9px 0 0}.czl span{display:flex;align-items:center}.czl b{color:var(--fg);font-weight:600;margin-left:6px}.czl i{width:14px;margin-right:7px;border-top:1.5px solid var(--ac)}.czl i.q{border-top:1.5px dotted var(--mut)}
.czt{display:flex;justify-content:space-between;align-items:baseline;gap:12px;margin:30px 0 4px;font-size:15px;font-weight:600}.czt span{font-size:12.5px;font-weight:400;color:var(--mut);text-align:right}
.czo{display:grid;grid-template-columns:52px 1fr 66px;column-gap:10px;align-items:center;min-height:27px;font-size:13px}.czo>:first-child{color:var(--mut)}.czo>:last-child{text-align:right;font-weight:500;white-space:nowrap}.czo.me>:first-child{color:var(--fg);font-weight:600}.czo .w{display:none;color:var(--mut);text-align:right;white-space:nowrap}
.czs{display:flex;justify-content:space-between;align-items:center;height:13px}.czs i{flex:none;width:min(calc((100% - 69px)/24),9px);height:2px;border-radius:1px;background:var(--fg);opacity:.14}.czs i.on{height:13px;background:var(--ac);opacity:.5}.me .czs i.on{opacity:.82}.czs.all{height:26px;align-items:flex-end}.czs.all i{background:var(--ac);opacity:.3}.czs.all i:last-child{opacity:.85}
.czx{position:relative;height:17px;font-size:11px;color:var(--mut)}.czx span{position:absolute;top:1px;transform:translateX(-50%);white-space:nowrap}.czx span:first-child{transform:none}.czx span:last-child{transform:none;right:0}
.czn{color:var(--mut);font-size:12.5px;line-height:1.55;margin:10px 0 0}#cz_more{border:0;background:none;box-shadow:none;padding:8px 0 0;color:var(--ac);font-size:13px}
.czk{display:grid;grid-template-columns:40px 1fr auto;column-gap:10px;align-items:center;height:37px;font-size:13.5px;position:relative;border-bottom:1px solid var(--bd)}.czk.s{grid-template-columns:1fr auto}.czk>.m{color:var(--mut);font-size:13px}.czk>:last-child{font-weight:550}.czk::after{content:"";position:absolute;left:0;bottom:-1px;height:1.5px;width:var(--w,0);background:var(--ac);opacity:.85}
.czf{margin-top:26px}.czf .sr{border-top:1px solid var(--bd)}
@media(min-width:900px){.czo{grid-template-columns:64px 1fr 92px 124px 72px;column-gap:16px}.czo .w{display:block}}`;document.head.appendChild(e)}
const c=el('div','card');c.id='cz_card';c.dataset.ngc='cz';s.appendChild(c);
const h=el('div','czh'),ht=el('div'),h3=el('h3'),hs=el('div','sm mut'),run=el('button'),msg=el('div','sm mut'),zz=el('div','czz'),box=el('div'),leg=el('div','czl'),rows=el('div');
run.id='cz_run';run.type='button';box.id='cz_c';msg.style.marginTop='10px';msg.setAttribute('role','status');ht.style.minWidth='0';ht.append(h3,hs);h.append(ht,run);c.append(h,msg,zz,box,leg,rows);
const RI='<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 12a8 8 0 1 1-2.6-5.9M20 4v4.4h-4.4"/></svg>';
let J=null,H={week:[],days:[]},R='30',timer=0,sg='',full=false;try{R=localStorage.getItem('czr')||'30'}catch(e){}
const svg=(t,a,p,x)=>{const e=document.createElementNS('http://www.w3.org/2000/svg',t);for(const k in a)e.setAttribute(k,a[k]);if(x!==undefined)e.textContent=x;if(p)p.appendChild(e);return e};
const day=(t,o)=>new Date(t*1000).toLocaleDateString(LOC,o||{day:'numeric',month:'short'});
const pct=v=>v.toLocaleString(LOC,v>=10?{maximumFractionDigits:0}:{maximumSignificantDigits:2})+' %';
/*Hochgerechnete Zahlen: „rund“ und zwei Stellen, die zählen*/
const about=n=>J.about&&n>0?L('rund ','around ')+Number(n.toPrecision(2)).toLocaleString(LOC):nf(n);
const ago=t=>{const m=Math.max(0,Math.round((Date.now()/1000-t)/60));if(m<2)return L('Gerade gezählt','Counted just now');const n=m<90?m:m<2880?Math.round(m/60):Math.round(m/1440),u=m<90?['Minuten','minutes']:m<2880?['Stunden','hours']:['Tagen','days'];return L('Vor '+n+' '+u[0]+' gezählt','Counted '+n+' '+u[1]+' ago')};

/*Überschrift: verglichen wird mit der Zählung vor einer Woche, sonst mit der ältesten, die wenigstens zwei Tage her ist*/
function head(){if(!J||!J.v)return[T('Noch nicht gezählt'),T(DROID?'Tippe auf „Neu zählen“, dann fragt die App im LBRY-Netz nach.':'Dein Node zählt alle sechs Stunden von selbst, zum ersten Mal kurz nach dem Start. Mit „Neu zählen“ geht es sofort.')];
 const n=J.seen,b=p=>J.at-p[0],near=H.days.filter(p=>b(p)>=6*DAY&&b(p)<=9*DAY).sort((x,y)=>Math.abs(b(x)-7*DAY)-Math.abs(b(y)-7*DAY))[0],old=near||H.days.find(p=>b(p)>=2*DAY&&b(p)<6*DAY);
 if(!old)return[L(nf(n)+' LBRY Oxide im Netz',nf(n)+' LBRY Oxide in the network'),J.on===n?L('Alle sind gerade an','All of them are on right now'):!J.on?L('Davon ist gerade keiner an','None of them is on right now'):L(nf(J.on)+' davon '+(J.on===1?'ist':'sind')+' gerade an',nf(J.on)+' of them '+(J.on===1?'is':'are')+' on right now')];
 const m=old[1],d=Math.round(b(old)/DAY),w=near?L('vor einer Woche','a week ago'):L('vor '+d+' Tagen',d+' days ago');
 return[T(n>m?'Das Netz wächst':n<m?'Das Netz ist kleiner geworden':'Das Netz ist stabil'),n===m?L(nf(n)+' LBRY Oxide, so viele wie '+w,nf(n)+' LBRY Oxide, as many as '+w):L(nf(n)+' LBRY Oxide, '+w+' '+(m===1?'war es ':'waren es ')+nf(m),nf(n)+' LBRY Oxide, '+w+' there '+(m===1?'was ':'were ')+nf(m))]}

/*Die Kurve: durchgezogen, wer in 24 Stunden da war, gepunktet, wer gerade an ist*/
function legend(p,when){leg.textContent='';if(!p)return;const one=(q,t,v)=>{const x=el('span');x.append(el('i',q),t);if(when!==undefined)x.appendChild(el('b',null,nf(v)));leg.appendChild(x)};one('',T('in 24 Stunden gesehen'),p[1]);one('q',T('gerade an'),p[2]);if(when){const x=el('span',null,when);x.style.marginLeft='auto';leg.appendChild(x)}}
function curve(){box.textContent='';const now=Date.now()/1000,P=R==='7'?H.week:R==='30'?H.days.filter(p=>p[0]>now-30*DAY):H.days;zz.hidden=Math.max(H.days.length,H.week.length)<2;
 if(P.length<2)return legend(P[0]||J&&J.v&&[J.at,J.seen,J.on],'');
 const W=Math.max(280,box.clientWidth||340),Hh=W>620?168:132,o=12,u=22,t0=P[0][0],t1=P[P.length-1][0],e=P[P.length-1],mx=Math.max(...P.map(p=>p[1]),1),r=12+7.5*nf(Math.max(e[1],e[2])).length,X=t=>1+(W-1-r)*(t-t0)/Math.max(1,t1-t0),Y=v=>Hh-u-(Hh-u-o)*v/mx;
 const line=k=>{let d='M'+X(t0).toFixed(1)+' '+Y(P[0][k]).toFixed(1);for(let i=1;i<P.length;i++){const a=X(P[i-1][0]),b=X(P[i][0]),m=((a+b)/2).toFixed(1);d+='C'+m+' '+Y(P[i-1][k]).toFixed(1)+' '+m+' '+Y(P[i][k]).toFixed(1)+' '+b.toFixed(1)+' '+Y(P[i][k]).toFixed(1)}return d};
 const g=svg('svg',{viewBox:`0 0 ${W} ${Hh}`,height:Hh,role:'img','aria-label':T('Verlauf')+': '+P[0][1]+' → '+e[1]},box);g.style.marginTop='8px';
 svg('line',{x1:0,x2:X(t1),y1:Y(0),y2:Y(0),stroke:'var(--fg)','stroke-opacity':.12},g);svg('path',{d:line(2),fill:'none',stroke:'var(--mut)','stroke-width':1.3,'stroke-dasharray':'.1 4','stroke-linecap':'round'},g);svg('path',{d:line(1),fill:'none',stroke:'var(--ac)','stroke-width':1.6,'stroke-linecap':'round'},g);
 /*Am Ende stehen beide Werte, außer sie sind gleich*/
 const ya=Y(e[1])+4,yb=Math.max(Y(e[2])+4,ya+13);svg('text',{x:X(t1)+7,y:ya,style:'fill:var(--fg);font-size:12px;font-weight:600'},g,nf(e[1]));if(e[2]!==e[1])svg('text',{x:X(t1)+7,y:yb,style:'font-size:12px'},g,nf(e[2]));
 const lab=R==='all'&&t1-t0>300*DAY?{month:'short',year:'numeric'}:undefined,today=new Date(t1*1000).toDateString()===new Date().toDateString(),n=W>620?5:3;
 for(let i=0;i<=n;i++){const t=t0+(t1-t0)*i/n;svg('text',{x:i===n?W:X(t),y:Hh-5,'text-anchor':i===0?'start':i===n?'end':'middle'},g,i===n&&today?T('heute'):day(t,lab))}
 const ln=svg('line',{y1:o-4,y2:Hh-u,stroke:'var(--fg)','stroke-opacity':0},g),d1=svg('circle',{r:2.9,fill:'var(--ac)'},g),d2=svg('circle',{r:2.2,fill:'var(--mut)'},g);
 const at=(i,user)=>{const p=P[i],x=X(p[0]);d1.setAttribute('cx',x);d1.setAttribute('cy',Y(p[1]));d2.setAttribute('cx',x);d2.setAttribute('cy',Y(p[2]));ln.setAttribute('x1',x);ln.setAttribute('x2',x);ln.setAttribute('stroke-opacity',user?.22:0);legend(p,user?R==='7'?new Date(p[0]*1000).toLocaleString(LOC,{weekday:'short',hour:'2-digit',minute:'2-digit'}):day(p[0],{day:'numeric',month:'long'}):undefined)};
 at(P.length-1);const mv=ev=>{const q=g.getBoundingClientRect(),x=(ev.clientX-q.left)/q.width*W;let b=0;P.forEach((p,i)=>{if(Math.abs(X(p[0])-x)<Math.abs(X(P[b][0])-x))b=i});at(b,1)};
 g.addEventListener('pointerdown',mv);g.addEventListener('pointermove',mv);g.addEventListener('pointerleave',()=>at(P.length-1))}

const title=(t,sub)=>{const h=el('div','czt',T(t));h.appendChild(el('span',null,sub));rows.appendChild(h)};
const note=t=>rows.appendChild(el('p','czn',t));
const HOW={o:'Offen',d:'Direkt',s:'Still'},ALLOFF='0'.repeat(24);
const up=x=>{const d=Math.floor(x/DAY),o=Math.round(x/HOUR);return d>=2?L('seit '+d+' Tagen','for '+d+' days'):o>=2?L('seit '+o+' Stunden','for '+o+' hours'):L('seit '+Math.max(1,Math.round(x/60))+' Minuten','for '+Math.max(1,Math.round(x/60))+' minutes')};
/*Beginn der Stunde Nummer i von 24, die letzte ist die laufende*/
const hourAt=i=>new Date((Math.floor(J.at/HOUR)-23+i)*HOUR*1000),clock=i=>LANG==='en'?hourAt(i).toLocaleTimeString(LOC,{hour:'numeric'}).replace(/^\d+$/,'$&:00'):hourAt(i).getHours()+' Uhr';

/*Wer war wann da: je Node ein Strich für jede der letzten 24 Stunden*/
/*Wer sich nur gemeldet hat, steht nicht einzeln da*/
const quiet=more=>{const n=J.mute;if(n)note(L((n===1?more?'1 weiterer hat':'1 Node hat':nf(n)+(more?' weitere haben':' Nodes haben'))+' sich gemeldet, '+(n===1?'antwortet':'antworten')+' aber nicht. Ältere Versionen nennen ihre Stunden nicht.',(n===1?more?'1 more has announced itself but does':'1 node has announced itself but does':nf(n)+(more?' more':' nodes')+' have announced themselves but do')+' not answer. Older versions do not report their hours.'))};
function nodes(){const A=J.hours,mx=Math.max(1,...A),known=J.seen-(J.mute||0),l=full?J.list:J.list.slice(0,24);title('Nodes',T('die letzten 24 Stunden'));if(!l.length)return quiet();
 {const r=el('div','czo'),s=el('div','czs all');s.setAttribute('role','img');s.setAttribute('aria-label',A.map((v,i)=>clock(i)+': '+v).join(', '));A.forEach(v=>{const i=el('i');i.style.height=Math.max(1.5,26*v/mx)+'px';s.appendChild(i)});r.append(el('span',null,T('Alle')),s,el('span','w'),el('span','w'),el('span',null,nf(J.on)+' '+T('an')));rows.appendChild(r);
  const x=el('div','czo'),t=el('div','czx');[0,6,12,18].forEach(i=>{const q=el('span',null,LANG==='en'||!i?clock(i):String(hourAt(i).getHours()));q.style.left=(100*i/24)+'%';t.appendChild(q)});t.appendChild(el('span',null,Date.now()/1000-J.at<HOUR?T('jetzt'):LANG==='en'?clock(23):String(hourAt(23).getHours())));x.append(el('span'),t,el('span','w'),el('span','w'),el('span'));x.style.minHeight='20px';rows.appendChild(x)}
 l.forEach(x=>{const r=el('div','czo'+(x.me?' me':'')),s=el('div','czs'),h=x.h||ALLOFF,n=h.split('1').length-1;for(const q of h)s.appendChild(el('i',q==='1'?'on':''));s.setAttribute('role','img');s.setAttribute('aria-label',L(n+' von 24 Stunden an','on for '+n+' of 24 hours'));
  r.append(el('span',null,T(x.me?'Du':HOW[x.how])),s,el('span','w',x.up===undefined?'':nf(x.videos)+' '+T(x.videos===1?'Video':'Videos')),el('span','w',x.up===undefined?'':up(x.up)),el('span',null,x.up===undefined?'–':npSz(x.bytes)));rows.appendChild(r)});
 if(J.list.length>l.length){const b=el('button',null,known>J.list.length?L('Die '+nf(J.list.length)+' größten zeigen','Show the '+nf(J.list.length)+' largest'):L('Alle '+nf(J.list.length)+' zeigen','Show all '+nf(J.list.length)));b.type='button';b.id='cz_more';b.onclick=()=>{full=true;body()};rows.appendChild(b)}
 else if(known>J.list.length)note(L('Gezeigt sind die '+nf(J.list.length)+' größten von '+nf(known)+'.','These are the '+nf(J.list.length)+' largest of '+nf(known)+'.'));
 quiet(1);
 const lo=Math.min(...A),av=Math.round(A.reduce((a,b)=>a+b,0)/24);
 note(T('Ein Strich ist eine Stunde.')+' '+(lo===Math.max(...A)?L('Es '+(lo===1?'war':'waren')+' durchgehend '+nf(lo)+' an.',nf(lo)+(lo===1?' was':' were')+' on all the time.'):av===lo?L('Meist '+(av===1?'war 1':'waren '+nf(av)+' zugleich')+' an.','Mostly '+nf(av)+(av===1?' was':' were')+' on.'):L('Im Schnitt waren '+nf(av)+' zugleich an, am wenigsten '+nf(lo)+' gegen '+clock(A.indexOf(lo))+'.','On average '+nf(av)+' were on at the same time, the fewest '+nf(lo)+' around '+clock(A.indexOf(lo))+'.')));
 note(T('Offen: von außen erreichbar. Direkt: Der Router ist zu, andere LBRY Oxide kommen trotzdem durch. Still: hat sich gemeldet, antwortet aber nicht.'))}

function body(){rows.textContent='';if(!J||!J.v)return own();nodes();const C=J.copies,n=C.one+C.two+C.three+C.more;
 /*Mit nur einem Node gibt es nichts zu vergleichen*/
 if(n&&C.nodes>1){title('Kopien',T('wie viele Nodes ein Video haben'));const top=Math.max(C.one,C.two,C.three,C.more);[[C.one,'1×'],[C.two,'2×'],[C.three,'3×'],[C.more,'4× +']].forEach(([v,t])=>{const k=el('div','czk'),q=J.about?Math.round(J.videos*v/n):v;k.style.setProperty('--w',100*v/top+'%');k.append(el('span',null,t),el('span','m',about(q)+' '+T(q===1?'Video':'Videos')),el('span',null,pct(100*v/n)));rows.appendChild(k)});
  if(!J.sure)note(T('Ältere LBRY Oxide fehlen hier, sie nennen ihre Videos nicht.'))}
 const twice=J.sure&&J.videos<J.copies_all,sum=(t,v)=>{const k=el('div','czk s');k.append(el('span','m',T(t)),el('span',null,npSz(v)));rows.appendChild(k)};
 title('Zusammen',about(J.videos)+' '+T(J.videos===1?'Video':twice?'verschiedene Videos':'Videos'));if(twice){sum('ohne doppelte',J.bytes_once);sum('mit allen Kopien',J.bytes)}else sum('alles zusammen',J.bytes);
 own()}
/*Ganz unten: von wann die Zahlen sind, und der Schalter zum Mitmachen. Das Handy meldet sich nicht*/
function own(){const f=el('div','czf');
 if(J&&J.v)f.appendChild(el('p','czn',ago(J.at)+(DROID?'. ':L(', danach alle sechs Stunden von selbst. ',', then every six hours by itself. '))+T('Die Zahlen nennt jeder Node selbst, geprüft sind sie nicht.')+(H.days.some(p=>!p[3])?' '+T('Ältere Werte der Kurve haben andere Nodes gezählt.'):'')));
 if(!DROID){const r=el('div','sr'),l=el('label','srl',T('Beim Zensus mitmachen')),w=el('input','sw'),m=el('div','sm mut');w.type='checkbox';w.id='cz_on';l.htmlFor='cz_on';r.append(l,w);if(f.firstChild)r.style.marginTop='16px';
  const p=el('p','czn',T('Dein Node meldet stündlich, dass er an ist. Auf Nachfrage nennt er Zahl und Größe seiner Videos, Laufzeit, Version und Prüfwerte von bis zu 512 Videos, die er ohnehin anbietet. Keine Titel, keine Namen, nichts zum Wallet.'));f.append(r,p,m);
  fetch('/api/settings').then(x=>x.json()).then(j=>{const x=(j.settings||[]).find(y=>y.key==='census_public');w.checked=!x||String(x.value!==''&&x.value!=null?x.value:x.default)!=='0'}).catch(()=>{});
  w.onchange=async()=>{m.textContent='';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({census_public:w.checked?'1':'0'})})).json();if(!j.ok)throw new Error(j.error)}catch(e){w.checked=!w.checked;m.textContent=T(e.message||'Der Node antwortet nicht.')}}}
 rows.appendChild(f)}

function tabs(){zz.textContent='';[['7',T('7 Tage')],['30',T('30 Tage')],['all',T('Alles')]].forEach(([k,t])=>{const b=el('button',R===k?'on':'',t);b.type='button';b.setAttribute('aria-pressed',R===k);b.onclick=()=>{R=k;try{localStorage.setItem('czr',k)}catch(e){}tabs();curve()};zz.appendChild(b)})}
function state(){const r=J&&J.running;run.disabled=!!r;run.classList.toggle('run',!!r);run.innerHTML=RI;run.appendChild(el('span',null,T(r?'Zählt …':'Neu zählen')));
 msg.textContent=!J?'':r?J.phase===2&&J.total?L(nf(J.done)+' von '+nf(J.total)+' Nodes gefragt',nf(J.done)+' of '+nf(J.total)+' nodes asked'):T('Sucht im LBRY-Netz …'):J.error?T(J.error):'';msg.hidden=!msg.textContent}
function paint(){const[a,b]=head();h3.textContent=a;hs.textContent=b;tabs();curve();body()}
const seen=()=>!document.hidden&&!s.hidden&&s.dataset.ng==='cz'&&!!c.offsetParent;
async function load(){clearTimeout(timer);if(!seen())return;let j=null;try{j=await (await fetch('/api/census')).json()}catch(e){}
 if(j&&j.ok){const n=JSON.stringify([j.at,j.v,LANG,document.documentElement.dataset.theme]);J=j;state();if(n!==sg&&!j.running||!sg){try{H=await (await fetch('/api/census/days')).json()}catch(e){}if(!j.running)sg=n;paint()}}
 timer=setTimeout(load,j&&j.running?1500:60000)}
run.onclick=async()=>{run.disabled=true;let e='';try{const j=await (await fetch('/api/census/run',{method:'POST'})).json();if(!j.ok)e=j.error||'Fehler'}catch(x){e='Der Node antwortet nicht.'}if(e){run.disabled=false;msg.hidden=false;msg.textContent=T(e);return}sg='x';setTimeout(load,300)};
{const w=window.showTab;window.showTab=function(){const r=w.apply(this,arguments);load();return r}}
{const b=$('ntb_netz');if(b)b.addEventListener('click',()=>setTimeout(load,0))}
document.addEventListener('visibilitychange',load);
{let w=0,t=0;new ResizeObserver(()=>{if(box.clientWidth!==w){w=box.clientWidth;clearTimeout(t);t=setTimeout(()=>{if(seen())curve()},120)}}).observe(box)}
state();h3.textContent=T('Zensus');load();
})();
/*SCENE-V1*/
(function(){
var host=document.getElementById('nz_found');if(!host||!host.parentNode)return;
var T=function(x){return window.tr?window.tr(x):x};
var AC=(getComputedStyle(document.documentElement).getPropertyValue('--ac')||'').trim()||'#19c9b8';var COL={aus:AC,seed:AC,serve:AC,onr:AC,dir:AC};
var show=true;
var css=document.createElement('style');
css.textContent='.sz{margin-top:10px}.sz-h{display:flex;justify-content:space-between;align-items:center;gap:8px;font-size:13px;color:var(--mut)}.sz-h b{font-weight:600}.sz canvas{width:100%;height:230px;display:block}.sz.sv canvas{height:300px;touch-action:manipulation;cursor:pointer}.sz-cap{font-size:14px;line-height:1.5;color:var(--fg);min-height:44px}.sz-cap em{font-style:normal;font-weight:600}.sz-sw{padding:4px 10px;min-height:32px;font-size:12px}.sz-rl{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px;margin:12px 0 8px}.sz-rl button{display:flex;flex-direction:column;gap:2px;align-items:center;padding:10px 4px;min-height:52px;--rc:var(--ac)}.sz-rl small{font-size:11px;color:var(--mut)}.sz-rl button.on{border-color:var(--rc);box-shadow:0 0 0 1px var(--rc) inset}.sz-rl button.lock{opacity:.55;border-style:dashed}.sz-op{display:flex;flex-wrap:wrap;gap:8px;margin:0 0 6px}.sz-op button{min-height:40px;padding:6px 12px;border-radius:999px;--oc:#fff}.sz-op button.on{border-color:var(--oc);box-shadow:0 0 0 1px var(--oc) inset}.sz-op button.lock{opacity:.5;border-style:dashed}.sz-ck{display:flex;gap:10px;align-items:center;flex-wrap:wrap;font-size:12px;color:var(--mut);margin:0 0 8px}.sz-ck button{padding:2px 10px;min-height:28px;font-size:12px}.sz-fw{display:none;gap:10px;align-items:center;flex-wrap:wrap;font-size:13px;line-height:1.45;margin:0 0 10px}.sz-fw button{padding:4px 14px;min-height:32px;font-size:13px;border:1px solid var(--ac);border-radius:10px}.sz-why{font-size:13px;line-height:1.45;color:var(--warn,#c98a1a);min-height:0;margin:0 0 6px}.sz-ex{font-size:13px;line-height:1.5;color:var(--mut)}.sz-ex b{color:var(--fg);font-weight:600}.sz-on #br_roles,.sz-on #br_modebox,.sz-on #brl_seed,.sz-on #brl_dir,.sz-on #brl_onr,.sz-on #brl_pm,.sz-on #br_adv1{display:none!important}';
document.head.appendChild(css);
var box=document.createElement('div');box.id='nz_scene';box.className='sz';
box.innerHTML='<div class="sz-h"><span id="sz_role"></span></div><canvas id="sz_c" role="img"></canvas><div id="sz_cap" class="sz-cap" aria-live="polite"></div><div id="sz_ctl"><div class="mq" hidden></div><div class="sz-rl" id="sz_rl"></div><div class="sz-why" id="sz_why"></div><div class="sz-ck" id="sz_ck"></div><div class="sz-fw" id="sz_fw"></div><div class="sz-op" id="sz_op"></div><div class="sz-ex" id="sz_ex"></div></div>';
host.parentNode.insertBefore(box,host);
var cv=document.getElementById('sz_c'),cx=cv.getContext('2d'),cap=document.getElementById('sz_cap');
var W=0,H=0,DPR=Math.min(2,window.devicePixelRatio||1),last=0,acc=0;
var reduce=window.matchMedia&&matchMedia('(prefers-reduced-motion: reduce)').matches;
var S={mode:'off',links:[],found:[],seeders:0,hashes:0,cache:null,today:0,limit:0,lastGet:-1,tx:0,rx:0,peers:0,net:0,onr:false,dir:false,ok:false};
var disp={tx:0,rx:0},kRole={aus:0,seed:0,serve:0},kOnr=0,kDir=0,prevGet=-1;
var parts=[],rip=[],dots=[];
function R(a,b){return a+Math.random()*(b-a)}
function lerp(a,b,t){return a+(b-a)*t}
function al(h,a){var v=Math.max(0,Math.min(255,Math.round(a*255))).toString(16);return h+(v.length<2?'0'+v:v)}
function nf(n){return Number(n).toLocaleString(document.documentElement.lang==='en'?'en-US':'de-DE')}
function dec(n,d){return nf(Number(n.toFixed(d)))}
function mbs(b){return b>=1e6?dec(b/1e6,1)+' MB/s':b>=1e3?dec(b/1e3,0)+' KB/s':dec(b,0)+' B/s'}
function gb(b){return b>=1e9?dec(b/1e9,1)+' GB':dec(b/1e6,0)+' MB'}
var HOLD=null;function hold(k){HOLD={k:k,t:Date.now()+30000}}
window.szRoleNow=function(){return role()};
window.szHeld=function(){return HOLD&&Date.now()<HOLD.t}
function role(){var m=S.mode==='serve'?'serve':S.mode==='seed'?'seed':'aus';if(HOLD){if(Date.now()>=HOLD.t||m===HOLD.k)HOLD=null;else return HOLD.k}return m}
function mk(n){while(dots.length<n)dots.push({x:R(.05,.95),y:R(.08,.92),vx:R(-.0003,.0003),vy:R(-.0003,.0003),ph:R(0,6.28)});dots.length=n}
function sync(){box.querySelector('canvas').style.display=cap.style.display=document.getElementById('sz_ctl').style.display=show?'':'none';document.documentElement.classList.toggle('sz-on',show);}
function vis(){return show&&!document.hidden&&box.offsetParent!==null}
function j(u){return fetch(u).then(function(r){return r.json()}).catch(function(){return null})}
async function poll(){
 if(!vis()||poll.on)return;poll.on=1;try{await pull()}finally{poll.on=0}}
async function pull(){
 var r=await Promise.all([j('/api/bridge'),j('/api/traffic'),j('/api/settings'),j('/api/status'),j('/api/capabilities'),FW.load()]);var nc=r[4];if(nc&&nc.ok){var pc=S.cap;if(pc&&pc.ok){['seed','serve'].forEach(function(k){if(nc[k]&&nc[k].why==='checking'&&pc[k]&&pc[k].why!=='checking'){nc[k]=pc[k]}})}S.cap=nc;S.way=nc.way||null}S.dir=me();
 var b=r[0],tr=r[1],se=r[2],s=r[3];if(!b)return;
 S.ok=true;S.mode=b.mode||'off';S.links=b.links||[];S.found=b.found||[];S.seeders=b.seeders||0;S.hashes=b.hashes||0;S.videos=b.videos||0;S.cache=b.cache||null;
 S.today=b.stats?b.stats.today:0;S.limit=b.stats?b.stats.limit:0;S.lastGet=b.stats?b.stats.last_get:-1;S.hashes=b.mode==='seed'&&b.stats?b.stats.offered:S.hashes;
 if(tr&&tr.rate){S.tx=tr.rate.tx||0;S.rx=tr.rate.rx||0;S.peers=tr.peer_n||0}
 var g=function(k){var x=((se&&se.settings)||[]).find(function(y){return y.key===k});return x?x.value:''};
 S.onr=g('offer_onramp')==='1';S.vz=g('offer_dir')==='1';S.keep=g('onramp_keep')==='1';
 if(s&&s.netsize)S.net=s.netsize;
 if(S.lastGet>=0&&prevGet>=0&&S.lastGet<prevGet+0&&S.lastGet<4)burst(2);
 prevGet=S.lastGet;
 mk(Math.max(10,Math.min(34,Math.round((S.net||150)/6))));
 box.classList.toggle('sv',role()==='serve');if(window.brSeed)await brSeed.load(role()==='serve');
 text();ctl();draw.done=false;
}

var RL=[{k:'seed',n:'Seeder',s:'wählt den Weg selbst'},{k:'aus',n:'Nur direkt',s:'mit offenem Port'},{k:'serve',n:'Brücke',s:'freiwillig'}];
var WY={no_iroh:'Geht hier nicht: dieses Programm wurde ohne iroh gebaut.',checking:'Dein Anschluss wird geprüft …',android:'Geht hier nicht: ein Handy hat keine feste öffentliche Adresse.',unverified:'Eine Brücke ist hier ungeprüft: Von außen konnte niemand testen, ob du erreichbar bist.',shared_address:'Eine Brücke betreiben geht hier nicht: dein Anschluss teilt sich die Adresse mit anderen, von außen kommt niemand an.',router_blocks:'Eine Brücke betreiben geht hier nicht: dein Router lässt keine Verbindungen von außen durch. Mit einer Portfreigabe geht es.',unreachable:'Eine Brücke betreiben geht hier nicht: dein Gerät ist von außen nicht erreichbar.'};
var SOFT={unverified:1};
function whyc(k){var c=S.cap;return c?(k==='serve'?c.serve.why:k==='seed'?c.seed.why:''):''}
function roleOk(k){var c=S.cap;if(!c||k===role())return true;if(SOFT[whyc(k)])return true;return k==='serve'?!!c.serve.ok:k==='seed'?!!c.seed.ok:true}
function why(k){var w=whyc(k);return w&&(SOFT[w]||!roleOk(k))?T(WY[w]||''):''}
/*Zu jeder Lage (way.rs) genau ein Satz. Was hier steht, tut der Node auch*/
var GT={phone:'Dein Handy gibt nichts ab und trägt sich nicht ins LBRY-Netz ein. Mit „Seeder“ gibt es ab, was vollständig bei dir liegt.',viewer:'Zuschauer-Modus: Dein Node gibt nichts ab. Ändern kannst du das unter „Mitmachen“.',off:'Der Node ist ausgeschaltet und gibt nichts ab.',hidden:'Die Sichtbarkeit ist aus: Dein Node trägt sich nicht als Anbieter ein.',direct:'Du bist von außen erreichbar und gibst direkt ab, ohne Brücke. Wer bei dir lädt, sieht deine IP-Adresse.',direct_unknown:'Du gibst direkt ab, sofern dein Port von außen offen ist. Das konnte noch niemand prüfen.',closed:'Von außen kommt niemand zu dir durch, deshalb gibst du gerade nichts ab. Öffne den Port am Router oder wähle „Seeder“, dann geht es auch ohne.',share:'Andere LBRY Oxide laden direkt bei dir, auch ohne offenen Port, und sehen dabei deine IP-Adresse. Die übrigen LBRY-Apps erreichen dich nur mit offenem Port, oder als „Seeder“ über eine Brücke.',share_phone:'Im WLAN laden andere LBRY Oxide direkt von deinem Handy, was vollständig darauf liegt. Sie sehen dabei deine IP-Adresse.',share_viewer:'Zuschauer-Modus: Gesehenes bleibt einen Tag. Bis dahin laden es andere LBRY Oxide direkt bei dir und sehen dabei deine IP-Adresse.',share_wait:'Du bist gerade im Mobilfunknetz. Dein Handy gibt erst im WLAN wieder ab.',bridge:'Eine Brücke gibt deine Videos weiter. Sie sieht, was du anbietest, und deine IP-Adresse. Wer dein Video lädt, sieht nur die Adresse der Brücke.',mesh:'Andere LBRY Oxide laden direkt bei dir, auch ohne offenen Port, und sehen dabei deine IP-Adresse. Für die übrigen LBRY-Apps sucht dein Node noch eine Brücke.',both:'Andere LBRY Oxide laden direkt bei dir und sehen dabei deine IP-Adresse. Für die übrigen LBRY-Apps gibt eine Brücke deine Videos weiter, sie sehen nur die Adresse der Brücke.',search:'Noch keine Brücke verbunden. Bis dahin kann niemand bei dir laden.',serve:'Du reichst Daten deiner Seeder weiter, nach außen mit deiner IP-Adresse. Deine eigenen Videos gibst du direkt ab.',serve_closed:'Achtung: Von außen kommt niemand zu dir durch. So erreicht auch niemand deine Seeder. Prüfe Port und Firewall.'};
window.szWay=function(){return S.way||{}};
function ph(){return !!(S.way&&S.way.phone)}
function rlab(x){return !ph()?x:x.k==='aus'?(shr()?{k:x.k,n:'Beim Schauen',s:'nur im WLAN'}:{k:x.k,n:'Nichts abgeben',s:'nur nutzen'}):x.k==='seed'?{k:x.k,n:x.n,s:'gibt Videos ab'}:x}
function giv(){var w=S.way;return w?w.giving:''}
function me(){return !!(S.way&&S.way.mesh&&S.way.mesh.on)}
/*Weitergeben, was man schaut (seen.rs): ohne Rolle, im Zuschauer-Modus und auf dem Handy*/
function shr(){var w=S.way||{};return !!(w.share&&w.share.set==='1')}
function dirNow(){var x=giv();return x==='direct'||x==='direct_unknown'||x==='share'}
function rtxt(r){var x=giv(),w=S.way||{},o=[GT[x==='bridge'&&me()?'both':x==='share'?(w.viewer?'share_viewer':ph()?'share_phone':x):x==='phone'&&shr()&&w.mobile?'share_wait':x]||''];
 if(r==='seed'&&x==='direct')o.push('Geht der Port später zu, gibt dein Node von selbst auf anderem Weg ab.');
 if(r==='seed'&&w.always&&(!ph()||w.pinned))o.push(w.pinned?'Du nutzt immer eine Brücke, zuerst die fest eingetragene.':'Du nutzt immer eine Brücke, auch wenn dein Port offen ist.');
 if(r==='serve')o.push(w.access==='invited'?'Zugang: nur Eingeladene.':'Zugang: offen für alle. Ändern kannst du das im Reiter „Brücke“.');return o.filter(Boolean)}
/*Seeder: Weg selbst wählen lassen oder immer eine Brücke nehmen*/
function setWay(v){hold(role());fetch('/api/settings',{method:'POST',body:JSON.stringify({seed_way:v})}).then(function(){[2300,5000,9000].forEach(function(t){setTimeout(poll,t)})});if(S.way)S.way.always=v==='bridge';ctl()}
var KT=[{v:'0',n:'Durchreichen',col:COL.onr,txt:'Du speicherst nichts. Ein Blob geht vom Seeder durch deine Brücke zum Client, höchstens ein paar Minuten im Arbeitsspeicher.'},{v:'1',n:'Selber speichern',lowdisk:true,col:COL.serve,txt:'Du behältst die ausgelieferten Blobs auf der Platte, mit Ablauf und Größenlimit. Der Seeder wird entlastet, aber du hältst dann fremde Inhalte.'}];
function ctl(){
 var rl=document.getElementById('sz_rl'),r=role();
 var sg=[r,S.vz,S.onr,S.dir,S.keep,giv(),S.way&&S.way.always,S.way&&S.way.access,S.way&&S.way.pinned,ph(),shr(),!!(S.way&&S.way.mobile),!!(S.way&&S.way.viewer),roleOk('seed'),roleOk('serve'),whyc('seed'),whyc('serve'),!!S.cap,document.documentElement.lang].join('|');
 if(ctl._s===sg){tidy(r);return}ctl._s=sg;
 if(!rl.children.length){RL.forEach(function(x){var b=document.createElement('button');b.type='button';b.dataset.k=x.k;b.style.setProperty('--rc',COL[x.k]);b.onclick=function(){pick(x.k)};rl.appendChild(b)})}
 Array.prototype.forEach.call(rl.children,function(b,i){var x=rlab(RL[i]),ok=roleOk(x.k);b.className=(r===x.k?'on':'')+(ok?'':' lock');b.innerHTML='<span>'+(ok?'':'\u{1F512} ')+T(x.n)+'</span><small>'+T(ok?(SOFT[whyc(x.k)]&&r!==x.k?'ungeprüft':x.s):'gesperrt')+'</small>'});
 var w=[];RL.forEach(function(x){if(x.k!==r&&(!roleOk(x.k)||SOFT[whyc(x.k)]))w.push(why(x.k))});document.getElementById('sz_why').textContent=w.filter(function(v,i){return v&&w.indexOf(v)===i}).join(' ');
 var op=document.getElementById('sz_op'),ex=rtxt(r);op.textContent='';
 if(r==='seed'&&!ph()){[['auto','Weg selbst wählen'],['bridge','Immer über eine Brücke']].forEach(function(o){var on=(S.way&&S.way.always?'bridge':'auto')===o[0],b=document.createElement('button');b.type='button';b.className=on?'on':'';b.setAttribute('aria-pressed',String(on));b.style.setProperty('--oc',COL.seed);b.textContent=(on?'● ':'○ ')+T(o[1]);b.onclick=function(){if(!on)setWay(o[0])};op.appendChild(b)})}
 if(r==='serve'){KT.forEach(function(o){var low=o.lowdisk&&S.cap&&S.cap.check&&S.cap.check.disk_free_gb>0&&S.cap.check.disk_free_gb<2;if(low){var lb=document.createElement('button');lb.type='button';lb.className='lock';lb.textContent='\u{1F512} '+T(o.n);lb.onclick=function(){document.getElementById('sz_why').textContent=T('Zu wenig freier Platz (unter 2 GB).')};op.appendChild(lb);return}var on=(S.keep?'1':'0')===o.v,b=document.createElement('button');b.type='button';b.className=on?'on':'';b.style.setProperty('--oc',o.col);b.textContent=(on?'● ':'○ ')+T(o.n);b.onclick=function(){keep(o.v)};op.appendChild(b);if(on)ex.push(o.txt)});if(!S.vz||!S.onr){fetch('/api/settings',{method:'POST',body:JSON.stringify({offer_dir:'1',offer_onramp:'1'})}).then(function(){setTimeout(poll,1200)})}}
 document.getElementById('sz_ex').innerHTML=ex.map(function(t){return T(t)}).join('<br><br>');
 tidy(r);
}
function tidy(r){ckPaint();fwPaint();
 var bar=document.getElementById('br_tabs'),ei=bar&&bar.querySelector('[data-bp=ei]'),op=document.getElementById('brtb_op');if(!bar||!ei)return;
 var a=document.getElementById('br_adv1'),sd=document.getElementById('br_seed');
 var aOk=!!a&&!a.hidden&&Array.prototype.some.call(a.querySelectorAll('label'),function(l){return getComputedStyle(l).display!=='none'});
 var sdOk=!!sd&&!sd.hidden;
 var setd=function(e,v){if(e&&e.style.display!==v)e.style.display=v};
 if(a)setd(a,aOk?'':'none');
 setd(ei,(r==='seed'&&sdOk)?'':'none');
 if(op)setd(op,r==='serve'?'':'none');
 var cbx=document.getElementById('br_cachebox');if(cbx&&cbx.hidden===!!S.keep)cbx.hidden=!S.keep;
 var on=bar.querySelector('.brtb.on');
 if(on&&on.style.display==='none'){var n=bar.querySelector('[data-bp=nz]');n&&n.click()}
 var inf=document.getElementById('nz_info'),ex=document.getElementById('nz_ex'),ctlb=document.getElementById('sz_ctl');
 if(ctlb&&inf&&!inf.dataset.mv){inf.dataset.mv='1';var par=ctlb.parentNode;par.appendChild(inf);if(ex)par.appendChild(ex)}
}
function ckPaint(){var c=S.cap,e=document.getElementById('sz_ck');if(!e||!c||!c.check)return;var k=c.check,t;
 if(k.running)t=T('Prüfung läuft …');else if(k.age<0)t=T('Die Prüfung startet gleich …');else if(k.dht===false)t=T('Netz noch nicht bereit, die Prüfung wird später wiederholt.')+(k.disk_free_gb?' · '+T('frei')+' '+k.disk_free_gb+' GB':'');else{var m=Math.floor(k.age/60);t=T('Geprüft')+' '+(m<1?T('gerade eben'):T('vor {m} Min.').replace('{m}',m))+' · '+T('Brücken gefunden')+': '+k.bridges+' · '+T('Von außen erreichbar')+': '+T(k.reach==='ok'?'ja':k.reach==='no'?'nein':'ungeprüft')+(k.disk_free_gb?' · '+T('frei')+' '+k.disk_free_gb+' GB':'')}
 if(e._t===t)return;e._t=t;e.textContent='';var sp=document.createElement('span');sp.textContent=t;e.appendChild(sp);
 if(!k.running&&k.age>=0&&k.dht!==false){var b=document.createElement('button');b.type='button';b.className='alt';b.textContent=T('Erneut prüfen');b.onclick=function(){b.disabled=true;fetch('/api/capabilities/check',{method:'POST'}).then(function(){[1500,6000,15000,30000].forEach(function(d){setTimeout(poll,d)})})};e.appendChild(b)}}
/*Windows: Nur wenn der Node direkt abgeben könnte und ihn noch niemand erreicht hat. Bei geteilter Adresse hilft auch eine offene Firewall nicht*/
function fwPaint(){var e=document.getElementById('sz_fw'),x=giv(),c=S.cap||{},w=S.way||{},h=null;if(!e)return;
 if(FW.win&&/^(direct_unknown|closed|bridge|search|serve|serve_closed)$/.test(x)&&w.reach!=='yes'&&!(w.always&&role()==='seed')&&!/^(cgnat|dslite)$/.test(c.kind||''))h=FW.hint();
 var k=h?h.join('|'):'';if(e._k===k)return;e._k=k;e.textContent='';e.style.display=h?'flex':'none';if(!h)return;
 var sp=document.createElement('span');sp.textContent=h[0];e.appendChild(sp);
 if(h[1]){var b=document.createElement('button');b.type='button';b.textContent=T('Firewall freigeben');b.onclick=function(){FW.set(true)};e.appendChild(b)}}
document.addEventListener('fw',fwPaint);
function pick(k,go){if(!roleOk(k)){document.getElementById('sz_why').textContent=why(k);return}if((S.way||{}).viewer){document.getElementById('sz_why').textContent=T('Du bist im Zuschauer-Modus. Schalte ihn zuerst unter „Mitmachen“ aus.');return}if(k===role())return;
 if(k==='serve'&&window.brAsk&&!go){brAsk(function(){pick(k,1)});return}hold(k);
 document.getElementById('sz_ex').textContent=T('Rolle wird umgeschaltet …');
 if(window.brRoleApply)brRoleApply(k);else{var b=k==='serve'?{offer_seed:'0',offer_dir:'1',offer_onramp:'1'}:k==='seed'?{offer_seed:'1',offer_dir:'0',offer_onramp:'0'}:{offer_seed:'0',offer_dir:'0',offer_onramp:'0'};fetch('/api/settings',{method:'POST',body:JSON.stringify(b)})}
 [1500,3500,7000].forEach(function(t){setTimeout(poll,t)})}
function keep(v){hold(role());fetch('/api/settings',{method:'POST',body:JSON.stringify({onramp_keep:v})}).then(function(){S.keep=v==='1';var e=document.getElementById('br_keep');if(e)e.value=v;ctl();setTimeout(poll,1200)})}
function pts(){
 var r=role(),me={x:.5*W,y:(r==='serve'?.42:.7)*H};
 var hubs=[],seeders=[],cl=[];
 if(r==='seed'&&!dirNow()){var n=Math.max(1,Math.min(3,S.links.length||1));for(var i=0;i<n;i++){var l=S.links[i]||{},f=S.found.find(function(z){return z.id===l.id});hubs.push({x:W*(S.dir?[.24,.76,.5][i]:n===1?.5:.3+i*.2),y:H*.36,ok:!!l.connected,ms:f?f.ms:null})}}
 if(r==='serve'&&window.brSeed)seeders=brSeed.place(W,H,me);
 var nc=r==='aus'&&!dirNow()?0:Math.max(1,Math.min(5,S.peers||1));for(var c=0;c<nc;c++)cl.push({x:W*(nc===1?.5:.18+c*.64/(nc-1)),y:H*(.1+(c%2)*.05)});
 return {me:me,hubs:hubs,seeders:seeders,cl:cl,r:r};
}
function burst(n){for(var i=0;i<n;i++)spawn(null)}
function spawn(){var P=pts();if(P.r!=='serve'&&dirNow()&&P.cl.length&&(P.r==='seed'||S.tx>S.rx)){parts.push({a:P.me,b:P.cl[(Math.random()*P.cl.length)|0],t:0,sp:.7,col:COL.seed});return}
 if(P.r==='seed'){var h=P.hubs.filter(function(x){return x.ok})[0]||P.hubs[0];if(!h)return;var c=P.cl[(Math.random()*P.cl.length)|0];if(S.dir&&c&&(!h.ok||Math.random()<.5))parts.push({a:P.me,b:c,t:0,sp:.9,col:COL.dir});else{parts.push({a:P.me,b:h,t:0,sp:.5,col:COL.seed,nx:c?{b:c,col:COL.serve}:null,hub:h})}}
 else if(P.r==='serve'){var s=window.brSeed?brSeed.source(P.seeders):null,c2=P.cl[(Math.random()*P.cl.length)|0];if(s&&c2)parts.push({a:s,b:P.me,t:0,sp:.55,col:COL.seed,nx:{b:c2,col:COL.serve},hub:P.me});else if(c2)parts.push({a:P.me,b:c2,t:0,sp:.7,col:COL.serve})}
 else{var d=dots[(Math.random()*dots.length)|0];if(d)parts.push({a:{x:d.x*W,y:d.y*H},b:P.me,t:0,sp:.35,col:AC})}}
function resize(){var r=cv.getBoundingClientRect();W=r.width;H=r.height;cv.width=W*DPR;cv.height=H*DPR;cx.setTransform(DPR,0,0,DPR,0,0)}
window.addEventListener('resize',function(){if(show)resize()});
if(window.ResizeObserver)new ResizeObserver(function(){if(show)resize()}).observe(cv);
function tick(dt){
 var r=role(),f=Math.min(1,dt*3);
 ['aus','seed','serve'].forEach(function(k){kRole[k]=lerp(kRole[k],r===k?1:0,f)});
 kOnr=lerp(kOnr,(r==='serve'&&S.onr)?1:0,f);kDir=lerp(kDir,(r==='seed'&&S.dir)?1:0,f);
 disp.tx=lerp(disp.tx,S.tx,Math.min(1,dt*1.5));disp.rx=lerp(disp.rx,S.rx,Math.min(1,dt*1.5));
 dots.forEach(function(d){d.x+=d.vx;d.y+=d.vy;if(d.x<.04||d.x>.96)d.vx*=-1;if(d.y<.06||d.y>.94)d.vy*=-1});
 var rate=r==='aus'?Math.min(2,Math.max(disp.rx,dirNow()?disp.tx:0)/150000):Math.min(6,disp.tx/150000);
 acc+=rate*dt;while(acc>=1){acc-=1;spawn()}
 parts.forEach(function(p){p.t+=dt*p.sp});
 parts=parts.filter(function(p){if(p.t>=1){if(p.nx&&parts.length<60)parts.push({a:p.b,b:p.nx.b,t:0,sp:.7,col:p.nx.col});else rip.push({x:p.b.x,y:p.b.y,t:0,col:p.col});return false}return true});
 rip.forEach(function(x){x.t+=dt*.9});rip=rip.filter(function(x){return x.t<1});
}
function node(x,y,rad,col,a,hollow){
 cx.globalAlpha=a;
 if(hollow){cx.strokeStyle=col;cx.setLineDash([3,3]);cx.lineWidth=1.2;cx.beginPath();cx.arc(x,y,rad,0,6.283);cx.stroke();cx.setLineDash([]);cx.globalAlpha=1;return}
 var g=cx.createRadialGradient(x,y,0,x,y,rad*2.6);g.addColorStop(0,al(col,.35*a));g.addColorStop(1,al(col,0));cx.fillStyle=g;cx.beginPath();cx.arc(x,y,rad*2.6,0,6.283);cx.fill();
 cx.fillStyle=col;cx.beginPath();cx.arc(x,y,rad,0,6.283);cx.fill();cx.globalAlpha=1;
}
function line(a,b,col,w,al2,dash){cx.strokeStyle=col;cx.globalAlpha=al2;cx.lineWidth=w;cx.setLineDash(dash||[]);cx.beginPath();cx.moveTo(a.x,a.y);cx.lineTo(b.x,b.y);cx.stroke();cx.setLineDash([]);cx.globalAlpha=1}
function fgc(){return getComputedStyle(document.documentElement).getPropertyValue('--fg')||'#fff'}
function fnt(){return getComputedStyle(document.body).fontFamily||'sans-serif'}
function lab(t,x,y,a,hi){cx.globalAlpha=a;cx.fillStyle=hi?fgc():getComputedStyle(document.documentElement).getPropertyValue('--mut')||'#8fa2ad';cx.font=(hi?'12px ':'11px ')+fnt();cx.textAlign='center';cx.fillText(t,x,y);cx.globalAlpha=1}
function draw(){
 if(!W)return;cx.clearRect(0,0,W,H);
 var P=pts(),me=P.me,r=P.r,C=COL[r];
 dots.forEach(function(d,i){var tw=.5+.5*Math.sin(performance.now()/1500+d.ph);node(d.x*W,d.y*H,1.4,'#8fa2ad',.22+.18*tw)});
 cx.strokeStyle=C;cx.globalAlpha=.16;cx.lineWidth=1;cx.setLineDash([2,7]);cx.beginPath();cx.arc(me.x,me.y,Math.min(W,H)*.28,0,6.283);cx.stroke();cx.setLineDash([]);cx.globalAlpha=1;
 if(r!=='serve'&&dirNow())P.cl.forEach(function(c){line(me,c,COL.seed,1.2,.25)});
 if(r==='seed'){P.hubs.forEach(function(h){line(me,h,COL.seed,1.5,h.ok?.45:.15,h.ok?null:[3,4]);P.cl.forEach(function(c){line(h,c,COL.serve,1,h.ok?.18:.06)})});
  if(kDir>.05)P.cl.forEach(function(c,i){if(i%2===0)line(me,c,COL.dir,1.2,.5*kDir,[4,5])})}
 if(r==='serve'){P.seeders.forEach(function(s){line(s,me,s.ok?COL.seed:'#8fa2ad',s.ok?s.w:1,s.ok?.45:.3,s.ok?null:[4,5])});P.cl.forEach(function(c){line(me,c,COL.serve,1.2,.25)})}
 if(kOnr>.05){var rad=13+9,fl=S.cache&&S.cache.gb?Math.min(1,S.cache.bytes/(S.cache.gb*1e9)):.1;cx.strokeStyle=COL.onr;cx.globalAlpha=.8*kOnr;cx.lineWidth=2;cx.beginPath();cx.arc(me.x,me.y,rad,-Math.PI/2,-Math.PI/2+6.283*Math.max(.04,fl));cx.stroke();cx.globalAlpha=1}
 rip.forEach(function(x){cx.strokeStyle=x.col;cx.globalAlpha=(1-x.t)*.3;cx.lineWidth=1.5;cx.beginPath();cx.arc(x.x,x.y,x.t*22,0,6.283);cx.stroke();cx.globalAlpha=1});
 P.cl.forEach(function(c){node(c.x,c.y,3.5,AC,.8)});
 P.hubs.forEach(function(h){node(h.x,h.y,8,COL.serve,h.ok?1:.6,!h.ok);if(h.ms!=null)lab(h.ms+' ms',h.x,h.y+22,.8)});
 P.seeders.forEach(function(s){node(s.x,s.y,s.r,s.ok?COL.seed:'#8fa2ad',s.ok?.95:.7,!s.ok);if(s.sel){cx.strokeStyle=fgc();cx.lineWidth=1.8;cx.beginPath();cx.arc(s.x,s.y,s.r+8,0,6.283);cx.stroke()}if(s.name){lab(s.name,s.x,s.y+s.r+(s.sel?23:17),1,1);lab(s.sub,s.x,s.y+s.r+(s.sel?36:30),.8)}});
 var rad2=r==='serve'?13:r==='seed'?10:7;node(me.x,me.y,rad2,C,1);
 if(r==='serve'){cx.textAlign='left';cx.fillStyle=fgc();cx.font='600 12px '+fnt();cx.fillText(T('Du'),me.x+(kOnr>.3?28:20),me.y-9)}else lab(T('Du'),me.x,me.y+rad2+(kOnr>.3?30:18),.9);
 if(P.hubs.length)lab(T('Brücke'),P.hubs[0].x,P.hubs[0].y-16,.7);
 parts.forEach(function(p){var x=lerp(p.a.x,p.b.x,Math.min(1,p.t)),y=lerp(p.a.y,p.b.y,Math.min(1,p.t));node(x,y,2.4,p.col,.9)});
}
function text(){
 var r=role(),C=COL[r],h='',tx=S.tx;
 var up=tx>1000?'<em>'+mbs(tx)+'</em>':T('gerade ruhig');
 if(r!=='serve'&&dirNow()){h=T('Du gibst direkt ab')+': '+up+(r==='seed'&&S.today?' · '+T('heute')+' '+gb(S.today)+(S.limit?' / '+gb(S.limit):''):'')}
 else if(r==='seed'){var n=S.links.filter(function(l){return l.connected}).length;
  h=(n?T('Du gibst ab')+': ':S.dir?T('Du gibst direkt ab')+': ':T('Noch keine Verbindung zu einer Brücke'))+(n||S.dir?up:'')+((n||S.dir)&&S.today?' · '+T('heute')+' '+gb(S.today)+(S.limit?' / '+gb(S.limit):''):'')}
 else if(r==='serve'){h='<em>'+S.seeders+'</em> '+(document.documentElement.lang==='en'?(S.seeders===1?'seeder':'seeders'):T('Seeder'))+' · '+(S.videos?nf(S.videos)+' '+T('Videos im Verzeichnis'):nf(S.hashes)+' '+T('Teile im Verzeichnis'))+' · '+T('Abgabe')+': '+up+(S.onr&&S.cache?' · '+T('Zwischenspeicher')+' '+gb(S.cache.bytes):'')}
 else{h=T((S.way||{}).viewer?'Du schaust zu':giv()==='phone'?'Dein Handy gibt nichts ab':'Du gibst gerade nichts ab')+(S.net?' · ≈ <em>'+nf(S.net)+'</em> '+T('Nodes im Netz'):'')+(S.rx>1000?' · '+T('Empfang')+' <em>'+mbs(S.rx)+'</em>':'')}
 var tk=r+'|'+h;if(text._k===tk)return;text._k=tk;
 cap.innerHTML=h;box.style.setProperty('--c',C);cap.querySelectorAll('em').forEach(function(e){e.style.color=C});
 var rn=document.getElementById('sz_role');rn.innerHTML='<b style="color:'+C+'">● '+((S.way||{}).viewer?T('Zuschauen'):{aus:T(ph()?(shr()?'Beim Schauen':'Nichts abgeben'):'Nur direkt'),seed:T('Seeder')+(dirNow()||giv()==='mesh'?' · '+T('direkt'):giv()==='bridge'?' · '+T(S.dir?'direkt und über eine Brücke':'über eine Brücke'):''),serve:T('Brücke')}[r])+'</b>'+(S.ok?'':'');
 cv.setAttribute('aria-label',cap.textContent);
}
function loop(ts){var am=animNow(),rd=reduce||am==='aus',dt=Math.min(.06,(ts-last)/1000);last=ts;if(vis()){if(!rd)tick(dt);if(!rd||!draw.done||am==='aus'){draw();draw.done=rd}}if(am==='voll')requestAnimationFrame(loop);else setTimeout(function(){requestAnimationFrame(loop)},am==='dezent'?250:1000)}
sync();resize();mk(24);text();
setInterval(poll,2000);poll();requestAnimationFrame(function(ts){last=ts;loop(ts)});
/*Punkt antippen: nächster Seeder im Umkreis eines Fingers*/
cv.addEventListener('click',function(e){if(role()!=='serve'||!window.brSeed)return;var q=cv.getBoundingClientRect(),x=e.clientX-q.left,y=e.clientY-q.top,b=null,bd=30;pts().seeders.forEach(function(s){var d=Math.hypot(s.x-x,s.y-y);if(d<bd){bd=d;b=s}});if(b)brSeed.open(b.id)});
window.__scene={S:S,poll:poll,spawn:spawn,redraw:function(){draw.done=false},pts:pts};
})();
/*SEEDER-V1: Reiter „Home-Seeder“ und „Offen“ in der Szene der Brücke, Liste darunter und das Feld zum Einstellen eines Seeders*/
(function(){
const cv=document.getElementById('sz_c'),cap=document.getElementById('sz_cap');if(!cv||!cap)return;
const T=x=>window.tr?window.tr(x):x,MAX=12;
const mk=(t,c,x)=>{const e=document.createElement(t);if(c)e.className=c;if(x!==undefined)e.textContent=x;return e};
const st=document.createElement('style');st.textContent='.sd-t[hidden],.sd-l[hidden]{display:none!important}.sd-t{display:flex;background:var(--soft);border-radius:999px;padding:4px;margin:8px 0 2px}.sd-t button{flex:1;background:none!important;border:0!important;box-shadow:none!important;border-radius:999px;padding:9px 6px;min-height:40px;color:var(--mut);font-weight:600;font-size:14px}.sd-t button.on{background:var(--card)!important;color:var(--fg)}.sd-t small{color:var(--ac);font-size:12px;margin-left:5px;font-weight:600}'
+'.sd-l{margin:4px 0 8px}.sd-l button{display:flex;width:100%;align-items:center;gap:12px;padding:10px 2px;background:none!important;border:0!important;border-top:1px solid var(--bd)!important;border-radius:0!important;box-shadow:none!important;color:var(--fg);text-align:left;font-weight:400;min-height:52px}.sd-l i{width:10px;height:10px;border-radius:50%;background:var(--ac);flex:none;box-sizing:border-box}.sd-l .off i{background:none;border:1.5px dashed var(--mut)}.sd-l span{flex:1;min-width:0}.sd-l b{display:block;font-weight:600;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.sd-l small{color:var(--mut);font-size:12px}.sd-l em{font-style:normal;font-size:14px}.sd-e{font-size:13px;line-height:1.5;color:var(--mut);margin:6px 0 12px}'
+'.sd-s{display:flex;gap:8px;margin:14px 0}.sd-s div{flex:1;min-width:0;background:var(--soft);border-radius:12px;padding:10px}.sd-s b{display:block;font-size:15px}.sd-s small,.sd-r small{color:var(--mut);font-size:12px}.sd-r{display:block;margin-top:14px;font-size:14px}.sd-r>span{display:flex;justify-content:space-between;gap:10px}.sd-r input[type=range]{width:100%;margin-top:8px}.sd-r input[type=text]{width:100%;margin-top:6px;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)}';
st.textContent+='.sd-i{margin-top:10px}.sd-ir{display:flex;align-items:center;gap:10px;padding:9px 0;border-top:1px solid var(--bd)}.sd-ip{flex:none;width:76px;height:43px;border-radius:8px;overflow:hidden;background:var(--soft);color:var(--mut);display:grid;place-items:center;font-size:11px;font-weight:600}.sd-ip img{width:100%;height:100%;object-fit:cover}.sd-it{flex:1;min-width:0}.sd-it b{display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;font-size:14px;font-weight:600;line-height:1.3;overflow-wrap:anywhere}.sd-it small{display:block;color:var(--mut);font-size:12px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.sd-ir button{flex:none;font-size:13px;padding:7px 10px}.sd-ir.off .sd-ip,.sd-ir.off .sd-it{opacity:.45}#sd_items{margin:2px 0 4px;border:1px solid var(--bd)!important;color:var(--fg)!important}';
document.head.appendChild(st);
const tabs=mk('div','sd-t'),list=mk('div','sd-l');tabs.hidden=list.hidden=true;tabs.id='sd_tabs';list.id='sd_list';tabs.setAttribute('role','tablist');cv.parentNode.insertBefore(tabs,cv);cap.parentNode.insertBefore(list,cap.nextSibling);
let all=[],tab='',sel='',sig='',more=false,D=null,cur=null,prev={},rate={};
try{tab=localStorage.getItem('sd_tab')||''}catch(e){}
const nf=n=>Number(n).toLocaleString(typeof LANG!=='undefined'&&LANG==='en'?'en':'de-DE');
const gb=b=>b>=1e9?nf(+(b/1e9).toFixed(1))+' GB':b>=1e6?nf(Math.round(b/1e6))+' MB':b>0?nf(Math.ceil(b/1e3))+' KB':'0 MB';
const sp=k=>k>=1000?nf(+(k/1000).toFixed(k<10000?1:0))+' Mbit/s':nf(k)+' kbit/s';
const nm=x=>x.name||T('Seeder')+' '+x.id.slice(0,4);
const sub=x=>x.blocked?T('ausgesperrt'):x.connected?gb(x.bytes_today||0):T('offline');
const which=()=>tab||(all.some(x=>x.home)?'home':'open');
const mine=t=>all.filter(x=>!!x.home===(t==='home'));
/*In der Karte stehen höchstens zwölf: die mit dem meisten Datenverkehr. Die Reihenfolge folgt der ID, damit kein Punkt springt.*/
function shown(){const l=mine(which()).filter(x=>!x.blocked).sort((a,b)=>(b.connected-a.connected)||(b.bytes_today||0)-(a.bytes_today||0)||(a.id<b.id?-1:1)).slice(0,MAX);
 const s=all.find(x=>x.id===sel);if(s&&!s.blocked&&!l.includes(s)&&mine(which()).includes(s)){l.pop();l.push(s)}
 return l.sort((a,b)=>a.id<b.id?-1:1)}
function place(W,H,me){const l=shown(),n=l.length,names=n<=5,top=Math.max(1,...l.map(x=>x.bytes_today||0));
 return l.map((x,i)=>{const a=Math.PI*(1-(i+.5)/n),far=n<=5||i%2===1,rx=Math.min(W*.37,190)*(far?1:.74),ry=H*(far?.4:.27),on=x.connected,s=x.id===sel;
  return{id:x.id,x:me.x+rx*Math.cos(a),y:me.y+14+ry*Math.sin(a),ok:on,sel:s,w:1.2+4*Math.sqrt((x.bytes_today||0)/top),r:5.5+Math.min(6,Math.sqrt(x.hashes||0)/40),name:names||s?nm(x).slice(0,18):'',sub:names||s?sub(x):''}})}
/*Lichtpunkte laufen von den Seedern, die gerade wirklich liefern*/
function source(p){const c=p.filter(s=>s.ok);if(!c.length)return null;const t=c.reduce((a,s)=>a+(rate[s.id]||0),0);if(!t)return c[Math.random()*c.length|0];let r=Math.random()*t;for(const s of c){r-=rate[s.id]||0;if(r<=0)return s}return c[0]}
const redraw=()=>{try{window.__scene.redraw()}catch(e){}};
/*neue Seeder melden ganze Dateien, alte jeden Blob einzeln*/
const cnt=x=>x.videos!=null?nf(x.videos)+' '+T('Items'):nf(x.hashes)+' '+T('Teile');
function paint(){const w=which(),s=JSON.stringify([w,more,document.documentElement.lang,all.map(x=>[x.id,x.name,x.connected,x.blocked,x.home,x.hashes,x.videos,gb(x.bytes_today||0)])]);if(s===sig)return;sig=s;
 tabs.textContent='';[['home','Home-Seeder'],['open','Offen']].forEach(([k,t])=>{const l=mine(k),b=mk('button',k===w?'on':'',T(t));b.type='button';b.setAttribute('role','tab');b.setAttribute('aria-selected',k===w);b.dataset.k=k;b.appendChild(mk('small',null,l.filter(x=>x.connected).length+'/'+l.length));b.onclick=()=>{tab=k;more=false;sel='';try{localStorage.setItem('sd_tab',k)}catch(e){}paint();redraw()};tabs.appendChild(b)});
 list.textContent='';const l=mine(w).sort((a,b)=>(b.connected-a.connected)||(b.bytes_today||0)-(a.bytes_today||0)||(a.id<b.id?-1:1));
 if(!l.length){list.appendChild(mk('div','sd-e',T(w==='open'?(all.length?'Alle Seeder sind als deine markiert.':'Noch kein Seeder verbunden.'):all.length?'Tippe unter „Offen“ dein Gerät an und schalte „Home-Seeder“ ein.':'Hier erscheinen deine eigenen Geräte, sobald sie mit der Brücke verbunden und markiert sind.')));return}
 (more?l:l.slice(0,6)).forEach(x=>{const b=mk('button',x.connected&&!x.blocked?'':'off');b.type='button';b.dataset.id=x.id;const t=mk('span'),n=mk('b');n.appendChild(window.rawEl(nm(x)));t.append(n,mk('small',null,cnt(x)));b.append(mk('i'),t,mk('em',null,sub(x)),mk('small',null,'›'));b.onclick=()=>open(x.id);list.appendChild(b)});
 if(l.length>6){const b=mk('button',null,more?T('Weniger anzeigen'):T('Alle anzeigen')+' ('+l.length+')');b.type='button';b.id='sd_more';b.style.justifyContent='center';b.onclick=()=>{more=!more;paint()};list.appendChild(b)}}
async function load(on){tabs.hidden=list.hidden=!on;const s=document.getElementById('nz_strip');if(s)s.style.display=on?'none':'';if(!on){if(D&&!D.hidden)shut();return}
 try{const j=await (await fetch('/api/bridge/seeders')).json();if(!j||!j.ok)return;const now=Date.now();
  j.seeders.forEach(x=>{const p=prev[x.id];if(p&&now-p.t<1000)return;if(p)rate[x.id]=Math.max(0,((x.bytes_today||0)-p.b)/(now-p.t));prev[x.id]={b:x.bytes_today||0,t:now}});
  all=j.seeders;paint();if(cur&&D&&!D.hidden)stats()}catch(e){}}

/* ---- Feld für einen Seeder ---- */
const BW=['',0,1000,2000,5000,10000,20000,30000,50000,100000,200000,500000],CAP=['',1000,10000,50000,100000,250000,500000,1000000,2000000,5000000,10000000];
/*ein eigener, schon gespeicherter Wert bekommt seinen Platz in der Reihe*/
const steps=(a,v)=>{const l=a.slice();if(v!=null&&!l.includes(v)){const i=l.findIndex(x=>x!==''&&x>v);l.splice(i<0?l.length:i,0,v)}return l};
function stats(){const x=all.find(y=>y.id===cur);if(!x)return;const s=D.querySelector('.sd-s');if(!s)return;s.textContent='';[[gb(x.bytes_today||0),'heute'],[x.tempo?sp(x.tempo):'–','Tempo, letzte Minute'],[nf(x.videos!=null?x.videos:x.hashes),x.videos!=null?'Items':'Teile']].forEach(([a,b])=>{const d=mk('div');d.append(mk('b',null,a),mk('small',null,T(b)));s.appendChild(d)});
 const o=D.querySelector('.sd-o');o.textContent='● '+(x.blocked?T('ausgesperrt'):x.connected?T('verbunden'):T('offline'));o.style.color=x.blocked?'var(--bad)':x.connected?'var(--ac)':'var(--mut)'}
function shut(){if(D)D.hidden=true;cur=null;sel='';redraw()}
function open(id){const x=all.find(y=>y.id===id);if(!x)return;cur=sel=id;redraw();
 if(!D){D=mk('div','fdlg');D.id='sd_dlg';D.onclick=e=>{if(e.target===D)shut()};document.addEventListener('keydown',e=>{if(e.key==='Escape'&&D&&!D.hidden)shut()});document.body.appendChild(D)}
 D.textContent='';D.hidden=false;const f=mk('div','fbox');f.setAttribute('role','dialog');const h=mk('div','fh'),ti=mk('b');ti.appendChild(window.rawEl(nm(x)));const c=mk('button','ghost',T('Schließen'));c.type='button';c.onclick=shut;h.append(ti,c);
 const o=mk('div','sm sd-o');f.append(h,o,mk('div','sd-s'));
 const ib=mk('button','alt',T('Items anzeigen'));ib.type='button';ib.id='sd_items';ib.style.width='100%';ib.disabled=!x.connected;ib.onclick=()=>items(x);f.appendChild(ib);
 const name=mk('input');name.type='text';name.maxLength=40;name.value=x.name||'';name.placeholder=T('zum Beispiel Pi im Keller');name.id='sd_name';const r0=mk('label','sd-r');r0.append(mk('span',null,T('Name')),name);f.appendChild(r0);
 const range=(id,l,v,vals,show)=>{const a=steps(vals,v),r=mk('label','sd-r'),t=mk('span'),b=mk('b'),i=mk('input');i.type='range';i.id=id;i.min=0;i.max=a.length-1;i.step=1;i.value=Math.max(0,a.indexOf(v==null?'':v));const p=()=>{b.textContent=show(a[i.value]);i.setAttribute('aria-valuetext',b.textContent)};i.oninput=p;t.append(mk('span',null,T(l)),b);r.append(t,i);p();f.appendChild(r);return()=>a[i.value]};
 const bw=range('sd_bw','Höchstes Tempo',x.bw,BW,v=>v===''?T('Voreinstellung'):v===0?T('unbegrenzt'):sp(v)),cp=range('sd_cap','Höchstens Einträge',x.cap,CAP,v=>v===''?T('Voreinstellung'):nf(v));
 f.appendChild(mk('small','mut',T('Eine Datei braucht 2 Einträge, egal wie groß sie ist. Ältere Seeder brauchen einen je Blob.')));
 const hr=mk('label','sd-r'),hs=mk('span'),ht=mk('span',null,T('Home-Seeder')),hb=mk('input');hb.type='checkbox';hb.checked=!!x.home;hb.id='sd_home';hs.append(ht,hb);hr.append(hs,mk('small',null,T('Dein eigenes Gerät. Das ordnet nur die Anzeige, an den Rechten ändert sich nichts.')));f.appendChild(hr);
 const i0=mk('details','sm mut');i0.style.marginTop='14px';const code=mk('code',null,x.id);code.style.cssText='word-break:break-all;user-select:all;display:block;margin-top:6px';i0.append(mk('summary',null,'ID'),code);f.appendChild(i0);
 const bt=mk('div','inl');bt.style.cssText='margin-top:18px;gap:10px;align-items:center;flex-wrap:wrap';const sv=mk('button',null,T('Speichern'));sv.type='button';sv.id='sdr_save';const bl=mk('button','alt',T(x.blocked?'Sperre aufheben':'Sperren'));bl.type='button';bl.id='sd_block';if(!x.blocked)bl.style.color='var(--bad)';const m=mk('span','sm mut');bt.append(sv,bl,m);f.appendChild(bt);
 const send=async b=>{sv.disabled=bl.disabled=true;m.textContent='…';try{const q=new URLSearchParams({id:x.id,name:name.value,cap:String(cp()),bw:String(bw()),blocked:b?'1':'0',home:hb.checked?'1':'0'});const j=await (await fetch('/api/bridge/seeder?'+q,{method:'POST'})).json();if(!j.ok)throw new Error(j.error||'Fehler');
   const was=!!x.home;shut();if(hb.checked!==was){tab=hb.checked?'home':'open';try{localStorage.setItem('sd_tab',tab)}catch(e){}}Object.assign(x,{name:name.value.trim(),home:hb.checked,blocked:b,cap:cp()===''?null:cp(),bw:bw()===''?null:bw()});paint();redraw()}
  catch(e){m.textContent=T(e.message||'Fehler');sv.disabled=bl.disabled=false}};
 sv.onclick=()=>send(!!x.blocked);let sure=false;bl.onclick=()=>{if(!x.blocked&&!sure){sure=true;bl.textContent=T('Wirklich sperren?');setTimeout(()=>{sure=false;if(!x.blocked)bl.textContent=T('Sperren')},4000);return}send(!x.blocked)};
 D.appendChild(f);stats()}
/* ---- Was ein Seeder anbietet ---- */
const KIND={video:'Video',audio:'Musik',image:'Bild',doc:'Dokument',model:'3D-Modell',app:'Software'};
const kind=(n,c)=>{const e=/\.[a-z0-9]{2,12}$/i.test(n||'');return e||c&&c.media_type?KIND[xKind({file_name:e?n:'',media_type:(c||{}).media_type})]||'Datei':'Datei'};
const size=b=>b>=1e9?nf(+(b/1e9).toFixed(1))+' GB':b>=1e6?nf(Math.round(b/1e6))+' MB':nf(Math.max(1,Math.round(b/1e3)))+' KB';
function items(x){D.textContent='';const f=mk('div','fbox'),h=mk('div','fh'),ti=mk('b'),l=mk('div','sd-i'),foot=mk('div','sm mut');f.setAttribute('role','dialog');
 ti.append(mk('span',null,T('Items von')),' ');ti.appendChild(window.rawEl(nm(x)));const c=mk('button','ghost',T('Zurück'));c.type='button';c.onclick=()=>open(x.id);h.append(ti,c);f.append(h,l,foot);D.appendChild(f);let off=0;
 const row=i=>{const r=mk('div','sd-ir'),p=mk('div','sd-ip'),t=mk('div','sd-it'),n=mk('b'),s=mk('small'),b=mk('button','alt',T('Sperren'));b.type='button';let on=false,sure=0;r.dataset.sd=i.sd;
  const show=c=>{const k=kind(i.name,c),u=c&&thumbSrc(c.thumbnail);n.textContent='';n.appendChild(window.rawEl(c&&c.title||i.name||i.sd.slice(0,16)+'…'));s.textContent='';
   const ch=c&&/^(?:lbry:\/\/)?(@[^#/:]+)/.exec(c.url||'');if(ch){s.appendChild(window.rawEl(ch[1]));s.append(' · ')}s.append(T(k)+(i.size?' · '+size(i.size):''));
   p.textContent='';if(u){const m=new Image();m.alt='';m.loading='lazy';m.onerror=()=>{p.textContent=(/\.([a-z0-9]{1,5})$/i.exec(i.name||'')||[0,T(k)])[1].toUpperCase()};m.src=u;p.appendChild(m)}else p.textContent=(/\.([a-z0-9]{1,5})$/i.exec(i.name||'')||[0,T(k)])[1].toUpperCase()};
  b.onclick=async()=>{if(!on&&!sure){sure=setTimeout(()=>{sure=0;if(!on)b.textContent=T('Sperren')},4000);b.textContent=T('Wirklich sperren?');return}clearTimeout(sure);sure=0;b.disabled=true;
   try{const j=await (await fetch('/api/bridge/block?hash='+i.sd+'&on='+(on?0:1),{method:'POST'})).json();if(!j.ok)throw 0;on=!on;r.classList.toggle('off',on);b.textContent=T(on?'Freigeben':'Sperren')}catch(e){b.textContent=T('Fehler')}b.disabled=false};
  show();r.show=show;t.append(n,s);r.append(p,t,b);return r};
 const more=async()=>{foot.textContent=T('Lade …');let j;try{j=await (await fetch('/api/bridge/items?id='+x.id+'&off='+off)).json()}catch(e){j=null}
  if(!f.isConnected)return;if(!j||!j.ok){foot.textContent=T('Der Node antwortet nicht.');return}
  if(!j.known){foot.textContent=T('Dieser Seeder läuft mit einer älteren Version. Sie meldet nur einzelne Teile, deshalb gibt es keine Liste.');return}
  const rows=j.items.map(row);l.append(...rows);off+=j.items.length;foot.textContent='';
  if(!j.total)foot.textContent=T('Dieser Seeder bietet gerade nichts an.');else if(off<j.total&&j.items.length){const b=mk('button','alt',T('Weitere anzeigen')+' ('+nf(j.total-off)+')');b.type='button';b.style.width='100%';b.onclick=more;foot.appendChild(b)}
  for(let a=0;a<rows.length&&f.isConnected;a+=10){const g=rows.slice(a,a+10);try{const q=await (await fetch('/api/bridge/titles?sd='+g.map(r=>r.dataset.sd).join(','))).json();(q.items||[]).forEach(c=>{const r=g.find(r=>r.dataset.sd===String(c.sd_hash).toLowerCase()&&!r.named);if(r){r.named=true;r.show(c)}})}catch(e){break}}};
 more()}
window.brSeed={load,place,source,open,get all(){return all}};
})();
/*BRCARD-V1*/
(function(){
const card=document.getElementById('brcard');if(!card)return;
const tr=x=>window.tr?window.tr(x):x,$=id=>document.getElementById(id),msg=$('br_msg');
function say(t){msg.textContent=t?tr(t):''}
async function jget(u){const r=await fetch(u);return r.json()}
async function jpost(u){const r=await fetch(u,{method:'POST'});return r.json()}
function mo(v){return v+' '+tr(v==1?'Monat':'Monate')}
function rows(box,items,txt,onrm,btnText){box.textContent='';if(!items.length){const d=document.createElement('div');d.style.color='var(--mut)';d.textContent=tr(txt);box.appendChild(d);return}
 items.forEach(x=>{const d=document.createElement('div'),c=document.createElement('code'),b=document.createElement('button');c.textContent=x;c.title=x;b.type='button';b.className='alt';b.textContent=tr(btnText);b.onclick=()=>onrm(x);d.appendChild(c);d.appendChild(b);box.appendChild(d)})}
async function load(){try{
 const j=await jget('/api/bridge/invited');if(!j||!j.ok)throw 0;
 card.querySelectorAll('.opt').forEach(o=>o.classList.toggle('on',o.dataset.a===j.access));
 const m=Math.max(1,Math.min(36,Math.round((j.log_days||365)/30)));$('br_mo').value=m;$('br_mo_v').textContent=mo(m);
 rows($('br_inv_list'),j.invited||[],'Noch niemand eingeladen.',async id=>{await jpost('/api/bridge/invite?id='+encodeURIComponent(id)+'&on=0');load()},'Einladung entfernen');
 const b=await jget('/api/bridge/blocked');rows($('br_blk_list'),(b&&b.blocked)||[],'Nichts gesperrt.',async h=>{await jpost('/api/bridge/block?hash='+encodeURIComponent(h)+'&on=0');load()},'Sperre aufheben');
 say('')}catch(e){say('Das kann dieser Node noch nicht (Update nötig).')}}
async function setting(k,v){const r=await fetch('/api/settings',{method:'POST',body:JSON.stringify({[k]:v})});const j=await r.json().catch(()=>({}));say(j&&j.ok===false?(j.error||'Fehler'):'Gespeichert.');load()}
card.querySelectorAll('.opt').forEach(o=>o.addEventListener('click',e=>{e.preventDefault();setting('bridge_access',o.dataset.a)}));
$('br_mo').addEventListener('input',()=>{$('br_mo_v').textContent=mo($('br_mo').value)});
$('br_mo').addEventListener('change',()=>setting('bridge_log_days',String(Math.round($('br_mo').value*30.4))));
$('br_inv_add').addEventListener('click',async()=>{const id=$('br_inv_id').value.trim();if(!id)return;const j=await jpost('/api/bridge/invite?id='+encodeURIComponent(id)+'&on=1');if(j&&j.ok){$('br_inv_id').value='';say('Gespeichert.')}else say((j&&j.error)||'Fehler');load()});
$('br_blk_add').addEventListener('click',async()=>{const h=$('br_blk_h').value.trim();if(!h)return;const j=await jpost('/api/bridge/block?hash='+encodeURIComponent(h)+'&on=1');if(j&&j.ok){$('br_blk_h').value='';say('Gespeichert.')}else say((j&&j.error)||'Fehler');load()});
$('br_log_btn').addEventListener('click',async()=>{const box=$('br_log_box');if(!box.hidden){box.hidden=true;$('br_log_btn').textContent=tr('Protokoll ansehen');return}
 try{const j=await jget('/api/bridge/log?n=60');const f=t=>{const d=new Date(t*1000);return d.toLocaleString()};
  box.textContent=(j.rows||[]).map(r=>f(r.to||r.from)+'  '+r.kind+'  '+r.id.slice(0,10)+'…  '+r.ip+'  '+(r.bytes/1048576).toFixed(1)+' MB').join('\n')||tr('Noch keine Einträge.')}catch(e){box.textContent=tr('Das kann dieser Node noch nicht (Update nötig).')}
 box.hidden=false;$('br_log_btn').textContent=tr('Protokoll ausblenden')});
const br=document.querySelector('#rolecard input[data-r=br]');if(br)br.addEventListener('change',()=>setTimeout(load,300));
load();
})();
/*BRCHIP-V1*/
(function(){var c=document.getElementById('brcard');if(!c)return;c.setAttribute('data-b','zug');
c.querySelectorAll('#brchips .fc').forEach(function(b){b.addEventListener('click',function(){c.setAttribute('data-b',b.dataset.b);c.querySelectorAll('#brchips .fc').forEach(function(x){x.classList.toggle('on',x===b)})})})})();
