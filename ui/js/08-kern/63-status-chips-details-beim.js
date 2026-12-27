/* ---- Status-Chips: Details beim Aufklappen ---- */
function ldKV(k,v){return '<div class="kv"><span>'+k+'</span><b>'+v+'</b></div>'}
function ldBars(h){const mx=Math.max(1,...h.map(x=>x[0]));return '<div class="bars">'+h.map((x,i)=>'<i class="'+(x[0]?'':'z')+'" style="height:'+Math.max(6,Math.round(100*x[0]/mx))+'%" title="vor '+(h.length-i-1)+' h: '+x[0]+' Blobs, '+fmt(x[1])+'"></i>').join('')+'</div><div style="display:flex;justify-content:space-between;font-size:11px"><span>vor 24 h</span><span>jetzt</span></div>'}
async function ldPaint(){const s=cur;if(!s)return;const t=s.traffic||{},r=s.reach||{};let ring=null;
 const o1=$('lights').querySelector('#d1').closest('.light').classList.contains('open'),o3=$('d3').closest('.light').classList.contains('open');
 if(o1){try{const j=await (await fetch('/api/ring')).json();if(j&&j.ok)ring=j}catch(e){}}
 // 1 DHT
 {let h='';const tr=ring&&ring.traffic||[],inn=tr.filter(q=>q[2]).length,out=tr.length-inn;
  h+=ldKV('Kontakte in deiner Tabelle','<strong>'+nf(s.dht_contacts||0)+'</strong>');
  if(s.netsize!=null)h+=ldKV('Geschätzt aktive Nodes im Netz','≈ '+nf(s.netsize));
  if(s.uptime!=null)h+=ldKV('Läuft seit',fmtUp(s.uptime));
  if(ring){h+=ldKV('Letzte 20 s',inn+' Anfragen an dich · '+out+' von dir');
   const g=ring.gnodes||[];if(g.length){const cnt={};g.forEach(q=>{const k=regOf(q[0],q[1]);cnt[k]=(cnt[k]||0)+1});h+=ldKV('Regionen',Object.entries(cnt).sort((a,b)=>b[1]-a[1]).map(e=>e[0]+' '+e[1]).join(' · '))}}
  if(!s.dht_running)h+='<div class="hint">Der DHT-Teil ist aus. Ohne ihn findet dich niemand und du findest niemanden.</div>';
  else if((s.dht_contacts||0)<5)h+='<div class="hint'+(s.dht_contacts?'':' bad')+'">'+(s.dht_contacts?'Wenig Kontakte. Das ist kurz nach dem Start normal, dein Node erkundet das Netz noch.':'Keine Kontakte. Prüfe die Internetverbindung und dht_seeds.txt.')+'</div>';
  h+='<span class="lbtn" id="ldglobe">Auf dem Globus zeigen</span>';$('ld1').innerHTML=h;const gb=$('ldglobe');if(gb)gb.onclick=e=>{e.stopPropagation();$('ringw').click()}}
 // 2 Erreichbarkeit
 {let h='';const st=r.state;
  h+=ldKV('Status',{ok:'Auffindbar',fehlt:'Nicht auffindbar',aus:'Sichtbarkeit aus',keine_sd:'Nichts anzubieten',bruecke:'Über die Brücke',suche:'Sucht eine Brücke',zu:'Nicht erreichbar'}[st]||'Prüfung läuft');
  h+=ldKV('TCP-Port',String(s.tcp_port||'?'));
  if(r.ago!=null&&r.ago>=0)h+=ldKV('Zuletzt geprüft',ago(r.ago));
  if(t.last_delivery_ago>=0)h+=ldKV('Letzter Abruf',ago(t.last_delivery_ago));
  if(r.detail)h+='<div style="margin-top:4px">'+String(r.detail).replace(/[<>&]/g,c=>({'<':'&lt;','>':'&gt;','&':'&amp;'})[c])+'</div>';
  if(st==='fehlt')h+='<div class="hint bad">'+(t.last_delivery_ago>=0&&t.last_delivery_ago<86400?'Dein Port ist offen, von außen kam vor Kurzem jemand durch.':'Prüfe, ob der Port in der Firewall und im Router offen ist (TCP und UDP).')+'</div><div class="hint">Zurzeit zeigen andere Nodes deine Einträge nicht her, deshalb findet man dich schwer. Dein Node trägt sie laufend neu ein.</div>';
  else if(st==='aus')h+='<div class="hint">Du bist unsichtbar. Du kannst Inhalte holen, aber andere können dich nicht finden. Einstellbar unter Einstellungen.</div>';
  else if(st==='keine_sd')h+='<div class="hint">Es gibt noch nichts, das dein Node anbieten könnte. Lade etwas herunter oder hoch, dann startet die Prüfung.</div>';
  else if(st==='bruecke')h+='<div class="hint">LBRY-Apps bekommen deine Videos über die Brücke. Ein offener Port ist dafür nicht nötig.</div>';
  else if(st==='mesh')h+=s.way&&s.way.giving==='share'?'<div class="hint">Andere LBRY Oxide laden direkt bei dir, ein offener Port ist dafür nicht nötig. Ausschalten kannst du das unter „Mitmachen“.</div>':'<div class="hint">Andere LBRY Oxide laden direkt bei dir, ein offener Port ist dafür nicht nötig. Für die übrigen LBRY-Apps sucht dein Node noch eine Brücke.</div>';
  else if(st==='suche')h+='<div class="hint">Dein Node sucht eine Brücke. Bis eine verbunden ist, kann niemand bei dir laden.</div>';
  else if(st==='zu')h+='<div class="hint bad">Von außen kommt niemand zu dir durch, deshalb trägt sich dein Node nicht als Anbieter ein. Öffne den Port am Router oder wähle unter „Netz“ die Rolle „Seeder“, dann geht es auch ohne.</div>';
  else if(st!=='ok'&&st!=='prueft')h+='<div class="hint">Die Prüfung startet, sobald dein Node zum ersten Mal etwas angekündigt hat. Das dauert meist wenige Minuten.</div>';
  $('ld2').innerHTML=h}
 // 3 Abrufe
 {let h='';const hrs=t.hours||[],dy=t.day;
  h+=ldKV('Letzte 24 h',nf(dy.blobs)+' Blobs · '+fmt(dy.bytes));
  h+=ldKV('Verbindungen mit Anfrage',nf(dy.peers));
  h+=ldKV('Ausgeliefert insgesamt',nf(dy.all_blobs)+' Blobs · '+fmt(dy.all_bytes));
  if(t.last_delivery_ago>=0)h+=ldKV('Letzter Abruf',ago(t.last_delivery_ago));
  if(hrs.length>1)h+=ldBars(hrs);
  if(!dy.all_blobs)h+='<div class="hint">Noch nichts ausgeliefert. Mögliche Gründe: Node ist neu, die Blobs sind noch nicht angekündigt (dauert Stunden), oder dein Speicher enthält nichts, das gerade jemand sucht.'+(dy.scanner?' Es gab '+nf(dy.scanner)+' Verbindungen ohne Anfrage (Scanner/Tests).':'')+'</div>';
  else if(!(t.last_delivery_ago>=0&&t.last_delivery_ago<3600))h+='<div class="hint">Seit über einer Stunde kein Abruf. Bei wenig Inhalt ist das normal, mehr Blobs im Speicher erhöhen die Chance.</div>';
  $('ld3').innerHTML=h}
}
document.querySelectorAll('.light').forEach(l=>l.addEventListener('click',()=>setTimeout(ldPaint,0)));
setInterval(()=>{if(!document.hidden&&document.querySelector('.light.open'))ldPaint()},5000);
document.querySelectorAll('.light').forEach(l=>l.onclick=()=>{l.classList.toggle('open');if(l.id==='lt4'&&l.classList.contains('open'))net4()});
if(!GUEST){loadChannels();loadPublished();
load();loadStreams();loadSubs();wstate();setInterval(qi(wstate),5000);setInterval(qi(loadSubs),8000);setInterval(qi(load),3000);setInterval(qi(loadStreams),6000)}
if(GUEST){modeInit=true;setFeedMode('disc',false)}
inviteOpen();
