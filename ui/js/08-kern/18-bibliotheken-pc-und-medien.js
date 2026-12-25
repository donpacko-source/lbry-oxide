/* ---- Bibliotheken (PC und Medien): alles Geladene, anbieten oder löschen ---- */
let pcMode='disc',mdMode='disc';
function pcModePaint(){document.querySelectorAll('#pcmode .fc').forEach(b=>b.classList.toggle('on',b.dataset.m===pcMode));$('pcdisc').hidden=pcMode!=='disc';$('pclib').hidden=pcMode!=='lib';$('pccol').hidden=pcMode!=='col';$('pcpro').hidden=pcMode!=='pro'}
function mdModePaint(){document.querySelectorAll('#mdmode .fc').forEach(b=>b.classList.toggle('on',b.dataset.m===mdMode));$('mddisc').hidden=mdMode!=='disc';$('mdlib').hidden=mdMode!=='lib'}
const LIBPC={tab:'pc',mode:()=>pcMode,box:'pclist',sum:'pcsum',vis:'pcvis',n:'pclibn',t:0,
 filter:x=>{const t=ftype(x.title||(metaMap[x.sd]||{}).t);return t==='doc'||t==='model'||t==='app'||t==='ai'},
 open:(x,title,m,name)=>pcOpen({sd_hash:x.sd,title:title,file_name:name,size:x.size,media_type:'',local:true,tags:[],description:'',channel_id:m.cid||'',url:m.ch?'@'+m.ch+'/':'',thumbnail:m.th||''}),
 empty:'Noch nichts geladen. Öffne unter „Entdecken“ eine Datei und tippe auf „Für andere bereithalten“.'};
const LIBMD={tab:'medien',mode:()=>mdMode,box:'mdlist',sum:'mdsum',vis:'mdvis',n:'mdlibn',t:0,
 filter:x=>{const n=x.title||(metaMap[x.sd]||{}).t||'';const t=ftype(n);return t==='image'||t==='audio'||(t==='doc'&&!/\.(stl|obj)$/i.test(n))},
 open:(x,title,m,name)=>{const t=ftype(name),it={sd_hash:x.sd,title:title,name:m.nm||'',claim_id:m.id,file_name:name,size:x.size,media_type:'',local:true,_calm:true,tags:[],description:'',channel_id:m.cid||'',url:m.ch?'@'+m.ch+'/':'',thumbnail:m.th||'',release_time:m.rt};
  if(t==='image'){const l=(window._mdLibImgs||[]).filter(z=>z.sd_hash);lbOpen(l.length?l:[it],Math.max(0,l.findIndex(z=>z.sd_hash===x.sd)));return}
  if(t==='audio'){play(x.sd,title,m.id,x.size,false);return}
  if(isTextItem(it)){readOpen(it);return}
  pcOpen(it)},
 empty:'Noch nichts geladen. Öffne unter „Entdecken“ ein Foto, Buch oder Lied.'};
async function libRun(cfg){clearTimeout(cfg.t);if(cfg.mode()!=='lib'||tabNow!==cfg.tab)return;
 let l=[];try{const j=await (await fetch('/api/streams')).json();if(Array.isArray(j))l=j}catch(e){}
 const mine=l.filter(cfg.filter);
 const box=$(cfg.box),sig=JSON.stringify(mine.map(x=>[x.sd,x.have,x.total,x.offer]));
 $(cfg.n).textContent=mine.length?'· '+mine.length:'';
 if(cfg===LIBMD)window._mdLibImgs=mine.filter(x=>ftype(x.title||(metaMap[x.sd]||{}).t)==='image'&&x.complete).map(x=>{const m=metaMap[x.sd]||{};return{sd_hash:x.sd,title:m.t||x.title,name:m.nm||'',claim_id:m.id,size:x.size,channel_id:m.cid||'',url:m.ch?'@'+m.ch+'/':'',thumbnail:m.th||''}});
 if(box._sig!==sig){box._sig=sig;box.textContent='';
  const tot=mine.reduce((a,x)=>a+(x.have&&x.total?x.size*x.have/x.total:x.size),0),off=mine.filter(x=>x.complete&&x.offer).length;
  const sm=$(cfg.sum);sm.textContent=mine.length?mine.length+' Dateien · '+fmt(tot)+' · '+off+' im Netz angeboten':'';
  if(off){const nb=el('button','alt','Alle nicht anbieten');nb.style.cssText='margin-left:8px;padding:3px 10px;font-size:12px';nb.onclick=async()=>{nb.disabled=true;for(const z of mine)if(z.offer)try{await fetch('/api/offer?sd='+z.sd+'&on=0',{method:'POST'})}catch(e){}box._sig='';libRun(cfg)};sm.appendChild(nb)}
  if(!mine.length)box.appendChild(el('div','sm mut',cfg.empty));
  mine.forEach(x=>box.appendChild(pcLibItem(x,cfg)))}
 $(cfg.vis).style.display=cur&&cur.visible===false?'':'none';
 cfg.t=setTimeout(()=>libRun(cfg),4000)}
