function showSubs(j){
 subList=j.subs||[];subIds=new Set(subList.map(x=>x.id));wiz.s=subList.length>0;
 /* nur neu zeichnen, wenn sich wirklich etwas geändert hat: sonst blinken Kanalbilder und Abo-Leiste bei jedem Abruf (alle 8 s) */
 {const sg=JSON.stringify(subList.map(x=>[x.id,x.name]))+document.documentElement.lang;if(sg!==chipSig){chipSig=sg;renderChips()}}
 renderWiz();
 if(!modeInit){modeInit=true;setFeedMode(feedMode||(subList.length?'abos':'disc'),false)}
 else if(!feedAt&&!feedBusy&&tabNow==='abos'&&feedMode==='abos')loadFeed();
 const box=$('subs');
 subTools(j);const bsg=JSON.stringify([j.subs,j.busy,j.status,Math.floor((j.now||0)/60),document.documentElement.lang,subSt(),SUBLIVE,SUBGRP(),subSort==='size'||subSort==='mine'?Object.keys(window.SUBSZ||{}).length:0]);
 if(!box.offsetParent){subBoxSig='';$('submsg').textContent=j.busy?(j.status||'prüfe …'):'';return}
 if(bsg===subBoxSig&&box.childElementCount){$('submsg').textContent=j.busy?(j.status||'prüfe …'):'';return}
 subBoxSig=bsg;box.textContent='';
 if(!j.subs.length){box.textContent='Noch keine Abos.'}
 subOrder(j.subs).forEach(x=>{
  const d=el('div','subcard sc2');const nm0=cleanName(x.name)||x.name||x.id.slice(0,8);
  const open=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(x.id,0,x.name||x.id.slice(0,8))};
  const hd=el('div','shd');hd.onclick=open;hd.appendChild(avatar(nm0,'av',x.id));
  const tx=el('div');tx.style.minWidth='0';tx.style.flex='1';
  const l1=el('div','sl1');l1.appendChild(el('span','t',nm0));
  if(x.last_new>0)l1.appendChild(el('span','sbadge',x.last_new+' '+T0('neu')));
  if(SUBLIVE[x.id])l1.appendChild(el('span','slive','● Live'));
  tx.appendChild(l1);
  {const sz=el('div','sm mut');sz.dataset.szid=x.id;tx.appendChild(sz)}
  {const br=el('div','sbar');br.dataset.szbar=x.id;br.appendChild(document.createElement('i'));tx.appendChild(br);const r=window.SUBSZ&&SUBSZ[x.id];if(r&&r.bytes>0)br.firstChild.style.width=Math.min(100,Math.max(r.local>0?2:0,r.local*100/r.bytes))+'%'}
  const rule=subRuleOf(x),g=SUBGRP()[x.id];
  tx.appendChild(el('div','sm mut sl3',[T0(rule==='all'?'Alles sichern':rule==='new'?'Neue behalten':'Nur ansehen'),g?g:'',(x.last_check?T0('geprüft')+' '+ago(j.now-x.last_check):T0('noch nicht geprüft'))].filter(Boolean).join(' · ')));
  hd.appendChild(tx);
  const mb=el('button','alt sdots','⋯');mb.title='Mehr';mb.setAttribute('aria-label','Mehr');
  mb.onclick=e=>{e.stopPropagation();openMenu(mb,[
   [T0('Videos ansehen'),open],
   ...(GUEST?[]:[[T0('Unterstützen'),()=>tipOpen('',x.id,nm0,'support')]]),
   [(rule==='view'?'✓ ':'○ ')+T0('Nur ansehen'),()=>subRuleSet(x,'view',j)],
   [(rule==='new'?'✓ ':'○ ')+T0('Neue behalten'),()=>subRuleSet(x,'new',j)],
   [(rule==='all'?'✓ ':'○ ')+T0('Alles sichern'),()=>subRuleSet(x,'all',j)],
   [(x.announce?'✓ ':'○ ')+T0('Im Netz anbieten'),()=>{x.announce=!x.announce;subSet(x.id,'announce',x.announce);showSubs(j)}],
   [T0('Gruppe')+(g?': '+g:'')+' …',()=>subGroupAsk(x,j,mb)],
   [T0('Abo entfernen'),async()=>{showSubs(await (await fetch('/api/subs/del?id='+x.id,{method:'POST'})).json())},'d']])};
  hd.appendChild(mb);d.appendChild(hd);box.appendChild(d)});

 $('submsg').textContent=j.busy?(j.status||'prüfe …'):'';
 subSizes((j.subs||[]).map(x=>x.id));
}
/* ABOS-V2: Sortieren, Filtern, Gruppen, Regel pro Abo, Live-Punkt */
var SUBLIVE={};
let subSort=lsGet('subsort','new'),subFlt=lsGet('subflt','all'),subGrpSel=lsGet('subgrpsel','');
function subSt(){return [subSort,subFlt,subGrpSel]}
function SUBGRP(){try{return JSON.parse(localStorage.getItem('subgroups')||'{}')||{}}catch(e){return{}}}
function SUBRULE(){try{return JSON.parse(localStorage.getItem('subrule')||'{}')||{}}catch(e){return{}}}
function subRuleOf(x){if(!x.auto)return 'view';return SUBRULE()[x.id]==='all'?'all':'new'}
async function subRuleSet(x,r,j){
 const o=SUBRULE();if(r==='all')o[x.id]='all';else delete o[x.id];try{localStorage.setItem('subrule',JSON.stringify(o))}catch(e){}
 x.auto=r!=='view';await subSet(x.id,'auto',x.auto);
 if(r==='all'){try{const k=await (await fetch('/api/getall/start?id='+encodeURIComponent(x.id)+'&name='+encodeURIComponent(x.name||''),{method:'POST'})).json();if(k&&k.ok===false)rToast('<span class="x">'+T0('Alles sichern')+':</span> '+esc(k.error||'Fehler'));else rToast('<span class="x">'+T0('Alles sichern')+':</span> '+T0('Das Laden aller Videos hat begonnen.'))}catch(e){}}
 showSubs(j)}
