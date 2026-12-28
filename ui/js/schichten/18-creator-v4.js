/*CREATOR-V4*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet)return;
const $=id=>document.getElementById(id);
const tr=x=>(window.tr?window.tr(x):x);
const V={"nochan": "Du hast hier noch keinen Kanal. Lege ihn unter „Veröffentlichen“ an.", "count": "wird gezählt …", "safe": "gesichert", "of": "von", "streams": "Vollständige Streams auf diesem Node:", "offered": "davon im Netz angeboten:", "notoff": "Nicht alle vollständigen Streams werden angeboten. Prüfe die Sichtbarkeit in den Einstellungen.", "kan": "Dein Kanal:", "hav": "Schon bei dir:", "todo": "Zu laden:", "free": "Freier Platz auf diesem Node:", "ok": "Der Platz reicht.", "tight": "Der Platz reicht knapp. Plane etwas Reserve ein.", "short": "Es fehlen etwa", "short2": "Schließe eine Platte an (Node → Speicher).", "nowallet": "Es gibt noch kein Wallet auf diesem Node. Lege zuerst eines an.", "warn": "Noch nicht bestätigt: Ohne gesicherte Wörter kannst du den Kanal nicht wiederherstellen.", "conf": "Bestätigt am", "tow": "Wörter anzeigen (Wallet)", "tow2": "Zum Wallet", "unk": "Die Größe ist noch nicht bekannt."};
const c=document.createElement('div');c.className='card';c.id='sg_card';c.dataset.cpc='sg';
c.innerHTML="<h2>Sicherung</h2><div class=\"sm mut\" style=\"margin-top:6px\">Hier siehst du, wie viel von deinem Kanal sicher bei dir liegt, ob dein Speicher dafür reicht und ob du deinen Kanalschlüssel gesichert hast.</div><div class=\"rt-box\" id=\"sg_c1\"><b>Sicherungsstatus</b><div id=\"sg_ch\" class=\"sm\" style=\"margin-top:8px\"></div><div id=\"sg_all\" class=\"sm\" style=\"margin-top:8px\"></div><div class=\"sm mut\" style=\"margin-top:8px\">Gesichert heißt: das Video liegt vollständig auf deinem Node. Wie viele andere Nodes es auch haben, siehst du in der Bibliothek unter „Gesichert“.</div></div><div class=\"rt-box\" id=\"sg_c2\"><b>Speicher-Rechner</b><div id=\"sg_calc\" class=\"sm\" style=\"margin-top:8px\"></div></div><div class=\"rt-box\" id=\"sg_c3\"><b>Kanalschlüssel sichern</b><div class=\"sm\" style=\"margin-top:6px\">Der Schlüssel deines Kanals steckt in den 12 Wörtern deines Wallets. Ohne sie ist der Kanal verloren, auch wenn alle Videos im Netz bleiben. Schreibe sie auf Papier und bewahre sie getrennt vom Rechner auf.</div><label class=\"sm\" style=\"display:flex;gap:8px;align-items:center;margin-top:10px\"><input type=\"checkbox\" id=\"sg_ck\"><span>Ich habe die 12 Wörter auf Papier gesichert</span></label><div id=\"sg_wst\" class=\"sm\" style=\"margin-top:6px\"></div><div class=\"sm mut\" style=\"margin-top:6px\">Dieser Haken wird nur in diesem Browser gemerkt und ersetzt keine Prüfung.</div><div class=\"inl\" style=\"margin-top:8px\"><button type=\"button\" class=\"alt\" id=\"sg_tow\">Wörter anzeigen (Wallet)</button></div></div>";
s.appendChild(c);
const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k='sg';b.textContent=tr("Sicherung");b.onclick=()=>window.crSet('sg');bar.appendChild(b);
const F=n=>typeof fmt==='function'?fmt(n):(Math.round(n/1e6)/1e3)+' GB';
function sp(box,txt,o){const x=document.createElement('span');x.textContent=txt;if(o&&o.b)x.style.fontWeight='650';if(o&&o.m)x.className='mut';box.appendChild(x);return x}
function line(box,parts){const d=document.createElement('div');d.style.marginTop='6px';parts.forEach((p,i)=>{if(i)sp(d,' ');sp(d,p[0],p[1])});box.appendChild(d);return d}
function barOf(box,pct,col){const o=document.createElement('div');o.style.cssText='height:8px;border-radius:6px;background:var(--bd);margin-top:4px;overflow:hidden';const i=document.createElement('div');i.style.cssText='height:100%;width:'+Math.max(0,Math.min(100,pct))+'%;background:'+(col||'#2f9e6b');o.appendChild(i);box.appendChild(o)}
let busy=false;
async function load(){if(busy||!$('sg_ch'))return;busy=true;
 try{
  let ch=null,sz=null,sy=null,ss=null;
  try{ch=await (await fetch('/api/channel/list')).json()}catch(e){}
  const chs=(ch&&ch.ok&&ch.channels)||[];
  const ids=chs.map(x=>x.claim_id).filter(Boolean);
  if(ids.length){try{sz=await (await fetch('/api/chansize?ids='+ids.join(',')+'&want=1')).json()}catch(e){}}
  try{sy=await (await fetch('/api/sysinfo')).json()}catch(e){}
  try{ss=await (await fetch('/api/streams')).json()}catch(e){}
  /* Kanäle */
  const box=$('sg_ch');box.textContent='';
  let totB=0,locB=0,unknown=false;
  if(!chs.length)sp(box,V.nochan,{m:1});
  chs.forEach(x=>{
   const r=sz&&sz.sizes&&sz.sizes[x.claim_id]||null;
   const d=document.createElement('div');d.style.marginTop='10px';
   d.appendChild(window.rawEl(x.name||'','font-weight:650'));box.appendChild(d);
   if(!r||(!r.upd&&!(r.part&&r.part.cnt))){unknown=true;line(box,[[r&&r.counting?V.count:V.unk,{m:1}]]);return}
   const bytes=r.bytes||0,loc=Math.min(r.local||0,bytes);totB+=bytes;locB+=loc;
   if(r.counting)unknown=true;
   barOf(box,bytes?100*loc/bytes:0);
   const pr=[[F(loc),{b:1}],[V.of],[F(bytes)],[V.safe]];
   if(r.counting)pr.push([V.count,{m:1}]);
   line(box,pr)});
  /* Streams */
  const al=$('sg_all');al.textContent='';
  if(Array.isArray(ss)){const comp=ss.filter(i=>i.complete),off=comp.filter(i=>i.offer);
   line(al,[[V.streams],[String(comp.length),{b:1}],[V.offered],[String(off.length),{b:1}]]);
   if(comp.length&&off.length<comp.length){const w=document.createElement('div');w.style.cssText='margin-top:6px;color:#c9a14f';w.textContent=V.notoff;al.appendChild(w)}}
  /* Rechner */
  const cb=$('sg_calc');cb.textContent='';
  const fr=sy&&sy.ok?sy.disk_free:0;
  if(!chs.length||(!totB&&unknown)){sp(cb,chs.length?V.unk:V.nochan,{m:1})}
  else{
   const todo=Math.max(0,totB-locB);
   line(cb,[[V.kan,{m:1}],[F(totB),{b:1}]]);
   line(cb,[[V.hav,{m:1}],[F(locB),{b:1}]]);
   line(cb,[[V.todo,{m:1}],[F(todo),{b:1}]]);
   if(fr){line(cb,[[V.free,{m:1}],[F(fr),{b:1}]]);
    const need=todo,left=fr-need;
    const v=document.createElement('div');v.style.cssText='margin-top:8px;font-weight:650';
    if(left<0){v.style.color='#c9a14f';sp(v,V.short);sp(v,' ');sp(v,F(-left));sp(v,'. ');sp(v,V.short2)}
    else if(left<need*0.1+5e9){v.style.color='#c9a14f';sp(v,V.tight)}
    else{v.style.color='#2f9e6b';sp(v,V.ok)}
    cb.appendChild(v)}
   if(unknown){const u=document.createElement('div');u.className='sm mut';u.style.marginTop='6px';sp(u,V.count);cb.appendChild(u)}}
  /* Schlüssel */
  let ws=null;try{ws=await (await fetch('/api/wallet/state')).json()}catch(e){}
  const ck=$('sg_ck'),wb=$('sg_wst');wb.textContent='';
  let at='';try{at=localStorage.getItem('wbk')||''}catch(e){}
  ck.checked=!!at;
  if(ws&&ws.ok&&!ws.exists){ck.disabled=true;const d=document.createElement('div');d.style.color='#c9a14f';d.textContent=V.nowallet;wb.appendChild(d)}
  else{ck.disabled=false;
   if(at){sp(wb,V.conf);sp(wb,' ');sp(wb,at.slice(0,10),{b:1})}
   else{const d=document.createElement('div');d.style.color='#c9a14f';d.textContent=V.warn;wb.appendChild(d)}}
 }finally{busy=false}}
$('sg_ck').onchange=function(){try{if(this.checked)localStorage.setItem('wbk',new Date().toISOString());else localStorage.removeItem('wbk')}catch(e){}load()};
$('sg_tow').onclick=()=>{showTab('wallet');const t=document.querySelector('#ntb_wal .fc[data-k=more]');if(t)t.click();window.scrollTo(0,0)};
const cs=window.crSet;
window.crSet=function(k,l){const r=cs.apply(this,arguments);if(k==='sg')load();return r};
setInterval(()=>{if(document.hidden||s.hidden||s.dataset.cp!=='sg')return;load()},20000);
})();