function pcLib(){return libRun(LIBPC)}
function mdLib(){return libRun(LIBMD)}
function pcLibItem(x,cfg){cfg=cfg||LIBPC;const m=metaMap[x.sd]||{},name=x.title||m.t||'Datei',title=m.t||name,e=(fext(name)||'FILE'),t=ftype(name);
 const d=el('div','pct k-'+(t==='model'?'3d':t==='app'?'sw':t==='ai'?'ai':'o'));d.style.cursor='default';
 const pi=el('div','pci',e.slice(0,5));if(thumbs&&m.th&&thumbSrc(m.th)){const im=new Image();im.onload=()=>{pi.textContent='';pi.style.backgroundImage='url('+thumbSrc(m.th)+')';pi.classList.add('has')};im.src=thumbSrc(m.th)}d.appendChild(pi);
 const c=el('div','pcm');c.appendChild(el('div','tt',title));
 const pct=x.total?Math.round(100*x.have/x.total):0;
 {const l=el('div','pcs');l.style.cssText='display:flex;flex-wrap:wrap;align-items:center;gap:4px 8px';if(m.ch&&m.cid)l.appendChild(pcChanChip(m.cid,m.ch));l.appendChild(document.createTextNode([m.ch&&!m.cid?m.ch:'',fmt(x.size),x.complete?T0('komplett'):'lädt '+pct+' %'].filter(Boolean).join(' · ')));c.appendChild(l)}
 const st=el('div','pcs');st.style.marginTop='4px';st.style.color=x.complete&&x.offer?'var(--ac)':'var(--mut)';st.textContent=!x.complete?'Wird erst angeboten, wenn sie komplett ist':x.offer?'✓ Wird im Netz angeboten':'Nicht angeboten (nur für dich)';c.appendChild(st);
 const acts=el('div','acts');acts.style.cssText='display:flex;gap:6px;flex-wrap:wrap;margin-top:8px';
 if(x.complete&&m.id&&m.cid&&t!=='ai'&&t!=='model')relNewer(m.cid,m.id).then(q=>{if(!q||!d.isConnected)return;if(q.gone){const w=el('div','warn bad',T0('Der Kanal hat diese Version zurückgezogen.')+(q.gone.reason?' '+q.gone.reason:''));w.translate=false;w.style.cssText='margin-top:6px;padding:8px 10px;border-radius:10px;background:rgba(255,90,90,.13);font-size:12.5px;line-height:1.5';st.after(w)}const z=q.newer;if(!z)return;st.appendChild(el('span','pcupd',T0('Neue Version')+' '+z.r.version));const ub=el('button','alt',T0('Öffnen')+' '+z.r.version);ub.translate=false;ub.onclick=()=>pcOpen(z.x);acts.appendChild(ub)});
 if(x.complete&&m.id&&m.nm){pcUpdCheck(m.nm,m.id,x.sd).then(it=>{if(!it||!d.isConnected)return;const bd=el('span','pcupd',T0('Neue Version'));st.appendChild(bd);const ub=el('button','alt',T0('Neue Version laden'));ub.onclick=()=>{ub.disabled=true;ub.textContent=T0('lädt')+' …';try{metaPut(it)}catch(e){}start(it.sd_hash)};acts.appendChild(ub)})}
 if(x.complete){const o=el('button','alt',x.offer?'Nicht anbieten':'Anbieten');o.onclick=async()=>{o.disabled=true;try{await fetch('/api/offer?sd='+x.sd+'&on='+(x.offer?0:1),{method:'POST'})}catch(er){}$(cfg.box)._sig='';libRun(cfg)};acts.appendChild(o);
  const ob=el('button','alt','Öffnen');ob.onclick=()=>cfg.open(x,title,m,name);acts.appendChild(ob)}
 else{const nb=el('button','alt','Nachladen');nb.onclick=()=>{start(x.sd);nb.disabled=true};acts.appendChild(nb)}
 const dl=el('button','alt','Löschen');dl.onclick=async()=>{await delStreams([x.sd],title);$(cfg.box)._sig='';libRun(cfg)};acts.appendChild(dl);
 c.appendChild(acts);d.appendChild(c);return d}
