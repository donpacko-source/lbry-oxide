/*Beginn der Gruppe „creator“: Platzhalter aus 03b-nachladen.js zurücknehmen*/
lzCreator();
/*CREATOR-GROUPS-V3: eine Seite. Oben Hochladen und ein Kachelfeld, darunter gleich die eigenen Inhalte. Jeder Bereich ist einen Tipp entfernt, „‹ Creator“ führt immer direkt zurück*/
(function(){
const T=x=>window.tr?window.tr(x):x;
const UP='<path d="M12 16V4M7 9l5-5 5 5"/><path d="M4 16v3a1 1 0 001 1h14a1 1 0 001-1v-3"/>';
/*Kacheln: Schlüssel, Name, Zeichen*/
const K=[['ve','Vorbereitet','<path d="M4 12l5 5L20 6"/>'],['od','Ordner','<path d="M3 6h6l2 2.5h10V19H3z"/>'],['st','Studio','<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M8 5v14M16 5v14M3 12h18"/>'],['sw','Software','<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>'],['rt','Sichern','<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M8.5 12l2.5 2.5 4.5-5"/>'],['pl','Planung','<rect x="4" y="5" width="16" height="15" rx="2"/><path d="M4 10h16M8 3v4M16 3v4"/>'],['pq','Playlists','<path d="M4 6h12M4 11h12M4 16h7"/><path d="M15 14v6l5-3z"/>'],['bk','Viele ändern','<path d="M4 20h4L19 9l-4-4L4 16z"/><path d="M13.5 6.5l4 4"/>'],['km','Kommentare','<path d="M4 5h16v11H11l-5 4v-4H4z"/>'],['sx','Statistik','<path d="M4 20h16M7 20v-7M12 20V5M17 20v-10"/>']];
/*„Sichern“ hat drei Teile nebeneinander*/
const SIC=[['rt','Odysee'],['yt','YouTube'],['sg','Status']],ALL=['pub','up','yt','sg',...K.map(k=>k[0])];
let tries=0,sec,home,hd,sub,open=false,cur='pub';
{const st=document.createElement('style');st.textContent=ALL.map(k=>'section[data-tab=upload][data-cp='+k+'] [data-cpc]:not([data-cpc='+k+'])').join(',')+'{display:none!important}'
 +'#cr_home[hidden],#cr_head[hidden],#cr_sub[hidden]{display:none}#cr_home{margin:4px 0 18px}#cr_home svg{width:20px;height:20px;flex:none;fill:none;stroke:currentColor;stroke-width:1.7;stroke-linecap:round;stroke-linejoin:round}#cr_up{display:flex;align-items:center;justify-content:center;gap:10px;width:100%;min-height:52px;font-size:15.5px;font-weight:600;border-radius:var(--rc);background:var(--glow)!important;color:var(--ac)!important;border:1px solid var(--ac)!important;box-shadow:none}#cr_grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(150px,1fr));gap:8px;margin-top:8px}#cr_grid button{display:flex;align-items:center;gap:10px;min-height:50px;min-width:0;padding:0 12px;text-align:left;font-size:14.5px;font-weight:500;background:var(--card);color:var(--fg);border:1px solid var(--bd);border-radius:var(--rc);box-shadow:none}#cr_grid button svg{stroke:var(--ac)}#cr_grid button span{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}@media(hover:hover){#cr_grid button:hover{background:var(--soft)}}#cr_back{padding:8px 14px 8px 0;color:var(--mut);background:none;border:0;box-shadow:none;font-size:15px;font-weight:500;min-height:44px}';document.head.appendChild(st)}
function paint(){if(!home)return;home.hidden=open;hd.hidden=!open;const s=open&&SIC.some(x=>x[0]===cur);sub.hidden=!s;
 [...sub.children].forEach(b=>b.classList.toggle('on',b.dataset.k===cur));if(typeof navSync==='function')setTimeout(navSync,0);if(!open&&window.crWork)window.crWork()}
/*Zurück zur Übersicht*/
window.crHome=()=>!!home&&!open&&!sec.hidden;window.crMenu=()=>{window.crSet('pub');window.scrollTo(0,0)};window.crOpen=()=>!!home&&open;
function init(){
 const old=document.getElementById('ntb_cr');sec=document.querySelector('section[data-tab=upload]');
 if(!old||!sec||!window.crSet||old.querySelectorAll('.fc').length<10){if(++tries<90)setTimeout(init,tries<30?10:300);return}
 const mk=(t,id,c)=>{const e=document.createElement(t);if(id)e.id=id;if(c)e.className=c;if(t==='button')e.type='button';return e},go=k=>()=>{window.crSet(k);window.scrollTo(0,0)},ic=p=>'<svg viewBox="0 0 24 24" aria-hidden="true">'+p+'</svg><span></span>';
 home=mk('div','cr_home','ownonly');hd=mk('div','cr_head','ownonly');sub=mk('div','cr_sub','fchips ntb ownonly');
 const up=mk('button','cr_up');up.innerHTML=ic(UP);up.lastChild.textContent=T('Video oder Datei hochladen');up.onclick=()=>{go('up')();if(window.upPick)window.upPick()};home.appendChild(up);
 home.appendChild(mk('div','cr_open'));const g=mk('div','cr_grid');K.forEach(([k,n,p])=>{const b=mk('button');b.dataset.k=k;b.innerHTML=ic(p);b.lastChild.textContent=T(n);b.onclick=go(k);g.appendChild(b)});home.appendChild(g);
 const bk=mk('button','cr_back');bk.textContent='‹ '+T('Creator');bk.onclick=window.crMenu;hd.appendChild(bk);
 SIC.forEach(([k,n])=>{const b=mk('button',null,'fc');b.dataset.k=k;b.textContent=T(n);b.onclick=go(k);sub.appendChild(b)});
 old.after(home,hd,sub);
 /*crSet('pub') ist die Übersicht mit den eigenen Inhalten, alles andere öffnet einen Bereich*/
 const cs=window.crSet;window.crSet=function(k){cur=k;open=k!=='pub';const r=cs.apply(this,arguments);paint();return r};
 const w=window.crWant;window.crWant=null;if(w&&w!=='pub'){cur=w;open=true;paint()}else{cs('pub',typeof tabNow!=='undefined'&&tabNow==='upload');paint()}
}
init();
})();
/*CREATOR-V1*/
(function(){
const s=document.querySelector('section[data-tab=upload]');if(!s)return;
const mc=document.getElementById('mycontent');
[].slice.call(s.children).forEach(c=>{if(c.id!=='publist')c.dataset.cpc='up'});
if(mc){mc.dataset.cpc='pub';s.insertBefore(mc,s.firstChild)}
const NI=[['pub','Meine Inhalte'],['up','Hochladen']];
let cur='pub';try{const v=localStorage.getItem('crp');if(v==='up'||v==='pub')cur=v}catch(e){}
const bar=document.createElement('div');bar.className='fchips ntb ownonly';bar.id='ntb_cr';
NI.forEach(([k,t])=>{const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k=k;b.textContent=t;b.onclick=()=>window.crSet(k);bar.appendChild(b)});
s.insertBefore(bar,s.firstChild);
window.crCur=()=>cur;
window.crSet=(k,load)=>{cur=k;s.dataset.cp=k;bar.querySelectorAll('.fc').forEach(b=>b.classList.toggle('on',b.dataset.k===k));try{localStorage.setItem('crp',k)}catch(e){}if(k==='pub'&&load!==false)contentsOpen(true)};
window.crUp=()=>{window.crSet('up',false);showTab('upload')};
window.crSet(cur,false);
const mb=document.querySelector('#side [data-go=upload]');if(mb)mb.addEventListener('click',()=>window.crSet('pub',false),true);
})();
/*CREATOR-V2*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet)return;
const tr=x=>(window.tr?window.tr(x):x);
const um=document.getElementById('upmine'),pc=document.getElementById('pubcard');
const c1=um&&um.closest('.card');if(c1)c1.dataset.cpc='ve';if(pc)pc.dataset.cpc='ve';
const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k='ve';b.textContent=tr('Veröffentlichen');b.onclick=()=>window.crSet('ve');bar.appendChild(b);
if(typeof pubOpen==='function'){const po=pubOpen;pubOpen=function(){window.crSet('ve',false);window.scrollTo(0,0);return po.apply(this,arguments)}}
})();
/*Creator, Sichern, Odysee: den eigenen Kanal auf diesem Node behalten. Das Sichern selbst steht in 67b-sichern.js*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=$('ntb_cr');if(!s||!bar||!window.crSet)return;
const T=T0,DOCS='https://github.com/donpacko-source/lbry-oxide/blob/main/docs/';
const c=el('div','card');c.id='rt_card';c.dataset.cpc='rt';c.appendChild(el('h2',null,'Odysee'));
c.appendChild(el('div','rtp',T('Sichere deinen Kanal auf diesem Node. Dann bleiben deine Videos im LBRY-Netz, auch wenn Odysee sie einmal nicht mehr anbietet. Ein Schlüssel ist dafür nicht nötig.')));
const f=el('form','rtf'),i=el('input'),go=el('button',null,T('Suchen')),hit=el('div'),own=el('div');
i.type='text';i.placeholder=T('@Kanal oder Link von Odysee');i.setAttribute('aria-label',i.placeholder);i.autocomplete='off';i.spellcheck=false;i.enterKeyHint='search';f.append(i,go);c.append(f,hit,own);
/*Zeilen zum Aufklappen*/
const more=(t,text,label,fn)=>{const d=el('details','srd srb'),u=el('summary');u.appendChild(el('span',null,T(t)));d.append(u,el('div','sm mut',T(text)));if(label){const b=el('button','alt',T(label)),l=el('div','inl');b.type='button';b.onclick=fn;l.appendChild(b);d.appendChild(l)}c.appendChild(d)};
const box=el('div');box.style.height='18px';c.appendChild(box);
more('Kommen andere zu mir durch?','Andere Nodes mit LBRY Oxide holen deine Videos direkt bei dir ab, meist auch ohne offenen Port am Router. Ältere LBRY-Apps erreichen dich über einen offenen Port oder eine Brücke. Unter „Netzwerk“ siehst du, was bei dir gerade geht.','Zum Netzwerk',()=>{showTab('netz');window.scrollTo(0,0)});
more('Welches Gerät eignet sich?','Eines, das immer läuft: ein NAS, ein Raspberry Pi oder ein PC mit großer Platte. Ein durchschnittliches Video belegt etwa 216 MB, auf 1 TB passen rund 4.600.','Anleitung für NAS und Raspberry Pi',()=>window.open(DOCS+(LANG==='de'?'DOCKER.de.md':'DOCKER.md'),'_blank','noopener'));
more('Unter dem Kanal weiter veröffentlichen','Dafür brauchst du den Schlüssel des Kanals, und Odysee bietet keinen Export dafür an. Hast du den Kanal auch in LBRY Desktop, übernimmst du dort die Wallet-Datei. Ob ein Konto von Odysee sich in LBRY Desktop laden lässt, ist nicht sicher.','Datei oder Schlüssel einlesen',()=>{showTab('wallet');setTimeout(()=>window.keyFileOpen&&window.keyFileOpen(),300)});
s.appendChild(c);
const b=el('button','fc',T('Inhalte von Odysee sichern'));b.type='button';b.dataset.k='rt';b.onclick=()=>window.crSet('rt');bar.appendChild(b);
/*Ein Kanal: schon gesichert (mit Stand) oder mit Knopf zum Sichern*/
let found=null,mine=[],size={},timer=0;
function row(x){if(pnChans.has(x.id)&&pnInfo[x.id])return pnChanRow(pnInfo[x.id],Math.floor(Date.now()/1000));
 const d=el('div','pnrow'),t=el('div','pntx'),n=el('div','tt',x.name),z=size[x.id],p=z&&(z.cnt?z:z.part);n.translate=false;d.appendChild(avatar(x.name,'av',x.id));
 t.append(n,el('div','pnsub',p&&p.cnt?(z.cnt?'':'≥ ')+nf(p.cnt)+' '+T(p.cnt===1?'Eintrag':'Einträge')+' · '+fmt(p.bytes):T('wird gezählt …')));
 const k=el('button',null,T('Kanal sichern'));k.type='button';k.onclick=e=>{e.stopPropagation();pnChan(x.id,x.name,()=>load())};d.append(t,k);
 d.onclick=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(x.id,0,x.name)};d.classList.add('rtr');return d}
function paint(){hit.textContent='';own.textContent='';if(found)hit.appendChild(row(found));
 if(mine.length){own.appendChild(el('div','rth',T(mine.length===1?'Dein Kanal':'Deine Kanäle')));mine.forEach(x=>own.appendChild(row(x)))}
 if(pnChans.size){const a=el('button','alt',T('Alles Gesicherte ansehen'));a.type='button';a.style.marginTop='10px';a.onclick=()=>{showTab('videos');libSetTab('pn');window.scrollTo(0,0)};own.appendChild(a)}}
async function load(){clearTimeout(timer);if(document.hidden||s.hidden||s.dataset.cp!=='rt')return;
 try{const j=await (await fetch('/api/channel/list')).json();mine=(j.ok&&j.channels||[]).filter(x=>x.claim_id).map(x=>({id:x.claim_id,name:cleanName(x.name)||x.name}))}catch(e){}
 await pnChanLoad(0);const ids=[...mine,...(found?[found]:[])].map(x=>x.id);
 if(ids.length)try{size=(await (await fetch('/api/chansize?ids='+ids.join(',')+'&want=1')).json()).sizes||{}}catch(e){}
 if(!found||hit.firstChild||!busy)paint();timer=setTimeout(load,ids.some(x=>!(size[x]&&size[x].cnt))?4000:20000)}
