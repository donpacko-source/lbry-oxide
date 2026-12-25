/* ---- PC-Seite ---- */
const pcs={kind:'software',order:'new',tags:'',offset:0,busy:false,seen:new Set(),more:false,init:false};
pcs.flt='';pcs.size='';pcs.auto=0;
try{const k=localStorage.getItem('pckind');if(['software','ai','other'].includes(k))pcs.kind=k}catch(e){}
const PC_NOTE={ai:'KI-Modelle, LoRAs und Datensätze. Bevorzuge .safetensors und .gguf. Dateien wie .ckpt oder .pt können beim Laden in manchen Programmen Code ausführen.',software:'Programme und Apps. Alles ohne Gewähr: nur öffnen, wenn du dem Kanal vertraust.','3d':'Modelle für den 3D-Druck. STL-Dateien kannst du vor dem Laden drehen und ansehen.',other:'Alle Dateien, die keine Videos sind.'};
function pcPaint(){pcFltPaint();$('pcsize').value=pcs.size;document.querySelectorAll('#pckinds button').forEach(b=>b.classList.toggle('on',b.dataset.k===pcs.kind));document.querySelectorAll('#pcord .fc').forEach(b=>b.classList.toggle('on',b.dataset.o===pcs.order));$('pcnote').textContent=PC_NOTE[pcs.kind]+(pcs.tags?' Suche: '+pcs.tags+'.':'')}
/*Dateien desselben Projekts teilen sich eine Kachel mit der neuesten Version. null = steht schon da*/
function pcProj(x){const r=pcs.kind==='software'&&x.channel_id?relOf(x):null;if(!r)return pcTile(x,pcs.kind);if(r.type)return null;
 const k=x.channel_id+'|'+relKey(r.project),o=pcs.proj.get(k),better=o&&(relDead(o.r)&&!relDead(r)||relDead(o.r)===relDead(r)&&relCmp(r.version,o.r.version)>0);if(o&&!better)return null;
 const t=pcTile(Object.assign({},x,{title:r.project}),pcs.kind);t.onclick=()=>projOpen(x.channel_id,r.project,chanOfUrl(x.url));{const g=t.querySelector('.pcg');if(g){const b=el('i','',T0('Projekt'));b.translate=false;g.insertBefore(b,g.firstChild);if(relDead(r))g.appendChild(el('i','',T0('zurückgezogen')))}}
 if(o)o.t.replaceWith(t);pcs.proj.set(k,{r,t});return o?null:t}
async function pcLoad(more){if(pcs.busy)return;const g=$('pcgrid'),msg=$('pcmsg');
 if(!more){pcs.offset=0;pcs.seen=new Set();pcs.proj=new Map();pcs.weap=0;pcs.auto=0;g.textContent='';skel(g,3)}
 pcs.busy=true;msg.textContent='';$('pcmore').disabled=true;
 try{const j=await (await fetch('/api/discover?order='+pcs.order+'&days=0&lang=&tags='+encodeURIComponent(pcEffTags())+'&kind='+pcs.kind+'&offset='+pcs.offset)).json();
  g.querySelectorAll('.skel').forEach(x=>x.remove());
  if(!j.ok){msg.textContent=j.error||'Fehler';pcs.more=false}
  else{pcs.addn=0;(j.items||[]).forEach(x=>{if(x.kind==='channel'||!x.claim_id||pcs.seen.has(x.claim_id)||isHidden(x)||pcIs3d(x)||!pcSizeOk(x))return;if(pcWeapHide()&&pcIsWeap(x)){pcs.weap=(pcs.weap||0)+1;return}pcs.seen.add(x.claim_id);pcs.addn++;const t=pcProj(x);if(t)g.appendChild(t)});
   pcs.offset+=12;pcs.more=(j.items||[]).length>=1;
   if(!pcs.seen.size&&!(pcs.size&&pcs.more&&pcs.auto<6))msg.textContent='Hier gibt es noch nichts. Tipp: Veröffentliche selbst etwas mit passender Kategorie, oder suche nach einem anderen Tag.'}
 }catch(e){g.textContent='';msg.textContent='nicht erreichbar'}
 {const wn=$('pcwnote');if(pcs.weap&&pcWeapHide()){wn.style.display='';wn.textContent='';wn.appendChild(document.createTextNode(pcs.weap+' waffenbezogene Dateien ausgeblendet. '));const a=el('button','alt','Anzeigen');a.style.cssText='padding:3px 10px;font-size:12px';a.onclick=()=>{try{localStorage.setItem('pcweap','0')}catch(e){}$('set_pcweap').value='0';pcLoad(false)};wn.appendChild(a)}else wn.style.display='none'}
 pcs.busy=false;if(pcs.size&&pcs.more&&!pcs.addn&&pcs.auto<6&&!msg.textContent){pcs.auto++;return pcLoad(true)}
 $('pcmore').style.display=pcs.more&&pcs.seen.size?'':'none';$('pcmore').disabled=false}
function pcTab(){pcModePaint();pcColCount();if(pcMode==='lib')pcLib();if(pcMode==='col')pcColRender();if(pcMode==='pro')proRender();if(!GUEST&&Date.now()-(pcs.pro||0)>1800000){pcs.pro=Date.now();proCount(1)}pcPaint();if(!pcs.init){pcs.init=true;pcLoad(false)}}


