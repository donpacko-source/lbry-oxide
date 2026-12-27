/*BELL-V1*/
(function(){
if(typeof GUEST!=='undefined'&&GUEST)return;
const b=document.getElementById('bell');if(!b)return;
const T=x=>window.tr?window.tr(x):x;
const LS=(k,v)=>{try{if(v===undefined)return localStorage.getItem(k);localStorage.setItem(k,v)}catch(e){}return null};
let items=[];try{items=JSON.parse(LS('bell:items')||'[]')}catch(e){items=[]}
let seen=+(LS('bell:seen')||0),base=+(LS('bell:base')||0),busy=false;
const badge=b.querySelector('.bb');
const unread=()=>{let l=0;const n=items.filter(x=>{if(!(x.t>seen&&(typeof vis!=='function'||vis(x))))return false;if(x.k==='like'||x.k==='repost'||x.k==='quote'){if(l)return false;l=1}return true}).length;return n};
function paint(){const n=unread();badge.hidden=!n;badge.textContent=n>99?'99+':String(n)}
async function poll(){if(busy||document.hidden||document.documentElement.classList.contains('lo'))return;busy=true;
 try{const ch=await (await fetch('/api/channel/list')).json();const mine=new Set(((ch&&ch.channels)||[]).map(c=>c.claim_id));if(!mine.size)return;
  const cj=await (await fetch('/api/claims/mine')).json();if(!cj||!cj.ok)return;
  const cl=(cj.claims||[]).slice().sort((a,c)=>(c.height||0)-(a.height||0)).slice(0,6);
  if(!base){base=Math.floor(Date.now()/1000);LS('bell:base',String(base))}
  const ids=new Set(items.map(x=>x.id));let add=0;
  for(const v of cl){try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(v.claim_id)+'&page=1')).json();if(!j||!j.ok)continue;
    (j.items||[]).forEach(c=>{if(mine.has(c.channel_id)||!(c.time>base)||ids.has(c.id))return;ids.add(c.id);items.push({id:c.id,t:c.time,cid:c.channel_id,n:c.channel_name||'',x:String(c.text||'').slice(0,160),v:v.title||v.name||'',r:c.parent_id?1:0});add++})}catch(e){}
   await new Promise(r=>setTimeout(r,300))}
  if(add){items.sort((a,c)=>c.t-a.t);items=items.slice(0,50);LS('bell:items',JSON.stringify(items))}
  paint()}catch(e){}finally{busy=false}}
const KL={comment:'Kommentar',reply:'Antwort im Feed',mention:'Erwähnung',live:'ist live',video:'Neues Video',like:'Like / Weitergabe',swap:'Handel',update:'Neue Version'};
let off={};try{off=JSON.parse(LS('bell:off')||'{}')||{}}catch(e){off={}}
const vis=x=>!off[(x.k==='repost'||x.k==='quote')?'like':(x.k||'comment')];
async function pollFeed(){if(document.hidden||document.documentElement.classList.contains('lo'))return;
 try{if(!base){base=Math.floor(Date.now()/1000);LS('bell:base',String(base))}
  const ids=new Set(items.map(x=>x.id));let add=0;
  const push=o=>{if(ids.has(o.id))return;ids.add(o.id);items.push(o);add++};
  try{const j=await (await fetch('/api/feed/notes?since='+base)).json();((j&&j.notes)||[]).forEach(n=>push({id:'n:'+n.id,t:n.ts,cid:n.ch,n:n.name,x:n.t,v:n.on,k:n.k}))}catch(e){}
  try{const j=await (await fetch('/api/plive/list')).json();((j&&j.items)||[]).forEach(x=>{if(x.mine||!x.follow)return;push({id:'lv:'+x.sess,t:Math.floor(Date.now()/1000),cid:'',n:x.name,x:x.title||'',k:'live'})})}catch(e){}
  try{const j=await (await fetch('/api/feed?limit=30')).json();((j&&j.posts)||[]).forEach(v=>{const p=v.post;if(!p||p.k!=='post'||v.mine||!(p.ts>base)||String(p.t||'').indexOf('▶')<0)return;push({id:'vd:'+p.id,t:p.ts,cid:p.ch,n:p.name,x:String(p.t).slice(0,160),k:'video'})})}catch(e){}
  if(add){items.sort((a,c)=>c.t-a.t);items=items.slice(0,50);LS('bell:items',JSON.stringify(items))}
  paint()}catch(e){}}
