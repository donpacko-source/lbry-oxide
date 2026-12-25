/*CREATOR-V5*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet)return;
const $=id=>document.getElementById(id);
const tr=x=>(window.tr?window.tr(x):x);
const V={saved:'Gespeichert',err:'Fehler',views:'Aufrufe'};
const c=document.createElement('div');c.className='card';c.id='sx_card';c.dataset.cpc='sx';
c.innerHTML='<h2>Statistik</h2><div class="sm mut" style="margin-top:6px">So oft wurden deine Videos von diesem Node abgerufen.</div><div id="sx_sum" class="sxs"></div><div id="sx_list"></div><details id="sx_oth" class="sm" style="margin-top:16px" hidden><summary></summary><div id="sx_ol"></div></details><label class="sm" style="display:flex;gap:8px;align-items:center;margin-top:18px"><input type="checkbox" id="sx_pub"><span>Zahlen unter meinen Videos für alle anzeigen</span></label><div id="sx_msg" class="sm"></div><details class="sm mut" style="margin-top:12px"><summary>Was wird gezählt?</summary><div style="margin-top:6px;line-height:1.5">Jeder Abruf vom Anfang eines Videos, auch durch andere Nodes. Ein Abruf ist deshalb nicht immer ein Zuschauer. Wer das Video über Odysee oder einen anderen Node ansieht, fehlt hier.</div><div id="sx_since" style="margin-top:6px"></div></details>';
s.appendChild(c);
const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k='sx';b.textContent=tr("Statistik");b.onclick=()=>window.crSet('sx');bar.appendChild(b);
const N=n=>(typeof nf==='function'?nf(n):String(n));
function sp(box,txt,o){const x=document.createElement('span');x.textContent=txt;if(o&&o.b)x.style.fontWeight='650';if(o&&o.m)x.className='mut';box.appendChild(x);return x}
let busy=false;
const E=(t,c,x)=>{const e=document.createElement(t);if(c)e.className=c;if(x!==undefined)e.textContent=x;return e};
/*Eine Zeile je Video: Titel und Gesamtzahl, darunter die letzten 14 Tage*/
function vrow(title,it,go){const r=E('div','sxr'),h=E('div','sxh'),t=E('div','sxt');t.appendChild(window.rawEl(title,'white-space:nowrap'));if(go)tap(t,go);h.append(t,E('b',null,N(it.t)));r.appendChild(h);
 const mx=Math.max(1,...it.s),g=E('div','sxg');it.s.forEach(x=>{const u=E('i');u.style.height=(x?Math.max(3,Math.round(26*x/mx)):2)+'px';if(!x)u.style.opacity='.25';u.title=N(x);g.appendChild(u)});r.appendChild(g);
 const f=E('div','sxf sm mut');f.append(E('span',null,tr('vor 14 Tagen')),E('span',null,'+'+N(it.d7)+' '+tr('in 7 Tagen')),E('span',null,tr('heute')));r.appendChild(f);return r}
/*Kennung (SD-Hash) der eigenen Videos über die normale Suche holen, je Eintrag nur einmal*/
const SD={},IT={};
/*Titel wird zum Knopf: tippen spielt ab*/
function tap(t,f){t.classList.add('sxp');t.setAttribute('role','button');t.tabIndex=0;t.onclick=f;t.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();f()}}}
async function sdFill(l){const w=l.filter(x=>SD[x.txid+x.vout]===undefined);
 for(let i=0;i<w.length;i+=30){const p=w.slice(i,i+30),j=await (await fetch('/api/claims?ids='+p.map(x=>x.claim_id).join(','))).json();if(!j.ok)throw new Error(j.error||V.err);
  const m={};(j.items||[]).forEach(x=>{const h=(x.sd_hash||'').toLowerCase();m[x.claim_id]=h;if(h)IT[h]=x});p.forEach(x=>{if(m[x.claim_id])SD[x.txid+x.vout]=m[x.claim_id]})}}