document.querySelectorAll('#pcmode .fc').forEach(b=>b.onclick=()=>{pcMode=b.dataset.m;pcModePaint();if(pcMode==='lib'){$('pclist')._sig='';pcLib()}if(pcMode==='col')pcColRender();if(pcMode==='pro')proRender()});
document.querySelectorAll('#pckinds button').forEach(b=>b.onclick=()=>{if(pcs.kind===b.dataset.k)return;pcs.kind=b.dataset.k;pcs.tags='';pcs.flt='';$('pctags').value='';try{localStorage.setItem('pckind',pcs.kind)}catch(e){}pcPaint();pcLoad(false)});
document.querySelectorAll('#pcord .fc').forEach(b=>b.onclick=()=>{pcs.order=b.dataset.o;pcPaint();pcLoad(false)});
$('pcsize').onchange=e=>{pcs.size=e.target.value;pcLoad(false)};
$('pcgo').onclick=()=>{pcs.flt='';pcs.tags=$('pctags').value.trim().toLowerCase().split(/[\s,;]+/).filter(Boolean).slice(0,6).join(', ');$('pctags').blur();pcPaint();pcLoad(false)};
$('pctags').onkeydown=e=>{if(e.key==='Enter')$('pcgo').click()};$('pcmore').onclick=()=>pcLoad(true);$('pcup').onclick=()=>{crUp();window.scrollTo(0,0)};
document.querySelectorAll('#discord .fc').forEach(b=>b.onclick=()=>{disc.order=b.dataset.o;discSave();discPaint();discLoad(false)});
$('discdays').onchange=()=>{disc.days=parseInt($('discdays').value)||0;discSave()};
{let hs=true;try{hs=localStorage.getItem('discseen')!=='0'}catch(e){}disc.hideSeen=hs;$('discseen').checked=hs;$('discseenl').classList.toggle('on',hs)}
$('discseen').onchange=()=>{disc.hideSeen=$('discseen').checked;$('discseenl').classList.toggle('on',disc.hideSeen);try{localStorage.setItem('discseen',disc.hideSeen?'1':'0')}catch(e){}discLoad(false)};
function discLpPaint(){const c=discLangCode();$('disclp').value=disc.lp;$('disclpn').textContent=c?(disc.lang?'Es werden nur Videos mit dieser Sprachangabe gezeigt.':'Videos in dieser Sprache kommen zuerst, danach alle anderen.')+' (Die Sprache stellen die Veröffentlicher selbst ein, manche Videos haben keine Angabe.)':'Es werden Videos in allen Sprachen gezeigt.'}
$('disclp').onchange=()=>{disc.lp=$('disclp').value;discSave();discLpPaint();discPaint();discLoad(false)};
discLpPaint();
$('disclang').onchange=()=>{disc.lang=$('disclang').checked;$('disclangl').classList.toggle('on',disc.lang);discSave();discLpPaint();discPaint()};
let fSig='';const fSigNow=()=>[disc.len,disc.lang,disc.days].join('|');
function fOpen(){fSig=fSigNow();$('fdlg').hidden=false}
function fClose(){$('fdlg').hidden=true;if(fSig!==fSigNow()){discSave();discLoad(false)}}
$('fbtn').onclick=fOpen;$('fclose').onclick=fClose;$('fok').onclick=fClose;$('fdlg').onclick=e=>{if(e.target===$('fdlg'))fClose()};
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&!$('fdlg').hidden)fClose()});
document.querySelectorAll('#flen .fc').forEach(b=>b.onclick=()=>{disc.len=b.dataset.l;discSave();discPaint()});
$('freset').onclick=()=>{disc.len='';disc.lang=false;disc.lp='auto';disc.days=30;discSave();discLpPaint();discPaint()};
$('discgo').onclick=()=>{const v=$('disctags').value.trim();sdropHide();if(v){$('disctags').value='';$('disctags').blur();tickAct();doSearch(v);return}disc.tags=tagList().join(', ');discSave();tickPaint();discLoad(false)};
$('disctags').onkeydown=e=>{if(e.key==='Enter')$('discgo').click()};
$('rgo').onclick=()=>{const v=$('rq').value.trim();if(v){$('rq').blur();doSearch(v)}};$('rq').onkeydown=e=>{if(e.key==='Enter')$('rgo').click()};
