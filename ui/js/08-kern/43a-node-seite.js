/* ---- Node-Seite: oben ein Satz, ob alles läuft, darunter eine Zeile je Thema. Einzelheiten klappen an Ort und Stelle auf ---- */
var NODEON=true;
const npN=n=>Number(n||0).toLocaleString(LOC);
/*Kurze Größen für die Zeilen: „343 GB“ statt „342,90 GB“, „343 von 500 GB“ statt zweimal GB*/
const npSz=b=>{const u=['B','KB','MB','GB','TB'];let i=0;while(b>=1000&&i<4){b/=1024;i++}const t=!i||b>=100?String(Math.round(b)):b.toFixed(b>=10?1:2).replace(/\.?0+$/,'');return t.replace('.',DEC)+' '+u[i]};
const npOf=(a,b)=>{const x=npSz(a),y=npSz(b);return(x.split(' ')[1]===y.split(' ')[1]?x.split(' ')[0]:x)+' von '+y};
const npIc=(id,c)=>{$(id).querySelector('.noi').className='noi '+c};
/*Der Satz oben. Stimmt etwas nicht, steht dort der Grund*/
function nodeHead(){const s=cur;if(!s||!s.rr)return;const r=s.rr,up='Läuft seit '+fmtUp(s.uptime);
 let t='Alles in Ordnung',x=up,c='';
 if(!NODEON){t='Node ist aus';x='Er nimmt keine Verbindungen an und kündigt nichts an. Die Oberfläche bleibt erreichbar.';c='off'}
 /*Die ersten zwei Minuten hat jeder Node noch kaum Kontakte*/
 else if(s.uptime<120&&(!s.dht_running||s.dht_contacts<5)){t='Node startet …';if(s.dht_contacts)x=s.dht_contacts+' Kontakte, Netz wird noch erkundet'}
 else if(!s.dht_running){t='DHT aus';c='warn'}
 else if(!s.dht_contacts){t='Keine Verbindung zum Netz';x='Dein Node findet gerade keinen anderen Node. Prüfe die Internetverbindung.';c='bad'}
 else if(s.dht_contacts<5){t='Verbindet sich noch';x=s.dht_contacts+' Kontakte, Netz wird noch erkundet';c='warn'}
 else if(r.state==='bruecke')x=up+', erreichbar über eine Brücke';
 else if(r.state==='mesh')x=up+', erreichbar ohne offenen Port';
 else if(r.state==='suche'){t='Noch keine Brücke verbunden';x='Bis dahin kann niemand bei dir laden, dein Node sucht weiter';c='warn'}
 else if(r.state!=='handy'&&(!s.visible||r.state==='aus')){t='Läuft, bietet nichts an';x='Sichtbarkeit ist aus, es wird nichts angekündigt'}
 else if(r.state==='zu'){t='Von außen nicht erreichbar';x='Dein Node gibt nichts ab. Port '+s.tcp_port+' öffnen oder unter „Netz“ die Rolle „Seeder“ wählen';c='bad'}
 else if(r.state==='fehlt'){t='Nicht auffindbar';x=r.detail;c='bad'}
 else if(r.state==='keine_sd')t='Noch nichts anzubieten';
 else if(r.state==='ok')x=up+(s.way&&s.way.reach==='unknown'?', im Netz eingetragen':', von außen erreichbar');
 else if(r.state!=='handy')t='Erreichbarkeit wird geprüft';
 if(!c&&lastRes&&lastRes.disk_warning){t='Speicher prüfen';x='Das Speicher-Limit passt nicht auf die Platte.';c='warn'}
 $('n_state').textContent=t;$('n_state').className=c;$('n_sub').textContent=x}
