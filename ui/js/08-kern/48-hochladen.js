/* ---- Hochladen ---- */
let upTimer=null;
function upRender(j){
 if(!j.ok){$('upmsg').textContent=j.error||'Fehler';return}
 const L=$('uplist');L.textContent='';
 if(!j.files.length)L.textContent='Keine Dateien.';
 j.files.forEach(f=>{const r=el('div','row');r.style.cssText='display:block;padding:10px 0;border-top:1px solid var(--bd)';const nm=el('div');nm.style.cssText='color:var(--fg);word-break:break-word';nm.appendChild(window.rawEl?window.rawEl(f.name):document.createTextNode(f.name));nm.appendChild(el('span','mut sm',' · '+fmt(f.size)));r.appendChild(nm);
  const hint=el('div','sm');r.appendChild(hint);const bs=el('div');bs.style.cssText='display:flex;gap:8px;flex-wrap:wrap;margin-top:6px';
  const vid=/\.(mp4|m4v|mov|webm|mkv|avi|wmv|flv|mpe?g|ts)$/i.test(f.name);
  if(vid&&window.studioOpen){const e=el('button','','Bearbeiten');e.onclick=()=>window.studioOpen(f.name);bs.appendChild(e)}
  const b=el('button',vid?'alt':'','Fertig, vorbereiten');b.onclick=async()=>{b.disabled=true;upRender(await upPost('/api/upload/prepare?name='+encodeURIComponent(f.name)+'&del='+($('updel').checked?1:0)))};
  const d=el('button','alt','Löschen');d.onclick=async()=>{if(confirm('Datei löschen?'))upRender(await upPost('/api/upload/del?name='+encodeURIComponent(f.name)))};
  bs.appendChild(b);bs.appendChild(d);r.appendChild(bs);L.appendChild(r);if(vid&&window.studioOpen)upHint(f,hint)});
 const J=$('upjobs');J.textContent='';
 if(!j.jobs.length)J.textContent='Keine Aufträge.';
 let busy=false;
 j.jobs.forEach(x=>{if(x.state==='läuft')busy=true;
  const pc=x.total?Math.floor(100*x.done/x.total):0;
  J.appendChild(el('div','',x.name+' – '+(x.state==='läuft'?pc+' %':x.state==='fertig'?'fertig, '+x.blobs+' Blobs, SD '+x.sd_hash.slice(0,12)+'…':'Fehler: '+x.error)));if(x.state==='fertig'&&(x.parts||1)>1){const q=el('div','mut sm');const nn=el('span','',String(x.parts));nn.style.marginRight='4px';q.appendChild(nn);q.appendChild(el('span','',window.__gfPjob||'Teile'));J.appendChild(q)}});
 const M=$('upmine');M.textContent='';
 if(!j.mine.length)M.textContent='Noch keine.';
 const mrow=(x,done)=>{const r=el('div','');r.style.cssText='display:flex;align-items:center;gap:10px;justify-content:space-between;padding:10px 0;border-top:1px solid var(--bd)';
  const t=el('div','');t.style.cssText='min-width:0;flex:1';const n=el('div','',x.name);n.style.cssText='overflow:hidden;text-overflow:ellipsis;white-space:nowrap';t.appendChild(n);t.appendChild(el('div','mut sm',fmt(x.size)+' · '+x.sd_hash.slice(0,10)+'…'));r.appendChild(t);
  if(done)r.appendChild(el('span','mut sm','✓ veröffentlicht'));
  else if(x.queued)r.appendChild(el('span','mut sm',T0('in der Warteschlange')));
  else if(x.publishable){const b=el('button','','Veröffentlichen');b.style.flex='none';b.onclick=()=>pubOpen(x);r.appendChild(b);
   const q=el('button','alt','Verwerfen');q.style.flex='none';q.onclick=async()=>{if(confirm('Diesen vorbereiteten Stream endgültig löschen? Er ist noch nicht veröffentlicht. Hast du die Originaldatei nicht mehr, ist das Video danach weg.'))upRender(await upPost('/api/upload/discard?sd='+x.sd_hash))};r.appendChild(q)}
  else{const q=el('button','alt',T0('Entfernen'));q.type='button';q.style.flex='none';q.onclick=async()=>{if(!confirm(T0('Diesen alten Eintrag und seine Daten vom Node entfernen?')))return;const j=await upPost('/api/upload/discard?sd='+x.sd_hash);if(j.ok)upRender(j);else alert(T0(j.error||'Fehler'))};r.appendChild(q);t.appendChild(el('div','mut sm',T0('Aus einer älteren Version, lässt sich so nicht mehr veröffentlichen. Lade die Datei bei Bedarf neu hoch.')))}
  return r};
 const isP=x=>x.pub||pubSet.has(x.sd_hash),open=j.mine.filter(x=>!isP(x)),done=j.mine.filter(isP);
 if(!open.length&&done.length)M.textContent='Nichts mehr zu veröffentlichen.';
 open.forEach(x=>M.appendChild(mrow(x,false)));
 if(done.length){const dt=el('details','');dt.style.marginTop='10px';const sm=el('summary','mut sm','Bereits veröffentlicht');sm.appendChild(el('span','',' ('+done.length+')'));dt.appendChild(sm);done.forEach(x=>dt.appendChild(mrow(x,true)));M.appendChild(dt)}
 clearTimeout(upTimer);if(busy)upTimer=setTimeout(upLoad,1500);
}
/*Hinweis je Datei, bevor sie in Blobs zerlegt wird: hier lässt sie sich noch ändern*/
const upInfo={};
async function upHint(f,box){const k=f.name+'|'+f.size;try{const j=upInfo[k]=upInfo[k]||await (await fetch('/api/studio/info?name='+encodeURIComponent(f.name))).json();if(!j.ok)return;
 const a=[],ex=j.mbit>10||j.v==='hevc'||!/^(h264|vp8|vp9|av1)$/.test(j.v);if(j.late)a.push('Startet langsam (Inhaltsverzeichnis am Ende).');if(j.mbit>10)a.push('Braucht viel Bandbreite und kann stocken.');if(!/^(h264|vp8|vp9|av1)$/.test(j.v))a.push('Viele Browser spielen dieses Format nicht ab.');
 if(!a.length){const g=el('span','mut','✓ Gut abspielbar');box.appendChild(g);return}
 a.forEach(t=>{const d=el('div','',t);d.style.color='#c9a14f';box.appendChild(d)});const b=el('button','alt','Im Studio beheben');b.style.marginTop='4px';b.onclick=()=>window.studioOpen(f.name,ex);box.appendChild(b)}catch(e){delete upInfo[k]}}
