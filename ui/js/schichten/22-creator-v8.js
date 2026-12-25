/*CREATOR-V8*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet)return;
const $=id=>document.getElementById(id);
const tr=x=>(window.tr?window.tr(x):x);
const V={"ph": "lbry://@kanal/playlist oder Claim-ID", "open": "Playlist öffnen", "busy": "lade …", "notpl": "Das ist keine Playlist.", "empty": "Die Playlist ist leer.", "items": "Einträge", "miss": "nicht lesbar", "err": "Fehler", "bad": "Bitte eine Adresse oder Claim-ID eingeben.", "more": "Es werden die ersten 500 Einträge gezeigt."};
const c=document.createElement('div');c.className='card';c.id='pq_card';c.dataset.cpc='pq';
c.innerHTML="<h2>Playlists</h2><div class=\"sm mut\" style=\"margin-top:6px\">Öffne die öffentliche Playlist eines anderen Creators. Gib die Adresse (lbry://…) oder die Claim-ID der Playlist ein. Eine eigene Playlist legst du darunter an. Deine privaten Listen findest du weiter unter „Listen“.</div><div class=\"inl\" style=\"margin-top:10px\"><input class=\"pf\" id=\"pq_in\" type=\"text\" style=\"flex:1;min-width:180px\" maxlength=\"300\"><button type=\"button\" id=\"pq_go\">Playlist öffnen</button></div><div class=\"sm mut\" id=\"pq_msg\" style=\"margin-top:8px\"></div><div id=\"pq_head\" style=\"margin-top:10px\"></div><div id=\"pq_grid\" class=\"grid\" style=\"margin-top:8px\"></div>";
s.appendChild(c);
const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k='pq';b.textContent=tr("Playlists");b.onclick=()=>window.crSet('pq');bar.appendChild(b);
$('pq_in').placeholder=tr(V.ph);
const HEX=/^[0-9a-f]{40}$/i;
let busy=false;
async function jf(u){return await (await fetch(u)).json()}
async function open(){
 if(busy)return;const m=$('pq_msg'),hd=$('pq_head'),g=$('pq_grid');m.textContent='';hd.textContent='';g.textContent='';
 const val=$('pq_in').value.trim();if(!val){m.textContent=V.bad;return}
 busy=true;$('pq_go').disabled=true;m.textContent=V.busy;
 try{
  const j=HEX.test(val)?await jf('/api/claims?ids='+val.toLowerCase()):await jf('/api/resolve?u='+encodeURIComponent(val));
  if(!j||!j.ok)throw new Error((j&&j.error)||V.err);
  const pl=(j.items||[]).find(x=>x.kind==='collection');
  if(!pl){m.textContent=V.notpl;return}
  const refs=(pl.refs||[]).slice(0,500);
  const t=document.createElement('div');t.style.fontWeight='650';t.appendChild(window.rawEl(pl.title||pl.name));hd.appendChild(t);
  if(pl.description){const d=document.createElement('div');d.className='sm mut';d.style.marginTop='4px';d.appendChild(window.rawEl(pl.description));hd.appendChild(d)}
  if(!refs.length){m.textContent=V.empty;return}
  const got={};
  for(let i=0;i<refs.length;i+=30){
   const part=refs.slice(i,i+30);
   try{const r=await jf('/api/claims?ids='+part.join(','));if(r&&r.ok)(r.items||[]).forEach(x=>{got[x.claim_id]=x})}catch(e){}
   m.textContent=V.busy+' '+Math.min(i+30,refs.length)+'/'+refs.length}
  let miss=0;
  refs.forEach(id=>{const x=got[id];if(!x||x.kind==='channel'){miss++;return}if(typeof vTile==='function')g.appendChild(vTile(x))});
  const n=document.createElement('div');n.className='sm mut';n.style.marginTop='4px';
  const sp=(t)=>{const e=document.createElement('span');e.textContent=t;n.appendChild(e)};
  sp(String(refs.length-miss));sp(' ');sp(V.items);
  if(miss){sp(' · ');sp(String(miss));sp(' ');sp(V.miss)}
  if((pl.refs||[]).length>=500){sp(' · ');sp(V.more)}
  hd.appendChild(n);m.textContent='';
 }catch(e){m.textContent=e.message||V.err}
 finally{busy=false;$('pq_go').disabled=false}}
$('pq_go').onclick=open;
$('pq_in').addEventListener('keydown',e=>{if(e.key==='Enter')open()});
})();