function subGroupAsk(x,j,anchor){
 const o=SUBGRP(),names=[...new Set(Object.values(o))].sort();
 const sv=()=>{try{localStorage.setItem('subgroups',JSON.stringify(o))}catch(e){}showSubs(j)};
 const it=names.map(n=>[(o[x.id]===n?'✓ ':'○ ')+n,()=>{o[x.id]=n;sv()}]);
 it.push([T0('Neue Gruppe …'),()=>{const n=(prompt(T0('Name der Gruppe'),'')||'').trim().slice(0,24);if(!n)return;o[x.id]=n;sv()}]);
 if(o[x.id])it.push([T0('Aus Gruppe entfernen'),()=>{delete o[x.id];sv()},'d']);
 setTimeout(()=>openMenu(anchor||document.body,it),30)}
function subOrder(list){
 const g=SUBGRP(),sz=window.SUBSZ||{};let a=list.slice();
 if(subFlt==='new')a=a.filter(x=>x.last_new>0);
 if(subGrpSel)a=a.filter(x=>g[x.id]===subGrpSel);
 const nm=x=>(cleanName(x.name)||x.name||'').toLowerCase();
 const cmp={new:(p,q)=>(q.last_new-p.last_new)||nm(p).localeCompare(nm(q)),az:(p,q)=>nm(p).localeCompare(nm(q)),
  size:(p,q)=>((sz[q.id]&&sz[q.id].bytes)||0)-((sz[p.id]&&sz[p.id].bytes)||0),mine:(p,q)=>((sz[q.id]&&sz[q.id].local)||0)-((sz[p.id]&&sz[p.id].local)||0)};
 return a.sort(cmp[subSort]||cmp.new)}
function subTools(j){
 let tb=$('subtools');if(!tb){tb=el('div','subtools');tb.id='subtools';$('subs').parentNode.insertBefore(tb,$('subs'))}
 const g=SUBGRP(),names=[...new Set(Object.values(g))].sort();
 const nn=j.subs.filter(x=>x.last_new>0).length;
 const sg=JSON.stringify([subSt(),names,nn,document.documentElement.lang]);if(tb._sg===sg)return;tb._sg=sg;tb.textContent='';
 const SN={new:'Neu zuerst',az:'A–Z',size:'Größe',mine:'Auf deinem Node'};
 const sb=el('button','fc','↕ '+T0(SN[subSort]||SN.new));sb.type='button';
 sb.onclick=e=>{e.stopPropagation();openMenu(sb,Object.keys(SN).map(k=>[(subSort===k?'✓ ':'○ ')+T0(SN[k]),()=>{subSort=k;lsSet('subsort',k);subBoxSig='';showSubs(j)}]))};
 tb.appendChild(sb);
 const nb=el('button','fc'+(subFlt==='new'?' on':''),T0('Nur Neues')+(nn?' ('+nn+')':''));nb.type='button';
 nb.onclick=()=>{subFlt=subFlt==='new'?'all':'new';lsSet('subflt',subFlt);subBoxSig='';showSubs(j)};tb.appendChild(nb);
 names.forEach(n=>{const b=el('button','fc'+(subGrpSel===n?' on':''),n);b.type='button';b.onclick=()=>{subGrpSel=subGrpSel===n?'':n;lsSet('subgrpsel',subGrpSel);subBoxSig='';showSubs(j)};tb.appendChild(b)})}
async function subLiveCheck(){
 if(GUEST||document.visibilityState!=='visible'||!$('subs')||!$('subs').offsetParent)return;
 const ids=(subList||[]).map(x=>x.id).slice(0,25);let ch=false;
 for(const id of ids){try{const k=await (await fetch('/api/live?id='+id)).json();const v=!!(k&&k.ok&&k.live);if(!!SUBLIVE[id]!==v){SUBLIVE[id]=v;ch=true}}catch(e){}}
 if(ch){subBoxSig='';loadSubs()}}
setTimeout(subLiveCheck,6000);setInterval(subLiveCheck,300000);
async function subSet(id,k,v){try{await fetch('/api/subs/set?id='+id+'&'+k+'='+(v?1:0),{method:'POST'})}catch(e){}}
async function loadSubs(){try{showSubs(await (await fetch('/api/subs')).json())}catch(e){}}
$('subchk').onclick=async()=>{try{showSubs(await (await fetch('/api/subs/check',{method:'POST'})).json())}catch(e){}};