window.bellPush=o=>{if(items.some(x=>x.id===o.id))return;items.push(o);items.sort((a,c)=>c.t-a.t);items=items.slice(0,50);LS('bell:items',JSON.stringify(items));paint()};
function close(){const p=document.getElementById('bellp');if(p)p.remove();b.setAttribute('aria-expanded','false')}
function open(){close();b.setAttribute('aria-expanded','true');const was=seen;
 const p=document.createElement('div');p.id='bellp';p.onclick=e=>e.stopPropagation();
 const h=document.createElement('div');h.style.cssText='display:flex;justify-content:space-between;align-items:center;gap:8px';
 const t=document.createElement('b');t.textContent=T('Benachrichtigungen');h.appendChild(t);
 const rd=document.createElement('button');rd.type='button';rd.className='alt';rd.textContent=T('Alle gelesen');rd.onclick=()=>{seen=Math.floor(Date.now()/1000);LS('bell:seen',String(seen));paint();open()};h.appendChild(rd);p.appendChild(h);
 if(!items.length){const e=document.createElement('div');e.className='sm mut';e.style.marginTop='10px';e.textContent=T('Neue Kommentare, Antworten, Erwähnungen, Live-Streams und Videos erscheinen hier.');p.appendChild(e)}
 let lk=0,lkt=0;const vl=items.filter(vis);vl.filter(x=>x.k==='like'||x.k==='repost'||x.k==='quote').forEach(x=>{lk++;lkt=Math.max(lkt,x.t)});let lkdone=false;
 vl.slice(0,30).forEach(c=>{const isl=c.k==='like'||c.k==='repost'||c.k==='quote';if(isl){if(lkdone)return;lkdone=true}
  const r=document.createElement('div');r.className='bi'+((isl?lkt:c.t)>was?' nw':'');
  if(c.k){r.style.cursor='pointer';r.onclick=()=>{close();try{if(c.k==='swap'){showTab('wallet');if(window.walSet)walSet('trade')}else if(c.k==='update')newVerGo();else showTab('feed')}catch(e){}}}
  if(isl){const hd=document.createElement('div');hd.className='sm';const nm=document.createElement('b');nm.textContent=lk+' '+T(lk===1?'neue Reaktion auf deine Beiträge':'neue Reaktionen auf deine Beiträge');hd.appendChild(nm);r.appendChild(hd);p.appendChild(r);return}
  const hd=document.createElement('div');hd.className='sm';const nm=document.createElement('b');nm.textContent=c.n||T('anonym');authorLink(nm,c.cid,c.n);hd.appendChild(nm);
  const meta=document.createElement('span');meta.className='mut';meta.textContent='  ·  '+(c.k?T(KL[c.k]||c.k)+'  ·  ':(c.r?T('Antwort')+'  ·  ':''))+(typeof relDate==='function'?relDate(c.t):'');hd.appendChild(meta);r.appendChild(hd);
  if(c.v){const v=document.createElement('div');v.className='sm mut';v.textContent='„'+c.v+'“';r.appendChild(v)}
  const x=document.createElement('div');x.className='bx';x.textContent=c.x;r.appendChild(x);p.appendChild(r)});
 const tgw=document.createElement('div');tgw.className='sm';tgw.style.marginTop='10px';Object.keys(KL).forEach(k=>{const l=document.createElement('label');l.style.cssText='display:inline-block;margin:2px 10px 2px 0';const cb=document.createElement('input');cb.type='checkbox';cb.checked=!off[k];cb.onchange=()=>{off[k]=!cb.checked;LS('bell:off',JSON.stringify(off));paint()};l.appendChild(cb);l.appendChild(document.createTextNode(' '+T(KL[k])));tgw.appendChild(l)});p.appendChild(tgw);
 const all=document.createElement('button');all.type='button';all.className='alt';all.style.cssText='margin-top:10px;width:100%';all.textContent=T('Alle Kommentare ansehen');
 all.onclick=()=>{close();showTab('upload');setTimeout(()=>{if(window.crSet)crSet('km')},0)};p.appendChild(all);
 document.body.appendChild(p);
 seen=Math.floor(Date.now()/1000);LS('bell:seen',String(seen));paint()}
b.onclick=e=>{e.stopPropagation();if(document.getElementById('bellp'))close();else{open();poll().then(()=>{if(document.getElementById('bellp')&&unread())open()})}};
document.addEventListener('click',close);
paint();setTimeout(poll,15000);setInterval(poll,600000);setTimeout(pollFeed,8000);setInterval(pollFeed,60000);
})();
