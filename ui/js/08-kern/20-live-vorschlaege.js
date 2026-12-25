/* Live-Vorschläge unter der Leiste */
let sdT=0,sdN=0;const sdrop=$('sdrop');
function sdropHide(){clearTimeout(sdT);sdrop.hidden=true;sdrop.textContent="";sdN++}
function sdGroup(t){return el('div','g',t)}
function sdItem(av,title,sub,fn){const d=el('div','it');d.appendChild(av);const b=el('div');b.appendChild(el('b',null,title));if(sub)b.appendChild(el('small',null,sub));d.appendChild(b);d.onclick=()=>{sdropHide();$('disctags').value='';$('disctags').blur();tickAct();fn()};return d}
function sdIcon(t){const a=el('div','av',t);a.style.background='var(--soft)';a.style.color='var(--ac)';return a}
async function sdLive(v){
 const n=++sdN;
 if(/^lbry:\/\//i.test(v)){sdrop.textContent='';sdrop.appendChild(sdGroup('Direkt'));sdrop.appendChild(sdItem(sdIcon('↗'),'Link öffnen',v,()=>doSearch(v,'resolve')));sdrop.hidden=false;return}
 const get=t=>fetch('/api/search?type='+t+'&q='+encodeURIComponent(v)).then(r=>r.json()).catch(()=>null);
 const [ch,vi]=await Promise.all([get('channel'),get('stream')]);
 if(n!==sdN||!$('disctags').value.trim())return;
 sdrop.textContent='';
 const cs=((ch&&ch.items)||[]).filter(x=>x.claim_id).slice(0,3),vs=((vi&&vi.items)||[]).filter(x=>x.claim_id&&!isHidden(x)).slice(0,3);
 if(cs.length){sdrop.appendChild(sdGroup('Kanäle'));cs.forEach(x=>{const nm=cleanName(x.name);const a=avatar(x.name,'av',x.claim_id,x.thumbnail);a.style.width=a.style.height='30px';a.style.flex='none';
  sdrop.appendChild(sdItem(a,x.title||nm,(x.url||x.name)+(x.videos?' · '+x.videos+' '+T0('Beiträge'):''),()=>{showTab('suchen');window.scrollTo(0,0);$('chead').textContent='Kanal';loadChannel(x.claim_id,0,x.url||x.name)}))})}
 if(vs.length){sdrop.appendChild(sdGroup('Videos'));vs.forEach(x=>{const t=el('div','th');if(x.thumbnail){t.style.cssText='width:52px;height:30px;border-radius:7px;flex:none;background:var(--soft) center/cover url('+JSON.stringify(x.thumbnail)+')'}
  const cn=chanOfUrl(x.url);sdrop.appendChild(sdItem(t,x.title||x.name,cn,()=>{if(x.sd_hash)watch(x);else doSearch(v,'stream')}))})}
 sdrop.appendChild(sdGroup('Direkt'));sdrop.appendChild(sdItem(sdIcon('↵'),'Nach „'+v+'“ suchen','alle Treffer anzeigen',()=>doSearch(v)));
 sdrop.hidden=false}
$('disctags').addEventListener('input',()=>{clearTimeout(sdT);const v=$('disctags').value.trim();if(v.length<2){sdropHide();return}sdT=setTimeout(()=>sdLive(v),380)});
$('disctags').addEventListener('keydown',e=>{if(e.key==='Escape')sdropHide()});
$('disctags').addEventListener('blur',()=>setTimeout(sdropHide,220));
sdrop.addEventListener('pointerdown',e=>e.preventDefault());
$('discmore').onclick=()=>discLoad(true);
function setFeedMode(m,store){
 if(loOn()&&m==='abos')m='disc';feedMode=m;if(store){try{localStorage.setItem('feedmode',m)}catch(e){}}
 $('feedabos').style.display=m==='abos'?'':'none';$('feeddisc').style.display=m==='disc'?'':'none';$('feedresume').style.display=m==='resume'?'':'none';
 document.querySelectorAll('#feedmode .fc').forEach(b=>b.classList.toggle('on',b.dataset.m===m));
 if(m==='disc'){discPaint();if(!disc.items.length&&!disc.busy)discLoad(false)}else if(m==='resume'){resPaint()}else if(!feedItems.length&&!feedBusy)loadFeed()}
document.querySelectorAll('#feedmode .fc').forEach(b=>b.onclick=()=>setFeedMode(b.dataset.m,true));

let modeInit=false;
var subSzT=0;
async function subSizes(ids){clearTimeout(subSzT);if(!ids.length||GUEST)return;let j=null;try{j=await (await fetch('/api/chansize?ids='+ids.join(',')+'&want=1')).json()}catch(e){}
 if(j&&j.ok){let open=0;const en=LANG==='en';ids.forEach(id=>{const r=j.sizes[id],e=document.querySelector('[data-szid="'+id+'"]');if(!r||!e)return;const lb=(typeof CHT!=='undefined'&&CHT[id]&&CHT[id].total)?chLabel(id):'Beiträge',lbe=({Videos:'videos',Artikel:'articles','Beiträge':'posts'})[lb]||'posts';if(r.upd){window.SUBSZ=window.SUBSZ||{};SUBSZ[id]=r;e.textContent=(r.local>0?(en?'on your node ':'bei dir ')+chSzFmt(r.local)+(en?' of ':' von '):'')+(r.approx?'≈ ':'')+chSzFmt(r.bytes)+' · '+r.cnt.toLocaleString(en?'en':'de')+' '+(en?lbe:lb)+(r.counting?(en?' · updating …':' · aktualisiere …'):'');if(r.counting)open++;{const bar=document.querySelector('[data-szbar="'+id+'"] i');if(bar)bar.style.width=(r.bytes>0?Math.min(100,Math.max(r.local>0?2:0,r.local*100/r.bytes)):0)+'%'}}else{open++;e.textContent=(r.part&&r.part.cnt)?(en?'counting: ':'zähle: ')+r.part.cnt.toLocaleString(en?'en':'de')+(en?' '+lbe+' so far':' '+lb+' bisher'):(en?'waiting to be counted':'wartet auf Zählung')}});
  if(open&&document.querySelector('[data-szid]'))subSzT=setTimeout(()=>subSizes(ids),6000)}}
