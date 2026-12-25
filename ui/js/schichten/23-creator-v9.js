/*CREATOR-V9*/
(function(){
const s=document.querySelector('section[data-tab=upload]');if(!s||!window.crSet)return;
const $=id=>document.getElementById(id);
const tr=x=>(window.tr?window.tr(x):x);
const V={"chan": "Kanal", "title": "Titel der Playlist", "name": "Name in der Adresse", "desc": "Beschreibung (optional)", "bid": "Einsatz in LBC", "own": "Meine Videos laden", "ownload": "lade … (der Server prüft deine Wallet, das kann etwas dauern)", "flt": "Filter nach Titel", "addo": "Hinzufügen", "other": "Video eines anderen hinzufügen: Adresse oder Claim-ID", "items": "Einträge der Playlist", "none": "Noch nichts hinzugefügt.", "prev": "Gebühr prüfen", "pw": "Wallet-Passwort", "go": "Playlist veröffentlichen", "busy": "lade …", "err": "Fehler", "notvid": "Das ist ein Kanal oder eine Playlist, kein Video.", "dup": "Das Video ist schon in der Liste.", "bad": "Bitte eine Adresse oder Claim-ID eingeben.", "nochan": "Wähle einen Kanal.", "notitle": "Bitte einen Titel eingeben.", "noitems": "Füge mindestens ein Video hinzu.", "nopw": "Bitte das Wallet-Passwort eingeben.", "cost": "Einsatz", "fee": "Gebühr", "ents": "Einträge", "ok": "Veröffentlicht. Sie wird nach der nächsten Bestätigung sichtbar (etwa 2 bis 3 Minuten). Die Claim-ID steht oben im Feld zum Öffnen, damit du sie danach kontrollieren kannst.", "mine": "eigenes", "up": "hoch", "dn": "runter", "rm": "Entfernen", "max": "Eine Playlist kann höchstens 200 Einträge haben."};
const c=document.createElement('div');c.className='card';c.id='pn_card';c.dataset.cpc='pq';
c.innerHTML="<h2>Neue Playlist</h2><div class=\"sm mut\" style=\"margin-top:6px\">Stelle eine öffentliche Playlist auf deinem Kanal zusammen. Sie kann eigene Videos und Videos anderer Creator enthalten und ist für alle sichtbar, auch in anderen LBRY-Apps. Das Anlegen ist ein Eintrag in der Blockchain: Der Einsatz bleibt hinterlegt und kommt zurück, wenn du die Playlist löschst. Dazu kommt eine kleine Gebühr. Nachträglich ändern geht in dieser Version noch nicht.</div><div class=\"sm mut\" style=\"margin:10px 0 4px\">Kanal</div><select id=\"pn_ch\" class=\"pf\" style=\"width:100%\"></select><div class=\"sm mut\" style=\"margin:10px 0 4px\">Titel der Playlist</div><input id=\"pn_ti\" type=\"text\" maxlength=\"200\" class=\"pf\" style=\"width:100%\"><div class=\"sm mut\" style=\"margin:10px 0 4px\">Name in der Adresse</div><input id=\"pn_nm\" type=\"text\" maxlength=\"80\" class=\"pf\" style=\"width:100%\"><div class=\"sm mut\" style=\"margin:10px 0 4px\">Beschreibung (optional)</div><textarea id=\"pn_de\" rows=\"3\" maxlength=\"1500\" class=\"pf\" style=\"width:100%\"></textarea><div class=\"sm mut\" style=\"margin:10px 0 4px\">Einsatz in LBC</div><input id=\"pn_bd\" type=\"text\" value=\"0.001\" class=\"pf\" style=\"width:100%\"><div class=\"inl\" style=\"margin-top:14px\"><button type=\"button\" class=\"alt\" id=\"pn_own\">Meine Videos laden</button><span class=\"sm mut\" id=\"pn_ownmsg\" style=\"align-self:center\"></span></div><div id=\"pn_ownbox\" hidden><input id=\"pn_flt\" type=\"text\" placeholder=\"\" class=\"pf\" style=\"width:100%\" style=\"margin-top:8px\"><div id=\"pn_ownlist\" style=\"max-height:260px;overflow:auto;margin-top:6px\"></div></div><div class=\"sm mut\" style=\"margin:10px 0 4px\">Video eines anderen hinzufügen: Adresse oder Claim-ID</div><div class=\"inl\"><input id=\"pn_ot\" type=\"text\" style=\"flex:1;min-width:160px\" class=\"pf\" maxlength=\"300\"><button type=\"button\" class=\"alt\" id=\"pn_ota\">Hinzufügen</button></div><div class=\"sm mut\" id=\"pn_msg\" style=\"margin-top:6px\"></div><h3 style=\"margin:14px 0 4px;font-size:15px\">Einträge der Playlist</h3><div id=\"pn_list\" class=\"sm\"></div><div class=\"inl\" style=\"margin-top:14px\"><button type=\"button\" id=\"pn_prev\">Gebühr prüfen</button></div><div class=\"rt-box\" id=\"pn_pv\" hidden></div><div id=\"pn_pay\" hidden><input id=\"pn_pw\" type=\"password\" class=\"pf\" style=\"width:100%\" style=\"margin-top:8px\"><div class=\"inl\" style=\"margin-top:8px\"><button type=\"button\" id=\"pn_go\">Playlist veröffentlichen</button></div></div><div class=\"sm\" id=\"pn_res\" style=\"margin-top:8px\"></div>";
s.appendChild(c);
$('pn_flt').placeholder=tr(V.flt);$('pn_ot').placeholder=tr('lbry://@kanal/video');$('pn_pw').placeholder=tr(V.pw);
const post=async(u,o)=>(await fetch(u,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)})).json();
const HEX=/^[0-9a-f]{40}$/i;
const slug=t=>{let o='',d=true;for(const ch of String(t).trim().toLowerCase()){if(/[\p{L}\p{N}]/u.test(ch)){o+=ch;d=false}else if(!d){o+='-';d=true}}return o.replace(/-+$/,'').slice(0,80)};
const lbc=n=>(n/1e8).toLocaleString(undefined,{maximumFractionDigits:8});
let ITEMS=[],MINE=null,nameEdited=false,PV=null;
function msg(x){$('pn_msg').textContent=x||''}
function invalidate(){PV=null;$('pn_pv').hidden=true;$('pn_pay').hidden=true}
function el(tag,cls,text,css){const e=document.createElement(tag);if(cls)e.className=cls;if(text!==undefined)e.textContent=text;if(css)e.style.cssText=css;return e}
function paintList(){const box=$('pn_list');box.textContent='';
 if(!ITEMS.length){box.appendChild(el('div','mut',V.none));return}
 ITEMS.forEach((it,i)=>{const r=el('div',null,undefined,'display:flex;gap:6px;align-items:center;padding:6px 0;border-top:1px solid var(--bd)');
  r.appendChild(el('span','mut',String(i+1),'flex:none;width:22px'));
  const t=el('div',null,undefined,'flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap');t.appendChild(window.rawEl(it.title||it.id.slice(0,12),'white-space:nowrap'));
  if(it.own){const o=el('span','mut','  '+V.mine);t.appendChild(o)}r.appendChild(t);
  const mk=(txt,fn,dis)=>{const b=el('button','alt',txt,'flex:none;padding:4px 8px');b.type='button';b.disabled=!!dis;b.onclick=fn;r.appendChild(b)};
  mk('▲',()=>{const x=ITEMS.splice(i,1)[0];ITEMS.splice(i-1,0,x);invalidate();paintList()},i===0);
  mk('▼',()=>{const x=ITEMS.splice(i,1)[0];ITEMS.splice(i+1,0,x);invalidate();paintList()},i===ITEMS.length-1);
  mk('✕',()=>{ITEMS.splice(i,1);invalidate();paintList();paintOwn()});
  box.appendChild(r)})}
