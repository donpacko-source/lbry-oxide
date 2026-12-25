/* ---- Sammlungen (lokal, mit Links teilbar) ---- */
function pcColGet(){try{const o=JSON.parse(localStorage.getItem('pccol')||'{}');return o&&typeof o==='object'?o:{}}catch(e){return{}}}
function pcColSet(o){try{localStorage.setItem('pccol',JSON.stringify(o))}catch(e){}}
function pcSnap(x){return{claim_id:x.claim_id||'',name:x.name||'',title:x.title||x.name||'',sd_hash:x.sd_hash||'',file_name:x.file_name||'',size:x.size||0,url:x.url||'',channel_id:x.channel_id||'',release_time:x.release_time||0,tags:(x.tags||[]).slice(0,5),thumbnail:x.thumbnail||'',media_type:x.media_type||'',amount:x.amount||0,effective_amount:x.effective_amount||0}}
function pcColAdd(name,x){name=(name||'').trim().slice(0,40);if(!name||!x.claim_id)return false;const o=pcColGet();const l=o[name]||(o[name]=[]);if(!l.some(z=>z.claim_id===x.claim_id)){l.push(pcSnap(x));if(l.length>500)l.shift()}pcColSet(o);pcColCount();return true}
function pcColCount(){const o=pcColGet(),n=Object.values(o).reduce((a,l)=>a+l.length,0);const c=$('pccoln');if(c)c.textContent=n?'· '+n:''}
function pcColPicker(x,into){const o=pcColGet(),names=Object.keys(o);const box=el('div','pcgc');box.appendChild(el('div','sm',T0('Zu Sammlung hinzufügen')));
 const row=el('div','inl');row.style.cssText='gap:6px;margin-top:6px;flex-wrap:wrap';const sel=document.createElement('select');
 names.forEach(n=>{const op=el('option','',n);op.value=n;sel.appendChild(op)});const nw=el('option','',T0('Neue Sammlung …'));nw.value='\u0000new';sel.appendChild(nw);
 const inp=document.createElement('input');inp.maxLength=40;inp.placeholder=T0('Name der Sammlung');inp.style.display=names.length?'none':'';sel.onchange=()=>{inp.style.display=sel.value==='\u0000new'?'':'none'};if(!names.length)sel.value='\u0000new';
 const go=el('button','alt',T0('Hinzufügen'));const msg=el('span','sm mut');
 go.onclick=()=>{const nm=sel.value==='\u0000new'?inp.value:sel.value;if(!nm.trim()){msg.textContent=T0('Bitte einen Namen eingeben');return}msg.textContent=pcColAdd(nm,x)?'✓ '+T0('Gespeichert in')+' „'+nm.trim().slice(0,40)+'“':T0('Nicht möglich')};
 row.appendChild(sel);row.appendChild(inp);row.appendChild(go);box.appendChild(row);box.appendChild(msg);if(into.parentNode)into.after(box);else into.appendChild(box)}
function pcColRender(){const box=$('pccol');box.textContent='';const o=pcColGet(),names=Object.keys(o);pcColCount();
 const top=el('div','sm mut',names.length?T0('Deine Sammlungen liegen nur in diesem Browser. Zum Teilen kopierst du die Links.'):T0('Noch keine Sammlung. Öffne eine Datei und wähle „Zu Sammlung“.'));top.style.margin='10px 0 6px';box.appendChild(top);
 names.forEach(nm=>{const l=o[nm],c=el('div','pccol');c.appendChild(el('h3','',nm+'  ·  '+l.length));
  const h=el('div','pch');
  const cp=el('button','alt',T0('Links kopieren'));cp.onclick=async()=>{const t=l.filter(z=>z.name&&z.claim_id).map(z=>'lbry://'+z.name+'#'+z.claim_id).join('\n');try{await navigator.clipboard.writeText('# '+nm+'\n'+t);cp.textContent=T0('Kopiert')+' ✓'}catch(e){cp.textContent=T0('Nicht kopiert')}};h.appendChild(cp);
  const dl=el('button','alt',T0('Sammlung löschen'));dl.onclick=()=>{if(dl.dataset.s!=='1'){dl.dataset.s='1';dl.textContent=T0('Wirklich löschen?');return}const q=pcColGet();delete q[nm];pcColSet(q);pcColRender()};h.appendChild(dl);c.appendChild(h);
  l.forEach(z=>{const w=el('div');w.appendChild(pcTile(z,'other'));const rm=el('button','alt',T0('Entfernen'));rm.style.cssText='padding:3px 10px;font-size:12px;margin:0 0 8px';rm.onclick=()=>{const q=pcColGet();q[nm]=(q[nm]||[]).filter(y=>y.claim_id!==z.claim_id);if(!q[nm].length)delete q[nm];pcColSet(q);pcColRender()};w.appendChild(rm);c.appendChild(w)});
  box.appendChild(c)});
 const imp=el('div','pcgc');imp.appendChild(el('div','sm',T0('Sammlung importieren')));const ta=document.createElement('textarea');ta.rows=4;ta.style.cssText='width:100%;margin-top:6px;padding:8px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);font:12px ui-monospace,monospace';ta.placeholder='# Meine Tools\nlbry://name#claimid';imp.appendChild(ta);
 const r=el('div','inl');r.style.cssText='gap:6px;margin-top:6px;align-items:center;flex-wrap:wrap';const gb=el('button','alt',T0('Importieren'));const im=el('span','sm mut');
 gb.onclick=async()=>{const lines=ta.value.split(/\r?\n/).map(z=>z.trim()).filter(Boolean);let nm=T0('Importiert'),n=0;gb.disabled=true;
  for(const ln of lines.slice(0,60)){if(ln[0]==='#'){nm=ln.replace(/^#+\s*/,'').slice(0,40)||nm;continue}if(!/^lbry:\/\//i.test(ln))continue;
   im.textContent=T0('lädt')+' … '+(n+1);try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent(ln))).json();const it=(j.items||[])[0];if(j.ok&&it&&it.claim_id&&it.kind!=='channel'){if(pcColAdd(nm,it))n++}}catch(e){}}
  gb.disabled=false;im.textContent=n+' '+T0('übernommen');ta.value='';pcColRender()};
 r.appendChild(gb);r.appendChild(im);imp.appendChild(r);box.appendChild(imp)}
