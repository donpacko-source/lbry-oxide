/*BRCARD-V1*/
(function(){
const card=document.getElementById('brcard');if(!card)return;
const tr=x=>window.tr?window.tr(x):x,$=id=>document.getElementById(id),msg=$('br_msg');
function say(t){msg.textContent=t?tr(t):''}
async function jget(u){const r=await fetch(u);return r.json()}
async function jpost(u){const r=await fetch(u,{method:'POST'});return r.json()}
function mo(v){return v+' '+tr(v==1?'Monat':'Monate')}
function rows(box,items,txt,onrm,btnText){box.textContent='';if(!items.length){const d=document.createElement('div');d.style.color='var(--mut)';d.textContent=tr(txt);box.appendChild(d);return}
 items.forEach(x=>{const d=document.createElement('div'),c=document.createElement('code'),b=document.createElement('button');c.textContent=x;c.title=x;b.type='button';b.className='alt';b.textContent=tr(btnText);b.onclick=()=>onrm(x);d.appendChild(c);d.appendChild(b);box.appendChild(d)})}
async function load(){try{
 const j=await jget('/api/bridge/invited');if(!j||!j.ok)throw 0;
 card.querySelectorAll('.opt').forEach(o=>o.classList.toggle('on',o.dataset.a===j.access));
 const m=Math.max(1,Math.min(36,Math.round((j.log_days||365)/30)));$('br_mo').value=m;$('br_mo_v').textContent=mo(m);
 rows($('br_inv_list'),j.invited||[],'Noch niemand eingeladen.',async id=>{await jpost('/api/bridge/invite?id='+encodeURIComponent(id)+'&on=0');load()},'Einladung entfernen');
 const b=await jget('/api/bridge/blocked');rows($('br_blk_list'),(b&&b.blocked)||[],'Nichts gesperrt.',async h=>{await jpost('/api/bridge/block?hash='+encodeURIComponent(h)+'&on=0');load()},'Sperre aufheben');
 say('')}catch(e){say('Das kann dieser Node noch nicht (Update nötig).')}}
async function setting(k,v){const r=await fetch('/api/settings',{method:'POST',body:JSON.stringify({[k]:v})});const j=await r.json().catch(()=>({}));say(j&&j.ok===false?(j.error||'Fehler'):'Gespeichert.');load()}
card.querySelectorAll('.opt').forEach(o=>o.addEventListener('click',e=>{e.preventDefault();setting('bridge_access',o.dataset.a)}));
$('br_mo').addEventListener('input',()=>{$('br_mo_v').textContent=mo($('br_mo').value)});
$('br_mo').addEventListener('change',()=>setting('bridge_log_days',String(Math.round($('br_mo').value*30.4))));
$('br_inv_add').addEventListener('click',async()=>{const id=$('br_inv_id').value.trim();if(!id)return;const j=await jpost('/api/bridge/invite?id='+encodeURIComponent(id)+'&on=1');if(j&&j.ok){$('br_inv_id').value='';say('Gespeichert.')}else say((j&&j.error)||'Fehler');load()});
$('br_blk_add').addEventListener('click',async()=>{const h=$('br_blk_h').value.trim();if(!h)return;const j=await jpost('/api/bridge/block?hash='+encodeURIComponent(h)+'&on=1');if(j&&j.ok){$('br_blk_h').value='';say('Gespeichert.')}else say((j&&j.error)||'Fehler');load()});
$('br_log_btn').addEventListener('click',async()=>{const box=$('br_log_box');if(!box.hidden){box.hidden=true;$('br_log_btn').textContent=tr('Protokoll ansehen');return}
 try{const j=await jget('/api/bridge/log?n=60');const f=t=>{const d=new Date(t*1000);return d.toLocaleString()};
  box.textContent=(j.rows||[]).map(r=>f(r.to||r.from)+'  '+r.kind+'  '+r.id.slice(0,10)+'…  '+r.ip+'  '+(r.bytes/1048576).toFixed(1)+' MB').join('\n')||tr('Noch keine Einträge.')}catch(e){box.textContent=tr('Das kann dieser Node noch nicht (Update nötig).')}
 box.hidden=false;$('br_log_btn').textContent=tr('Protokoll ausblenden')});
const br=document.querySelector('#rolecard input[data-r=br]');if(br)br.addEventListener('change',()=>setTimeout(load,300));
load();
})();