function add(id,title,own){id=id.toLowerCase();if(ITEMS.some(x=>x.id===id)){msg(V.dup);return false}if(ITEMS.length>=200){msg(V.max);return false}ITEMS.push({id:id,title:title,own:own});invalidate();msg('');paintList();return true}
function paintOwn(){const box=$('pn_ownlist');if(!MINE)return;box.textContent='';const f=$('pn_flt').value.trim().toLowerCase();
 MINE.filter(x=>!ITEMS.some(i=>i.id===x.claim_id)&&(!f||(x.title||x.name||'').toLowerCase().includes(f))).slice(0,200).forEach(x=>{
  const r=el('div',null,undefined,'display:flex;gap:8px;align-items:center;padding:6px 0;border-top:1px solid var(--bd)');
  const t=el('div',null,undefined,'flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap');t.appendChild(window.rawEl(x.title||x.name,'white-space:nowrap'));r.appendChild(t);
  const b=el('button','alt','+','flex:none;padding:4px 12px');b.type='button';b.onclick=()=>{if(add(x.claim_id,x.title||x.name,true))paintOwn()};r.appendChild(b);box.appendChild(r)})}
async function chans(){try{const j=await (await fetch('/api/channel/list')).json();const sel=$('pn_ch');sel.textContent='';(j&&j.channels||[]).forEach(x=>{const o=document.createElement('option');o.value=x.name;o.textContent=x.name;sel.appendChild(o)})}catch(e){}}
$('pn_ti').oninput=()=>{if(!nameEdited)$('pn_nm').value=slug($('pn_ti').value);invalidate()};
$('pn_nm').oninput=()=>{nameEdited=true;invalidate()};
['pn_de','pn_bd','pn_ch'].forEach(i=>{$(i).oninput=invalidate;$(i).onchange=invalidate});
$('pn_flt').oninput=paintOwn;
$('pn_own').onclick=async()=>{const m=$('pn_ownmsg');m.textContent=V.ownload;$('pn_own').disabled=true;
 try{const j=await (await fetch('/api/claims/mine')).json();if(!j||!j.ok)throw new Error((j&&j.error)||V.err);MINE=j.claims||[];$('pn_ownbox').hidden=false;m.textContent='';paintOwn()}
 catch(e){m.textContent=e.message||V.err}finally{$('pn_own').disabled=false}};