let busy=false;
f.onsubmit=async e=>{e.preventDefault();let v=i.value.trim();if(!v||busy)return;if(!/^(@|https?:|lbry:)/.test(v))v='@'+v;/*Link zu einem Video: der Kanal davor genügt*/v=v.replace(/^((?:https?:\/\/(?:www\.)?odysee\.com\/|lbry:\/\/)?@[^\/?]+).*$/,'$1');busy=true;go.disabled=true;found=null;hit.textContent='';hit.appendChild(el('div','sm mut rtm',T('wird gesucht …')));let m='';
 try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent(v))).json(),x=j.ok&&(j.items||[])[0];if(!j.ok)m=j.error||'Fehler';else if(!x)m='Diesen Kanal gibt es nicht.';
  else if(x.kind==='channel')found={id:x.claim_id,name:cleanName(x.name)||x.name};else if(x.channel_id)found={id:x.channel_id,name:cleanName((/@[^#:\/]+/.exec(x.url||'')||[''])[0])||x.channel_id.slice(0,8)};else m='Das gehört zu keinem Kanal.'}catch(x){m='Der Node antwortet nicht.'}
 busy=false;go.disabled=false;if(found){paint();load()}else{hit.textContent='';hit.appendChild(el('div','sm rtm',T(m)))}};
const cs=window.crSet;
window.crSet=function(k){const r=cs.apply(this,arguments);if(k==='rt'){paint();load()}return r};
document.addEventListener('visibilitychange',load);
})();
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
/*CREATOR-V6*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet)return;
const $=id=>document.getElementById(id);
const tr=x=>(window.tr?window.tr(x):x);
const V={"bk_load": "Meine Videos laden", "bk_loading": "lade … (der Server prüft deine Wallet, das kann etwas dauern)", "bk_flt": "Filter nach Titel", "bk_all": "Alle", "bk_none": "Keine", "bk_sel": "ausgewählt", "op0": "Tag hinzufügen", "op1": "Tag entfernen", "op2": "Text an die Beschreibung anhängen", "op3": "Text an den Anfang der Beschreibung setzen", "op4": "In der Beschreibung ersetzen", "op5": "Im Titel ersetzen", "op6": "Vor den Titel setzen", "op7": "An den Titel anhängen", "ph_tag": "Tags, durch Komma getrennt", "ph_txt": "Text", "ph_find": "Suchen nach", "ph_repl": "Ersetzen durch", "bk_prev": "Vorschau", "bk_nochg": "Bei keinem der ausgewählten Videos würde sich etwas ändern.", "bk_pick": "Wähle zuerst Videos aus.", "bk_chg": "würden sich ändern:", "bk_skip": "ohne Änderung oder nicht möglich:", "bk_fee1": "Gebühr etwa", "bk_fee2": "LBC je Eintrag, insgesamt etwa", "bk_fee3": "LBC.", "bk_feeerr": "Die Gebühr konnte nicht berechnet werden:", "bk_before": "vorher:", "bk_after": "nachher:", "bk_pw": "Wallet-Passwort", "bk_ok": "Ich habe Vorschau und Gebühr geprüft", "bk_go": "Änderungen senden", "bk_stop": "Stopp", "st_wait": "wartet", "st_run": "läuft …", "st_done": "gesendet", "st_err": "Fehler:", "st_conf": "wartet auf Bestätigung, neuer Versuch folgt", "st_stop": "angehalten", "pr_done": "Fertig:", "pr_of": "von", "pr_sent": "gesendet", "pr_failed": "mit Fehler", "pr_note": "Geänderte Einträge erscheinen in der Liste erst nach der Bestätigung im nächsten Block.", "bk_nopw": "Bitte das Wallet-Passwort eingeben.", "bk_nocheck": "Bitte bestätige zuerst die Vorschau.", "bk_empty": "Nichts veröffentlicht oder noch nicht bestätigt.", "bk_toolong": "Beschreibung zu lang", "km_load": "Kommentare laden", "km_own": "Meine eigenen Kommentare anzeigen", "km_prog": "lade Video", "km_of": "von", "km_none": "Es gibt keine Kommentare zu deinen letzten Videos.", "km_new": "neu", "km_reply": "Antworten", "km_send": "Senden", "km_cancel": "Abbrechen", "km_ph": "Deine Antwort …", "km_sent": "Gesendet.", "km_locked": "Das Wallet ist gesperrt. Gib dein Passwort ein und sende erneut.", "km_pw": "Wallet-Passwort", "km_more": "Mehr anzeigen", "km_ans": "Antwort", "km_chan": "Kanal:", "km_err": "Fehler", "km_total": "Kommentare, davon neu:", "km_limit": "Es werden die Kommentare der 25 neuesten Videos geladen."};
const mk=(id,key,html,label)=>{const c=document.createElement('div');c.className='card';c.id=id;c.dataset.cpc=key;c.innerHTML=html;s.appendChild(c);
 const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k=key;b.textContent=tr(label);b.onclick=()=>window.crSet(key);bar.appendChild(b)};
mk('bk_card','bk',"<h2>Sammelbearbeitung</h2><div class=\"sm mut\" style=\"margin-top:6px\">Ändere Titel, Beschreibung oder Tags mehrerer Videos auf einmal. Jede Änderung ist ein Eintrag in der Blockchain und kostet eine kleine Gebühr in LBC. Vorschaubild und Kategorie lassen sich hier nicht ändern.</div><div class=\"sm mut\" style=\"margin-top:6px\">Der Node gibt nur bestätigte Münzen aus. Hast du wenig Guthaben in einer Münze, wird etwa ein Eintrag pro Block (ungefähr alle 2,5 Minuten) geändert. Lass diese Seite dann offen, bis alles durch ist.</div><div class=\"inl\" style=\"margin-top:10px\"><button type=\"button\" id=\"bk_load\">Meine Videos laden</button><span class=\"sm mut\" id=\"bk_msg\" style=\"align-self:center\"></span></div><div id=\"bk_area\" hidden><div class=\"inl\" style=\"margin-top:10px;gap:6px;flex-wrap:wrap\"><input type=\"text\" id=\"bk_flt\" placeholder=\"Filter nach Titel\" autocomplete=\"off\" class=\"pf\" style=\"flex:1;min-width:150px\"><button type=\"button\" class=\"alt\" id=\"bk_all\">Alle</button><button type=\"button\" class=\"alt\" id=\"bk_none\">Keine</button></div><div id=\"bk_cnt\" class=\"sm mut\" style=\"margin-top:6px\"></div><div id=\"bk_list\" style=\"max-height:340px;overflow:auto;margin-top:6px;border:1px solid var(--bd);border-radius:12px\"></div><div class=\"rt-box\"><select id=\"bk_op\" style=\"width:100%;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)\"><option value=\"0\">Tag hinzufügen</option><option value=\"1\">Tag entfernen</option><option value=\"2\">Text an die Beschreibung anhängen</option><option value=\"3\">Text an den Anfang der Beschreibung setzen</option><option value=\"4\">In der Beschreibung ersetzen</option><option value=\"5\">Im Titel ersetzen</option><option value=\"6\">Vor den Titel setzen</option><option value=\"7\">An den Titel anhängen</option></select><input type=\"text\" id=\"bk_a\" autocomplete=\"off\" class=\"pf\" style=\"margin-top:6px;width:100%\"><input type=\"text\" id=\"bk_b\" autocomplete=\"off\" class=\"pf\" style=\"margin-top:6px;width:100%\" hidden><div class=\"inl\" style=\"margin-top:8px\"><button type=\"button\" class=\"alt\" id=\"bk_prev\">Vorschau</button></div><div id=\"bk_pbox\" class=\"sm\" style=\"margin-top:8px\"></div></div><div class=\"rt-box\"><input type=\"password\" id=\"bk_pw\" placeholder=\"Wallet-Passwort\" autocomplete=\"current-password\" class=\"pf\" style=\"width:100%\"><label class=\"sm\" style=\"display:flex;gap:8px;align-items:center;margin-top:8px\"><input type=\"checkbox\" id=\"bk_ok\"><span>Ich habe Vorschau und Gebühr geprüft</span></label><div class=\"inl\" style=\"margin-top:8px\"><button type=\"button\" id=\"bk_go\">Änderungen senden</button><button type=\"button\" class=\"alt\" id=\"bk_stop\" hidden>Stopp</button></div><div id=\"bk_prog\" class=\"sm\" style=\"margin-top:8px\"></div></div></div>","Sammelbearbeitung");
mk('km_card','km','<h2>Kommentare</h2><div class="inl" style="margin-top:8px;align-items:center;justify-content:space-between"><span class="sm mut" id="km_msg"></span><button type="button" class="alt" id="km_load">Aktualisieren</button></div><div id="km_fail" class="sm" style="margin-top:8px;line-height:1.5"></div><div id="km_list"></div><div class="inl" style="margin-top:8px"><button type="button" class="alt" id="km_more" hidden>Mehr anzeigen</button></div><label class="sm" id="km_ol" style="display:flex;gap:8px;align-items:center;margin-top:14px"><input type="checkbox" id="km_own"><span>Meine eigenen Kommentare anzeigen</span></label>',"Kommentare");
function el(tag,cls,text,css){const e=document.createElement(tag);if(cls)e.className=cls;if(text!==undefined)e.textContent=text;if(css)e.style.cssText=css;return e}
function sp(box,txt,o){const x=document.createElement('span');x.textContent=txt;if(o&&o.b)x.style.fontWeight='650';if(o&&o.m)x.className='mut';box.appendChild(x);return x}
const N=n=>(typeof nf==='function'?nf(n):String(n));
const post=async(u,o)=>(await fetch(u,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)})).json();
let CL=null,CLat=0;
async function mine(force){if(!force&&CL&&Date.now()-CLat<120000)return CL;const j=await (await fetch('/api/claims/mine')).json();if(j&&j.ok){CL=j.claims||[];CLat=Date.now()}else throw new Error((j&&j.error)||V.km_err);return CL}
window.myClaims=()=>mine(false);

/* ================= Sammelbearbeitung ================= */
let SEL={},ROWS=[],PLAN=[],RUN=0;
const OPS=['tag_add','tag_del','desc_append','desc_prepend','desc_replace','title_replace','title_prefix','title_suffix'];
function normTags(x){return (x||'').split(',').map(a=>a.trim().toLowerCase()).filter(Boolean)}
function applyOp(c,op,a,b){
 let ti=c.title||'',de=c.description||'',tg=normTags(c.tags);
 switch(op){
  case 'tag_add':normTags(a).forEach(x=>{if(!tg.includes(x)&&tg.length<5)tg.push(x)});break;
  case 'tag_del':{const d=normTags(a);tg=tg.filter(x=>!d.includes(x))}break;
  case 'desc_append':if(a&&!de.endsWith(a))de=de?de+'\n\n'+a:a;break;
  case 'desc_prepend':if(a&&!de.startsWith(a))de=de?a+'\n\n'+de:a;break;
  case 'desc_replace':if(a)de=de.split(a).join(b);break;
  case 'title_replace':if(a)ti=ti.split(a).join(b);break;
  case 'title_prefix':if(a&&!ti.startsWith(a))ti=a+ti;break;
  case 'title_suffix':if(a&&!ti.endsWith(a))ti=ti+a;break;
 }
 return {title:ti,description:de,tags:tg.join(', ')};
}
function opUi(){const o=OPS[+$('bk_op').value],a=$('bk_a'),b=$('bk_b');
 const two=o==='desc_replace'||o==='title_replace';b.hidden=!two;
 a.placeholder=tr(o.startsWith('tag')?V.ph_tag:(two?V.ph_find:V.ph_txt));b.placeholder=tr(V.ph_repl);$('bk_pbox').textContent='';PLAN=[]}
function paintList(){const L=$('bk_list');L.textContent='';const f=($('bk_flt').value||'').toLowerCase();
 ROWS.forEach(c=>{const t=(c.title||c.name||'');if(f&&!t.toLowerCase().includes(f))return;
  const r=el('label','sm',undefined,'display:flex;gap:8px;align-items:center;padding:8px 10px;border-top:1px solid var(--bd)');
  const cb=document.createElement('input');cb.type='checkbox';cb.checked=!!SEL[c.claim_id];cb.onchange=()=>{SEL[c.claim_id]=cb.checked;cnt()};r.appendChild(cb);
  const tt=el('span',null,undefined,'overflow:hidden;text-overflow:ellipsis;white-space:nowrap;flex:1');tt.appendChild(window.rawEl(t,'white-space:nowrap'));r.appendChild(tt);
  const st=el('span','mut',undefined,'font-size:12px');st.dataset.cid=c.claim_id;r.appendChild(st);L.appendChild(r)});cnt()}
function cnt(){const n=Object.keys(SEL).filter(k=>SEL[k]).length;const b=$('bk_cnt');b.textContent='';sp(b,String(n),{b:1});sp(b,' ');sp(b,V.bk_sel)}
function setSt(cid,txt,col){const e=document.querySelector('#bk_list [data-cid="'+cid+'"]');if(e){e.textContent=txt;e.style.color=col||''}}
$('bk_load').onclick=async()=>{const m=$('bk_msg');m.textContent=V.bk_loading;$('bk_load').disabled=true;
 try{const cl=await mine(true);ROWS=cl;m.textContent='';
  if(!cl.length){m.textContent=V.bk_empty;return}
  $('bk_area').hidden=false;paintList();opUi()}catch(e){m.textContent=e.message||V.km_err}finally{$('bk_load').disabled=false}};
$('bk_flt').oninput=paintList;
$('bk_all').onclick=()=>{const f=($('bk_flt').value||'').toLowerCase();ROWS.forEach(c=>{if(!f||(c.title||c.name||'').toLowerCase().includes(f))SEL[c.claim_id]=true});paintList()};
$('bk_none').onclick=()=>{SEL={};paintList()};
$('bk_op').onchange=opUi;
function plan(){const o=OPS[+$('bk_op').value],a=$('bk_a').value,b=$('bk_b').value;PLAN=[];let skipped=0;
 ROWS.filter(c=>SEL[c.claim_id]).forEach(c=>{const n=applyOp(c,o,a,b);
  const same=n.title===(c.title||'')&&n.description===(c.description||'')&&n.tags===normTags(c.tags).join(', ');
  const bad=n.title.length>200||n.description.length>1500||!n.title.trim();
  if(same||bad){skipped++;setSt(c.claim_id,bad&&!same?V.bk_toolong:'','');return}
  PLAN.push({c,n})});
 return {skipped}}
$('bk_prev').onclick=async()=>{const box=$('bk_pbox');box.textContent='';
 const sel=Object.keys(SEL).filter(k=>SEL[k]).length;if(!sel){box.textContent=V.bk_pick;return}
 const r=plan();if(!PLAN.length){box.textContent=V.bk_nochg;return}
 const l1=el('div');sp(l1,String(PLAN.length),{b:1});sp(l1,' ');sp(l1,V.bk_chg);box.appendChild(l1);
 if(r.skipped){const l2=el('div','mut');sp(l2,String(r.skipped));sp(l2,' ');sp(l2,V.bk_skip);box.appendChild(l2)}
 PLAN.slice(0,3).forEach(p=>{const d=el('div',null,undefined,'margin-top:8px;padding:8px 10px;border:1px solid var(--bd);border-radius:10px');
  const k=['title','description','tags'].find(f=>(p.n[f]||'')!==(f==='tags'?normTags(p.c.tags).join(', '):(p.c[f]||'')));
  {const dt=el('div',null,undefined,'font-weight:650');dt.appendChild(window.rawEl(p.c.title||p.c.name));d.appendChild(dt)}
  const old=k==='tags'?normTags(p.c.tags).join(', '):(p.c[k]||'');
  const a=el('div','mut');sp(a,V.bk_before+' ');a.appendChild(window.rawEl(old.slice(0,160)||'–'));d.appendChild(a);
  const b=el('div');sp(b,V.bk_after+' ');b.appendChild(window.rawEl((p.n[k]||'').slice(0,160)||'–'));d.appendChild(b);box.appendChild(d)});
 const fe=el('div',null,undefined,'margin-top:8px');box.appendChild(fe);
 try{const f=PLAN[0];const j=await post('/api/update/preview',{txid:f.c.txid,vout:f.c.vout,title:f.n.title,description:f.n.description,tags:f.n.tags});
  if(!j.ok){sp(fe,V.bk_feeerr);sp(fe,' ');sp(fe,j.error||V.km_err)}
  else{const per=j.fee/1e8;sp(fe,V.bk_fee1);sp(fe,' ');sp(fe,per.toFixed(4),{b:1});sp(fe,' ');sp(fe,V.bk_fee2);sp(fe,' ');sp(fe,(per*PLAN.length).toFixed(3),{b:1});sp(fe,' ');sp(fe,V.bk_fee3)}
 }catch(e){sp(fe,V.bk_feeerr);sp(fe,' ');sp(fe,String(e.message||e))}};
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
$('bk_stop').onclick=()=>{RUN=0;$('bk_stop').hidden=true};
$('bk_go').onclick=async()=>{const pw=$('bk_pw').value,pr=$('bk_prog');pr.textContent='';
 if(!PLAN.length){const r=plan();if(!PLAN.length){pr.textContent=V.bk_nochg;return}}
 if(!$('bk_ok').checked){pr.textContent=V.bk_nocheck;return}
 if(!pw){pr.textContent=V.bk_nopw;return}
 const my=++RUN;$('bk_go').disabled=true;$('bk_stop').hidden=false;
 PLAN.forEach(p=>setSt(p.c.claim_id,V.st_wait,''));
 let ok=0,bad=0,total=PLAN.length;const paint=()=>{pr.textContent='';sp(pr,V.pr_done+' ');sp(pr,String(ok+bad),{b:1});sp(pr,' ');sp(pr,V.pr_of);sp(pr,' ');sp(pr,String(total),{b:1});sp(pr,' · ');sp(pr,String(ok));sp(pr,' ');sp(pr,V.pr_sent);if(bad){sp(pr,' · ');sp(pr,String(bad));sp(pr,' ');sp(pr,V.pr_failed)}};
 paint();let stopAll=false;
 for(const p of PLAN){if(RUN!==my||stopAll)break;
  let tries=0;
  for(;;){if(RUN!==my){setSt(p.c.claim_id,V.st_stop,'');break}
   setSt(p.c.claim_id,V.st_run,'');
   let pv=null,j=null,err='';
   try{pv=await post('/api/update/preview',{txid:p.c.txid,vout:p.c.vout,title:p.n.title,description:p.n.description,tags:p.n.tags});
    if(pv.ok){j=await post('/api/update/send',{pw:pw,txid:p.c.txid,vout:p.c.vout,title:p.n.title,description:p.n.description,tags:p.n.tags,expect_fee:pv.fee});if(!j.ok)err=j.error||V.km_err}
    else err=pv.error||V.km_err}catch(e){err=String(e.message||e)}
   if(j&&j.ok){ok++;setSt(p.c.claim_id,V.st_done,'#2f9e6b');paint();break}
   if(/Passwort|Fehlversuche|Prüfung/.test(err)){setSt(p.c.claim_id,V.st_err+' '+err,'#c9a14f');bad++;stopAll=true;paint();break}
   if(/Guthaben reicht nicht|unbestätigt|Zahlung läuft|Es läuft schon/.test(err)&&tries<20){tries++;setSt(p.c.claim_id,V.st_conf,'');for(let i=0;i<60&&RUN===my;i++)await sleep(1000);continue}
   setSt(p.c.claim_id,V.st_err+' '+err,'#c9a14f');bad++;paint();break}}
 $('bk_pw').value='';$('bk_go').disabled=false;$('bk_stop').hidden=true;
 const nt=el('div','mut',V.pr_note,'margin-top:6px');pr.appendChild(nt);PLAN=[];CL=null};

/* ================= Kommentare ================= */
let KM=[],KMshown=0,KMmine={},KMchan=[],KMseen=0;
const KMPAGE=25;
function ago(ts){const d=Math.max(0,Date.now()/1000-ts);if(d<3600)return Math.max(1,Math.round(d/60))+' min';if(d<86400)return Math.round(d/3600)+' h';return new Date(ts*1000).toLocaleDateString()}
let KMvids=0,KMat=0;
/*Video eines Kommentars öffnen, dort stehen alle Kommentare*/
async function kmVid(id){try{const j=await (await fetch('/api/claims?ids='+id)).json();if(j&&j.ok&&j.items&&j.items[0])window.watch(j.items[0])}catch(e){}}
function kmPaint(){const L=$('km_list');L.textContent='';const own=$('km_own').checked;
 const items=KM.filter(c=>own||!KMmine[c.channel_id]),mineN=KM.filter(c=>KMmine[c.channel_id]).length;
 $('km_ol').style.display=mineN?'flex':'none';
 const nw=items.filter(c=>c.time>KMseen).length,m=$('km_msg');try{localStorage.setItem('kmn',String(items.length))}catch(e){}
 m.textContent=items.length+' '+tr(items.length===1?'Kommentar':'Kommentare')+(nw?' · '+nw+' '+tr('neu'):'');
 if(!items.length){L.appendChild(el('div','sm mut',tr(!KMvids?'Du hast noch nichts veröffentlicht.':mineN?'Bisher gibt es nur deine eigenen Kommentare.':KMbad>=KMvids?'':'Zu deinen Videos hat noch niemand kommentiert.'),'margin-top:14px'));$('km_more').hidden=true;return}
 items.slice(0,KMshown).forEach(c=>{
  const r=el('div',null,undefined,'padding:10px 0;border-top:1px solid var(--bd)');
  {const vt=el('div','sm mut',undefined,'overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:12px');vt.appendChild(window.rawEl(c.vtitle||'','white-space:nowrap'));vt.style.cursor='pointer';vt.setAttribute('role','link');vt.onclick=()=>kmVid(c.claim_id);r.appendChild(vt)}
  const h=el('div','sm',undefined,'margin-top:2px');{const nm=window.rawEl(c.channel_name||'?','font-weight:650');authorLink(nm,c.channel_id,c.channel_name);h.appendChild(nm)}sp(h,'  ·  ');sp(h,ago(c.time),{m:1});
  if(c.parent_id){sp(h,'  ·  ');sp(h,V.km_ans,{m:1})}
  if(c.time>KMseen){sp(h,'  ');const nb=sp(h,V.km_new,{b:1});nb.style.color='#2f9e6b'}
  r.appendChild(h);{const ct=el('div',null,undefined,'margin-top:4px');ct.appendChild(window.rawEl(c.text));r.appendChild(ct)}
  const act=el('div','inl',undefined,'margin-top:6px');const bt=el('button','alt',V.km_reply);bt.type='button';act.appendChild(bt);r.appendChild(act);
  const fm=el('div',null,undefined,'margin-top:6px');fm.hidden=true;r.appendChild(fm);
  bt.onclick=()=>{if(!fm.hidden){fm.hidden=true;return}fm.hidden=false;fm.textContent='';
   const ta=el('textarea',null,undefined,'width:100%;padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)');ta.rows=2;ta.maxLength=2000;ta.placeholder=tr(V.km_ph);fm.appendChild(ta);
   const sel=el('select',null,undefined,'margin-top:6px;width:100%;padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)');KMchan.forEach(x=>{const o=el('option',null,x.name);o.value=x.name;sel.appendChild(o)});if(KMchan.length>1)fm.appendChild(sel);
   const pw=el('input',null,undefined,'margin-top:6px;width:100%;padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)');pw.type='password';pw.placeholder=tr(V.km_pw);pw.hidden=true;fm.appendChild(pw);
   const row=el('div','inl',undefined,'margin-top:6px');const sd=el('button',null,V.km_send);sd.type='button';const cn=el('button','alt',V.km_cancel);cn.type='button';const ms=el('span','sm mut',undefined,'align-self:center');
   row.appendChild(sd);row.appendChild(cn);row.appendChild(ms);fm.appendChild(row);
   cn.onclick=()=>{fm.hidden=true};
   sd.onclick=async()=>{const text=ta.value.trim();if(!text)return;const ch=sel.value||(KMchan[0]&&KMchan[0].name);if(!ch){ms.textContent=V.km_err;return}
    sd.disabled=true;ms.textContent='…';
    try{if(!pw.hidden&&pw.value){const u=await post('/api/wallet/unlock',{pw:pw.value});pw.value='';if(!u.ok){ms.textContent=u.error||V.km_err;return}pw.hidden=true}
     const j=await post('/api/comments/create',{channel:ch,claim_id:c.claim_id,text:text,parent_id:c.id});
     if(!j.ok){if(/gesperrt/.test(j.error||'')){pw.hidden=false;pw.focus();ms.textContent=V.km_locked}else ms.textContent=j.error||V.km_err;return}
     ms.textContent=V.km_sent;ta.value=''}catch(e){ms.textContent=V.km_err}finally{sd.disabled=false}}};
  L.appendChild(r)});
 $('km_more').hidden=items.length<=KMshown}
let kmBusy=false,KMbad=0;
async function kmLoad(force){if(kmBusy)return;kmBusy=true;const m=$('km_msg'),fb=$('km_fail');$('km_load').disabled=true;fb.textContent='';m.textContent=tr('Suche deine Videos …');
 try{
  let ch=null;try{ch=await (await fetch('/api/channel/list')).json()}catch(e){}
  KMchan=(ch&&ch.channels)||[];KMmine={};KMchan.forEach(x=>{KMmine[x.claim_id]=1});
  try{KMseen=+(localStorage.getItem('kmseen')||0)}catch(e){KMseen=0}
  const cl=(await mine(force===true)).slice().sort((a,b)=>(b.release_time||0)-(a.release_time||0)||(b.height||0)-(a.height||0)).slice(0,25);
  const out=[];let done=0,why='',next=0;KMvids=cl.length;KMbad=0;
  /*vier zugleich; ein Fehler wird gezählt und angezeigt, nicht verschluckt*/
  const run=async()=>{while(next<cl.length){const c=cl[next++];
   try{const j=await (await fetch('/api/comments?claim_id='+c.claim_id+'&page=1')).json();if(!j||!j.ok)throw new Error((j&&j.error)||V.km_err);
    (j.items||[]).forEach(x=>{x.claim_id=c.claim_id;x.vtitle=c.title||c.name;out.push(x)})}catch(e){KMbad++;why=why||e.message||V.km_err}
   done++;m.textContent=tr('lade')+' '+done+'/'+cl.length+' …'}};
  await Promise.all([run(),run(),run(),run()]);
  KM=out.sort((a,b)=>b.time-a.time);KMshown=KMPAGE;KMat=Date.now();kmPaint();
  if(KMbad){if(KMbad>=KMvids)m.textContent='';fb.textContent=tr(KMbad>=KMvids?'Die Kommentare lassen sich gerade nicht laden':'Nicht bei allen Videos geladen')+' ('+(KMvids-KMbad)+'/'+KMvids+'): '+tr(why)}
  const mx=KM.reduce((a,c)=>Math.max(a,c.time),0);try{if(mx)localStorage.setItem('kmseen',String(Math.max(KMseen,mx)))}catch(e){}
 }catch(e){m.textContent='';fb.textContent=tr('Deine Videos lassen sich gerade nicht laden')+': '+tr(e.message||V.km_err)}finally{kmBusy=false;$('km_load').disabled=false}}
/*Reiter geöffnet: von selbst laden, höchstens alle zwei Minuten*/
{const cs=window.crSet;window.crSet=function(k){const r=cs.apply(this,arguments);if(k==='km'&&Date.now()-KMat>120000)kmLoad();return r}}
$('km_load').onclick=()=>kmLoad(true);$('km_own').onchange=kmPaint;$('km_more').onclick=()=>{KMshown+=KMPAGE;kmPaint()};
})();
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
/*CREATOR-V9*/
(function(){
const s=document.querySelector('section[data-tab=upload]');if(!s||!window.crSet)return;
const $=id=>document.getElementById(id);
const tr=x=>(window.tr?window.tr(x):x);
const V={"chan": "Kanal", "title": "Titel der Playlist", "name": "Name in der Adresse", "desc": "Beschreibung (optional)", "bid": "Einsatz in LBC", "own": "Meine Videos laden", "ownload": "lade … (der Server prüft deine Wallet, das kann etwas dauern)", "flt": "Filter nach Titel", "addo": "Hinzufügen", "other": "Video eines anderen hinzufügen: Adresse oder Claim-ID", "items": "Einträge der Playlist", "none": "Noch nichts hinzugefügt.", "prev": "Gebühr prüfen", "pw": "Wallet-Passwort", "go": "Playlist veröffentlichen", "busy": "lade …", "err": "Fehler", "notvid": "Das ist ein Kanal oder eine Playlist, kein Video.", "dup": "Das Video ist schon in der Liste.", "bad": "Bitte eine Adresse oder Claim-ID eingeben.", "nochan": "Wähle einen Kanal.", "notitle": "Bitte einen Titel eingeben.", "noitems": "Füge mindestens ein Video hinzu.", "nopw": "Bitte das Wallet-Passwort eingeben.", "cost": "Einsatz", "fee": "Gebühr", "ents": "Einträge", "ok": "Veröffentlicht. Sie wird nach der nächsten Bestätigung sichtbar (etwa 2 bis 3 Minuten). Die Claim-ID steht oben im Feld zum Öffnen, damit du sie danach kontrollieren kannst.", "mine": "eigenes", "up": "hoch", "dn": "runter", "rm": "Entfernen", "max": "Eine Playlist kann höchstens 200 Einträge haben.", "new": "Neue Playlist", "prev2": "Kosten prüfen", "go2": "Änderung senden", "done": "Gesendet. Die Änderung ist nach der Bestätigung sichtbar (etwa 5 Minuten).", "gone": "nicht mehr im Netz", "load": "Einträge werden geladen …"};
const c=document.createElement('div');c.className='card';c.id='pn_card';c.dataset.cpc='pq';
/*Was nur beim Anlegen gefragt wird, hat die Klasse pnneu*/
c.innerHTML="<div id=\"pn_mine\" hidden><h2>Deine Playlists</h2><div id=\"pn_ml\"></div></div><h2 id=\"pn_h\">Neue Playlist</h2><div class=\"sm mut pnneu\" style=\"margin-top:6px\">Stelle eine öffentliche Playlist auf deinem Kanal zusammen. Sie kann eigene Videos und Videos anderer Creator enthalten und ist für alle sichtbar, auch in anderen LBRY-Apps. Das Anlegen ist ein Eintrag in der Blockchain: Der Einsatz bleibt hinterlegt und kommt zurück, wenn du die Playlist löschst. Dazu kommt eine kleine Gebühr.</div><div class=\"pnneu\"><div class=\"sm mut\" style=\"margin:10px 0 4px\">Kanal</div><select id=\"pn_ch\" class=\"pf\" style=\"width:100%\"></select></div><div class=\"sm mut\" style=\"margin:10px 0 4px\">Titel der Playlist</div><input id=\"pn_ti\" type=\"text\" maxlength=\"200\" class=\"pf\" style=\"width:100%\"><div class=\"pnneu\"><div class=\"sm mut\" style=\"margin:10px 0 4px\">Name in der Adresse</div><input id=\"pn_nm\" type=\"text\" maxlength=\"80\" class=\"pf\" style=\"width:100%\"></div><div class=\"sm mut\" style=\"margin:10px 0 4px\">Beschreibung (optional)</div><textarea id=\"pn_de\" rows=\"3\" maxlength=\"1500\" class=\"pf\" style=\"width:100%\"></textarea><div class=\"pnneu\"><div class=\"sm mut\" style=\"margin:10px 0 4px\">Einsatz in LBC</div><input id=\"pn_bd\" type=\"text\" value=\"0.001\" class=\"pf\" style=\"width:100%\"></div><div class=\"inl\" style=\"margin-top:14px\"><button type=\"button\" class=\"alt\" id=\"pn_own\">Meine Videos laden</button><span class=\"sm mut\" id=\"pn_ownmsg\" style=\"align-self:center\"></span></div><div id=\"pn_ownbox\" hidden><input id=\"pn_flt\" type=\"text\" placeholder=\"\" class=\"pf\" style=\"width:100%\" style=\"margin-top:8px\"><div id=\"pn_ownlist\" style=\"max-height:260px;overflow:auto;margin-top:6px\"></div></div><div class=\"sm mut\" style=\"margin:10px 0 4px\">Video eines anderen hinzufügen: Adresse oder Claim-ID</div><div class=\"inl\"><input id=\"pn_ot\" type=\"text\" style=\"flex:1;min-width:160px\" class=\"pf\" maxlength=\"300\"><button type=\"button\" class=\"alt\" id=\"pn_ota\">Hinzufügen</button></div><div class=\"sm mut\" id=\"pn_msg\" style=\"margin-top:6px\"></div><h3 style=\"margin:14px 0 4px;font-size:15px\">Einträge der Playlist</h3><div id=\"pn_list\" class=\"sm\"></div><div class=\"inl\" style=\"margin-top:14px\"><button type=\"button\" id=\"pn_prev\">Gebühr prüfen</button><button type=\"button\" class=\"alt\" id=\"pn_no\" hidden>Abbrechen</button></div><div class=\"rt-box\" id=\"pn_pv\" hidden></div><div id=\"pn_pay\" hidden><input id=\"pn_pw\" type=\"password\" class=\"pf\" style=\"width:100%\" style=\"margin-top:8px\"><div class=\"inl\" style=\"margin-top:8px\"><button type=\"button\" id=\"pn_go\">Playlist veröffentlichen</button></div></div><div class=\"sm\" id=\"pn_res\" style=\"margin-top:8px\"></div>";
s.appendChild(c);
$('pn_flt').placeholder=tr(V.flt);$('pn_ot').placeholder=tr('lbry://@kanal/video');$('pn_pw').placeholder=tr(V.pw);
const post=async(u,o)=>(await fetch(u,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)})).json();
const HEX=/^[0-9a-f]{40}$/i;
const slug=t=>{let o='',d=true;for(const ch of String(t).trim().toLowerCase()){if(/[\p{L}\p{N}]/u.test(ch)){o+=ch;d=false}else if(!d){o+='-';d=true}}return o.replace(/-+$/,'').slice(0,80)};
const lbc=n=>(n/1e8).toLocaleString(undefined,{maximumFractionDigits:8});
let ITEMS=[],MINE=null,nameEdited=false,PV=null,ED=null,run=0;/*ED: die Playlist, die gerade geändert wird*/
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
async function chans(){try{const j=await (await fetch('/api/channel/list')).json();const sel=$('pn_ch');sel.textContent='';(j&&j.channels||[]).forEach(x=>{const o=document.createElement('option');o.value=x.name;o._id=x.claim_id;o.textContent=x.name;sel.appendChild(o)})}catch(e){}}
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
function body(){if(ED)return{txid:ED.txid,vout:ED.vout,title:$('pn_ti').value.trim(),description:$('pn_de').value,tags:ED.tags||'',ids:ITEMS.map(x=>x.id).join(',')};return{channel:$('pn_ch').value,name:$('pn_nm').value.trim(),title:$('pn_ti').value.trim(),desc:$('pn_de').value,bid:$('pn_bd').value.trim(),ids:ITEMS.map(x=>x.id).join(',')}}
$('pn_prev').onclick=async()=>{$('pn_res').textContent='';
 if(!ED&&!$('pn_ch').value){msg(V.nochan);return}if(!$('pn_ti').value.trim()){msg(V.notitle);return}if(!ITEMS.length){msg(V.noitems);return}
 msg(V.busy);$('pn_prev').disabled=true;invalidate();
 try{const j=await post(ED?'/api/update/preview':'/api/playlist/preview',body());if(!j.ok){msg(j.error||V.err);return}msg('');PV=j;
  const b=$('pn_pv');b.textContent='';
  const row=(a,x)=>{const d=el('div','sm',undefined,'margin-top:4px');d.appendChild(el('b',null,a+': '));d.appendChild(document.createTextNode(x));b.appendChild(d)};
  const u=el('div');u.appendChild(window.rawEl(j.url||j.name,'font-weight:650'));b.appendChild(u);
  row(V.ents,String(ITEMS.length));row(V.cost,(ED?tr('bleibt unverändert')+' ('+lbc(j.bid)+' LBC)':lbc(j.bid)+' LBC'));row(V.fee,lbc(j.fee)+' LBC');
  b.hidden=false;$('pn_pay').hidden=false}
 catch(e){msg(e.message||V.err)}finally{$('pn_prev').disabled=false}};