async function upPost(u){try{return await (await fetch(u,{method:'POST'})).json()}catch(e){return {ok:false,error:String(e)}}}
/*Genau eine Datei auf den Node laden und in Blobs zerlegen. Ergibt SD-Hash, Name und Größe, sonst einen Fehler*/
async function fileReady(file,name,say){
 const lim=await (await fetch('/api/upload')).json();if(lim.max_bytes&&file.size>lim.max_bytes)throw new Error('Die Datei ist größer als erlaubt. Die Grenze stellst du unter „Hochladen“ bei „Große Dateien“ ein.');
 const put=await new Promise((ok,no)=>{const x=new XMLHttpRequest();x.open('POST','/api/upload/put?name='+encodeURIComponent(name));x.upload.onprogress=e=>{if(e.total)say(T0('lade hoch …')+' '+Math.floor(100*e.loaded/e.total)+' %')};x.onerror=()=>no(new Error('Verbindung abgebrochen'));
  x.onload=()=>{let j={};try{j=JSON.parse(x.responseText)}catch(e){}j.ok?ok(j):no(new Error(j.error||'Fehler'))};x.send(file)});
 const n=put.name||name,p=await upPost('/api/upload/prepare?name='+encodeURIComponent(n)+'&del=1');if(!p.ok)throw new Error(p.error||'Fehler');
 for(let miss=0;;){await new Promise(r=>setTimeout(r,600));let j;try{j=await (await fetch('/api/upload')).json()}catch(e){if(++miss>20)throw new Error('nicht erreichbar');continue}
  const x=(j.jobs||[]).find(y=>y.name===n);if(!x)throw new Error('Vorbereitung fehlgeschlagen');if(x.state==='läuft'){say(T0('bereite vor …')+(x.total?' '+Math.floor(100*x.done/x.total)+' %':''));continue}
  if(x.state!=='fertig')throw new Error(x.error||'Vorbereitung fehlgeschlagen');if((x.parts||1)>1)throw new Error('Diese Datei ist so groß, dass sie in Teile zerlegt wurde. Ein Eintrag kann nur eine Datei haben. Veröffentliche die Teile unter „Vorbereitet“.');
  return{sd_hash:x.sd_hash,name:n,size:file.size}}}
async function upLoad(){try{upRender(await (await fetch('/api/upload')).json())}catch(e){}}

function showTab(n){if(loOn()&&['kanal','upload','wallet','subs'].indexOf(n)>=0)n='abos';if(tabNow==='shorts'&&n!=='shorts'){try{shStop();shCloseSheet()}catch(e){}}const war=tabNow,pb=$('playbox');tabNow=n;document.body.dataset.tab=n;if(pb.style.display!=='none'){if(plBig&&plBig===n&&war!==n){playMini(false);setTimeout(()=>window.scrollTo(0,0),0)}else{const big=!pb.classList.contains('mini');playMini(true);if(big&&war!==n)plBig=war}}
 if(n==='abos'&&!GUEST&&modeInit&&feedMode==='abos')loadFeed();
 document.querySelectorAll('section[data-tab]').forEach(s=>{s.hidden=s.dataset.tab!==n});
 document.querySelectorAll('#tabs button').forEach(b=>b.classList.toggle('on',b.dataset.t===(n==='pc'?'medien':n)));
 {const gn=(n==='speicher'||n==='blobs'||n==='traffic')?'node':n;document.querySelectorAll('#side [data-go]').forEach(b=>b.classList.toggle('on',b.dataset.go===gn))}
 try{shBadge()}catch(e){}
 try{localStorage.setItem('tab',n)}catch(e){}
 if(n==='upload'){upLoad();loadChannels();loadPublished();if(window.crCur&&window.crCur()==='pub')contentsOpen(true)}
 if(n==='kanal'){loadChannels();loadPublished()}
 if(n==='blobs'){blStart();if(window.biLoad)biLoad()}
 if(n==='speicher'||n==='node'||n==='netz')loadRes();if(n==='speicher'){smLoad();volLoad(true);if(window.scLoad)scLoad();if(window.kpLoad)kpLoad(true)}if(n==='netz'){plLoad();if(window.brLoad)brLoad();if(window.__scene)__scene.poll()}if(n==='netz'||n==='blobs')rnLoad();if(n==='netz')nlLoad();if(n==='traffic'&&window.trafficLoad)window.trafficLoad();
 if(n==='subs'&&subsLast)showSubs(subsLast);if(n==='subs'||n==='abos')loadSubs();
 if(n==='shorts')shOpen();
 if(n==='feed'&&window.fdOpen)window.fdOpen();
 if(n==='pc')pcTab();
 if(n==='medien')mdTab();
 if(n==='settings'&&!GUEST)gsLoad()}
