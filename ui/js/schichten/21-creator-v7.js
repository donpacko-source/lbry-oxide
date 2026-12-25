/*CREATOR-V7*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet)return;
const $=id=>document.getElementById(id);
const tr=x=>(window.tr?window.tr(x):x);
const V={"load": "Kalender laden", "loading": "lade … (der Server prüft deine Wallet, das kann etwas dauern)", "today": "Heute", "next": "Nächste Premiere:", "nonext": "Keine Premiere angekündigt.", "pub": "Veröffentlicht", "prem": "Premiere", "note": "Notiz", "empty": "An diesem Tag ist nichts eingetragen.", "ph": "Notiz, zum Beispiel „Video über Pi aufnehmen“", "add": "Notiz merken", "del": "Löschen", "drafts": "Bereit zum Veröffentlichen", "nodraft": "Es ist nichts vorbereitet. Lade unter „Hochladen“ eine Datei hoch und bereite sie vor.", "go": "Veröffentlichen", "err": "Fehler", "lbl_pub": "grün: veröffentlicht", "lbl_prem": "gold: Premiere", "lbl_note": "blau: Notiz", "in": "in", "hours": "Std.", "days": "Tagen", "min": "Min."};
const c=document.createElement('div');c.className='card';c.id='pl_card';c.dataset.cpc='pl';
c.innerHTML="<h2>Planung</h2><div class=\"sm mut\" style=\"margin-top:6px\">Dein Kalender: Veröffentlichtes, Premieren und eigene Notizen. Eine Premiere ist eine Ankündigung, die du jetzt veröffentlichst und die bis zu 7 Tage vorausliegt. Weiter entfernte Termine merkst du dir als Notiz. Notizen liegen nur in diesem Browser.</div><div class=\"inl\" style=\"margin-top:10px\"><button type=\"button\" id=\"pl_load\">Kalender laden</button><span class=\"sm mut\" id=\"pl_msg\" style=\"align-self:center\"></span></div><div id=\"pl_next\" class=\"sm\" style=\"margin-top:8px\"></div><div id=\"pl_area\" hidden><div class=\"inl\" style=\"margin-top:12px;align-items:center;gap:8px\"><button type=\"button\" class=\"alt\" id=\"pl_prev\">◀</button><b id=\"pl_mon\" style=\"flex:1;text-align:center\"></b><button type=\"button\" class=\"alt\" id=\"pl_nxt\">▶</button><button type=\"button\" class=\"alt\" id=\"pl_now\">Heute</button></div><div id=\"pl_grid\" style=\"margin-top:8px\"></div><div class=\"sm mut\" style=\"margin-top:6px;display:flex;gap:12px;flex-wrap:wrap\"><span>grün: veröffentlicht</span><span>gold: Premiere</span><span>blau: Notiz</span></div><div class=\"rt-box\" id=\"pl_day\"></div></div><h3 style=\"margin:16px 0 4px;font-size:15px\">Bereit zum Veröffentlichen</h3><div id=\"pl_dr\" class=\"sm\"></div>";
s.appendChild(c);
const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k='pl';b.textContent=tr("Planung");b.onclick=()=>window.crSet('pl');bar.appendChild(b);
function el(tag,cls,text,css){const e=document.createElement(tag);if(cls)e.className=cls;if(text!==undefined)e.textContent=text;if(css)e.style.cssText=css;return e}
function sp(box,txt,o){const x=document.createElement('span');x.textContent=txt;if(o&&o.b)x.style.fontWeight='650';if(o&&o.m)x.className='mut';if(o&&o.c)x.style.color=o.c;box.appendChild(x);return x}
const G='#2f9e6b',Y='#c9a14f',B='#2f7df6';
let EV=[],VIEW=new Date(),SELD=null,NOTES=[];
const key=d=>d.getFullYear()+'-'+String(d.getMonth()+1).padStart(2,'0')+'-'+String(d.getDate()).padStart(2,'0');
function loadNotes(){try{NOTES=JSON.parse(localStorage.getItem('plan')||'[]')||[]}catch(e){NOTES=[]}}
function saveNotes(){try{localStorage.setItem('plan',JSON.stringify(NOTES.slice(-500)))}catch(e){}}
function dayEvents(k){const o=[];EV.forEach(e=>{if(key(new Date(e.t*1000))===k)o.push(e)});NOTES.forEach(n=>{if(n.d===k)o.push({t:0,kind:'note',title:n.t,id:n.id})});return o}
function paintNext(){const n=$('pl_next');n.textContent='';const now=Date.now()/1000;
 const up=EV.filter(e=>e.kind==='prem'&&e.t>now).sort((a,b)=>a.t-b.t)[0];
 if(!up){if(EV.length)sp(n,V.nonext,{m:1});return}
 sp(n,V.next,{b:1});sp(n,' ');n.appendChild(window.rawEl(up.title));sp(n,' · ');
 const d=up.t-now;sp(n,V['in']);sp(n,' ');
 if(d<3600){sp(n,String(Math.max(1,Math.round(d/60))));sp(n,' ');sp(n,V.min)}else if(d<86400){sp(n,String(Math.round(d/3600)));sp(n,' ');sp(n,V.hours)}else{sp(n,String(Math.round(d/86400)));sp(n,' ');sp(n,V.days)}}
function paintGrid(){
 $('pl_mon').textContent=VIEW.toLocaleDateString(undefined,{month:'long',year:'numeric'});
 const g=$('pl_grid');g.textContent='';
 const grid=el('div',null,undefined,'display:grid;grid-template-columns:repeat(7,1fr);gap:4px');
 const mon=new Date(2024,0,1);for(let i=0;i<7;i++){const d=new Date(2024,0,1+i);grid.appendChild(el('div','sm mut',d.toLocaleDateString(undefined,{weekday:'short'}),'text-align:center;font-size:11px'))}
 const first=new Date(VIEW.getFullYear(),VIEW.getMonth(),1);let off=(first.getDay()+6)%7;
 for(let i=0;i<off;i++)grid.appendChild(el('div'));
 const last=new Date(VIEW.getFullYear(),VIEW.getMonth()+1,0).getDate(),tk=key(new Date());
 for(let dn=1;dn<=last;dn++){const d=new Date(VIEW.getFullYear(),VIEW.getMonth(),dn),k=key(d);
  const cell=el('button','alt',undefined,'padding:6px 2px;min-height:48px;display:flex;flex-direction:column;align-items:center;gap:3px;border-radius:10px'+(k===tk?';outline:2px solid var(--ac,#2f9e6b)':'')+(k===SELD?';background:var(--soft)':''));
  cell.type='button';cell.appendChild(el('span',null,String(dn),'font-size:13px'));
  const ev=dayEvents(k),dots=el('span',null,undefined,'display:flex;gap:3px');
  const kinds=[['pub',G],['prem',Y],['note',B]];kinds.forEach(([kk,col])=>{if(ev.some(e=>e.kind===kk)){const dt=el('i',null,undefined,'width:7px;height:7px;border-radius:50%;background:'+col);dots.appendChild(dt)}});
  cell.appendChild(dots);cell.onclick=()=>{SELD=k;paintGrid();paintDay()};grid.appendChild(cell)}
 g.appendChild(grid)}
function paintDay(){const box=$('pl_day');box.textContent='';
 if(!SELD)SELD=key(new Date());
 const dd=new Date(SELD+'T12:00:00');box.appendChild(el('b',null,dd.toLocaleDateString(undefined,{weekday:'long',day:'numeric',month:'long',year:'numeric'})));
 const ev=dayEvents(SELD).sort((a,b)=>a.t-b.t);
 if(!ev.length)box.appendChild(el('div','sm mut',V.empty,'margin-top:6px'));
 ev.forEach(e=>{const r=el('div','sm',undefined,'margin-top:8px;display:flex;gap:8px;align-items:flex-start');
  const col=e.kind==='pub'?G:e.kind==='prem'?Y:B;r.appendChild(el('i',null,undefined,'flex:none;margin-top:5px;width:8px;height:8px;border-radius:50%;background:'+col));
  const tx=el('div',null,undefined,'flex:1;min-width:0');
  const h=el('div');sp(h,e.kind==='pub'?V.pub:e.kind==='prem'?V.prem:V.note,{b:1,c:col});
  if(e.t){sp(h,'  ');sp(h,new Date(e.t*1000).toLocaleTimeString(undefined,{hour:'2-digit',minute:'2-digit'}),{m:1})}
  tx.appendChild(h);const tt=el('div');tt.appendChild(window.rawEl(e.title));tx.appendChild(tt);r.appendChild(tx);
  if(e.kind==='note'){const x=el('button','alt',V.del,'flex:none');x.type='button';x.onclick=()=>{NOTES=NOTES.filter(n=>n.id!==e.id);saveNotes();paintGrid();paintDay()};r.appendChild(x)}
  box.appendChild(r)});
 const f=el('div',null,undefined,'margin-top:12px;display:flex;gap:6px;flex-wrap:wrap');
 const inp=el('input','pf',undefined,'flex:1;min-width:160px');inp.type='text';inp.maxLength=140;inp.placeholder=tr(V.ph);f.appendChild(inp);
 const ad=el('button','alt',V.add);ad.type='button';ad.onclick=()=>{const tx=inp.value.trim();if(!tx)return;NOTES.push({id:Date.now()+'-'+Math.random().toString(36).slice(2,6),d:SELD,t:tx});saveNotes();paintGrid();paintDay()};f.appendChild(ad);
 box.appendChild(f)}
async function drafts(){const box=$('pl_dr');
 try{const [u,p]=await Promise.all([fetch('/api/upload').then(r=>r.json()),fetch('/api/publish/list').then(r=>r.json()).catch(()=>({}))]);
  const done=new Set(((p&&p.published)||[]).map(x=>x.sd_hash));
  const open=((u&&u.mine)||[]).filter(x=>!done.has(x.sd_hash)&&x.publishable);
  box.textContent='';
  if(!open.length){box.appendChild(el('div','mut',V.nodraft));return}
  open.forEach(x=>{const r=el('div',null,undefined,'display:flex;gap:10px;align-items:center;padding:8px 0;border-top:1px solid var(--bd)');
   const n=el('div',null,undefined,'flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap');n.appendChild(window.rawEl(x.name,'white-space:nowrap'));r.appendChild(n);
   const g=el('button',null,V.go,'flex:none');g.type='button';g.onclick=()=>{if(typeof pubOpen==='function')pubOpen(x)};r.appendChild(g);box.appendChild(r)})
 }catch(e){}}
async function load(){const m=$('pl_msg');m.textContent=V.loading;$('pl_load').disabled=true;
 try{const j=await (await fetch('/api/claims/mine')).json();if(!j||!j.ok)throw new Error((j&&j.error)||V.err);
  const now=Date.now()/1000;EV=[];
  (j.claims||[]).forEach(x=>{const t=x.release_time||0;if(!t)return;EV.push({t:t,kind:t>now?'prem':'pub',title:x.title||x.name})});
  m.textContent='';loadNotes();$('pl_area').hidden=false;if(!SELD)SELD=key(new Date());VIEW=new Date(SELD+'T12:00:00');paintNext();paintGrid();paintDay()}
 catch(e){m.textContent=e.message||V.err}finally{$('pl_load').disabled=false}}
$('pl_load').onclick=load;
$('pl_prev').onclick=()=>{VIEW=new Date(VIEW.getFullYear(),VIEW.getMonth()-1,1);paintGrid()};
$('pl_nxt').onclick=()=>{VIEW=new Date(VIEW.getFullYear(),VIEW.getMonth()+1,1);paintGrid()};
$('pl_now').onclick=()=>{SELD=key(new Date());VIEW=new Date();paintGrid();paintDay()};
const cs=window.crSet;
window.crSet=function(k,l){const r=cs.apply(this,arguments);if(k==='pl')drafts();return r};
})();
