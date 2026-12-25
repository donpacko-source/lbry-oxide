/*CREATOR-V3*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet)return;
const $=id=>document.getElementById(id);
const tr=x=>(window.tr?window.tr(x):x);
const V={"ok_t": "Von außen erreichbar", "ok_1": "Dein Anschluss ist von außen erreichbar. Du kannst direkt von zuhause anbieten und brauchst keinen VPS. Weiter mit Schritt 4.", "sv_t": "Dieser Node läuft auf einem Server", "sv_1": "Er läuft selbst als Brücke und hat eine öffentliche Adresse. Du brauchst keine Portfreigabe und keinen zweiten VPS.", "sv_2": "Die Schritte unten gelten für Creator, die von zuhause anbieten. Sie tragen die Brücken-ID dieses Nodes bei sich ein.", "w_t": "Prüfung läuft …", "w_1": "Der Node fragt deinen Router. Das dauert einen Moment.", "n_t": "Nicht erreichbar", "n_0": "Von außen kommt niemand zu dir.", "n_1": "Weder der Router noch die Prüfung über eine Brücke konnten eine Freigabe bestätigen.", "n_2": "Dein Anbieter teilt die öffentliche Adresse mit anderen (CGNAT oder DS-Lite). Eine Portfreigabe hilft hier nicht.", "n_3": "Der Router hat die Freigabe abgelehnt.", "n_4": "Der Router lässt keine Freigabe per Programm zu oder wurde nicht gefunden.", "n_5": "Router oder Firewall blockiert den Port.", "n_9": "Nimm den Weg über deinen eigenen VPS (Schritte 2 und 3).", "u_t": "Prüfung hier nicht möglich", "u_1": "Dieses Gerät kann die Erreichbarkeit nicht selbst messen (zum Beispiel am Handy). Wenn du am Router keine Freigabe einrichten kannst, nimm den Weg über den VPS.", "s_br": "Brücke:", "s_c": "mit der Brücke verbunden", "s_v": "verbinde …", "s_srv": "Dieser Node läuft selbst als Brücke", "s_off": "aus", "s_sp": "Speicher:", "s_miss": "nicht erreichbar, Laufwerk prüfen", "s_id": "Eigene ID", "s_blobs": "Blobs", "s_seed": "Seeder verbunden"};
const c=document.createElement('div');c.className='card';c.id='rt_card';c.dataset.cpc='rt';
c.innerHTML="<h2>Inhalte von Odysee sichern</h2><div class=\"sm mut\" style=\"margin-top:6px\">Ein Video bleibt nur im Netz, solange jemand es anbietet. Wenn Odysee wegfällt, tragen die Nodes der Creator selbst. So bringst du deinen Kanal zuverlässig ins Netz, ohne öffentliche Brücken und ohne fremde Server.</div><div id=\"rt_chk\" class=\"rt-box\"></div><div id=\"rt_st\" class=\"sm\" style=\"margin-top:8px\"></div><div class='rt-dg'><div class='sm' style='font-weight:600'>So kommt dein Pi mit Speicher ins Netz</div><div class='rt-nd'><b>Raspberry Pi mit Speicher</b><small>Seeder zu Hause, USB-Platte oder SSD</small></div><div class='rt-ar'>baut die Verbindung selbst nach außen auf (iroh)</div><div class='rt-nd'><b>VPS oder Heim-Anschluss mit Portfreigabe</b><small>Brücke, nur eine Tür, speichert nichts</small></div><div class='rt-ar'>holt Blobs nur bei Bedarf</div><div class='rt-nd'><b>LBRY-Apps und Zuschauer</b><small>finden deine Videos wie gewohnt</small></div><div class='inl' style='margin-top:8px'><button type='button' class='alt' data-rt='br'>Zur iroh-Karte</button></div></div><details class='mdet' style='margin-top:10px'><summary class='sm'><b>Wie komme ich an meinen Schlüssel von Odysee?</b></summary><div class='sm mut' style='margin-top:6px;line-height:1.6'>Die Odysee-App bietet keinen Schlüssel-Export. Ob die Anmeldung in der LBRY-Desktop-App mit derselben E-Mail dein Konto lädt, ist nicht bestätigt. Neuere Konten mit Wander haben eine Wiederherstellungsphrase, sichere sie. Ohne Schlüssel kannst du den Kanal nicht übernehmen, deine Videos bleiben aber im Netz, solange jemand sie anbietet. Alles Weitere klärt der Odysee-Support. Bewahre Schlüssel und Phrase nur auf deinem eigenen Gerät auf.</div></details><ol class=\"rt-steps\"><li><b>Prüfen, ob du einen VPS brauchst</b><div class=\"sm mut\">Die Prüfung oben läuft automatisch. Steht dort „Von außen erreichbar“, kannst du direkt von zuhause anbieten und gleich zu Schritt 4 springen. Sonst brauchst du Schritt 2 und 3.</div></li><li><b>Eigenen VPS einrichten (nur ohne Portfreigabe)</b><div class=\"sm mut\">Miete einen kleinen Linux-Server (Debian oder Ubuntu) mit öffentlicher IPv4-Adresse. Er leitet nur Verbindungen weiter, dein Speicher bleibt zuhause. Installiere dort den Node und öffne in der Firewall den UDP-Port 7843 sowie die Ports, die dir die Brücken-Karte nennt. Öffne die Oberfläche des VPS nur per SSH-Tunnel, nie offen im Internet. Wähle im Reiter „iroh“ die Rolle „Brücke“ und stelle unter „Brücke“ den Zugang auf „Nur Eingeladene“, dann nutzt nur dein Heim-Node die Brücke. Kopiere dort deine Brücken-ID.</div><div class=\"inl\" style=\"margin-top:6px\"><button type=\"button\" class=\"alt\" data-rt=\"br\">Zur iroh-Karte</button></div></li><li><b>Node zuhause installieren (PC oder Pi)</b><div class=\"sm mut\">Installiere denselben Node auf deinem PC oder Pi und wähle im Reiter „iroh“ die Rolle „Seeder“. Trage unter der Szene bei „Fest eintragen“ die Brücken-ID deines VPS ein. Sobald die Szene eine Verbindung zeigt, erreicht dich das Netz auch hinter Mobilfunk, CGNAT oder einem Router ohne Freigabe. Kopiere deine „Seeder-ID“ und trage sie beim VPS unter „Nur Eingeladene“ ein.</div><div class=\"inl\" style=\"margin-top:6px\"><button type=\"button\" class=\"alt\" data-rt=\"br\">Zur iroh-Karte</button></div></li><li><b>Speicher anschließen</b><div class=\"sm mut\">Schließe eine USB-Platte oder SSD an den PC oder Pi an und binde sie unter „Node → Speicher → Externe Speicher“ ein. Plane Platz ein: Ein durchschnittliches Video ist etwa 216 MB groß, 1 TB reicht für rund 4.600 davon.</div><div class=\"inl\" style=\"margin-top:6px\"><button type=\"button\" class=\"alt\" data-rt=\"sp\">Zum Speicher</button></div></li><li><b>Inhalte bereitstellen</b><div class=\"sm mut\">Veröffentliche neue Videos über „Hochladen“ und „Veröffentlichen“. Für bestehende Videos deines Kanals öffne das Kanalmenü und wähle „Alle Videos laden“, lass die Sichtbarkeit an und den Node laufen. Jedes Video, das du vollständig hast und anbietest, bleibt im Netz.</div></li></ol><div class=\"sm mut\" style=\"margin-top:8px\">Bis die Veröffentlichung steht, bekommst du das Programm und die Anleitung für den VPS im LBRY-Discord. Rechtliches zur Brücke (Sitzungsprotokoll, Haftung) findest du bei „Brücke“. Das ist keine Rechtsberatung.</div>";
s.appendChild(c);
const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k='rt';b.textContent=tr("Inhalte von Odysee sichern");b.onclick=()=>window.crSet('rt');bar.appendChild(b);
c.querySelectorAll('[data-rt]').forEach(x=>x.onclick=()=>{
 if(x.dataset.rt==='br'){showTab('netz');const t=document.querySelector('#ntb_netz .fc[data-k=br]');if(t)t.click()}
 else showTab('speicher');
 window.scrollTo(0,0)});
function paintChk(kind,title,parts){const e=$('rt_chk');e.className='rt-box rt-'+kind;e.textContent='';
 const h=document.createElement('b');h.textContent=title;e.appendChild(h);
 parts.forEach(p=>{const d=document.createElement('div');d.className='sm';d.style.marginTop='4px';d.textContent=p;e.appendChild(d)})}
function sp(box,txt,mono){const x=document.createElement('span');x.textContent=txt;if(mono)x.style.fontFamily='monospace';box.appendChild(x);return x}
let busy=false;
async function chk(){if(busy||!$('rt_chk'))return;busy=true;
 try{
  let pm=null,st=null,vo=null;
  try{pm=await (await fetch('/api/portmap')).json()}catch(e){}
  try{st=await (await fetch('/api/bridge')).json()}catch(e){}
  try{vo=await (await fetch('/api/volumes')).json()}catch(e){}
  const reach=st&&st.reach;
  const okDirect=(reach&&reach.ok===true)||(pm&&(pm.v4==='ok'||pm.v6==='ok'));
  if(st&&st.mode==='serve')paintChk('ok',V.sv_t,[V.sv_1,V.sv_2]);
  else if(okDirect)paintChk('ok',V.ok_t,[V.ok_1]);
  else if(pm&&(pm.v4==='suche'||pm.v6==='suche'))paintChk('wait',V.w_t,[V.w_1]);
  else if(pm||reach){
   let why=V.n_1;
   if(pm&&(pm.ext_kind==='cgnat'||pm.ext_kind==='dslite'))why=V.n_2;
   else if(pm&&pm.v4==='abgelehnt')why=V.n_3;
   else if(pm&&pm.v4==='kein_router')why=V.n_4;
   else if(reach&&reach.why==='zu')why=V.n_5;
   paintChk('no',V.n_t,[V.n_0,why,V.n_9])}
  else paintChk('unk',V.u_t,[V.u_1]);
  const box=$('rt_st'),n=document.createDocumentFragment();
  const add=(t,mono)=>sp(n,t,mono);
  const gap=()=>add('   ·   ');
  add(V.s_br);add(' ');
  if(st&&st.mode==='seed'){add(st.connected?V.s_c:V.s_v);if(st.id){add(' · ');add(V.s_id);add(' ');add(st.id.slice(0,16)+'…',1)}}
  else if(st&&st.mode==='serve'){add(V.s_srv);add(' · ');add(String(st.seeders||0));add(' ');add(V.s_seed)}
  else add(V.s_off);
  if(vo&&vo.ok&&vo.current){const cu=vo.current;gap();add(V.s_sp);add(' ');
   if(cu.missing)add(V.s_miss);else{add(cu.path||'blobs',1);add(' · ');add(String(cu.files||0));add(' ');add(V.s_blobs)}}
  box.textContent='';box.appendChild(n);
 }finally{busy=false}}
const cs=window.crSet;
window.crSet=function(k,load){const r=cs.apply(this,arguments);if(k==='rt')chk();return r};
setInterval(()=>{if(document.hidden||s.hidden||s.dataset.cp!=='rt')return;chk()},15000);
})();
