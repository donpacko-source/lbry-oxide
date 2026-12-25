/* ---- Beiträge (Text-Posts als Markdown-Claim) ---- */
function postCard(x){
 const d=el('div','mpost');const t=el('div','pt',x.title||x.name);d.appendChild(t);
 const full=x.description||'',lim=280,short=full.length>lim?full.slice(0,lim)+' …':full;
 const b=el('div','px',short);d.appendChild(b);
 const a=el('div','acts');a.style.marginTop='6px';
 if(x.sd_hash){const rb=el('button','alt','Lesen');rb.type='button';rb.onclick=()=>readOpen(x);a.appendChild(rb)}
 if(full.length>lim){const m=el('button','alt','Mehr');m.type='button';let open=false;m.onclick=()=>{open=!open;b.textContent=open?full:short;m.textContent=open?'Weniger':'Mehr'};a.appendChild(m)}
 const meta=el('div','sub');meta.textContent=[relDate(x.release_time)].filter(Boolean).join(' · ');
 if(x.amount){meta.appendChild(document.createTextNode(' · '));const w=el('span','amt');w.appendChild(document.createTextNode(lbcS(x.amount)));meta.appendChild(w)}
 d.appendChild(meta);
 if(!GUEST&&x.claim_id&&x.name){const tb=el('button','alt','Tip');tb.type='button';tb.onclick=()=>tipOpen(x.name,x.claim_id,x.title||x.name);a.appendChild(tb)}
 if(!GUEST&&x.claim_id&&x.name)a.appendChild(pickBtn({kind:'stream',id:x.claim_id,name:x.name,author:'',title:x.title||x.name}));
 if(x.claim_id){const cb=el('button','alt',T0('Kommentare'));cb.type='button';const box=el('div');box.style.display='none';let loaded=false;
  cb.onclick=()=>{const on=box.style.display==='none';box.style.display=on?'':'none';if(on&&!loaded){loaded=true;postComments(box,x)}};a.appendChild(cb);d.appendChild(a);d.appendChild(box);return d}
 if(a.children.length)d.appendChild(a)
 return d}
/* Kommentare unter einem Beitrag: lesen, und als Ersteller einzeln für alle entfernen */
async function postComments(box,x){
 box.textContent='';const msg=el('div','sm mut',T0('lade …'));box.appendChild(msg);
 const mc=GUEST?null:(chans||[]).find(c=>c.claim_id===(x.channel_id||x._chanId));
 try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(x.claim_id)+'&page=1')).json();
  if(!j.ok){msg.textContent=j.error||'Fehler';return}
  let items=(j.items||[]);
  const paint=()=>{box.textContent='';if(!items.length){box.appendChild(el('div','sm mut',T0('Noch keine Kommentare.')));return}
   items.forEach(c=>{const r=el('div','mcm');r.appendChild(authorLink(avatar(c.channel_name||'?','av',c.channel_id),c.channel_id,c.channel_name));const b=el('div');b.style.cssText='min-width:0;flex:1';
    const t=el('div','t');t.appendChild(authorLink(el('b',null,c.channel_name||T0('anonym')),c.channel_id,c.channel_name));t.appendChild(document.createTextNode(' · '+relDate(c.time)));b.appendChild(t);
    const tx=el('div','x',c.text);tx.style.cssText='white-space:pre-wrap;word-break:break-word';b.appendChild(tx);
    if(mc){const rb=cmRemoveBtn(c.id,mc.name,()=>{items=items.filter(k=>k.id!==c.id&&k.parent_id!==c.id);paint()});rb.style.marginTop='6px';b.appendChild(rb)}
    r.appendChild(b);box.appendChild(r)});
   if(j.total_pages>1)box.appendChild(el('div','sm mut',T0('Es werden die ersten Kommentare gezeigt.')))};
  paint()}catch(e){msg.textContent=T0('Kommentar-Server nicht erreichbar')}}
function postComposer(sec,c){
 if(GUEST)return null;
 const w=el('div');const tog=el('button','alt','Neuer Beitrag');tog.type='button';w.appendChild(tog);
 const f=el('div');f.style.cssText='display:none;margin-top:8px';
 const ti=el('input');ti.type='text';ti.placeholder='Titel';ti.maxLength=120;ti.autocomplete='off';
 const tx=el('textarea');tx.placeholder='Was gibt’s Neues?';tx.rows=5;tx.maxLength=1500;
 [ti,tx].forEach(i=>{i.style.cssText='width:100%;margin-top:6px;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);font:inherit'});
 const row=el('div','inl');const go=el('button',null,'Weiter zur Veröffentlichung');go.type='button';const msg=el('span','mut sm');msg.style.alignSelf='center';
 row.appendChild(go);row.appendChild(msg);f.appendChild(ti);f.appendChild(tx);f.appendChild(row);
 f.appendChild(el('div','sm mut','Bis 1.500 Zeichen. Ein Beitrag wird wie ein Video im Netz veröffentlicht (Einsatz + kleine Gebühr). Auf der nächsten Seite siehst du die Kosten, bevor etwas gesendet wird.')).style.marginTop='6px';
 tog.onclick=()=>{f.style.display=f.style.display==='none'?'':'none'};
 go.onclick=async()=>{const title=ti.value.trim(),text=tx.value.trim();
  if(!title){msg.textContent='Bitte einen Titel angeben';return}if(!text){msg.textContent='Bitte einen Text schreiben';return}
  go.disabled=true;try{await postPrepare(c,title,text,msg)}catch(e){msg.textContent=String(e&&e.message||e)}finally{go.disabled=false}};
 w.appendChild(f);sec.appendChild(w);return()=>{f.style.display='';ti.scrollIntoView({block:'center',behavior:'smooth'});ti.focus()}}
async function postPrepare(c,title,text,msg){
 const suf=Date.now().toString(36).slice(-4),base=(slugify(title)||'beitrag').slice(0,60),file=base+'-'+suf+'.md';
 msg.textContent='lege Datei an …';
 const put=await (await fetch('/api/upload/put?name='+encodeURIComponent(file),{method:'POST',body:new Blob([text],{type:'text/markdown'})})).json();
 if(!put.ok)throw new Error(put.error||'Datei konnte nicht angelegt werden');
 const name=put.name||file;
 msg.textContent='bereite vor …';
 const pr=await upPost('/api/upload/prepare?name='+encodeURIComponent(name)+'&del=1');
 if(pr&&pr.ok===false)throw new Error(pr.error||'Vorbereitung fehlgeschlagen');
 let sd='';
 for(let i=0;i<40&&!sd;i++){await new Promise(r=>setTimeout(r,750));
  const j=await (await fetch('/api/upload')).json();const job=(j.jobs||[]).find(x=>x.name===name);
  if(job&&job.state==='fertig')sd=job.sd_hash;else if(job&&job.state==='Fehler')throw new Error(job.error||'Vorbereitung fehlgeschlagen')}
 if(!sd)throw new Error('Das dauert zu lange, bitte später unter „Hochladen" weitermachen');
 msg.textContent='';
 crUp();window.scrollTo(0,0);
 await pubOpen({sd_hash:sd,name:name,size:new Blob([text]).size});
 $('pubtitle').value=title;$('pubname').value=base+'-'+suf;pubNameTouched=true;$('pubdesc').value=text;
 const sel=$('pubch');for(const o of sel.options)if(o.value===c.name){sel.value=c.name;break}
 $('pubwho').textContent='Beitrag: '+title+' (Text)';
}