$('pn_go').onclick=async()=>{if(!PV)return;const pw=$('pn_pw').value;if(!pw){msg(V.nopw);return}
 msg(V.busy);$('pn_go').disabled=true;
 try{const o=body();o.pw=pw;o.expect_bid=PV.bid;o.expect_fee=PV.fee;const j=await post(ED?'/api/update/send':'/api/playlist/create',o);$('pn_pw').value='';
  if(!j.ok){msg(j.error||V.err);return}
  msg('');const was=ED;mode(null);$('pn_res').textContent=was?V.done:V.ok;if(!was)try{$('pq_in').value=j.claim_id}catch(e){}
  load(true)}
 catch(e){msg(e.message||V.err)}finally{$('pn_go').disabled=false}};
const cs=window.crSet;
window.crSet=function(k,l){const r=cs.apply(this,arguments);if(k==='pq'){chans();load()}return r};
/*Zwischen Anlegen und Ändern wechseln*/
function mode(p){run++;ED=p;ITEMS=[];nameEdited=false;invalidate();msg('');$('pn_res').textContent='';$('pn_h').translate=!p;$('pn_h').style.textTransform=p?'none':'';$('pn_h').textContent=p?(LANG==='de'?'„'+(p.title||p.name)+'“ ändern':'Edit “'+(p.title||p.name)+'”'):V['new'];c.querySelectorAll('.pnneu').forEach(e=>{e.hidden=!!p});
 meText0($('pn_ti'),p&&p.title,200);meText0($('pn_de'),p&&p.description,1500);$('pn_nm').value='';$('pn_prev').textContent=p?V.prev2:tr('Gebühr prüfen');$('pn_go').textContent=p?V.go2:V.go;$('pn_no').hidden=!p;paintList();paintOwn()}
$('pn_no').onclick=()=>mode(null);
window.pnEdit=async p=>{mode(p);const me=run,ids=(p.ids||'').split(',').filter(Boolean),got={};msg(V.load);$('pn_h').scrollIntoView({behavior:'smooth',block:'start'});
 for(let i=0;i<ids.length;i+=30){try{const j=await (await fetch('/api/claims?ids='+ids.slice(i,i+30).join(','))).json();(j.items||[]).forEach(x=>{got[x.claim_id]=x})}catch(e){}if(me!==run)return}
 const mine=new Set([...$('pn_ch').options].map(o=>o._id));ITEMS=ids.map(id=>{const x=got[id];return{id,title:x?x.title||x.name:id.slice(0,12)+'… ('+tr(V.gone)+')',own:!!x&&mine.has(x.channel_id)}});msg('');paintList();paintOwn()};
/*Eigene Playlists aus „Meine Inhalte“, Unbestätigtes zuerst*/
let last=0;
async function load(force){const box=$('pn_ml');if(!force&&Date.now()-last<8000)return;last=Date.now();try{const j=await (await fetch('/api/claims/mine?quick=1')).json();if(!j.ok)return;const w=(j.pending||[]).filter(x=>x.list),neu=new Set(w.map(x=>x.claim_id)),l=[...w,...(j.lists||[]).filter(x=>!neu.has(x.claim_id))];if(j.stale)setTimeout(()=>load(true),8000);
  if($('mcbox').parentNode&&box.contains($('mcbox'))&&$('mcbox').style.display!=='none')return;$('mycontent').append($('mcbox'),$('mcdone'));$('pn_mine').hidden=!l.length;box.textContent='';
  l.forEach(p=>{const n=(p.ids||'').split(',').filter(Boolean).length,r=el('div'),d=el('div',null,undefined,'display:flex;gap:8px;align-items:center;padding:10px 0;border-top:1px solid var(--bd);flex-wrap:wrap'),t=el('div',null,undefined,'flex:1 1 180px;min-width:0');t.translate=false;t.appendChild(el('b',null,p.title||p.name,'display:block;overflow-wrap:anywhere'));t.appendChild(el('small','mut',n+' '+tr(n===1?'Eintrag':V.ents)+(p.height>0?'':' · '+tr('wird bestätigt'))));d.appendChild(t);
   const b=(x,f)=>{const k=el('button','alt',tr(x),'flex:none');k.type='button';k.onclick=()=>f(k);d.appendChild(k)};b('Öffnen',()=>{$('pq_in').value=p.claim_id;$('pq_go').click();$('pq_card').scrollIntoView({behavior:'smooth',block:'start'})});if(p.height>0){b('Ändern',()=>window.pnEdit(p));b('Löschen',async k=>{r.append($('mcbox'),$('mcdone'));await mcPreview(p,k)})}
   r.appendChild(d);box.appendChild(r)})}catch(e){}}
window.pnLoad=load;
paintList();
})();
/*CREATOR-V10*/
(function(){
const s=document.querySelector('section[data-tab=upload]');if(!s)return;
const $=id=>document.getElementById(id);
const V={"part": "Größe eines Teils in GB (1 bis 20)", "max": "Größte Datei in GB (1 bis 5000)", "save": "Speichern", "saving": "speichere …", "saved": "gespeichert", "err": "Fehler", "nr": "nicht erreichbar", "space": "Du brauchst Platz für die Datei und noch einmal so viel für die vorbereiteten Teile.", "badn": "Bitte ganze Zahlen eingeben.", "pjob": "Teile: jeder Teil ist ein eigener Stream (Endungen .001, .002 …). Veröffentliche alle und fasse sie danach unter „Playlists“ zusammen."};
const c=document.createElement('div');c.className='card';c.id='gf_card';c.dataset.cpc='up';
c.innerHTML="<h2>Große Dateien</h2><div class=\"sm mut\" style=\"margin-top:6px\">Ein LBRY-Stream fasst höchstens etwa 21 GB. Größere Dateien teilt der Node beim Vorbereiten in gleich große Teile mit den Endungen .001, .002 und so weiter. Jeder Teil ist ein eigener Stream, den man einzeln laden und seeden kann. Die Teile fasst du danach unter „Playlists“ zusammen.</div><div class=\"sm mut\" style=\"margin:10px 0 4px\">Größe eines Teils in GB (1 bis 20)</div><input id=\"gf_part\" type=\"text\" class=\"pf\" style=\"width:100%\" inputmode=\"numeric\"><div class=\"sm mut\" style=\"margin:10px 0 4px\">Größte Datei in GB (1 bis 5000)</div><input id=\"gf_max\" type=\"text\" class=\"pf\" style=\"width:100%\" inputmode=\"numeric\"><div class=\"sm mut\" style=\"margin-top:8px\">Du brauchst Platz für die Datei und noch einmal so viel für die vorbereiteten Teile.</div><div class=\"inl\" style=\"margin-top:10px\"><button type=\"button\" id=\"gf_go\">Speichern</button><span class=\"sm mut\" id=\"gf_msg\" style=\"align-self:center\"></span></div>";
const ups=s.querySelectorAll('[data-cpc=up]'),first=ups[ups.length-1];/*ans Ende: die Dateiliste ist wichtiger*/if(first&&first.nextSibling)s.insertBefore(c,first.nextSibling);else s.appendChild(c);
async function load(){try{const j=await (await fetch('/api/settings')).json();if(!j||!j.ok)return;
 const g=k=>{const x=(j.settings||[]).find(y=>y.key===k);if(!x)return '';return (x.value!==''&&x.value!=null)?x.value:x.default};
 $('gf_part').value=g('upload_part_gb')||'20';$('gf_max').value=g('upload_max_gb')||'200'}catch(e){}}
$('gf_go').onclick=async()=>{const m=$('gf_msg'),p=$('gf_part').value.trim(),x=$('gf_max').value.trim();
 if(!/^\d+$/.test(p)||!/^\d+$/.test(x)){m.textContent=V.badn;return}
 m.textContent=V.saving;$('gf_go').disabled=true;
 try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({upload_part_gb:p,upload_max_gb:x})})).json();
  m.textContent=j.ok?V.saved:(j.error||V.err);if(j.ok)setTimeout(()=>{if(m.textContent===V.saved||m.textContent==='saved')m.textContent=''},3000)}
 catch(e){m.textContent=V.nr}finally{$('gf_go').disabled=false}};