/*Die Zeilen, nach jedem Status*/
function nodePaint(){const s=cur;if(!s||!s.rr)return;const r=s.rr,t=s.traffic,dy=t.day,a=s.announce,rf=s.reflector||{},dot=(id,c)=>{$(id).className='nd '+c},unk=s.way&&s.way.reach==='unknown';
 const rc=r.state==='ok'&&!unk||r.state==='bruecke'||r.state==='mesh'||r.state==='handy'?'ok':r.state==='fehlt'||r.state==='zu'?'bad':'warn',
  rt=r.state==='ok'?(unk?'eingetragen, ungeprüft':'von außen ok'):r.state==='bruecke'?'über die Brücke':r.state==='mesh'?'ohne offenen Port':r.state==='suche'?'sucht eine Brücke':r.state==='fehlt'?'nicht auffindbar':r.state==='zu'?'nicht erreichbar':r.state==='aus'?'unsichtbar':'wird geprüft';
 $('no_ret').textContent=r.state==='handy'?'Verbunden':rc==='ok'?'Erreichbar':'Erreichbarkeit';
 $('no_res').textContent=(r.state==='handy'?'':rt+', ')+npN(s.dht_contacts)+' Kontakte';npIc('no_re',s.dht_running?rc:'warn');
 dot('nd_dht',s.dht_running?'ok':'bad');$('nv_dht').textContent=s.dht_running?(s.dht_contacts>=5?'verbunden':s.dht_contacts>0?'schwach':'keine Kontakte'):'aus';$('nw_c').textContent=npN(s.dht_contacts);
 dot('nd_blob',rc);$('ns_blob').textContent='TCP '+s.tcp_port;$('nv_blob').textContent=rt;
 dot('nd_refl',rf.listening?'ok':'warn');$('ns_refl').textContent=rf.port?'TCP '+rf.port:'';
 $('nv_refl').textContent=rf.listening?(rf.quota_bytes?npOf(rf.used_bytes,rf.quota_bytes):'bereit'):'nicht aktiv';
 $('no_outv').textContent=npSz(dy.bytes);
 $('no_outs').textContent=dy.blobs?npN(dy.blobs)+' Blobs in 24 Std, '+npN(dy.peers)+' Anfragen':t.last_delivery_ago>=0?'in 24 Std nichts, zuletzt '+ago(t.last_delivery_ago):'noch nichts abgeholt';
 $('t_blobs').textContent=npN(dy.blobs);$('t_bytes').textContent=fmt(dy.bytes);$('nw_p').textContent=npN(dy.peers);nodeOut();
 const pc=s.limit_bytes>0?Math.round(100*s.used_bytes/s.limit_bytes):-1,of=pc<0?npSz(s.used_bytes):npOf(s.used_bytes,s.limit_bytes);
 $('no_stv').textContent=pc<0?'':pc+' %';$('fill').style.width=Math.max(0,Math.min(100,pc))+'%';
 $('n_stor').textContent=of+(pc<0?'':' · '+pc+' % voll');$('n_blobs').textContent=npN(s.blobs);
 const dw=lastRes&&lastRes.disk_warning;$('no_sts').textContent=dw?'Limit passt nicht auf die Platte':of+', '+npN(s.blobs)+' Blobs';npIc('no_st',dw?'warn':'ok');
 $('a_total').textContent=npN(a.ok_total);$('a_open').textContent=npN(a.wanted)+' / '+npN(a.open);$('a_last').textContent=a.ago<0?'noch keiner':npN(a.last_ok)+' von '+npN(a.last_batch)+' ('+ago(a.ago)+')';
 $('no_anv').textContent=a.wanted?npN(a.wanted):'';
 $('no_ans').textContent=!s.visible||r.state==='aus'?'ausgeschaltet':a.open?'noch '+npN(a.open)+' offen':a.ago<0?'noch nichts gemeldet':'alles gemeldet, zuletzt '+ago(a.ago);
 npIc('no_an',s.visible&&r.state!=='aus'?'ok':'off');
 nodeMesh(s.way);nodeHead();nodeDev()}
/*Abgeben an andere LBRY Oxide, auch wenn der Router zu ist (mesh.rs)*/
function nodeMesh(w){const m=w&&w.mesh,on=!!m&&m.on,ro=$('nr_mesh'),sd=!!w&&w.role==='seed';ro.hidden=!m||!sd&&!(w.role==='plain'&&shareOn());if(ro.hidden)return;
 $('nd_mesh').className='nd '+(on&&m.entered>=m.videos?'ok':on?'warn':'off');$('nv_mesh').textContent=on?(m.entered>=m.videos?'an':'trägt ein …'):!sd?(w.mobile?'erst im WLAN':m.allowed?'nicht nötig':'aus'):!m.asked?'noch nicht gewählt':m.allowed?'nicht nötig':'aus';
 $('ns_mesh').textContent=on?npN(m.entered)+' von '+npN(m.videos)+' Videos eingetragen'+(m.guests?', '+npN(m.guests)+' verbunden':'')+(m.given?', '+npSz(m.given)+' abgegeben':''):''}
/*Stunden und Gegenstellen: nur, solange sie aufgeklappt sind*/
function nodeOut(){const s=cur;if(!s||!$('no_out').open)return;const t=s.traffic;
 const ch=$('chart');ch.textContent='';const mx=Math.max(1,...t.hours.map(h=>h[0]));
 t.hours.forEach((h,i)=>{const b=el('i',h[0]?'':'z');b.style.height=Math.max(3,Math.round(60*h[0]/mx))+'px';b.title=(24-i-1)+' h zurück: '+h[0]+' Blobs, '+fmt(h[1]);ch.appendChild(b)});
 const pl=$('plist');pl.textContent='';
 if(!t.peer_list.length){const tr=el('tr');const td=el('td','mut','noch keine Verbindungen');td.colSpan=5;tr.appendChild(td);pl.appendChild(tr)}
 t.peer_list.forEach(p=>{const tr=el('tr');tr.appendChild(el('td',null,p.ip));
  const tg=el('td'),tn=el('span','tag'+(p.oxide?' o':p.role==='peer'?' p':''),p.oxide?'LBRY Oxide':p.role==='peer'?'Peer':'Scanner');tn.translate=false;tg.appendChild(tn);tr.appendChild(tg);
  if(p.blobs){tr.appendChild(el('td',null,npN(p.blobs)));tr.appendChild(el('td',null,fmt(p.bytes)))}
  else{/*Nichts geholt: sagen, warum*/const w=el('td','mut',p.cut?'abgebrochen':p.missed?'nicht da':p.role==='peer'?'nur gefragt':p.oxide==='feed'?'Feed-Einstieg':p.oxide?'Zensus':'–');w.colSpan=2;tr.appendChild(w)}
  tr.appendChild(el('td',null,ago(p.ago)));pl.appendChild(tr)})}
$('no_out').addEventListener('toggle',nodeOut);
/*„Dieses Gerät“, nach jeder Messung*/
function nodeDev(){const j=lastRes;if(!j)return;const nv=typeof NV!=='undefined'&&NV&&NV.newer,cpu=$('rs_cpu').textContent;
 $('rs_disk').textContent=npOf(j.disk_used,j.disk_total)+', '+npSz(j.disk_avail)+' frei';
 $('no_gev').textContent=npSz(j.rss);$('no_ges').className=nv?'ac':'';
 $('no_ges').textContent=nv?'Neue Version '+NV.version:(/\d/.test(cpu)?'CPU '+cpu+', ':'')+'Version '+j.ver}
nodePaint();