async function load(){if(busy||!$('sx_list'))return;busy=true;const lst=$('sx_list');if(!lst.firstChild)lst.appendChild(E('div','sm mut',tr('lade …')));
 try{
  let v=null,ss=[],mine=null,err='';
  try{v=await (await fetch('/api/views')).json()}catch(e){}
  if(!v||!v.ok){lst.textContent='';lst.appendChild(E('div','sm mut',tr('nicht erreichbar')));return}
  try{const x=await (await fetch('/api/streams')).json();if(Array.isArray(x))ss=x}catch(e){}
  try{mine=await window.myClaims();await sdFill(mine)}catch(e){mine=null;err=e.message||V.err}
  const items=v.items||{},file={};ss.forEach(i=>{file[(i.sd||'').toLowerCase()]=i});
  const own={};let unk=0;(mine||[]).forEach(x=>{const h=SD[x.txid+x.vout];if(h)own[h]=x.title||x.name;else unk++});
  const all=Object.keys(items).sort((a,b)=>items[b].t-items[a].t),me=all.filter(k=>own[k]!==undefined),oth=all.filter(k=>own[k]===undefined);
  const add=(l,k)=>l.reduce((a,x)=>a+items[x][k],0);
  const sum=$('sx_sum');sum.textContent='';lst.textContent='';
  if(mine){[['7 Tage','d7'],['30 Tage','d30'],['Gesamt','t']].forEach(([l,k])=>{const d=E('div');d.append(E('b',null,N(add(me,k))),E('span','sm mut',tr(l)));sum.appendChild(d)});
   me.forEach(k=>lst.appendChild(vrow(own[k],items[k],IT[k]?()=>window.watch(IT[k]):null)));
   const zero=Object.keys(own).filter(k=>!items[k]).length;
   if(unk)lst.appendChild(E('div','sm mut sxz',tr('Nicht zugeordnet')+': '+unk));
   if(!mine.length)lst.appendChild(E('div','sm mut',tr('Du hast noch nichts veröffentlicht.')));
   else if(zero)lst.appendChild(E('div','sm mut sxz',me.length?tr('Noch ohne Abruf')+': '+zero:tr('Deine Videos wurden von diesem Node noch nicht abgerufen.')))}
  else lst.appendChild(E('div','sm',tr('Deine Videos lassen sich gerade nicht laden')+': '+tr(err)));
  const o=$('sx_oth'),ol=$('sx_ol');o.hidden=!oth.length;o.firstChild.textContent=tr(mine?'Andere Videos auf deinem Node':'Alle Videos auf deinem Node')+': '+N(add(oth,'t'))+' '+tr('Abrufe');ol.textContent='';
  if(oth.some(k=>!file[k]))ol.appendChild(E('div','sm mut',tr('Graue Einträge liegen nicht mehr auf deinem Node.')));
  oth.slice(0,30).forEach(k=>{const h=E('div','sxh sxo'),t=E('div','sxt');const f=file[k],mt=(typeof metaMap!=='undefined'&&metaMap[k])||{};t.appendChild(window.rawEl(mt.t||(f&&f.title)||(k.slice(0,12)+'…'),'white-space:nowrap'));
   /*nur was noch auf dem Node liegt, lässt sich abspielen*/
   if(f)tap(t,()=>window.watch({sd_hash:k,title:mt.t||f.title||'',name:'',file_name:f.title||'',claim_id:mt.id||'',size:f.size,thumbnail:mt.th||'',channel_id:mt.cid||'',_chan:mt.ch||''}));else t.classList.add('mut');h.append(t,E('span',null,N(items[k].t)));ol.appendChild(h)});
  $('sx_since').textContent=v.since?tr('Gezählt seit')+' '+new Date(v.since*1000).toLocaleDateString():'';
  if(document.activeElement!==$('sx_pub'))$('sx_pub').checked=!!v.public;
 }finally{busy=false}}
$('sx_pub').onchange=async function(){lastSd='';lastTxt=null;const m=$('sx_msg');m.textContent='…';const on=this.checked;
 try{const j=await (await fetch('/api/settings',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({views_public:on?'1':'0'})})).json();
  m.textContent=j.ok===false||j.error?(j.error||V.err):V.saved;if(j.ok===false||j.error)this.checked=!on;
  setTimeout(()=>{m.textContent=''},3000)}catch(e){m.textContent=V.err;this.checked=!on}};
const cs=window.crSet;
window.crSet=function(k,l){const r=cs.apply(this,arguments);if(k==='sx')load();return r};
setInterval(()=>{if(document.hidden||s.hidden||s.dataset.cp!=='sx')return;load()},20000);
/* Aufrufzahl unter dem Video, nur wenn der Betreiber sie freigegeben hat */
let lastSd='',lastTxt=null;
async function pv(){
 try{
  const pb=$('playbox');if(!pb||pb.style.display==='none'||typeof playInfo==='undefined'||!playInfo||!playInfo.sd){return}
  const sd=String(playInfo.sd).toLowerCase();
  let el=$('pviews');
  if(!el){const ch=$('pchan');if(!ch||!ch.parentNode)return;el=document.createElement('div');el.id='pviews';el.className='sm mut';el.style.cssText='margin:6px 0';ch.parentNode.insertBefore(el,ch.nextSibling)}
  if(sd===lastSd&&lastTxt!==null)return;
  lastSd=sd;lastTxt=null;el.textContent='';
  const j=await (await fetch('/api/views/public?sd='+sd)).json();
  if(playInfo&&String(playInfo.sd).toLowerCase()!==sd)return;
  lastTxt=(j&&j.ok&&j.public)?String(j.views):'';
  el.textContent='';
  if(lastTxt!==''){sp(el,N(j.views),{b:1});sp(el,' ');sp(el,V.views)}
 }catch(e){}}
setInterval(()=>{if(!document.hidden)pv()},2500);
})();