load();
window.__gfPjob=V.pjob;
})();
/*STUDIO-GRAFIK-V1: Schriften, Farbfilter, Rahmen und Text für Vorschaubild und Video. Gemeinsamer Zeichenteil, lädt nichts von fremden Servern.*/
window.StArt=(function(){
/*Mitgelieferte Schriften (freie Lizenzen, siehe assets/FONTS-LICENSE.txt), erst bei Gebrauch geladen*/
const FONTS=[['std','Standard','"Plus Jakarta Sans",JakartaUI,InterUI,system-ui,sans-serif','800'],['anton','Anton','"St Anton",Impact,sans-serif','400','anton.woff'],['bebas','Bebas Neue','"St Bebas",Impact,sans-serif','400','bebas-neue.woff'],['bangers','Bangers','"St Bangers",Impact,sans-serif','400','bangers.woff'],['marker','Permanent Marker','"St Marker",cursive','400','permanent-marker.woff'],['pacifico','Pacifico','"St Pacifico",cursive','400','pacifico.woff'],['playfair','Playfair Display','"St Playfair",Georgia,serif','700','playfair-700.woff'],['mono','Mono','ui-monospace,Menlo,Consolas,monospace','700']];
const got={};
function font(k){const f=FONTS.find(x=>x[0]===k)||FONTS[0];if(!f[4])return Promise.resolve();return got[k]=got[k]||(async()=>{try{const x=new FontFace(f[2].split('"')[1],'url(/f/'+f[4]+')',{weight:f[3]});await x.load();document.fonts.add(x)}catch(e){delete got[k]}})()}
const css=(k,px)=>{const f=FONTS.find(x=>x[0]===k)||FONTS[0];return f[3]+' '+px+'px '+f[2]};
/*Dieselben Werte wie look() in src/content/studio.rs*/
const ID=[0,.25,.5,.75,1],sat=s=>{const r=.2126*(1-s),g=.7152*(1-s),b=.0722*(1-s);return[r+s,g,b,r,g+s,b,r,g,b+s]};
const LOOKS=[['','Original'],['vivid','Kräftig',sat(1.35),[0,.21,.5,.8,1]],['pop','Bunt',sat(1.8),[0,.22,.53,.83,1]],['warm','Warm',[1.08,0,0,0,1,0,0,0,.86],ID],['cool','Kühl',[.88,0,0,0,1,0,0,0,1.1],ID],['film','Film',sat(.75),[.08,.29,.51,.72,.92]],['sepia','Sepia',[.393,.769,.189,.349,.686,.168,.272,.534,.131],ID],['bw','Schwarzweiß',sat(0),[0,.22,.5,.79,1]],['drama','Dramatisch',sat(.8),[0,.16,.5,.84,1],1],['noir','Noir',sat(0),[0,.1,.45,.85,1],1]];
function look(cx,W,H,k){const f=LOOKS.find(x=>x[0]===k);if(!f||!f[2])return;const d=cx.getImageData(0,0,W,H),p=d.data,m=f[2],c=f[3],lut=new Uint8ClampedArray(256);for(let i=0;i<256;i++){const x=i/255*4,j=Math.min(3,Math.floor(x));lut[i]=Math.round(255*(c[j]+(c[j+1]-c[j])*(x-j)))}
 const q=x=>lut[x<0?0:x>255?255:x|0];for(let i=0;i<p.length;i+=4){const r=p[i],g=p[i+1],b=p[i+2];p[i]=q(r*m[0]+g*m[1]+b*m[2]+.5);p[i+1]=q(r*m[3]+g*m[4]+b*m[5]+.5);p[i+2]=q(r*m[6]+g*m[7]+b*m[8]+.5)}cx.putImageData(d,0,0);
 if(f[4]){const g=cx.createRadialGradient(W/2,H/2,Math.min(W,H)*.3,W/2,H/2,Math.hypot(W,H)/2);g.addColorStop(0,'rgba(0,0,0,0)');g.addColorStop(1,'rgba(0,0,0,.62)');cx.fillStyle=g;cx.fillRect(0,0,W,H)}}
const FRAMES=[['','Keiner'],['line','Schlicht'],['double','Doppelt'],['round','Rund'],['corner','Ecken'],['shade','Schatten unten'],['cine','Kino'],['film','Filmstreifen'],['polaroid','Polaroid'],['neon','Neon'],['tape','Klebestreifen']];
function rr(cx,x,y,w,h,r){cx.beginPath();cx.moveTo(x+r,y);cx.arcTo(x+w,y,x+w,y+h,r);cx.arcTo(x+w,y+h,x,y+h,r);cx.arcTo(x,y+h,x,y,r);cx.arcTo(x,y,x+w,y,r);cx.closePath()}
function frame(cx,W,H,k,col){if(!k)return;const u=Math.min(W,H)/720;cx.save();cx.strokeStyle=cx.fillStyle=col;const box=(d,w)=>{cx.lineWidth=w*u;cx.strokeRect(d*u,d*u,W-2*d*u,H-2*d*u)};
 if(k==='line')box(8,16);
 if(k==='double'){box(10,8);box(28,5)}
 if(k==='round'){cx.beginPath();cx.rect(0,0,W,H);const r=70*u,d=20*u;cx.moveTo(d+r,d);cx.arcTo(d,d,d,d+r,r);cx.arcTo(d,H-d,d+r,H-d,r);cx.arcTo(W-d,H-d,W-d,H-d-r,r);cx.arcTo(W-d,d,W-d-r,d,r);cx.closePath();cx.fill('evenodd')}
 if(k==='corner'){const d=34*u,l=130*u;cx.lineWidth=12*u;cx.lineCap='square';[[d,d,1,1],[W-d,d,-1,1],[d,H-d,1,-1],[W-d,H-d,-1,-1]].forEach(([x,y,a,b])=>{cx.beginPath();cx.moveTo(x+a*l,y);cx.lineTo(x,y);cx.lineTo(x,y+b*l);cx.stroke()})}
 if(k==='shade'){const g=cx.createLinearGradient(0,H*.4,0,H);g.addColorStop(0,'rgba(0,0,0,0)');g.addColorStop(1,'rgba(0,0,0,.85)');cx.fillStyle=g;cx.fillRect(0,H*.4,W,H*.6)}
 if(k==='cine'){cx.fillStyle='#000';const h=H*.115;cx.fillRect(0,0,W,h);cx.fillRect(0,H-h,W,h)}
 if(k==='film'){const h=76*u;cx.fillStyle='#0b0b0b';cx.fillRect(0,0,W,h);cx.fillRect(0,H-h,W,h);cx.fillStyle='#f3f0e6';const n=Math.max(4,Math.round(W/(80*u))),s=W/n;for(let i=0;i<n;i++)[17*u,H-h+17*u].forEach(y=>{rr(cx,i*s+s*.24,y,s*.52,42*u,8*u);cx.fill()})}
 if(k==='polaroid'){cx.fillStyle='#f7f5ef';const d=30*u,b=120*u;cx.fillRect(0,0,W,d);cx.fillRect(0,0,d,H);cx.fillRect(W-d,0,d,H);cx.fillRect(0,H-b,W,b)}
 if(k==='neon'){cx.shadowColor=col;cx.lineWidth=7*u;rr(cx,30*u,30*u,W-60*u,H-60*u,36*u);[46,24,12].forEach(b=>{cx.shadowBlur=b*u;cx.stroke()});cx.shadowBlur=0;cx.strokeStyle='rgba(255,255,255,.9)';cx.lineWidth=2.5*u;cx.stroke()}
 if(k==='tape'){box(6,12);cx.globalAlpha=.82;cx.fillStyle='#ead9a0';[[0,0,-.785],[W,0,.785],[0,H,.785],[W,H,-.785]].forEach(([x,y,a])=>{cx.save();cx.translate(x,y);cx.rotate(a);cx.fillRect(-130*u,-32*u,260*u,64*u);cx.restore()})}
 cx.restore()}
const STYLES=[['out','Umriss'],['box','Kasten'],['shadow','Schatten'],['glow','Leuchten'],['plain','Schlicht']];
/*Umbrechen auf die Breite; eigene Zeilen bleiben, überlange Wörter werden geteilt*/
function wrap(cx,text,max){const out=[];String(text).split('\n').forEach(l=>{let cur='';l.split(/\s+/).filter(Boolean).forEach(w=>{const t=cur?cur+' '+w:w;if(cx.measureText(t).width<=max){cur=t;return}if(cur)out.push(cur);while(w.length>1&&cx.measureText(w).width>max){let n=w.length-1;while(n>1&&cx.measureText(w.slice(0,n)).width>max)n--;out.push(w.slice(0,n));w=w.slice(n)}cur=w});out.push(cur)});while(out.length&&!out[out.length-1])out.pop();return out}
/*o: text,font,size (bezogen auf 720er Höhe),color,style,ax,ay*/
function text(cx,W,H,o){if(!String(o.text||'').trim())return;const u=Math.min(W,H)/720,sz=o.size*u;cx.save();cx.font=css(o.font,sz);cx.textBaseline='alphabetic';cx.textAlign=o.ax;cx.lineJoin='round';
 const pad=56*u,ls=wrap(cx,o.text,W-2*pad),lh=sz*1.16,th=ls.length*lh,x=o.ax==='left'?pad:o.ax==='right'?W-pad:W/2,y0=(o.ay==='top'?pad:o.ay==='bottom'?H-pad-th:(H-th)/2)+sz*.9;
 const dark=/^#(0|1|2)/.test(o.color);
 ls.forEach((l,i)=>{if(!l)return;const y=y0+i*lh;
  if(o.style==='box'){const tw=cx.measureText(l).width,b=18*u,bx=(o.ax==='left'?x:o.ax==='right'?x-tw:x-tw/2)-b;cx.fillStyle=dark?'rgba(255,255,255,.85)':'rgba(0,0,0,.68)';cx.fillRect(bx,y-sz*.92,tw+2*b,lh+1)}
  if(o.style==='out'){cx.strokeStyle=dark?'#fff':'#000';cx.lineWidth=Math.max(4*u,sz*.15);cx.strokeText(l,x,y)}
  cx.fillStyle=o.color;
  if(o.style==='shadow'){cx.shadowColor='rgba(0,0,0,.85)';cx.shadowBlur=sz*.12;cx.shadowOffsetX=cx.shadowOffsetY=sz*.06}
  if(o.style==='glow'){cx.shadowColor=o.color;[.5,.28].forEach(b=>{cx.shadowBlur=sz*b;cx.fillText(l,x,y)});cx.shadowBlur=0;cx.fillStyle='#fff'}
  cx.fillText(l,x,y);cx.shadowColor='transparent';cx.shadowBlur=cx.shadowOffsetX=cx.shadowOffsetY=0});cx.restore()}
const COLORS=['#ffffff','#ffd84d','#5be08c','#6cc5ff','#ff6b5e','#c792ff','#111111'];
/* ---------- Bedienteile ---------- */
const tr=x=>(window.tr?window.tr(x):x);
function el(t,c,x,cs){const e=document.createElement(t);if(c)e.className=c;if(x!=null)e.textContent=x;if(cs)e.style.cssText=cs;return e}
function row(lab){const r=el('div','sm',null,'margin-top:10px');r.appendChild(el('div','mut',tr(lab),'margin-bottom:5px'));const g=el('div',null,null,'display:flex;gap:7px;overflow-x:auto;padding:3px 2px 5px');r.appendChild(g);return[r,g]}
function mark(g,v){[...g.children].forEach(b=>{const on=b.dataset.v===v;b.style.outline=on?'2px solid var(--ac,#2e9e5b)':'none';b.setAttribute('aria-pressed',on)})}
function chip(g,v,fn){const b=el('button','alt',null,'flex:none;padding:7px 12px;font-size:13px');b.type='button';b.dataset.v=v;b.onclick=()=>{mark(g,v);fn(v)};g.appendChild(b);return b}
/*arr: [[wert,name]…]*/
function choice(lab,arr,cur,fn){const[r,g]=row(lab);arr.forEach(a=>{chip(g,a[0],fn).textContent=tr(a[1])});mark(g,cur);return r}
function fonts(cur,fn){const[r,g]=row('Schrift');FONTS.forEach(f=>{const b=chip(g,f[0],fn);b.style.font=css(f[0],17);const c=document.createElement('code');c.textContent=f[1];c.style.cssText='font:inherit;background:none;padding:0;border:0;color:inherit';b.appendChild(c);font(f[0])});mark(g,cur);return r}
function colors(lab,cur,fn){const[r,g]=row(lab);COLORS.forEach(c=>{const b=chip(g,c,fn);b.style.cssText+=';width:32px;height:32px;min-width:32px;padding:0;border:1px solid var(--bd);border-radius:50%;background:'+c;b.setAttribute('aria-label',c)});mark(g,cur);return r}
/*Kleine Vorschau je Filter oder Rahmen; draw(cx,w,h,wert)*/
function tiles(lab,arr,cur,fn,draw){const[r,g]=row(lab);arr.forEach(a=>{const b=chip(g,a[0],fn);b.style.cssText+=';padding:4px;display:flex;flex-direction:column;gap:3px;align-items:center;font-size:11px';const c=document.createElement('canvas');c.width=128;c.height=72;c.style.cssText='width:80px;height:45px;border-radius:6px;display:block';b.appendChild(c);b.appendChild(el('span',null,tr(a[1])))});mark(g,cur);r.redraw=()=>[...g.children].forEach(b=>{const c=b.firstChild,x=c.getContext('2d');x.setTransform(1,0,0,1,0,0);x.clearRect(0,0,128,72);try{draw(x,128,72,b.dataset.v)}catch(e){}});r.redraw();return r}
return{FONTS,LOOKS,FRAMES,STYLES,COLORS,font,look,frame,text,choice,fonts,colors,tiles,el}})();
/*CREATOR-STUDIO-V1: Vorschaubild-Editor, Kapitel, Entwürfe und Vorlagen, Prüfung der Datei. Alles läuft im Browser, erst „Übernehmen“ lädt ein Bild hoch.*/
(function(){
const $=id=>document.getElementById(id);
if(!$('pubcard')||typeof pubThSend!=='function'||typeof pubOpen!=='function')return;
const tr=x=>(window.tr?window.tr(x):x);
const raw=(t,c)=>window.rawEl?window.rawEl(t,c):document.createTextNode(t);
function el(t,c,x,css){const e=document.createElement(t);if(c)e.className=c;if(x!=null)e.textContent=x;if(css)e.style.cssText=css;return e}
function btn(x,fn,alt){const b=el('button',alt===false?null:'alt',x);b.type='button';b.onclick=fn;return b}
const clock=s=>{s=Math.max(0,Math.floor(s));const h=Math.floor(s/3600),m=Math.floor(s/60)%60,q=String(s%60).padStart(2,'0');return h?h+':'+String(m).padStart(2,'0')+':'+q:m+':'+q};

/* ================= Vorschaubild-Editor ================= */
const W=1280,H=720;
let E=null;
const sendRaw=pubThSend;
function edClose(){if(E&&E.src&&E.src.close)try{E.src.close()}catch(e){}E=null;const d=$('thed');if(d)d.remove()}
function photo(cx,w,h){const o=E.o;cx.fillStyle='#000';cx.fillRect(0,0,w,h);const f=w/W,base=o.fit?Math.min(W/E.w,H/E.h):Math.max(W/E.w,H/E.h),sc=base*o.zoom,iw=E.w*sc,ih=E.h*sc,mx=Math.max(0,(iw-W)/2),my=Math.max(0,(ih-H)/2);o.x=Math.max(-mx,Math.min(mx,o.x));o.y=Math.max(-my,Math.min(my,o.y));cx.drawImage(E.img,((W-iw)/2+o.x)*f,((H-ih)/2+o.y)*f,iw*f,ih*f)}
function paint(){if(!E)return;const cx=E.cv.getContext('2d',{willReadFrequently:true}),o=E.o;photo(cx,W,H);StArt.look(cx,W,H,o.look);
 if(o.light!==0){cx.fillStyle=o.light>0?'rgba(255,255,255,'+o.light/200+')':'rgba(0,0,0,'+(-o.light)/125+')';cx.fillRect(0,0,W,H)}
 StArt.frame(cx,W,H,o.frame,o.fcol);StArt.text(cx,W,H,o)}
function edOpen(source,w,h){edClose();
 /*Standbild festhalten: das Video darf sich danach weiterbewegen*/
 const im=document.createElement('canvas'),k=Math.min(1,2560/Math.max(w,h));im.width=Math.max(1,Math.round(w*k));im.height=Math.max(1,Math.round(h*k));im.getContext('2d').drawImage(source,0,0,im.width,im.height);
 const cv=document.createElement('canvas');cv.width=W;cv.height=H;cv.style.cssText='width:100%;aspect-ratio:16/9;border-radius:10px;display:block;touch-action:none;cursor:grab;background:#000';
 E={cv,img:im,w:im.width,h:im.height,o:{x:0,y:0,zoom:1,fit:false,light:0,text:'',font:'std',size:110,color:'#ffffff',style:'out',ax:'left',ay:'bottom',frame:'',fcol:'#ffffff',look:''}};const o=E.o;
 const d=el('div',null,null,'margin-top:10px;padding:12px;border:1px solid var(--bd);border-radius:12px');d.id='thed';
 d.appendChild(el('b',null,tr('Vorschaubild bearbeiten')));const hint=el('div','sm mut',tr('Mit dem Finger oder der Maus das Bild verschieben.'),'margin:2px 0 8px');d.appendChild(hint);d.appendChild(cv);
 const ta=el('textarea','pf');ta.id='thed_t';ta.rows=2;ta.maxLength=120;ta.placeholder=tr('Text auf dem Bild (optional)');ta.style.marginTop='10px';ta.oninput=()=>{o.text=ta.value;paint()};d.appendChild(ta);
 const range=(lab,min,max,step,get,set)=>{const r=el('label','sm',null,'display:grid;grid-template-columns:110px 1fr;gap:10px;align-items:center;margin-top:8px');r.appendChild(el('span','mut',tr(lab)));const i=el('input');i.type='range';i.min=min;i.max=max;i.step=step;i.value=get();i.style.cssText='width:100%;padding:0;border:0';i.oninput=()=>{set(+i.value);paint()};r.appendChild(i);d.appendChild(r);return i};
 range('Schriftgröße',50,220,2,()=>o.size,v=>o.size=v);range('Zoom',1,3,.02,()=>o.zoom,v=>o.zoom=v);range('Helligkeit',-100,100,2,()=>0,v=>o.light=v);
 const put=x=>d.appendChild(x);
 put(StArt.fonts(o.font,async v=>{o.font=v;await StArt.font(v);paint()}));
 put(StArt.choice('Textstil',StArt.STYLES,o.style,v=>{o.style=v;paint()}));put(StArt.colors('Textfarbe',o.color,v=>{o.color=v;paint()}));
 put(StArt.choice('Höhe',[['top','Oben'],['middle','Mitte'],['bottom','Unten']],o.ay,v=>{o.ay=v;paint()}));put(StArt.choice('Ausrichtung',[['left','Links'],['center','Mitte'],['right','Rechts']],o.ax,v=>{o.ax=v;paint()}));
 put(StArt.tiles('Filter',StArt.LOOKS,o.look,v=>{o.look=v;paint()},(x,w,h,v)=>{photo(x,w,h);StArt.look(x,w,h,v)}));
 const fr=StArt.tiles('Rahmen',StArt.FRAMES,o.frame,v=>{o.frame=v;paint()},(x,w,h,v)=>{photo(x,w,h);StArt.frame(x,w,h,v,o.fcol)});put(fr);put(StArt.colors('Rahmenfarbe',o.fcol,v=>{o.fcol=v;fr.redraw();paint()}));
 {const l=el('label','sm',null,'display:inline-flex;gap:6px;align-items:center;margin-top:10px'),i=el('input');i.type='checkbox';i.onchange=()=>{o.fit=i.checked;paint()};l.appendChild(i);l.appendChild(el('span',null,tr('Ganzes Bild zeigen (mit Rand)')));put(l)}
 const row=el('div','inl',null,'margin-top:12px');
 /*Klappt das Hochladen nicht, bleibt der Editor offen, damit die Arbeit nicht verloren ist*/
 const take=async(src,w,h)=>{const e=E,i=$('pubthumb'),old=i.value;if(!e)return;row.querySelectorAll('button').forEach(b=>b.disabled=true);i.value='';await sendRaw(src,w,h);if(i.value){if(E===e)edClose()}else{i.value=old;er.textContent=$('pubthmsg').textContent}row.querySelectorAll('button').forEach(b=>b.disabled=false)};
 const ok=btn(tr('Übernehmen'),()=>E&&take(E.cv,W,H),false);ok.id='thed_ok';row.appendChild(ok);
 row.appendChild(btn(tr('Ohne Bearbeitung nehmen'),()=>E&&take(E.img,E.w,E.h)));row.appendChild(btn(tr('Als Datei speichern'),()=>E&&E.cv.toBlob(b=>{if(!b)return;const a=el('a');a.href=URL.createObjectURL(b);a.download='vorschaubild.jpg';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),5000)},'image/jpeg',.9)));row.appendChild(btn(tr('Abbrechen'),edClose));row.style.flexWrap='wrap';d.appendChild(row);const er=el('div','sm mut',null,'margin-top:6px;word-break:break-word');d.appendChild(er);
 $('pubfrm').parentNode.insertBefore(d,$('pubfrm').nextSibling);
 let p=null;cv.onpointerdown=e=>{p=[e.clientX,e.clientY,o.x,o.y];try{cv.setPointerCapture(e.pointerId)}catch(x){}};cv.onpointermove=e=>{if(!p)return;const f=W/(cv.getBoundingClientRect().width||W);o.x=p[2]+(e.clientX-p[0])*f;o.y=p[3]+(e.clientY-p[1])*f;paint()};cv.onpointerup=cv.onpointercancel=()=>{p=null};
 paint();if(document.fonts&&document.fonts.ready)document.fonts.ready.then(paint);d.scrollIntoView({block:'nearest'})}
/*„Bild wählen“ und „Bild aus dem Video“ öffnen jetzt den Editor statt sofort hochzuladen*/
window.pubThSend=async function(source,w,h){if(!(w>0&&h>0))return sendRaw(source,w,h);$('pubthmsg').textContent='';try{edOpen(source,w,h)}catch(e){edClose();return sendRaw(source,w,h)}};

/* ================= Kapitel im Formular (Lesen und Player: 24b0-kapitel.js) ================= */
const chapLines=chapLib.lines,chapCheck=chapLib.check;
/* im Formular */
const cb=el('div','sm',null,'margin-top:6px');cb.id='pubchap';$('pubdesc').parentNode.insertBefore(cb,$('pubdesc').nextSibling);
function chapForm(){cb.textContent='';const a=chapLines($('pubdesc').value),e=chapCheck(a,pubVid?pubVid.dur:0);
 if(!a.length){cb.appendChild(el('span','mut',tr('Kapitel: Schreibe je Zeile eine Zeit und einen Titel, zum Beispiel „0:00 Start“ und „2:30 Thema“.')));}
 else if(e){cb.appendChild(el('span',null,tr(e),'color:#c9a14f'))}
 else{cb.appendChild(el('span',null,tr('Kapitel erkannt')+': '+a.length,'color:var(--ac,#2e9e5b)'))}}
$('pubdesc').addEventListener('input',chapForm);
/*Kapitel an der Stelle einfügen, die im Bildwähler gerade zu sehen ist*/
const cbt=btn(tr('Kapitel hier einfügen'),()=>{const v=$('pubfv'),t=Math.floor(v.currentTime||0),d=$('pubdesc');let s=d.value.replace(/\s+$/,'');const has=chapLines(s);let add='';if(!has.length){add='0:00 '+tr('Start');if(t>0)add+='\n'+clock(t)+' '+tr('Kapitel')}else{if(has.some(x=>x.t===t))return;add=clock(t)+' '+tr('Kapitel')}
 if(has.length&&has[has.length-1].t>t){const ls=s.split('\n'),i=ls.findIndex(l=>{const c=chapLines(l);return c.length&&c[0].t>t});ls.splice(i<0?ls.length:i,0,add);s=ls.join('\n')}else s=s?(has.length?s+'\n'+add:s+'\n\n'+add):add;
 if(s.length>1500){$('pubthmsg').textContent=tr('Die Beschreibung ist voll (höchstens 1500 Zeichen).');return}d.value=s;d.dispatchEvent(new Event('input'));$('pubthmsg').textContent=tr('Kapitel eingefügt. Den Titel änderst du in der Beschreibung.')});
{const r=$('pubfok').parentNode;const tm=el('span','sm mut','0:00');tm.id='pubftm';tm.style.alignSelf='center';r.appendChild(cbt);r.appendChild(tm);const up=()=>{tm.textContent=clock($('pubfv').currentTime||0)};$('pubfv').addEventListener('timeupdate',up);$('pubfv').addEventListener('seeked',up)}
/* ================= Entwürfe und Vorlagen (nur in diesem Browser) ================= */
const F=['pubtitle','pubname','pubdesc','pubthumb','pubcat','pubtags','publang','public','pubauth','pubbid'],TF=['pubcat','pubtags','publang','public','pubauth','pubbid'];
const get=k=>{try{return JSON.parse(localStorage.getItem(k)||'null')}catch(e){return null}},set=(k,v)=>{try{localStorage.setItem(k,JSON.stringify(v));return true}catch(e){return false}};
const dr=el('div','sm');dr.id='pubdraft';dr.hidden=true;dr.style.marginTop='6px';$('pubwho').parentNode.insertBefore(dr,$('pubwho').nextSibling);
let dT=0,dOn=false;
const snap=fs=>{const o={};fs.forEach(i=>o[i]=$(i).value);o.mature=$('pubmature').checked;return o};
function put(o,fs){fs.forEach(i=>{if(o[i]!=null)$(i).value=o[i]});$('pubmature').checked=!!o.mature;pubThShow($('pubthumb').value.trim());pubReset();pubTagPaint();chapForm()}
function dSave(){clearTimeout(dT);if(!dOn||!pubSd)return;dT=setTimeout(()=>{if(!dOn||!pubSd)return;const all=get('crdrafts')||{};all[pubSd]=Object.assign(snap(F),{at:Date.now(),nt:pubNameTouched});Object.keys(all).sort((a,b)=>all[b].at-all[a].at).slice(30).forEach(k=>delete all[k]);set('crdrafts',all)},500)}
function dDrop(sd){clearTimeout(dT);const all=get('crdrafts')||{};delete all[sd];set('crdrafts',all)}
const card=$('pubcard');card.addEventListener('input',dSave);card.addEventListener('change',dSave);
const po0=pubOpen;
window.pubOpen=async function(x){dOn=false;edClose();dr.hidden=true;$('pubdesc').value=''; /*sonst bliebe die Beschreibung des vorigen Videos stehen*/const r=await po0.apply(this,arguments);if(pubSd!==x.sd_hash)return r;const orig=snap(F),nt=pubNameTouched;
 const d=(get('crdrafts')||{})[x.sd_hash];if(d){put(d,F);pubNameTouched=!!d.nt;dr.textContent='';dr.appendChild(el('span','mut',tr('Entwurf geladen')+' · '+new Date(d.at).toLocaleString([], {day:'2-digit',month:'2-digit',hour:'2-digit',minute:'2-digit'})+' '));const b=btn(tr('Verwerfen'),()=>{dDrop(x.sd_hash);put(orig,F);pubNameTouched=nt;dr.hidden=true});b.style.padding='3px 10px';dr.appendChild(b);dr.hidden=false}
 dOn=true;tplPaint();chapForm();check(x);return r};
