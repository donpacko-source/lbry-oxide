/* ---- Medien: Entdecken ---- */
const MD_KINDS=['article','book','photo','audio','comic'];
const mds={kind:'article',order:'new',tags:'',offset:0,busy:false,seen:new Set(),more:false,init:false,items:[],auto:0};
try{const k=localStorage.getItem('mdkind');if(MD_KINDS.includes(k))mds.kind=k}catch(e){}
const MD_NOTE={article:'Texte und Beiträge zum Lesen.',book:'PDF, EPUB und andere Bücher. EPUB liest du direkt hier.',photo:'Fotos und Bilder. Antippen für Vollbild, wischen zum Blättern.',audio:'Musik, Hörbücher und Podcasts. Antippen zum Abspielen.',comic:'CBZ-Comics mit Seitenleser. CBR (RAR) kannst du nur herunterladen.'};
function mdMatch(x,k){const t=isTextItem(x);return k==='article'?t:k==='book'?!t:true}
function mdPaint(){document.querySelectorAll('#mdkinds button').forEach(b=>b.classList.toggle('on',b.dataset.k===mds.kind));document.querySelectorAll('#mdord .fc').forEach(b=>b.classList.toggle('on',b.dataset.o===mds.order));$('mdnote').textContent=MD_NOTE[mds.kind]+(mds.tags?' Suche: '+mds.tags+'.':'');$('mdgrid').className=mds.kind==='photo'?'ph':''}
function mdTile(x,kind){metaPut(x);x._calm=true;
 if(kind==='photo'){const d=el('div','mph');const ts=thumbSrc(x.thumbnail);const im=new Image();im.alt=x.title||'';im.loading='lazy';
  if(ts)im.src=ts;else if(x.size&&x.size<=2000000)im.src='/file/'+x.sd_hash+'?live=1&size='+Math.round(x.size);else d.textContent=(pcExt(x)||'IMG').toUpperCase();
  if(im.src)d.appendChild(im);d.onclick=()=>{const l=mds.items;lbOpen(l,Math.max(0,l.indexOf(x)))};return d}
 const d=pcTile(x,'other');
 if(kind==='article')d.onclick=()=>readOpen(x);
 else if(kind==='audio')d.onclick=()=>watch(x);
 return d}
async function mdLoad(more){if(mds.busy)return;const g=$('mdgrid'),msg=$('mdmsg');
 if(!more){mds.offset=0;mds.seen=new Set();mds.items=[];mds.auto=0;g.textContent='';skel(g,3)}
 mds.busy=true;msg.textContent='';$('mdmore').disabled=true;let add=0;const kind=mds.kind;
 try{const j=await (await fetch('/api/discover?order='+mds.order+'&days=0&lang=&tags='+encodeURIComponent(mds.tags)+'&kind='+kind+'&offset='+mds.offset)).json();
  if(kind!==mds.kind){mds.busy=false;return}
  g.querySelectorAll('.skel').forEach(x=>x.remove());
  if(!j.ok){msg.textContent=j.error||'Fehler';mds.more=false}
  else{(j.items||[]).forEach(x=>{if(x.kind==='channel'||!x.claim_id||mds.seen.has(x.claim_id)||isHidden(x)||!mdMatch(x,kind))return;mds.seen.add(x.claim_id);mds.items.push(x);g.appendChild(mdTile(x,kind));add++});
   mds.offset+=12;mds.more=(j.items||[]).length>=1;
   if(!mds.items.length&&!(mds.more&&mds.auto<6))msg.textContent='Hier gibt es noch nichts. Tipp: Veröffentliche selbst etwas oder suche nach einem anderen Tag.'}
 }catch(e){g.textContent='';msg.textContent='nicht erreichbar'}
 mds.busy=false;if(mds.more&&add===0&&mds.auto<6&&!msg.textContent){mds.auto++;return mdLoad(true)}
 $('mdmore').style.display=mds.more&&mds.items.length?'':'none';$('mdmore').disabled=false}
function mdTab(){mdModePaint();if(mdMode==='lib')mdLib();mdPaint();if(!mds.init){mds.init=true;mdLoad(false)}}
document.querySelectorAll('#mdkinds button').forEach(b=>b.onclick=()=>{if(mds.kind===b.dataset.k)return;mds.kind=b.dataset.k;mds.tags='';$('mdtags').value='';try{localStorage.setItem('mdkind',mds.kind)}catch(e){}mdPaint();mdLoad(false)});
document.querySelectorAll('#mdord .fc').forEach(b=>b.onclick=()=>{mds.order=b.dataset.o;mdPaint();mdLoad(false)});
$('mdgo').onclick=()=>{mds.tags=$('mdtags').value.trim().toLowerCase().split(/[\s,;]+/).filter(Boolean).slice(0,6).join(', ');$('mdtags').blur();mdPaint();mdLoad(false)};
$('mdtags').onkeydown=e=>{if(e.key==='Enter')$('mdgo').click()};$('mdmore').onclick=()=>mdLoad(true);$('mdup').onclick=()=>{crUp();window.scrollTo(0,0)};
document.querySelectorAll('#mdmode .fc').forEach(b=>b.onclick=()=>{mdMode=b.dataset.m;mdModePaint();if(mdMode==='lib'){$('mdlist')._sig='';mdLib()}});