$('pn_ota').onclick=async()=>{const val=$('pn_ot').value.trim();if(!val){msg(V.bad);return}msg(V.busy);$('pn_ota').disabled=true;
 try{const j=HEX.test(val)?await (await fetch('/api/claims?ids='+val.toLowerCase())).json():await (await fetch('/api/resolve?u='+encodeURIComponent(val))).json();
  if(!j||!j.ok)throw new Error((j&&j.error)||V.err);
  const it=(j.items||[]).find(x=>x.kind!=='channel'&&x.kind!=='collection');
  if(!it){msg(V.notvid);return}
  if(add(it.claim_id,it.title||it.name,false))$('pn_ot').value=''}
 catch(e){msg(e.message||V.err)}finally{$('pn_ota').disabled=false}};
function body(){return{channel:$('pn_ch').value,name:$('pn_nm').value.trim(),title:$('pn_ti').value.trim(),desc:$('pn_de').value,bid:$('pn_bd').value.trim(),ids:ITEMS.map(x=>x.id).join(',')}}
$('pn_prev').onclick=async()=>{$('pn_res').textContent='';
 if(!$('pn_ch').value){msg(V.nochan);return}if(!$('pn_ti').value.trim()){msg(V.notitle);return}if(!ITEMS.length){msg(V.noitems);return}
 msg(V.busy);$('pn_prev').disabled=true;invalidate();
 try{const j=await post('/api/playlist/preview',body());if(!j.ok){msg(j.error||V.err);return}msg('');PV=j;
  const b=$('pn_pv');b.textContent='';
  const row=(a,x)=>{const d=el('div','sm',undefined,'margin-top:4px');d.appendChild(el('b',null,a+': '));d.appendChild(document.createTextNode(x));b.appendChild(d)};
  const u=el('div');u.appendChild(window.rawEl(j.url,'font-weight:650'));b.appendChild(u);
  row(V.ents,String(j.count));row(V.cost,lbc(j.bid)+' LBC');row(V.fee,lbc(j.fee)+' LBC');
  b.hidden=false;$('pn_pay').hidden=false}
 catch(e){msg(e.message||V.err)}finally{$('pn_prev').disabled=false}};
$('pn_go').onclick=async()=>{if(!PV)return;const pw=$('pn_pw').value;if(!pw){msg(V.nopw);return}
 msg(V.busy);$('pn_go').disabled=true;
 try{const o=body();o.pw=pw;o.expect_bid=PV.bid;o.expect_fee=PV.fee;const j=await post('/api/playlist/create',o);$('pn_pw').value='';
  if(!j.ok){msg(j.error||V.err);return}
  msg('');invalidate();$('pn_res').textContent=V.ok;try{$('pq_in').value=j.claim_id}catch(e){}
  ITEMS=[];paintList();paintOwn()}
 catch(e){msg(e.message||V.err)}finally{$('pn_go').disabled=false}};
const cs=window.crSet;
window.crSet=function(k,l){const r=cs.apply(this,arguments);if(k==='pq')chans();return r};
paintList();
})();