/*Nach dem Veröffentlichen ist der Entwurf erledigt*/
new MutationObserver(()=>{if(dOn&&pubSd&&$('pubdone').querySelector('a')){dDrop(pubSd);dOn=false;dr.hidden=true}}).observe($('pubdone'),{childList:true});
const tb=el('details','sm');tb.id='pubtpl';tb.style.marginTop='8px';tb.appendChild(el('summary','mut',tr('Vorlagen')));const tl=el('div',null,null,'margin-top:6px');tb.appendChild(tl);
{const r=el('div','inl',null,'margin-top:6px');const n=el('input','pf');n.type='text';n.id='pubtpln';n.maxLength=40;n.placeholder=tr('Name der Vorlage');n.style.cssText='flex:1;min-width:140px;margin:0';r.appendChild(n);
 r.appendChild(btn(tr('Als Vorlage speichern'),()=>{const nm=n.value.trim();if(!nm)return n.focus();const t=(get('crtpl')||[]).filter(x=>x.name!==nm);t.push(Object.assign(snap(TF),{name:nm,desc:$('pubdesc').value}));if(set('crtpl',t.slice(-30))){n.value='';tplPaint()}}));tb.appendChild(r);
 tb.appendChild(el('div','mut',tr('Gespeichert werden Beschreibung, Tags, Kategorie, Sprache, Lizenz, Autor und Einsatz. Vorlagen und Entwürfe liegen nur in diesem Browser.'),'margin-top:6px'))}
dr.parentNode.insertBefore(tb,dr.nextSibling);tb.addEventListener('input',e=>e.stopPropagation());
function tplPaint(){tl.textContent='';const t=get('crtpl')||[];if(!t.length){tl.appendChild(el('div','mut',tr('Noch keine Vorlage.')));return}
 t.forEach(x=>{const r=el('div',null,null,'display:flex;gap:8px;align-items:center;padding:6px 0;border-top:1px solid var(--bd)');const nm=el('span',null,null,'flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis');nm.appendChild(raw(x.name));r.appendChild(nm);
  r.appendChild(btn(tr('Anwenden'),()=>{const d=$('pubdesc'),c=d.value.trim();put(x,TF);if(x.desc&&!c.includes(x.desc.trim()))d.value=(c?c+'\n\n':'')+x.desc;if(d.value.length>1500)d.value=d.value.slice(0,1500);chapForm();dSave()}));
  r.appendChild(btn('✕',()=>{set('crtpl',(get('crtpl')||[]).filter(y=>y.name!==x.name));tplPaint()}));tl.appendChild(r)})}

/* ================= Prüfung der Datei ================= */
const kb=el('div','sm');kb.id='pubchk';kb.style.marginTop='6px';dr.parentNode.insertBefore(kb,dr);
/*Oberste MP4-Kästen: steht „moov“ (Inhaltsverzeichnis) vor „mdat“ (Bilddaten)?*/
window.mp4Info=function(b){const dv=new DataView(b.buffer,b.byteOffset,b.byteLength);let p=0,moov=-1,mdat=-1,first='';const at=o=>String.fromCharCode(b[o],b[o+1],b[o+2],b[o+3]);
 while(p+8<=b.length){let n=dv.getUint32(p);const t=at(p+4);if(!first)first=t;if(t==='moov'&&moov<0)moov=p;if(t==='mdat'&&mdat<0)mdat=p;if(n===1){if(p+16>b.length)break;n=dv.getUint32(p+8)*4294967296+dv.getUint32(p+12)}if(n<8)break;p+=n}
 let codec='';if(moov>=0){for(let i=moov;i+4<=b.length&&!codec;i++){const c=b[i];if(c!==97&&c!==104&&c!==118)continue;const t=at(i);if(/^(avc1|avc3|hvc1|hev1|av01|vp09)$/.test(t))codec=t}}
 return{mp4:first==='ftyp',fast:moov>=0&&(mdat<0||moov<mdat),late:mdat>=0&&moov<0,codec}};
async function check(x){kb.textContent='';if(!/\.(mp4|m4v|mov|webm|mkv|avi|wmv|flv|mpe?g|ts)$/i.test(x.name||''))return;const sd=x.sd_hash,out=[];const say=(t,c)=>out.push([t,c]);const Y='#c9a14f',B='var(--bad,#d9534f)',G='var(--ac,#2e9e5b)';
 kb.appendChild(el('span','mut',tr('Datei wird geprüft …')));
 let mi=null;if(/\.(mp4|m4v|mov)$/i.test(x.name)){try{const r=await fetch('/file/'+sd+'?live=1'+(x.size>0?'&size='+Math.round(x.size):''),{headers:{Range:'bytes=0-524287'}});if(r.status===206){mi=window.mp4Info(new Uint8Array(await r.arrayBuffer()))}else if(r.body)r.body.cancel()}catch(e){}}
 const v=$('pubfv');for(let i=0;i<40&&pubSd===sd&&!(v.readyState>=1)&&!v.error;i++)await new Promise(r=>setTimeout(r,250));
 if(pubSd!==sd)return;
 if(v.error||(v.readyState>=1&&!(v.videoWidth>0)))say('Dieser Browser kann das Video nicht abspielen. Viele Zuschauer sehen dann nur Ton oder gar nichts. Am sichersten ist MP4 mit H.264 und AAC.',B);
 else if(!(v.readyState>=1))say('Die Datei ließ sich nicht rechtzeitig prüfen.',Y);
 if(/\.(mkv|avi|wmv|flv|mpe?g|ts|mov)$/i.test(x.name))say('Dieses Dateiformat spielen nicht alle Browser ab. Am sichersten ist MP4 mit H.264 und AAC.',Y);
 if(mi&&(mi.codec==='hvc1'||mi.codec==='hev1'))say('Das Video ist in H.265 (HEVC). Viele Browser spielen das nicht ab. H.264 läuft fast überall.',Y);
 if(mi&&mi.late)say('Das Inhaltsverzeichnis steht am Ende der Datei. Das Video startet dadurch langsamer. Das Studio behebt das in Sekunden, ohne Qualitätsverlust.',Y);
 let big=false;const dur=v.duration;if(dur>1&&isFinite(dur)&&x.size>0){const mb=x.size*8/dur/1e6;big=mb>10;if(big)say(tr('Die Datei braucht zum Abspielen etwa')+' '+Math.round(mb)+' Mbit/s. '+tr('Bei langsamen Verbindungen wird es stocken.'),Y)}
 kb.textContent='';if(!out.length){kb.appendChild(el('span',null,tr('Datei geprüft: spielt in diesem Browser ab, keine Auffälligkeiten.'),'color:'+G));return}
 out.forEach(([t,c])=>kb.appendChild(el('div',null,tr(t),'color:'+c+';margin-top:4px;line-height:1.45')));
 /*Knopf: Datei mit passender Voreinstellung im Studio öffnen. Geht nur, solange die Originaldatei noch unter „Hochladen“ liegt.*/
 const bad=!!(v.error||(v.readyState>=1&&!(v.videoWidth>0))),hevc=!!(mi&&/^h(vc|ev)1$/.test(mi.codec)),ex=big||bad||hevc,late=!!(mi&&mi.late);if(!window.studioOpen||!(ex||late))return;
 let there=false;try{const u=await (await fetch('/api/upload')).json();there=(u.files||[]).some(f=>f.name===x.name)}catch(e){}if(pubSd!==sd)return;
 if(there){const b=btn(tr('Im Studio beheben'),()=>window.studioOpen(x.name,ex));b.id='pubfix';b.style.marginTop='6px';kb.appendChild(b)}
 else kb.appendChild(el('div','mut',tr('Zum Beheben lade das Original noch einmal hoch und öffne es im Studio.'),'margin-top:4px'))}
chapForm();tplPaint();
})();
/*YOUTUBE-KARTE-V1: Platzhalter im Creator-Bereich, der Rest (24f) lädt erst beim Öffnen*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet||GUEST)return;
const c=document.createElement('div');c.className='card';c.id='yt_card';c.dataset.cpc='yt';c.innerHTML='<h2>YouTube</h2><div id="yt_body"></div>';s.appendChild(c);
const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k='yt';b.textContent='YouTube';b.onclick=()=>window.crSet('yt');bar.appendChild(b);
const cs=window.crSet;window.crSet=function(k){const r=cs.apply(this,arguments);if(k==='yt')teil('youtube').then(()=>window.ytShow()).catch(()=>{});return r};
if(s.dataset.cp==='yt')teil('youtube').catch(()=>{});
})();
/*RELEASE-V1: Release-Angaben beim Veröffentlichen von Software. Kommen als lesbarer Block ans Ende der Beschreibung*/
(function(){
const cat=$('pubcat');if(!cat)return;const T=x=>window.tr?window.tr(x):x,LK='rel_last';
const P='style="margin-top:6px;width:100%;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)"';
const box=document.createElement('div');box.id='rel_box';box.hidden=true;box.style.cssText='background:var(--soft);border-radius:14px;padding:12px 14px;margin-top:8px';
box.innerHTML='<b class="sm">Release-Angaben</b><div class="sm mut" style="margin-top:2px">So findet jeder die passende Datei und sieht, was neu ist. Veröffentliche für jedes System eine eigene Datei mit demselben Projektnamen.</div>'
+'<input id="rel_proj" maxlength="60" placeholder="Projekt (immer gleich schreiben)" autocomplete="off" '+P+'><input id="rel_ver" maxlength="40" placeholder="Version, z. B. 1.2.0" autocomplete="off" autocapitalize="none" '+P+'>'
+'<div style="display:grid;grid-template-columns:1fr 1fr;gap:8px"><select id="rel_os" aria-label="Betriebssystem" '+P+'><option value="">System: egal</option><option>Windows</option><option>Linux</option><option>macOS</option><option>Android</option></select><select id="rel_cpu" aria-label="Prozessor" '+P+'><option value="">Prozessor: egal</option><option value="x86-64">x86-64 (PC)</option><option value="ARM64">ARM64 (Handy, Raspberry Pi)</option><option>x86</option><option>ARM</option></select></div>'
+'<textarea id="rel_chg" rows="3" maxlength="900" placeholder="Was ist neu? (optional)" '+P+'></textarea><div id="rel_sum" class="sm mut" style="margin-top:6px;word-break:break-all"></div>';
cat.insertAdjacentElement('afterend',box);
const F={project:$('rel_proj'),version:$('rel_ver'),os:$('rel_os'),cpu:$('rel_cpu'),changes:$('rel_chg')},sum=$('rel_sum');
let sha='',shaErr='',tit=false,auto='',run=0;
const on=()=>cat.value==='software'&&!box.hidden,vals=()=>({project:F.project.value.trim(),version:F.version.value.trim(),os:F.os.value,cpu:F.cpu.value,changes:F.changes.value.trim(),sha256:sha});
const used=()=>on()&&(F.project.value.trim()||F.version.value.trim());
function paint(){box.hidden=cat.value!=='software';if(box.hidden)return;sum.textContent=sha?'SHA-256: '+sha:shaErr?T('Prüfsumme nicht möglich')+': '+shaErr:T('Prüfsumme wird berechnet')+' …'}
/*Titel und Adresse vorschlagen, solange du sie nicht selbst geschrieben hast*/
function name(){if(!used()||tit)return;const v=vals(),t=[v.project,v.version].filter(Boolean).join(' ')+(v.os?' ('+[v.os,v.cpu].filter(Boolean).join(', ')+')':'');if(!t)return;$('pubtitle').value=t.slice(0,200);if(!pubNameTouched)$('pubname').value=slugify([v.project,v.version,v.os,v.cpu].filter(Boolean).join('-'))}
$('pubtitle').addEventListener('input',()=>{tit=true});
Object.values(F).forEach(e=>e.addEventListener('input',()=>{name();pubReset();pubTagPaint()}));cat.addEventListener('change',()=>{paint();name();if(on()&&!sha)hash()});
async function hash(){const me=++run,sd=pubSd;sha='';shaErr='';paint();if(!on()||!sd)return;
 try{for(;;){const j=await (await fetch('/api/filehash?sd='+sd,{method:'POST'})).json();if(me!==run)return;if(!j.ok||j.error)throw new Error(j.error||'');if(!j.running){sha=j.sha256;break}sum.textContent=T('Prüfsumme wird berechnet')+' … '+(j.total?Math.round(100*j.done/j.total)+' %':'');await new Promise(r=>setTimeout(r,700))}}
 catch(e){if(me!==run)return;shaErr=(e&&e.message)||T('nicht erreichbar')}paint();pubReset()}
/*Beim Öffnen: Programmdateien erkennen und Angaben vorschlagen*/
const po=window.pubOpen;window.pubOpen=async function(x){tit=false;Object.values(F).forEach(e=>e.value='');run++;sha='';shaErr='';const r=await po.apply(this,arguments);
 const n=x&&x.name||'',e=pcExt({file_name:n}),g=relGuess(n);
 if(!cat.value&&!(x&&x.hint)&&PC_EXE.has(e)&&!['js','bin','sh','bat','ps1','vbs','lnk'].includes(e)){cat.value='software';pubTagPaint()}
 let l={};try{l=JSON.parse(localStorage.getItem(LK)||'{}')||{}}catch(er){}
 F.version.value=g.version;F.os.value=g.os;F.cpu.value=g.cpu;
 if(l.project&&n.toLowerCase().replace(/[^a-z0-9]/g,'').startsWith(String(l.key||''))&&l.key){F.project.value=l.project;if(l.version===g.version||!g.version){F.version.value=l.version;F.changes.value=l.changes||''}}
 else F.project.value=on()||PC_EXE.has(e)?n.replace(/\.[^.]+$/,'').split(/[-_ ]v?\d|[-_ ](?:win|linux|mac|android|x86|x64|arm|setup|installer)/i)[0].replace(/[-_]+/g,' ').trim():'';
 paint();if(!(x&&x.ptitle))name();pubTagPaint();if(on())hash();return r};
/*Beschreibung und Tags*/
const pb=window.pubBody;window.pubBody=function(){const b=pb.apply(this,arguments);if(used())b.desc=relBuild(b.desc,vals());return b};
const tl=window.pubTagList;window.pubTagList=function(){const a=tl.apply(this,arguments);if(used()&&F.os.value){const o=F.os.value.toLowerCase();if(!a.includes(o))a.splice(a.indexOf('software')+1,0,o)}return a};
/*Vor dem Prüfen: Angaben vollständig?*/
$('pubcard').addEventListener('click',e=>{if(e.target!==$('pubprev')||!used())return;const v=vals(),L=relBuild($('pubdesc').value,v).length;
 const m=!v.project||!v.version?'Bitte Projekt und Version angeben oder beide leer lassen':!sha&&!shaErr?'Einen Moment, die Prüfsumme wird noch berechnet':L>1500?'Beschreibung und Neuerungen sind zusammen zu lang':'';
 if(m){e.stopPropagation();e.preventDefault();$('pubmsg').textContent=T(m)+(L>1500&&v.project&&v.version?' ('+L+' / 1500)':'')}},true);
/*Nach dem Senden für die nächste Datei desselben Projekts merken*/
new MutationObserver(()=>{if(/^Gesendet|^Sent/.test($('pubdone').textContent)&&used()){const v=vals();try{localStorage.setItem(LK,JSON.stringify({project:v.project,version:v.version,changes:v.changes,key:v.project.toLowerCase().replace(/[^a-z0-9]/g,'')}))}catch(e){}}}).observe($('pubdone'),{childList:true,characterData:true,subtree:true});
paint()})();
/*HOCHLADEN-V1: erkennt vor dem Hochladen am Namen und am Anfang der Datei, was es ist, und führt durch die nächsten Schritte. Veröffentlicht wird erst nach „Prüfen“ und Passwort*/
(function(){
const T=T0,view=async(f,a,b)=>new DataView(await f.slice(a,b).arrayBuffer());
/* ---------- Inhaltsverzeichnis einer ZIP-Datei lesen, auch über 4 GB (ZIP64) ---------- */
async function zipList(f){
 const from=Math.max(0,f.size-65558),d=await view(f,from,f.size);let e=-1;
 for(let i=d.byteLength-22;i>=0;i--)if(d.getUint32(i,true)===0x06054b50){e=i;break}
 if(e<0)throw new Error(T('Diese Datei ist kein vollständiges ZIP. Lade sie noch einmal bei Google herunter.'));
 let cs=d.getUint32(e+12,true),co=d.getUint32(e+16,true);
 if((co===0xffffffff||cs===0xffffffff||d.getUint16(e+10,true)===0xffff)&&e>=20&&d.getUint32(e-20,true)===0x07064b50){
  const o=Number(d.getBigUint64(e-12,true)),z=await view(f,o,o+56);if(z.getUint32(0,true)!==0x06064b50)throw new Error(T('Die ZIP-Datei ist beschädigt'));
  cs=Number(z.getBigUint64(40,true));co=Number(z.getBigUint64(48,true))}
 if(co+cs>f.size||cs>3e8)throw new Error(T('Die ZIP-Datei ist beschädigt'));
 const c=await view(f,co,co+cs),out=[];let o=0;
 while(o+46<=c.byteLength&&c.getUint32(o,true)===0x02014b50){
  const nl=c.getUint16(o+28,true),xl=c.getUint16(o+30,true),kl=c.getUint16(o+32,true);
  const r={f,m:c.getUint16(o+10,true),enc:c.getUint16(o+8,true)&1,cs:c.getUint32(o+20,true),size:c.getUint32(o+24,true),lo:c.getUint32(o+42,true),name:new TextDecoder().decode(new Uint8Array(c.buffer,o+46,nl))};
  for(let x=o+46+nl,end=x+xl;x+4<=end;){const id=c.getUint16(x,true),l=c.getUint16(x+2,true);
   if(id===1){let p=x+4;const big=()=>{const v=Number(c.getBigUint64(p,true));p+=8;return v};if(r.size===0xffffffff)r.size=big();if(r.cs===0xffffffff)r.cs=big();if(r.lo===0xffffffff)r.lo=big()}
   x+=4+l}
  if(!r.name.endsWith('/'))out.push(r);o+=46+nl+xl+kl}
 return out}
window.zipList=zipList;
const s=document.querySelector('section[data-tab=upload]'),card=document.getElementById('up_card');if(!s||!card||GUEST)return;
/* ---------- Erkennen ---------- */
const X={video:/^(mp4|m4v|mov|webm|mkv|avi|wmv|flv|mpe?g|3gp|ts|m2ts)$/,audio:/^(mp3|m4a|aac|ogg|oga|opus|flac|wav|wma|aiff?)$/,image:/^(jpe?g|png|gif|webp|avif|heic|heif|bmp|tiff?|svg|dng|raw)$/,doc:/^(pdf|epub|mobi|azw3?|fb2|djvu|cbz|cbr|docx?|odt|rtf|xlsx?|ods|pptx?|odp)$/,prog:/^(exe|msi|msix|msixbundle|appx|appxbundle|apk|aab|dmg|pkg|deb|rpm|appimage|flatpak|snap|run|jar)$/,post:/^(md|markdown|txt)$/,side:/^(sha\d*|sha\d*sums?|asc|sig|minisig|blockmap|sbom)$/};
const ext=n=>(/\.([a-z0-9]{1,12})$/i.exec(n)||[])[1]?.toLowerCase()||'',kindOf=e=>['video','audio','image','doc','prog','post'].find(k=>X[k].test(e))||'file';
const SECRET=/^(default_wallet|wallet(\.(dat|json|aes))?|id_(rsa|ed25519|ecdsa|dsa)|\.env.*|.*\.(pem|key|kdbx|keystore|jks|p12|pfx|ovpn))$/i;
const FOTO=/^(jpe?g|heic|heif|tiff?|dng|raw)$/;
/*Kennung am Dateianfang: {k: Art, os, cpu, what}. Leer heißt: nichts Eindeutiges*/
function magic(d,n){const at=(o,...b)=>o+b.length<=d.byteLength&&b.every((x,i)=>d.getUint8(o+i)===x),st=(o,l)=>{let r='';for(let i=o;i<o+l&&i<d.byteLength;i++)r+=String.fromCharCode(d.getUint8(i));return r};
 if(st(4,4)==='ftyp'){const b=st(8,4);return{k:/^M4[AB]/.test(b)?'audio':/^(heic|heix|hevc|mif1|msf1|avif|avis)/.test(b)?'image':'video'}}
 if(at(0,0x1A,0x45,0xDF,0xA3)||st(0,3)==='FLV'||at(0,0x30,0x26,0xB2,0x75)&&ext(n)!=='wma'||at(0,0,0,1,0xBA))return{k:'video'};
 if(st(0,4)==='RIFF')return{k:st(8,4)==='WAVE'?'audio':st(8,4)==='WEBP'?'image':'video'};
 if(st(0,3)==='ID3'||st(0,4)==='fLaC'||d.byteLength>1&&d.getUint8(0)===0xFF&&(d.getUint8(1)&0xE0)===0xE0&&d.getUint8(1)!==0xFE&&d.getUint8(1)!==0xFF)return{k:'audio'};
 if(st(0,4)==='OggS')return{k:/theora/.test(st(0,200))?'video':'audio'};
 if(at(0,0x89,0x50,0x4E,0x47)||at(0,0xFF,0xD8,0xFF)||st(0,4)==='GIF8'||st(0,2)==='BM'&&/^bmp$/.test(ext(n)))return{k:'image'};
 if(st(0,5)==='%PDF-')return{k:'doc'};if(/^# v\d git bundle\n/.test(st(0,20)))return{k:'git'};
 if(st(0,2)==='MZ'){let cpu='';const p=d.byteLength>64?d.getUint32(60,true):0;if(p&&p+6<=d.byteLength&&st(p,2)==='PE')cpu={0x8664:'x86-64',0xAA64:'ARM64',0x14c:'x86'}[d.getUint16(p+4,true)]||'';return{k:'prog',os:'Windows',cpu:/setup|install/i.test(n)&&cpu==='x86'?'':cpu}}
 if(at(0,0x7F,0x45,0x4C,0x46))return{k:'prog',os:'Linux',cpu:{0x3E:'x86-64',0xB7:'ARM64',0x28:'ARM',3:'x86'}[d.byteLength>20?d.getUint16(18,true):0]||''};
 if(d.byteLength>8&&[0xFEEDFACF,0xCFFAEDFE,0xFEEDFACE,0xCEFAEDFE].includes(d.getUint32(0)))return{k:'prog',os:'macOS',cpu:''};
 if(st(0,4)==='xar!')return{k:'prog',os:'macOS',cpu:''};if(at(0,0xED,0xAB,0xEE,0xDB))return{k:'prog',os:'Linux',cpu:''};if(st(0,21)==='!<arch>\ndebian-binary')return{k:'prog',os:'Linux',cpu:''};
 return null}
/*In ein ZIP hineinschauen*/
async function zip(f){let l;try{l=await zipList(f)}catch(e){return{k:'file',warn:'Das ZIP ist unvollständig oder beschädigt.'}}const N=l.map(r=>r.name),has=re=>N.some(n=>re.test(n));
 if(N[0]==='mimetype'&&/^application\/epub/.test(new TextDecoder().decode(await f.slice(38,70).arrayBuffer())))return{k:'doc'};
 if(has(/^\[Content_Types\]\.xml$/)||N[0]==='mimetype')return{k:'doc'};if(has(/^AndroidManifest\.xml$/)){const a=[...new Set(N.map(n=>(/^lib\/([^/]+)\/./.exec(n)||[])[1]).filter(Boolean))];return{k:'prog',os:'Android',cpu:a.length===1?{'arm64-v8a':'ARM64','x86_64':'x86-64','armeabi-v7a':'ARM',x86:'x86'}[a[0]]||'':''}}
 const apk=l.filter(r=>/\.apk$/i.test(r.name)&&!r.enc);if(apk.length===1&&N.every(n=>n===apk[0].name||n.endsWith('/')||X.side.test(ext(n))))return{k:'prog',os:'Android',cpu:'',apk:apk[0]};if(has(/^META-INF\/MANIFEST\.MF$/i)&&ext(f.name)==='jar')return{k:'prog'};
 if(has(/(^|\/)youtube( |%20|_)?(and|und|y|et|e|en|i)?.*\/.*\.(csv|mp4|mov|webm|mkv)$/i)||/^takeout-/i.test(f.name)&&has(/\.(csv|mp4|mov|webm|mkv)$/i))return{k:'yt'};
 const g=relGuess(f.name),bin=N.find(n=>/\.(exe|msi|appimage|dll|so|dylib)$/i.test(n))||has(/\.app\/Contents\/MacOS\//)&&'app',src=has(/(^|\/)(Cargo\.toml|package\.json|go\.mod|CMakeLists\.txt|Makefile|setup\.py|pyproject\.toml|pom\.xml|build\.gradle)$/);
 if(bin||g.os)return{k:'prog',os:g.os||(/\.(exe|msi|dll)$/i.test(bin)?'Windows':bin==='app'||/\.dylib$/i.test(bin)?'macOS':'Linux'),n:N.length};
 if(src||g.version)return{k:'file',ask:['prog','file'],n:N.length};return{k:'file',n:N.length}}
/*Eine APK steckt oft in einem ZIP, so liefert sie zum Beispiel GitHub. Veröffentlicht wird die APK selbst*/
async function unpack(r){const h=await view(r.f,r.lo,r.lo+30),st=r.lo+30+h.getUint16(26,true)+h.getUint16(28,true),b=r.f.slice(st,st+r.cs),x=r.m===8?await new Response(b.stream().pipeThrough(new DecompressionStream('deflate-raw'))).blob():r.m===0?b:null;
 if(!x||x.size!==r.size)throw new Error('zip');return new File([x],r.name.split('/').pop())}
/*Eine Datei beurteilen*/
async function look(f){const e=ext(f.name),byName=kindOf(e),r={f,k:byName,os:'',cpu:'',n:0};
 if(SECRET.test(f.name))return Object.assign(r,{k:'secret'});
 try{const d=await view(f,0,Math.min(f.size,4096)),u=new Uint8Array(d.buffer),m=u[0]===0x50&&u[1]===0x4B&&u[2]===3?await zip(f):magic(d,f.name);
  if(m&&m.apk){try{const g=await look(await unpack(m.apk));g.zip=f.name;return g}catch(x){return Object.assign(r,{k:'file',warn:'Das ZIP ist unvollständig oder beschädigt.'})}}
  if(m){Object.assign(r,m);if(byName!=='file'&&byName!==r.k&&!(byName==='doc'||r.k==='yt'))r.warn='Die Endung passt nicht zum Inhalt. Sieh dir die Datei an, bevor du sie veröffentlichst.';if(byName==='doc'&&r.k==='file')r.k='doc'}
  else if(!u.includes(0)){let t='';try{t=new TextDecoder('utf-8',{fatal:true}).decode(u.slice(0,Math.max(0,u.length-4)))}catch(x){}
   if(/-----BEGIN [A-Z ]*PRIVATE KEY|"(private_key|private-key|seed|signing_private_key)"\s*:|"encrypt-on-disk"/.test(t))r.k='secret';else if(r.k==='post')r.ask=/^(readme|liesmich)/i.test(f.name)?null:['post','readme'],r.k=/^(readme|liesmich)/i.test(f.name)?'readme':'post'}
  else if(r.k==='post')r.k='file'}catch(x){}
 if(r.k==='prog'){const g=relGuess(f.name);r.os=g.os||r.os;r.cpu=g.cpu||r.cpu;r.ver=g.version}
 if(r.k==='file'&&/^(gz|xz|bz2|zst|tgz|7z|rar)$/.test(e)&&relAuto({file_name:f.name,title:''})){const g=relGuess(f.name);Object.assign(r,{k:'prog',os:g.os,cpu:g.cpu,ver:g.version})}
 else if(r.k==='file'&&!r.ask&&/^(gz|xz|bz2|zst|tgz|7z|rar)$/.test(e)&&relGuess(f.name).version)r.ask=['prog','file'];
 return r}
/*Maße und Länge, wenn der Browser das Format kennt*/
const media=(f,k)=>new Promise(ok=>{const u=URL.createObjectURL(f),v=document.createElement(k==='image'?'img':k==='audio'?'audio':'video'),end=x=>{clearTimeout(t);URL.revokeObjectURL(u);v.removeAttribute('src');ok(x)},t=setTimeout(()=>end(''),3000);
 const dur=()=>{const n=Math.round(v.duration);return isFinite(n)&&n>0?(n>=3600?Math.floor(n/3600)+':'+String(Math.floor(n%3600/60)).padStart(2,'0'):Math.floor(n/60))+':'+String(n%60).padStart(2,'0'):''};
 if(k==='image')v.onload=()=>end(v.naturalWidth+' × '+v.naturalHeight);else{v.preload='metadata';v.onloadedmetadata=()=>end([dur(),v.videoWidth?v.videoWidth+' × '+v.videoHeight:''].filter(Boolean).join(' · '))}v.onerror=()=>end('');v.src=u});
/* ---------- Arten ---------- */
const PUB=['Hochladen','Vorbereiten','Titel, Vorschaubild und Preis','Prüfen und mit Passwort bestätigen'];
const K={video:['Video',PUB],audio:['Musik oder Ton',PUB],image:['Bild',PUB],doc:['Buch oder Dokument',PUB],file:['Datei',PUB],post:['Textbeitrag',PUB],
 prog:['Programm',['Hochladen','System, Version und Neuerungen prüfen','Kosten sehen und mit Passwort bestätigen']],git:['Quellcode (Git-Bundle)',['Hochladen','Ansehen und nach Zugangsdaten suchen','Kosten sehen und mit Passwort bestätigen']],readme:['README für ein Projekt',['In den Entwurf übernehmen','Ansehen und ändern','Veröffentlichen, wenn sie fertig ist']],
 yt:['YouTube-Export',['Export lesen','Videos auswählen','Kosten sehen und mit Passwort bestätigen']],many:['Mehrere Dateien',['Titel und Schlagworte prüfen','Kosten sehen und mit Passwort bestätigen','Hochladen und veröffentlichen läuft dann von selbst']],secret:['Schlüssel oder Wallet-Datei',[]],proj:['Ganzes Projekt',['Hochladen','Angaben prüfen','Kosten sehen und alles mit einem Passwort veröffentlichen']]};
/* ---------- Ansicht ---------- */
card.textContent='';card.translate=false;const h2=el('h2',null,T('Hochladen')),inp=el('input'),pick=el('button','',T('Dateien auswählen')),lead=el('div','sm mut',T('Wähle eine oder mehrere Dateien. Der Node erkennt, was es ist, und zeigt dir die nächsten Schritte.')),box=el('div'),msg=el('div','sm');
inp.type='file';inp.multiple=true;inp.hidden=true;inp.id='upf';pick.type='button';pick.id='up_pick';pick.style.marginTop='12px';box.id='up_box';msg.id='upmsg';msg.style.marginTop='8px';msg.setAttribute('aria-live','polite');card.append(h2,lead,pick,inp,msg,box);
{const st=document.createElement('style');st.textContent='.upk{margin-top:14px;padding:14px;border:1px solid var(--bd);border-radius:var(--rc);background:var(--card)}.upk b{font-size:16px}.upk ol{margin:12px 0 0;padding-left:20px;line-height:1.7;font-size:14px;color:var(--mut)}.upk ol .now{color:var(--fg);font-weight:600}.upk ol .ok{color:var(--ac)}.upk .inl{margin-top:14px;gap:8px;flex-wrap:wrap}.upk [hidden]{display:none!important}#up_go,#up_pick{background:var(--glow)!important;color:var(--ac)!important;border:1px solid var(--ac)!important;border-radius:var(--rc);padding:10px 16px}.upk .upw{margin-top:10px;padding:10px 12px;border-radius:10px;background:rgba(255,170,60,.12);line-height:1.5;font-size:13px}.upk select,.upk input[type=text]{width:100%;padding:12px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);margin-top:4px}#up_card.drop{outline:2px dashed var(--ac);outline-offset:6px;border-radius:var(--rc)}.upbar{height:6px;border-radius:3px;background:var(--soft);overflow:hidden;margin-top:12px}.upbar i{display:block;height:100%;width:0;background:var(--ac)}';document.head.appendChild(st)}
let run=0,xhr=null,busy=false;const btn=(t,fn,alt)=>{const b=el('button',alt?'alt':'',T(t));b.type='button';b.onclick=fn;return b},say=t=>{msg.textContent=t?T(t):''};
pick.onclick=()=>inp.click();inp.onchange=()=>{const f=[...inp.files];inp.value='';if(f.length)take(f)};
/*Vom großen Knopf in der Übersicht: gleich die Dateiauswahl öffnen*/
window.upPick=()=>{if(!busy)inp.click()};
card.addEventListener('dragover',e=>{e.preventDefault();card.classList.add('drop')});card.addEventListener('dragleave',()=>card.classList.remove('drop'));card.addEventListener('drop',e=>{e.preventDefault();card.classList.remove('drop');const f=[...(e.dataTransfer.files||[])];if(f.length&&!busy)take(f)});
addEventListener('beforeunload',e=>{if(xhr)e.preventDefault()});
async function take(fs){const me=++run;say('');box.textContent='';fs=fs.filter(f=>f.size>0);if(!fs.length){say('Diese Datei ist leer.');return}
 say('Sehe mir die Auswahl an …');const R=[];for(const f of fs.slice(0,40)){R.push(await look(f));if(me!==run)return}say('');
 fs=fs.map((f,i)=>R[i]?R[i].f:f);const main=R.filter(r=>!X.side.test(ext(r.f.name))&&!/checksum|sha256sum/i.test(r.f.name)),bad=R.find(r=>r.k==='secret');let k,ask=null;
 if(bad)k='secret';else if(fs.length===1){k=R[0].k;ask=R[0].ask}
 else if(main.some(r=>r.k==='yt'))k='yt';else if(fs.length<=40&&main.length&&main.every(r=>r.k==='prog'))k='prog';
 else if(fs.length<=40&&main.every(r=>['prog','git','readme'].includes(r.k))&&['git','readme'].every(x=>main.filter(r=>r.k===x).length<2)&&main.some(r=>r.k!=='prog'))k='proj';else k='many';
 const sel={me,fs,R,k,ask,first:bad||main[0]||R[0]};show(sel);
 if(fs.length===1&&['video','audio','image'].includes(k)){const m=await media(fs[0],k);if(me===run&&m){const i=$('up_info');if(i)i.append(' · '+m)}}}
/*Bekannte Projekte des Kanals und die gemerkten*/
async function projects(){const o=new Map();try{JSON.parse(localStorage.getItem('sw_projects')||'[]').forEach(p=>p&&p.project&&o.set(relKey(p.project),p.project))}catch(e){}const a=activeCh();if(a)try{(await relChan(a.claim_id)).forEach(z=>{if(!z.r.mirror&&!z.r.auto&&!o.has(relKey(z.r.project)))o.set(relKey(z.r.project),z.r.project)})}catch(e){}return[...o.values()]}
const guess=n=>{const r=relAuto({file_name:n,title:''});if(r)return r.project;return n.replace(/\.[a-z0-9]{1,10}$/i,'').split(/(?:^|[\s_.(-]+)v?\d+\.\d|[-_ .(](?:win(?:dows|32|64)?|linux|mac(?:os)?|android|x86|x64|amd64|arm\w*|setup|installer|portable)(?![a-z])/i)[0].replace(/[-_\s]+/g,' ').trim().slice(0,60)};
function show(S){box.textContent='';const c=el('div','upk'),r=S.first,k=S.k;c.id='up_kind';c.dataset.k=S.ask?'ask':k;box.appendChild(c);
 const total=S.fs.reduce((a,f)=>a+f.size,0),os=[...new Set(S.R.map(x=>x.os).filter(Boolean))].join(', '),ver=(S.R.find(x=>x.ver)||{}).ver||'';
 const t=el('div');t.append(el('span','mut',S.ask?'':T(S.own?'Ausgewählt':'Erkannt')+': '),el('b',null,S.ask?T('Was ist das?'):T(K[k][0])+(k==='prog'?(os?' · '+os:'')+(ver?' · '+T('Version')+' '+ver:''):'')));c.appendChild(t);
 const i=el('div','sm mut',S.fs.length===1?r.f.name+' · '+fmt(total):S.fs.length+' '+T('Dateien')+' · '+fmt(total));i.id='up_info';i.style.cssText='margin-top:4px;overflow-wrap:anywhere';c.appendChild(i);
 const warn=x=>{const w=el('div','upw',T(x));c.appendChild(w)};if(S.R.some(x=>x.k==='secret'))warn('Das sieht nach Schlüsseln oder einer Wallet-Datei aus. Wer sie hat, kann an dein Guthaben oder deine Zugänge. Veröffentliche sie nicht.');S.R.map(x=>x.warn).filter((x,j,a)=>x&&a.indexOf(x)===j).forEach(warn);if(S.R.some(x=>FOTO.test(ext(x.f.name)))&&k!=='many')warn('In Fotos steckt oft der Aufnahmeort. Er wird mit veröffentlicht und lässt sich nicht zurückholen.');
 const w=el('div','inl');
 if(S.ask){S.ask.forEach((x,j)=>{const b=btn(K[x][0],()=>{S.k=x;S.ask=null;S.own=true;show(S)},j>0);b.dataset.k=x;w.appendChild(b)});c.appendChild(w);return}
 let pr=null;if(k==='proj'){const u=el('div','sm');u.id='up_parts';u.style.cssText='margin-top:10px;line-height:1.7;overflow-wrap:anywhere';S.R.filter(x=>K[x.k]).forEach(x=>{const d=el('div');d.append(el('b',null,x.k==='prog'?[x.os||T('Programm'),x.cpu].filter(Boolean).join(', '):x.k==='git'?T('Quellcode'):'README'),el('span','mut',' · '+x.f.name));u.appendChild(d)});c.appendChild(u)}
 if(['prog','readme','git','proj'].includes(k)){const l=el('label','sm',T('Projekt'));l.style.cssText='display:block;margin-top:12px';pr=el('input');pr.type='text';pr.id='up_proj';pr.maxLength=60;pr.autocomplete='off';pr.setAttribute('list','up_dl');const dl=el('datalist');dl.id='up_dl';l.append(pr,dl);c.appendChild(l);const g=k==='readme'?'':guess(k==='proj'?(S.R.find(x=>x.k==='git')||S.R.find(x=>x.k==='prog')||r).f.name:r.f.name);pr.value=g;let touched=false;pr.oninput=()=>{touched=true};projects().then(P=>{P.forEach(p=>{const o=el('option');o.value=p;dl.appendChild(o)});if(touched||!pr.isConnected)return;const q=relKey(g),hit=q&&P.find(p=>relKey(p)===q)||q&&P.find(p=>relKey(p).startsWith(q)||q.startsWith(relKey(p)));if(hit)pr.value=hit;else if(k==='readme'&&P.length===1)pr.value=P[0]})}
 if(K[k][1].length){const ol=el('ol');ol.id='up_steps';K[k][1].forEach(x=>ol.appendChild(el('li',null,T(x))));c.appendChild(ol)}
 const need=()=>{const p=pr.value.replace(/\s+/g,' ').trim();if(!p){say('Gib einen Projektnamen ein');pr.focus();return''}say('');return p};
 const go=(n,fn,alt)=>{const b=btn(n,fn,alt);if(!alt)b.id='up_go';w.appendChild(b);return b};
 if(k==='yt')go('Weiter zur Übernahme',()=>hand('yt','youtube',()=>window.ytRead(S.fs)));
 else if(k==='many')go('Weiter',()=>hand('od','ordner',()=>window.odRead(S.fs)));
 else if(k==='readme')go('In den Entwurf übernehmen',async()=>{const p=need();if(!p)return;let x;try{x=new TextDecoder('utf-8',{fatal:true}).decode(await r.f.arrayBuffer())}catch(e){say('Das ist keine Textdatei (UTF-8)');return}window.rmText={p,t:x};hand('sw','software',()=>{window.swKeep(p);window.swGo('rm',p)})});
 else if(k==='prog')go('Hochladen und weiter',()=>{const p=need();if(p)upload(S,c,n=>{const m={};S.R.forEach((x,j)=>{m[n[j]]={os:x.os,cpu:x.cpu,side:X.side.test(ext(x.f.name))||/checksum|sha256sum/i.test(x.f.name)}});hand('sw','software',()=>{window.swGo('rel',p);window.swLocal(m,ver)})})});
 else if(k==='proj')go('Hochladen und weiter',async()=>{const p=need();if(!p)return;const md=S.R.find(x=>x.k==='readme'),L=S.R.filter(x=>x.k!=='readme');let x=null;if(md)try{x=new TextDecoder('utf-8',{fatal:true}).decode(await md.f.arrayBuffer())}catch(e){say('Das ist keine Textdatei (UTF-8)');return}
  upload(Object.assign({},S,{fs:L.map(y=>y.f)}),c,async n=>{/*Die README wird zum Entwurf des Projekts. Einen vorhandenen hebt der Node als frühere Fassung auf*/
   if(md)try{const q='/api/readme?project='+encodeURIComponent(p),d=await (await fetch(q)).json();if(!d.ok)throw new Error(d.error);const j=await (await fetch('/api/readme/save?project='+encodeURIComponent(p)+'&base='+(d.sha384||'')+'&keep=1',{method:'POST',body:x})).json();if(!j.ok)throw new Error(j.error)}catch(e){box.textContent='';say(e.message||'nicht erreichbar');return}
   const m={};let gf='';L.forEach((y,j)=>{if(y.k==='git')gf=n[j];else m[n[j]]={os:y.os,cpu:y.cpu,side:X.side.test(ext(y.f.name))||/checksum|sha256sum/i.test(y.f.name)}});hand('sw','software',()=>{window.swKeep(p);window.rmText=null;window.swGo('rel',p);window.swLocal(m,ver,gf)})})});
 else if(k==='git')go('Hochladen und weiter',()=>{const p=need();if(p)upload(S,c,n=>hand('sw','software',()=>{window.swKeep(p);window.swGo('gc',p);window.gcOpen(n[0])}))});
 else if(k!=='secret'){go('Hochladen und weiter',()=>upload(S,c,n=>prepare(S,c,n[0])));if(k==='video')go('Erst im Studio bearbeiten',()=>upload(S,c,n=>{done(S);window.studioOpen(n[0])},true),true).id='up_studio'}
 go('Verwerfen',()=>{run++;box.textContent='';say('')},true).id='up_no';c.appendChild(w);
 /*Falsch erkannt? Art selbst wählen*/
 const kinds=(S.fs.length>1?['many','prog','yt',...(S.R.some(x=>x.k==='git'||x.k==='readme')?['proj']:[])]:['video','audio','image','doc','prog','git','post','readme','yt','file']).filter(x=>x!==k),d=el('details','sm'),q=el('select');d.style.marginTop='12px';d.appendChild(el('summary','mut',T('Ist etwas anderes')));q.id='up_other';q.setAttribute('aria-label',T('Ist etwas anderes'));q.appendChild(el('option',null,T('Bitte wählen')));kinds.forEach(x=>{const o=el('option',null,T(K[x][0]));o.value=x;q.appendChild(o)});q.onchange=()=>{if(!K[q.value])return;S.k=q.value;S.own=true;show(S)};d.appendChild(q);c.appendChild(d)}
/*An einen anderen Bereich übergeben: crSet zeigt ihn, danach bekommt er die Auswahl*/
function hand(cp,group,fn){run++;window.crSet(cp);window.scrollTo(0,0);teil(group).then(()=>{fn();box.textContent='';say('')}).catch(()=>{})}
const done=S=>{if(S.me===run)box.textContent=''},seen=()=>s.dataset.cp==='up'&&!s.hidden;
const step=(c,n)=>{const l=c.querySelectorAll('#up_steps li');l.forEach((x,i)=>{x.className=i<n?'ok':i===n?'now':''})};
/*Dateien nacheinander auf den Node laden*/
async function upload(S,c,next){if(busy)return;busy=true;pick.disabled=true;const me=S.me,w=c.querySelector('.inl'),det=c.querySelector('details'),bar=el('div','upbar'),fill=el('i'),tx=el('div','sm mut');bar.appendChild(fill);tx.id='up_prog';tx.style.marginTop='6px';w.hidden=true;if(det)det.hidden=true;[...c.querySelectorAll('input')].forEach(x=>{x.disabled=true});step(c,0);
 const total=S.fs.reduce((a,f)=>a+f.size,0),st=btn('Abbrechen',()=>{stop=true;if(xhr)xhr.abort()},true),names=[],t0=Date.now();let sum=0,stop=false;st.style.marginTop='10px';c.append(bar,tx,st);
 const one=f=>new Promise((ok,no)=>{const x=xhr=new XMLHttpRequest();x.open('POST','/api/upload/put?name='+encodeURIComponent(f.name));x.upload.onprogress=e=>{const n=sum+e.loaded,p=Math.min(100,100*n/total),q=(Date.now()-t0)/1000,left=n>0&&q>4?q*(total-n)/n:0;fill.style.width=p+'%';tx.textContent=(p>=100?T('Der Node speichert die Datei …'):Math.floor(p)+' % · '+fmt(n)+' '+T('von')+' '+fmt(total)+(left>5?' · '+T('noch etwa')+' '+(left<90?Math.ceil(left)+' s':Math.ceil(left/60)+' min'):''))};
  x.onerror=()=>no(new Error('Verbindung abgebrochen'));x.onabort=()=>no(new Error('Abgebrochen'));x.onload=()=>{let j={};try{j=JSON.parse(x.responseText)}catch(e){}j.ok?ok(j.name):no(new Error(j.error||'Fehler'))};x.send(f)});
 let err=null;try{const j=await (await fetch('/api/upload')).json();if(j.max_bytes&&S.fs.some(f=>f.size>j.max_bytes))throw new Error(T('Die Datei ist größer als erlaubt. Die Grenze stellst du weiter unten bei „Große Dateien“ ein.'));for(const f of S.fs){if(stop)throw new Error('Abgebrochen');names.push(await one(f));sum+=f.size}}catch(e){err=e}
 xhr=null;busy=false;pick.disabled=false;upLoad();[bar,tx,st].forEach(x=>x.remove());
 if(err){w.hidden=false;if(det)det.hidden=false;[...c.querySelectorAll('input')].forEach(x=>{x.disabled=false});c.querySelectorAll('#up_steps li').forEach(x=>{x.className=''});say(err.message);if(names.length)msg.append(' '+T('Bereits geladene Dateien liegen unten bei „Dateien auf dem Node“.'));return}
 if(me!==run)return;if(!seen()){box.textContent='';say('Fertig hochgeladen. Die Datei liegt unten bei „Dateien auf dem Node“.');return}
 next(names)}
/*In Blobs zerlegen und das Formular öffnen. Bei Videos vorher sagen, wenn sie schlecht laufen würden: Danach lässt sich die Datei nicht mehr ändern*/
async function prepare(S,c,name){step(c,1);
 if(S.k==='video'){const tx=el('div','sm mut',T('Prüfe das Video …'));tx.style.marginTop='12px';c.appendChild(tx);let j=null;try{j=await (await fetch('/api/studio/info?name='+encodeURIComponent(name))).json()}catch(e){}tx.remove();if(S.me!==run)return;
  if(j&&j.ok){const ex=j.mbit>10||!/^(h264|vp8|vp9|av1)$/.test(j.v),a=[];if(j.late)a.push('Startet langsam (Inhaltsverzeichnis am Ende).');if(j.mbit>10)a.push('Braucht viel Bandbreite und kann stocken.');if(!/^(h264|vp8|vp9|av1)$/.test(j.v))a.push('Viele Browser spielen dieses Format nicht ab.');
   if(a.length&&seen()){const h=el('div','upw',a.map(T).join(' '));h.id='up_hint';const w=el('div','inl');const y=await new Promise(ok=>{w.append(btn('Im Studio beheben',()=>ok(false)),btn('Trotzdem weiter',()=>ok(true),true));c.append(h,w)});h.remove();w.remove();if(!y){done(S);window.studioOpen(name,ex);return}}}}
 const bar=el('div','upbar'),fill=el('i'),tx=el('div','sm mut');bar.appendChild(fill);tx.style.marginTop='6px';c.append(bar,tx);const fail=t=>{bar.remove();tx.remove();say(t);if(S.me===run)box.textContent=''};
 const p=await upPost('/api/upload/prepare?name='+encodeURIComponent(name)+'&del='+($('updel').checked?1:0));if(!p.ok){fail(p.error||'Fehler');return}
 for(;;){await new Promise(r=>setTimeout(r,700));let j;try{j=await (await fetch('/api/upload')).json()}catch(e){continue}if(!j.ok)continue;const x=(j.jobs||[]).find(y=>y.name===name);if(!x){fail('Die Vorbereitung ist abgebrochen. Die Datei liegt unten bei „Dateien auf dem Node“.');return}
  if(x.state==='läuft'){const q=x.total?100*x.done/x.total:0;fill.style.width=q+'%';tx.textContent=Math.floor(q)+' %';continue}
  upRender(j);if(x.state!=='fertig'){fail(x.error||'Fehler');return}
  const m=(j.mine||[]).find(y=>y.sd_hash===x.sd_hash);bar.remove();tx.remove();if(S.me!==run)return;box.textContent='';
  if((x.parts||1)>1||!m||!m.publishable||!seen()){say('Fertig vorbereitet. Weiter geht es unter „Vorbereitet“.');if(seen())window.crSet('ve');return}
  await window.pubOpen(m);{const t=$('pubtitle');if(t.value===m.name.replace(/\.[^.]+$/,'')&&/_/.test(t.value)){t.value=t.value.replace(/_+/g,' ').trim();t.dispatchEvent(new Event('input'))}}const cat=$('pubcat');if(cat&&!cat.value&&['doc','file','image'].includes(S.k)){cat.value='datei';pubTagPaint()}return}}
})();
/*OFFEN-V1: zeigt in der Creator-Übersicht, was wo noch liegt, und führt mit einem Tipp zum nächsten Schritt*/
(function(){
if(GUEST)return;const T=T0,Q={yt:['YouTube','yt'],ord:['Ordner','od'],rel:['Software','sw']};let J=null,D=[],timer=0,sig='',busy=false,at=0;
{const st=document.createElement('style');st.textContent='#cr_open:empty{display:none}#cr_open{margin:16px 0 14px}#cr_open h3{margin:0 0 4px;font-size:13px;font-weight:600;color:var(--mut);letter-spacing:0;text-transform:none}.crw{display:flex;align-items:center;gap:12px;padding:10px 0;border-top:1px solid var(--bd);min-height:52px}.crw>div{flex:1;min-width:0}.crw b{display:block;font-size:14.5px;font-weight:600;overflow-wrap:anywhere;line-height:1.35}.crw small{display:block;color:var(--mut);font-size:12.5px;line-height:1.4;margin-top:2px;overflow-wrap:anywhere}.crw button{flex:none;margin:0;background:var(--glow)!important;color:var(--ac)!important;border:1px solid var(--ac)!important;border-radius:var(--rc);padding:8px 14px;font-size:14px;min-height:40px}.crw button.alt{background:none!important;color:var(--mut)!important;border-color:var(--bd)!important}#cr_grid button i.crn,#cr_up i.crn{font-style:normal;margin-left:auto;flex:none;min-width:22px;text-align:center;padding:2px 7px;border-radius:99px;color:var(--mut);font-size:13px;font-weight:500;line-height:1.4}#cr_grid button i.crn.hot,#cr_up i.crn{background:var(--glow);color:var(--ac);font-weight:600}#cr_up i.crn{margin-left:2px;border:1px solid var(--ac)}';document.head.appendChild(st)}
const go=k=>()=>{window.crSet(k);window.scrollTo(0,0)},say=(n,a,b)=>n===1?T(a):n+' '+T(b);
/*Ein einzelnes vorbereitetes Stück gleich im Formular öffnen*/
const pub=sd=>async()=>{try{const j=await (await fetch('/api/upload')).json(),x=(j.mine||[]).find(m=>m.sd_hash===sd);if(x&&x.publishable){window.pubOpen(x);return}}catch(e){}go('ve')()};
function rows(){const R=[],j=J;if(!j)return R;const s=j.studio&&j.studio.job;
 if(j.job)R.push([j.job.name,T('wird vorbereitet')+' · '+j.job.pct+' %',null]);
 if(s&&s.state==='läuft')R.push([T('Studio')+': '+s.out,T('wird erstellt')+' · '+Math.floor(s.pct)+' %',T('Ansehen'),go('st'),1]);
 if(j.ready.n===1)R.push([j.ready.first[0].name,T('Bereit. Es fehlen nur noch Titel und Bestätigung.'),T('Veröffentlichen'),pub(j.ready.first[0].sd)]);else if(j.ready.n)R.push([j.ready.n+' '+T('Dateien sind bereit'),T('Es fehlen nur noch Titel und Bestätigung.'),T('Veröffentlichen'),go('ve')]);
 for(const k in Q){const q=j.queue[k],left=q.n-q.done;if(!left&&!q.on)continue;R.push([T(Q[k][0])+': '+q.done+' '+T('von')+' '+q.n+' '+T('veröffentlicht'),[q.on?T(q.msg||'läuft'):T('angehalten'),q.fail?q.fail+' '+T('mit Fehler'):''].filter(Boolean).join(' · '),T(q.on?'Ansehen':'Fortsetzen'),go(Q[k][1]),q.on])}
 if(j.files.n)R.push([j.files.n===1?j.files.first[0].name:j.files.n+' '+T('Dateien liegen auf dem Node'),T('Hochgeladen, aber noch nicht vorbereitet'),T('Weiter'),()=>{window.crSet('up');const c=$('uplist');if(c)c.parentNode.scrollIntoView({block:'start'})}]);
 D.forEach(d=>R.push(['README '+d.project,T(d.live?'Entwurf geändert, noch nicht veröffentlicht':'Entwurf, noch nicht veröffentlicht'),T('Weiter'),()=>{go('sw')();teil('software').then(()=>window.swGo('rm',d.project)).catch(()=>{})}]));
 if(j.old.n)R.push([j.old.n===1?j.old.first[0].name:j.old.n+' '+T('alte Einträge'),T('Aus einer älteren Version, lässt sich nicht mehr veröffentlichen'),T('Aufräumen'),go('ve'),1]);return R}
function paint(){const o=$('cr_open'),g=$('cr_grid');if(!o||!g||!J)return;const R=rows(),q=J.queue,left=k=>q[k].n-q[k].done,X=window.crN||{},N={up:J.files.n,ve:J.ready.n+J.old.n,od:left('ord'),st:J.vids||0,sw:X.sw||0,rt:left('yt')+(X.miss||0),pl:X.pl||0,pq:X.pq||0,bk:X.bk||0,km:X.km||0},hot={ve:1,od:1,rt:1,up:1};const s=JSON.stringify([R.map(r=>r.slice(0,3)),N,window.LANG]);if(s===sig&&o.children.length===(R.length?R.length+1:0))return;sig=s;
 o.textContent='';o.translate=false;if(R.length){o.appendChild(el('h3',null,T('Noch offen')));R.forEach(([a,b,t,fn,quiet])=>{const r=el('div','crw'),d=el('div');d.append(el('b',null,a),el('small',null,b));r.appendChild(d);if(t){const x=el('button',quiet?'alt':'',t);x.type='button';x.onclick=fn;r.appendChild(x)}o.appendChild(r)})}
 const mark=(b,n,h)=>{if(!b)return;let i=b.querySelector('.crn');if(!n){if(i)i.remove();return}if(!i){i=el('i','crn');b.appendChild(i)}i.textContent=n>9999?Math.floor(n/1000)+'k':String(n);i.classList.toggle('hot',!!h);i.setAttribute('aria-label',n+' '+T(h?'offen':'Einträge'))};
 mark($('cr_up'),N.up,1);for(const k in N)if(k!=='up')mark(g.querySelector('[data-k='+k+']'),N[k],hot[k])}
window.crPaint=paint;
/*Entwürfe mit der veröffentlichten Fassung vergleichen. Ist der Kanal nicht erreichbar, bleiben sie weg, statt falsch zu zählen*/
async function drafts(){const l=(J&&J.readme&&(J.readme.items||J.readme))||[],a=activeCh(),out=[];if(!Array.isArray(l))return;for(const d of l.slice(0,6)){if(!d.size)continue;try{const live=a?(await relReadmes(a.claim_id,d.project))[0]:null;if(live){const f=await (await fetch('/api/readme?project='+encodeURIComponent(d.project))).json();if(f.full===live.x.file_hash)continue}out.push({project:d.project,live:!!live})}catch(e){}}D=out;paint()}
async function load(){if(busy)return;busy=true;try{const j=await (await fetch('/api/upload/open')).json();if(j.ok){const k=JSON.stringify(j.readme);const fresh=!J||k!==JSON.stringify(J.readme)||Date.now()-at>120000;J=j;paint();if(fresh){at=Date.now();drafts()}}}catch(e){}busy=false;clearTimeout(timer);timer=setTimeout(tick,J&&(J.job||J.queue.yt.on||J.queue.ord.on||J.queue.rel.on||J.studio.job&&J.studio.job.state==='läuft')?4000:30000)}
function tick(){if(!document.hidden&&window.crHome&&window.crHome())load();else timer=setTimeout(tick,4000)}
/*Die Übersicht ruft das bei jedem Zeigen*/
window.crWork=()=>{paint();clearTimeout(timer);load()};if(window.crHome&&window.crHome())window.crWork();
})();
/*INHALTE-V1: die eigenen Einträge unter den Kacheln: mit Bild, nach Monaten, nach Format gefiltert. Zuerst die letzte bekannte Liste, dann frisch vom Wallet-Server*/
(function(){
const box=$('mclist'),tabs=$('ci_t'),num=$('ci_n'),q=$('ci_q'),card=$('mycontent');if(!box||!tabs||GUEST)return;const T=T0;/*Schon übersetzt oder Text des Nutzers: Der Übersetzer lässt es in Ruhe*/
const no=e=>{e.translate=false;return e};
/*Formate: Schlüssel, Name in den Reitern, Zeichen*/
const F=[['video','Videos','<path d="M8 5.500v13l10.500-6.500z"/>'],['audio','Musik','<path d="M9 18V6l10-2v12"/><circle cx="6.500" cy="18" r="2.500"/><circle cx="16.500" cy="16" r="2.500"/>'],['image','Bilder','<rect x="3" y="5" width="18" height="14" rx="2.500"/><circle cx="8.500" cy="10" r="1.500"/><path d="M4 17l5-4.500 3.500 3 3-2.500L20 16"/>'],['doc','Bücher','<path d="M5 4h9a3 3 0 013 3v13H8a3 3 0 01-3-3z"/><path d="M5 17a3 3 0 013-3h9"/>'],['post','Beiträge','<path d="M5 6h14M5 11h14M5 16h9"/>'],['soft','Software','<path d="M12 3l8 4.500v9L12 21l-8-4.500v-9z"/><path d="M4 7.500l8 4.500 8-4.500M12 12v9"/>'],['model','3D-Modelle','<path d="M12 4l7 12H5z"/><path d="M12 4v8M12 12l7 4M12 12l-7 4"/>'],['ai','KI-Modelle','<rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9.500 2.500v3.500M14.500 2.500v3.500M9.500 18v3.500M14.500 18v3.500M2.500 9.500H6M2.500 14.500H6M18 9.500h3.500M18 14.500h3.500"/>'],['file','Dateien','<path d="M6 3h8l4 4v14H6zM14 3v4h4"/>'],['list','Playlists','<path d="M4 6h16M4 11h16M4 16h8"/><path d="M15.500 14.500v5l4-2.500z"/>'],['rep','Reposts','<path d="M7 7h9a3 3 0 013 3v2M17 17H8a3 3 0 01-3-3v-2M9.500 4.500L7 7l2.500 2.500M14.500 19.500L17 17l-2.500-2.500"/>']];
const ICO={open:'<path d="M4 6h16M4 11h16M4 16h8"/><path d="M15.500 14.500v5l4-2.500z"/>',edit:'<path d="M4 20h4L19 9l-4-4L4 16z"/><path d="M13.500 6.500l4 4"/>',share:'<circle cx="6" cy="12" r="2.500"/><circle cx="17" cy="6" r="2.500"/><circle cx="17" cy="18" r="2.500"/><path d="M8.200 10.800l6.600-3.600M8.200 13.200l6.600 3.600"/>',stat:'<path d="M4 20h16M7 20v-7M12 20V5M17 20v-10"/>',load:'<path d="M12 4v11M7 11l5 5 5-5"/><path d="M4 20h16"/>',del:'<path d="M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13"/>'};
const svg=p=>'<svg viewBox="0 0 24 24" aria-hidden="true">'+p+'</svg>';
{const st=document.createElement('style');st.textContent='.cih{display:flex;align-items:baseline;gap:9px;margin:4px 0 6px}.cih b{font-size:20px;font-weight:600;letter-spacing:-.01em}.cih span{flex:1;color:var(--mut);font-size:14px}.cih button{align-self:center;width:44px;height:44px;margin:0 -10px 0 0!important;padding:0!important;display:grid;place-items:center;background:none!important;border:0!important;box-shadow:none;color:var(--mut)}#mycontent svg{width:20px;height:20px;fill:none;stroke:currentColor;stroke-width:1.6;stroke-linecap:round;stroke-linejoin:round}#ci_q{width:100%;padding:12px 14px;border-radius:var(--rc);border:1px solid var(--bd);background:var(--soft);color:var(--fg);font-size:15px;margin:0 0 8px}#ci_q[hidden]{display:none}#ci_t[hidden]{display:none}#ci_t{padding-top:2px;flex-wrap:nowrap;overflow-x:auto;scrollbar-width:none;margin-bottom:2px}#ci_t::-webkit-scrollbar{display:none}#ci_t .fc{flex:none}#ci_t .fc i{font-style:normal;color:var(--mut);font-size:12.5px;margin-left:5px;font-weight:400}'
 +'.cim{font-size:12.5px;color:var(--mut);margin:20px 0 2px}.cir{display:flex;gap:14px;align-items:center;padding:10px 0}.cig{flex:1;min-width:0;display:flex;gap:14px;align-items:center;text-align:left;padding:0!important;margin:0!important;background:none!important;border:0!important;box-shadow:none;color:var(--fg)!important;font-weight:400;min-height:0}.cip{position:relative;width:124px;flex:none;aspect-ratio:16/9;border-radius:11px;overflow:hidden;background:var(--soft);display:grid;place-items:center;color:var(--ac)}.cip svg{width:26px!important;height:26px!important;opacity:.85}.cip img{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;opacity:0;transition:opacity .35s}.cip img.in{opacity:1}.cip em{position:absolute;right:6px;bottom:6px;font-style:normal;font-size:11px;line-height:1.5;padding:0 6px;border-radius:5px;background:rgba(8,10,13,.82);color:#eef1f4}.cix{min-width:0;flex:1}.cix b{display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;font-size:15px;font-weight:600;line-height:1.35;overflow-wrap:anywhere}.cix small{display:block;color:var(--mut);font-size:12.5px;line-height:1.45;margin-top:3px}.cis{display:flex;align-items:center;gap:6px;font-size:12px;margin-top:4px;color:#d3a95f}.cis::before{content:"";width:6px;height:6px;border-radius:50%;background:currentColor;flex:none}.cis.no{color:#dd8781}html[data-theme=light] .cis{color:#8a5a00}html[data-theme=light] .cis.no{color:#b3372f}.cio{width:40px;height:48px;flex:none;margin:0 -8px 0 0!important;padding:0!important;background:none!important;border:0!important;box-shadow:none;color:var(--mut)!important;font-size:19px;line-height:1}'
 +'.cia{border:1px solid var(--bd);border-radius:var(--rc);background:var(--card);margin:0 0 12px;overflow:hidden}.cia div{padding:11px 14px;font-size:12.5px;line-height:1.5;color:var(--mut);border-bottom:1px solid var(--bd);overflow-wrap:anywhere}.cia button{display:flex;gap:13px;align-items:center;width:100%;min-height:48px;margin:0!important;padding:0 14px!important;background:none!important;border:0!important;border-bottom:1px solid var(--bd)!important;border-radius:0!important;box-shadow:none;color:var(--fg)!important;font-size:14.500px;font-weight:500;text-align:left}.cia button:last-child{border-bottom:0!important}.cia button.del{color:#dd8781!important}html[data-theme=light] .cia button.del{color:#b3372f!important}.ciw{color:var(--mut);font-size:13px;padding:14px 0;line-height:1.5}#ci_more{width:100%;margin:12px 0 0!important}@media(prefers-reduced-motion:reduce){.cip img{transition:none}}';document.head.appendChild(st)}
const KEY='ci:last';let S={C:[],R:[],L:[],I:{},at:0},P=[],V={},ST=null,f='',lim=30,busy=false,last=0,note='',shown=false;
try{const o=JSON.parse(localStorage.getItem(KEY)||'null');if(o&&Array.isArray(o.C)&&Array.isArray(o.R)&&o.I){S=o;S.L=S.L||[]}}catch(e){}
const save=()=>{try{const I={};S.C.slice(0,150).forEach(c=>{if(S.I[c.claim_id])I[c.claim_id]=S.I[c.claim_id]});localStorage.setItem(KEY,JSON.stringify({C:S.C.slice(0,150),R:S.R.slice(0,50),L:S.L.slice(0,50),I,at:S.at}))}catch(e){}};
/*Welches Format hat ein Eintrag? Die Angaben zur Datei gehen vor, sonst zählt die Endung*/
const cache=new Map();
function kind(c){const i=S.I[c.claim_id]||{},k=c.claim_id+(i.file_name?'+':'');if(cache.has(k))return cache.get(k);const x={file_name:i.file_name||'',title:c.title,description:c.description||'',media_type:c.media_type||''},m=x.media_type,r=relOf(x);let v;
 if(r)v='soft';else if(isTextItem(x))v='post';else if(/^video\//.test(m))v='video';else if(/^audio\//.test(m))v='audio';else if(/^image\//.test(m))v='image';else{const t=ftype(x.file_name);v={doc:'doc',model:'model',ai:'ai',image:'image',audio:'audio'}[t]||(/pdf|epub|mobi|msword|officedocument|opendocument/.test(m)?'doc':/^model\//.test(m)?'model':PC_EXE.has(pcExt(x))?'soft':t==='video'&&x.file_name&&/\./.test(x.file_name)?'video':'file')}
 cache.set(k,v);return v}
const secs=n=>{n=Math.round(n||0);if(!n)return'';const h=Math.floor(n/3600),m=Math.floor(n%3600/60),s=String(n%60).padStart(2,'0');return(h?h+':'+String(m).padStart(2,'0'):m)+':'+s};
const day=t=>{const d=new Date(t*1000),y=d.getFullYear()!==new Date().getFullYear();return d.toLocaleDateString(LOC,y?{day:'numeric',month:'long',year:'numeric'}:{day:'numeric',month:'long'})},month=t=>new Date(t*1000).toLocaleDateString(LOC,{month:'long',year:'numeric'});
const stream=c=>{const i=S.I[c.claim_id];return i&&i.sd_hash&&ST?ST.get(i.sd_hash)||null:undefined},missing=c=>{const s=stream(c);return c.height>0&&(s===null||!!s&&!s.complete)};
/*Den Eintrag so öffnen, wie es zum Format passt*/
function openIt(c,k){const i=S.I[c.claim_id];if(!i||!i.sd_hash){rToast(T('Der Eintrag ist noch nicht im Netz lesbar. Versuche es nach der Bestätigung noch einmal.'));return}
 if(k==='post')readOpen(i);else if(k==='image'){const l=list().filter(x=>kind(x)==='image').map(x=>S.I[x.claim_id]).filter(x=>x&&x.sd_hash);lbOpen(l.length?l:[i],Math.max(0,l.indexOf(i)))}else if(k==='video'||k==='audio')watch(i);else pcOpen(i)}
function list(){const v=q.value.trim().toLowerCase();return S.C.filter(c=>(!v||((c.title||'')+' '+c.name).toLowerCase().includes(v))&&(!f||kind(c)===f))}
function row(c,art){const rep=art==='rep',pl=art==='list',w=el('div'),r=no(el('div','cir')),g=el('button','cig'),k=art||kind(c),i=S.I[rep?c.of:c.claim_id]||{},p=el('div','cip'),x=el('div','cix'),title=(rep?i.title||c.name:c.title||c.name);g.type='button';p.innerHTML=svg(F.find(z=>z[0]===k)[2]);
 const src=thumbs?thumbSrc(pl?c.thumbnail:i.thumbnail):null;if(src){const im=el('img');im.alt='';im.loading='lazy';im.decoding='async';im.onload=()=>im.classList.add('in');im.onerror=()=>im.remove();im.src=src;p.appendChild(im)}
 const lab=k==='video'||k==='audio'?secs(i.duration):k==='post'||k==='image'||k==='rep'||pl?'':pcExt({file_name:i.file_name||''}).toUpperCase().slice(0,8);if(lab)p.appendChild(el('em',null,lab));
 const m=[],n=!rep&&i.sd_hash&&V[i.sd_hash]?V[i.sd_hash].t:0;if(c.fee)m.push(window.feeText(c.fee));if(n)m.push(n.toLocaleString(LOC)+' '+T(n===1?'Aufruf':'Aufrufe'));if(rep)m.push(T('Repost'));else if(pl){const z=(c.ids||'').split(',').filter(Boolean).length;m.push(z+' '+T(z===1?'Eintrag':'Einträge'))}else if(!['video','audio','post','image'].includes(k)&&c.size)m.push(fmt(c.size));if(c.release_time)m.push((c.release_time>Date.now()/1000?T('Premiere am')+' ':'')+day(c.release_time));
 x.append(el('b',null,title),el('small',null,m.join(' · ')));if(!(c.height>0))x.appendChild(el('div','cis',T(c.update?'Änderung wird bestätigt':'wird bestätigt')));else{if(c.unsigned)x.appendChild(el('div','cis no',T('Andere LBRY-Apps zeigen das ohne deinen Kanal. Einmal ändern und senden behebt es.')));if(!art&&missing(c))x.appendChild(el('div','cis no',T(stream(c)?'nicht vollständig auf deinem Node':'fehlt auf deinem Node')))}
 g.append(p,x);g.onclick=()=>pl?plShow(c):rep?(i.sd_hash?openRep(i):rToast(T('nicht erreichbar'))):openIt(c,k);
 const o=el('button','cio','⋯');o.type='button';o.setAttribute('aria-label',T('Aktionen')+': '+title);o.setAttribute('aria-expanded','false');o.onclick=()=>menu(w,o,c,i,k,art);r.append(g,o);w.appendChild(r);return w}
const openRep=i=>isTextItem(i)?readOpen(i):/^image\//.test(i.media_type||'')?lbOpen([i],0):/^(video|audio)\//.test(i.media_type||'')?watch(i):pcOpen(i);
/*Playlists öffnen und ändern sich auf ihrer eigenen Seite*/
const plShow=c=>{window.crSet('pq');window.scrollTo(0,0);$('pq_in').value=c.claim_id;$('pq_go').click();$('pq_card').scrollIntoView({behavior:'smooth',block:'start'})};
let open=null,wait=false;
/*Formulare und Meldung stehen beim Eintrag, solange er offen ist, sonst am Ende der Karte*/
function park(){['mebox','mcbox','mcdone'].forEach(id=>card.appendChild($(id)))}
function menu(w,o,c,i,k,art){const rep=art==='rep',pl=art==='list';const was=open&&open.o===o;if(open){open.a.remove();open.o.setAttribute('aria-expanded','false');open=null}mcReset();$('mcdone').textContent='';park();if(was){if(wait)paint();return}
 const a=no(el('div','cia')),info=el('div');info.append(T('Adresse')+': ',c.name,' · '+T('Einsatz')+' '+lbcS(c.bid)+(c.size?' · '+fmt(c.size):''));a.appendChild(info);
 const b=(ic,t,fn,cls)=>{const z=el('button',cls||'');z.type='button';z.innerHTML=svg(ICO[ic]);z.appendChild(el('span',null,T(t)));z.onclick=()=>fn(z);a.appendChild(z)};
 const wartet=!(c.height>0);if(wartet)a.appendChild(el('div',null,T('Ändern und Löschen geht, sobald der Eintrag bestätigt ist. Das dauert meist wenige Minuten.')));if(pl){if(!wartet)b('edit','Ändern',()=>{window.crSet('pq');window.pnEdit(c)});b('open','Öffnen',()=>plShow(c))}else if(!rep){if(!wartet)b('edit','Ändern',()=>{meOpen(c,i);w.appendChild($('mebox'));$('mebox').scrollIntoView({behavior:'smooth',block:'nearest'})});if(i.sd_hash){b('share','Teilen',()=>shareOpen({sd:i.sd_hash,title:c.title||c.name,thumb:i.thumbnail||'',claim_id:c.claim_id,size:c.size,name:c.name,chan:{id:i.channel_id||'',name:chanOfUrl(i.url)||''}}));if(missing(c))b('load','Auf den Node laden',z=>{z.disabled=true;start(i.sd_hash);rToast(T('wird geladen'))})}b('stat','Statistik',()=>{window.crSet('sx');window.scrollTo(0,0)})}
 if(!wartet)b('del','Löschen',async z=>{await mcPreview(c,z);if($('mcbox').style.display!=='none'){w.appendChild($('mcbox'));$('mcbox').scrollIntoView({behavior:'smooth',block:'nearest'})}},'del');
 w.append(a,$('mcdone'));o.setAttribute('aria-expanded','true');open={a,o};a.scrollIntoView({behavior:'smooth',block:'nearest'})}
function paint(){/*Ein offenes Formular nie wegräumen*/if(open&&open.o.isConnected){wait=true;return}wait=false;park();shown=true;
 const all=S.C.length+S.R.length+S.L.length;num.textContent=all?nf(all):'';no(tabs).textContent='';const cnt={};S.C.forEach(c=>{const k=kind(c);cnt[k]=(cnt[k]||0)+1});if(S.R.length)cnt.rep=S.R.length;if(S.L.length)cnt.list=S.L.length;const have=F.filter(x=>cnt[x[0]]);if(f&&!cnt[f])f='';tabs.hidden=have.length<2;
 [['','Alle'],...have].forEach(([k,n])=>{const l=T(n),b=el('button','fc'+(f===k?' on':''),l.charAt(0).toUpperCase()+l.slice(1));b.type='button';b.dataset.k=k;b.setAttribute('aria-pressed',String(f===k));if(k)b.appendChild(el('i',null,nf(cnt[k])));b.onclick=()=>{f=k;lim=30;closeMenu();paint()};tabs.appendChild(b)});
 $('ci_s').hidden=all<8&&!q.value;box.className='';box.textContent='';if(note)box.appendChild(no(el('div','ciw',note)));
 if(!all){if(!note)box.appendChild(el('div','ciw',T(S.at?'Noch nichts veröffentlicht oder noch nicht bestätigt.':'Lädt')+(S.at?'':' …')));return}
 const L=f==='rep'||f==='list'?[]:list().slice().sort((a,b)=>(b.height>0?0:1)-(a.height>0?0:1)||(b.release_time||0)-(a.release_time||0)||b.height-a.height),v=q.value.trim().toLowerCase(),Q=f&&f!=='list'?[]:S.L.filter(c=>!v||(c.title+' '+c.name).toLowerCase().includes(v)),R=f&&f!=='rep'?[]:S.R.filter(c=>!v||(c.name+' '+((S.I[c.of]||{}).title||'')).toLowerCase().includes(v));let mo='';
 L.slice(0,lim).forEach(c=>{const m=c.release_time?month(c.release_time):T('Ohne Datum');if(m!==mo){mo=m;box.appendChild(no(el('div','cim',m)))}box.appendChild(row(c))});
 if(L.length>lim){const b=el('button','alt',T('Mehr zeigen')+' ('+nf(L.length-lim)+')');b.type='button';b.id='ci_more';b.onclick=()=>{lim+=30;closeMenu();paint()};box.appendChild(b)}
 else{if(Q.length){if(!f)box.appendChild(no(el('div','cim',T('Playlists'))));Q.forEach(c=>box.appendChild(row(c,'list')))}if(R.length){if(!f)box.appendChild(no(el('div','cim',T('Reposts'))));R.forEach(c=>box.appendChild(row(c,'rep')))}}
 if(!L.length&&!R.length&&!Q.length)box.appendChild(el('div','ciw',T('Nichts gefunden.')))}
function closeMenu(){if(open){open.a.remove();open=null}mcReset();$('mcdone').textContent='';park()}
/*Bild, Dateiname, Länge und SD-Hash holen, je Eintrag nur einmal. Geänderte Einträge haben eine neue Transaktion*/
async function fill(){const w=[...S.C.map(c=>[c.claim_id,c.txid]),...S.R.map(c=>[c.of,c.txid])].filter(([id,t])=>id&&(!S.I[id]||S.I[id]._t!==t||S.I[id]._p&&!P.some(x=>x.claim_id===id))).slice(0,300);for(let i=0;i<w.length;i+=30){const p=w.slice(i,i+30),j=await (await fetch('/api/claims?ids='+p.map(x=>x[0]).join(','))).json();if(!j.ok)throw 0;(j.items||[]).forEach(x=>{const t=p.find(z=>z[0]===x.claim_id);if(t)S.I[x.claim_id]={claim_id:x.claim_id,name:x.name,title:x.title,url:x.url,channel_id:x.channel_id,sd_hash:(x.sd_hash||'').toLowerCase(),file_name:x.file_name,size:x.size,media_type:x.media_type,duration:x.duration,thumbnail:x.thumbnail,description:String(x.description||'').slice(0,1500),release_time:x.release_time,fee:x.fee,_t:t[1]}});cache.clear();paint()}}
/*Zahlen für die Kacheln darüber*/
function counts(){const p=new Set();S.C.forEach(c=>{if(kind(c)==='soft'){const r=relOf({file_name:(S.I[c.claim_id]||{}).file_name||'',title:c.title,description:c.description||''});if(r&&!r.mirror)p.add(relKey(r.project))}});try{JSON.parse(localStorage.getItem('sw_projects')||'[]').forEach(x=>x&&x.project&&p.add(relKey(x.project)))}catch(e){}
 let notes=0;try{notes=JSON.parse(localStorage.getItem('plan')||'[]').length}catch(e){}const now=Date.now()/1000;
 Object.assign(window.crN=window.crN||{},{sw:p.size,pl:notes+S.C.filter(c=>c.release_time>now).length,bk:S.C.length,miss:S.C.filter(missing).length,km:+lsGet('kmn','0')||0});if(window.crPaint)window.crPaint()}
async function comments(){if(Date.now()-(+lsGet('kmat','0')||0)<216e5||!S.C.length)return;lsSet('kmat',String(Date.now()));let n=0,ok=0;for(const c of S.C.slice(0,25)){if(document.hidden)return;try{const j=await (await fetch('/api/comments?claim_id='+c.claim_id+'&page=1')).json();if(j.ok){ok++;n+=(j.items||[]).length}}catch(e){}}if(ok){lsSet('kmn',String(n));counts()}}
const stale=e=>{e=T(e);e=e.charAt(0).toUpperCase()+e.slice(1);return S.C.length?T('Stand von')+' '+new Date(S.at).toLocaleString(LOC,{dateStyle:'short',timeStyle:'short'})+'. '+e:e};
/*Gerade gesendet, noch nicht bestätigt: Die Angaben kennt der Node aus der eigenen Transaktion*/
function take(j){const rep=x=>!!x.of,pl=x=>!!x.list;P=j.pending||[];const neu=new Set(P.map(x=>x.claim_id));S.L=[...P.filter(pl),...(j.lists||[]).filter(c=>!neu.has(c.claim_id))];S.C=[...P.filter(x=>!rep(x)&&!pl(x)),...(j.claims||[]).filter(c=>!neu.has(c.claim_id))];S.R=[...P.filter(rep),...(j.reposts||[]).filter(c=>!neu.has(c.claim_id))];
 P.forEach(x=>{if(rep(x)||pl(x))return;const old=S.I[x.claim_id]||{};S.I[x.claim_id]={claim_id:x.claim_id,name:x.name,title:x.title,url:old.url||'lbry://'+x.name+'#'+x.claim_id,channel_id:x.channel_id,sd_hash:x.sd_hash.toLowerCase(),file_name:x.file_name,size:x.size,media_type:x.media_type,duration:x.duration||old.duration||0,thumbnail:x.thumbnail,description:x.description.slice(0,1500),release_time:x.release_time,fee:x.fee,_t:x.txid,_p:1}})}
let again=0,tries=0;const here=()=>!document.hidden&&tabNow==='upload'&&window.crCur&&crCur()==='pub';
window.ciLoad=async force=>{clearTimeout(again);if(!shown||!box.children.length)paint();counts();if(busy||!force&&Date.now()-last<10000)return;busy=true;
 const loc=(async()=>{try{const x=await (await fetch('/api/streams')).json();if(Array.isArray(x))ST=new Map(x.map(s=>[String(s.sd||'').toLowerCase(),s]))}catch(e){}try{const v=await (await fetch('/api/views')).json();if(v.ok)V=v.items||{}}catch(e){}try{const l=await (await fetch('/api/lists')).json(),a=l.lists||l;if(Array.isArray(a)){window.crN=window.crN||{};window.crN.pq=a.filter(z=>z.id!=='later').length}}catch(e){}paint();counts()})();
 try{const j=await (await fetch('/api/claims/mine?quick=1')).json();if(!j.ok){if(/^Es gibt noch kein Wallet/.test(j.error||'')){S={C:[],R:[],L:[],I:{},at:0};save()}note=stale(j.error||'Fehler')}
  else{take(j);S.at=Date.now()-(j.age||0)*1000;note=j.note?stale(j.note):'';/*Alter Stand oder etwas Unbestätigtes: bald noch einmal nachsehen, solange die Seite offen ist*/tries=j.stale?tries+1:0;if(j.stale||P.length)again=setTimeout(()=>{if(here())window.ciLoad(true)},j.stale?Math.min(8000*2**(tries-1),300000):50000);last=Date.now();cache.clear();paint();try{await fill()}catch(e){}save();await loc}}
 catch(e){note=stale('nicht erreichbar')}
 busy=false;paint();counts();comments()};
$('ci_s').onclick=()=>{q.hidden=!q.hidden;$('ci_s').setAttribute('aria-expanded',String(!q.hidden));if(q.hidden){q.value='';closeMenu();paint()}else q.focus()};q.oninput=()=>{lim=30;closeMenu();paint()};
if(tabNow==='upload'&&window.crCur&&crCur()==='pub')window.ciLoad();
})();
/*KARTEN SOFTWARE UND ORDNER: Platzhalter im Creator-Bereich, der Rest (24j, 24k) lädt erst beim Öffnen*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet||GUEST)return;
[['sw','Software','software',()=>window.swShow()],['od','Ordner','ordner',()=>window.odShow()]].forEach(([k,name,group,show])=>{
 const c=document.createElement('div');c.className='card';c.id=k+'_card';c.dataset.cpc=k;c.innerHTML='<h2>'+name+'</h2><div id="'+k+'_body"></div>';s.appendChild(c);
 const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k=k;b.textContent=name;b.onclick=()=>window.crSet(k);bar.appendChild(b);
 const cs=window.crSet;window.crSet=function(x){const r=cs.apply(this,arguments);if(x===k)teil(group).then(show).catch(()=>{});return r};
 if(s.dataset.cp===k)teil(group).then(show).catch(()=>{})});
})();
