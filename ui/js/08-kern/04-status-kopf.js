function el(tag,cls,text){const e=document.createElement(tag);if(cls)e.className=cls;if(text!==undefined)e.textContent=text;return e}
function light(n,cls,title,sub){const _t=(e,v)=>{if(e.textContent!==v)e.textContent=v},_c=(e,v)=>{if(e.className!==v)e.className=v};_c($('d'+n),'dot '+cls);if(title)_t($('l'+n),title);_t($('s'+n),sub);if(window.statPaint)setTimeout(statPaint,0);if(n===1){_c($('sdot'),'dot '+cls);$('sdot').style.margin='0';if(title){_t($('stxt'),title);$('sdot').title=title}}}
let cur=null,NSLIVE=null;
const GIB=1073741824;let rfBusy=false;
function showReflector(s){
 const r=s.reflector;if(!r)return;
 const lim=Math.floor(s.limit_bytes/GIB);const sl=$('rf');
 sl.max=lim;sl.disabled=false;$('rf_max').textContent=lim+' GB (Gesamtlimit)';
 const gb=Math.round(r.quota_bytes/GIB);
 if(!rfBusy){sl.value=gb;$('rf_val').textContent=gb?gb+' GB':'aus'}
 const on=r.quota_bytes>0;
 $('rf_state').textContent=!r.listening?'Port nicht verfügbar':on?'nimmt an (Port '+r.port+')':'aus';$('rf_state').parentNode.hidden=$('rf_state').textContent==='aus';
 $('rf_fill').style.width=on?Math.min(100,Math.round(100*r.used_bytes/r.quota_bytes))+'%':'0';
 $('rf_used').textContent=fmt(r.used_bytes)+(on?' von '+fmt(r.quota_bytes):'');
 $('rf_blobs').textContent=r.blobs+' Blobs';
 $('rf_acc').textContent=r.accepted+' angenommen, '+r.rejected+' abgelehnt';
 $('rf_last').textContent='letzter Empfang: '+(r.last_ago<0?'noch nie':ago(r.last_ago));
}
$('rf').oninput=e=>{rfBusy=true;let v=+e.target.value;const sn=Math.max(2,Math.round((+e.target.max||0)*0.03));if(v>0&&v<=sn){v=0;e.target.value=0}$('rf_val').textContent=v?v+' GB':'aus'};
$('rf_off').onclick=()=>{const s=$('rf');if(s.disabled)return;rfBusy=true;s.value=0;$('rf_val').textContent='aus';s.onchange({target:s})};
$('rf').onchange=async e=>{const v=+e.target.value;
 try{const r=await fetch('/api/reflector/'+v,{method:'POST'});
  if(!r.ok){$('rf_msg').textContent='Nicht gespeichert';rfBusy=false;return}
  const j=await r.json();rfBusy=false;show(j);$('rf_msg').textContent=v?'Gespeichert: '+v+' GB':'Gespeichert'}
 catch(x){rfBusy=false;$('rf_msg').textContent='nicht erreichbar'}};
const BAND_KEYS=['price','blobs','used','req','dht','net','hash'];
function bandBuild(){const t=$('btrk');t.textContent='';
 for(let r=0;r<1;r++)BAND_KEYS.forEach(k=>{if(GUEST&&k!=='price')return;const d=el('span','bi');d.dataset.k=k;d.hidden=true;t.appendChild(d)})}
function bandSet(k,html){document.querySelectorAll('#btrk .bi[data-k='+k+']').forEach(d=>{if(d._h!==html){d._h=html;d.innerHTML=html}const h=!html;if(d.hidden!==h)d.hidden=h})}
const nf=n=>String(n).replace(/\B(?=(\d{3})+(?!\d))/g,'.');
function numPaint(s){if(GUEST)return;
 if(s.blobs!=null)bandSet('blobs','<b>'+nf(s.blobs)+'</b> Blobs');
 if(s.used_bytes!=null)bandSet('used','<b>'+fmt(s.used_bytes)+'</b> belegt');
 try{if(s.traffic&&typeof s.traffic.blobs==='number'){if(RG.lastBlobs!=null&&s.traffic.blobs>RG.lastBlobs)ringWave();RG.lastBlobs=s.traffic.blobs}}catch(e){}
 const h=(s.traffic&&s.traffic.hours)||[];bandSet('req',s.way&&s.way.phone?'':'<b>'+h.reduce((a,x)=>a+(x[0]||0),0)+'</b> Abrufe 24 h');
 if(s.dht_contacts!=null)bandSet('dht','<b>'+s.dht_contacts+'</b> Kontakte');
 if(s.netsize!=null)bandSet('net','<b>≈ '+nf(s.netsize)+'</b> Nodes '+spark(s.netsize_hist||[]));else bandSet('net',s.dht_running?'Nodes im Netz <b>wird gemessen …</b>':'')}
function spark(a){if(a.length<2)return '';const w=44,h=14,mn=Math.min(...a),mx=Math.max(...a),r=Math.max(1,mx-mn);
 const pts=a.map((v,i)=>(i*w/(a.length-1)).toFixed(1)+','+(h-1-(v-mn)*(h-2)/r).toFixed(1)).join(' ');
 return '<svg class="spk" width="'+w+'" height="'+h+'" viewBox="0 0 '+w+' '+h+'" aria-hidden="true"><polyline points="'+pts+'" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round"/></svg>'}
async function pricePull(){try{const j=await (await fetch('/api/price')).json();
 if(!j.ok){bandSet('price','');return}
 const u=j.usd,txt=u>=1?u.toFixed(2):u>=0.01?u.toFixed(4):u.toFixed(5);
 let c='';if(j.chg24!=null){const up=j.chg24>=0;c=' <span class="'+(up?'up':'dn')+'">'+(up?'▲':'▼')+' '+Math.abs(j.chg24).toFixed(1).replace('.',DEC)+' %</span>'}
 bandSet('price','LBC <b>$'+txt.replace('.',DEC)+'</b>'+c+(j.src==='uniswap'?' <small>Uniswap</small>':''))}catch(e){}}
async function hashPull(){try{const h=await (await fetch('/api/hashrate')).json();if(!h||!h.ok||!(h.hashrate>0)){bandSet('hash','');return}
 let v=h.hashrate,u=['H/s','KH/s','MH/s','GH/s','TH/s','PH/s'],i=0;while(v>=1000&&i<u.length-1){v/=1000;i++}
 bandSet('hash',(window.tr?window.tr('Hashrate'):'Hashrate')+' <b>'+v.toFixed(v>=100?0:v>=10?1:2).replace('.',DEC)+'</b> '+u[i])}catch(e){}}
bandBuild();pricePull();hashPull();setInterval(()=>{if(!document.hidden){pricePull();hashPull()}},300000);setInterval(()=>{if(!GUEST&&$('hello'))setHello()},30000);
function statPaint(){
 const c=n=>$('d'+n).className.replace('dot ','').trim();
 const a=c(1),b=c(2);let t,cl='ok';
 if(a==='bad'||b==='bad'){t=$('l'+(a==='bad'?1:2)).textContent;cl='bad'}
 else if(a==='warn'||b==='warn'){t=$('l'+(a==='warn'?1:2)).textContent;cl='warn'}
 else{t='Online'+(cur&&cur.dht_contacts!=null?' · '+cur.dht_contacts+' Kontakte':'')}
 $('stt').textContent=t;$('stdot').className='dot '+cl;$('stl').title=t}
$('stl').onclick=()=>{const l=$('lights');l.hidden=!l.hidden;$('band').hidden=l.hidden;$('stl').setAttribute('aria-expanded',String(!l.hidden))};
$('stl').onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();$('stl').click()}};
const REG=[['Europa',-25,45,35,72],['Nordamerika',-170,-50,12,75],['Südamerika',-85,-33,-57,12],['Afrika',-20,52,-36,35],['Asien',45,180,-12,75],['Ozeanien',110,180,-50,-12]];
function regOf(la,lo){for(const r of REG)if(lo>=r[1]&&lo<=r[2]&&la>=r[3]&&la<=r[4])return r[0];return'Andere'}
async function net4(){const s=$('s4'),c=cur;if(!c)return;let g=RG.g||[];try{const j=await (await fetch('/api/ring')).json();if(j&&j.ok)g=j.gnodes||[]}catch(e){}
 const cnt={};g.forEach(p=>{const k=regOf(p[0],p[1]);cnt[k]=(cnt[k]||0)+1});const tot=g.length||1,rows=Object.entries(cnt).sort((a,b)=>b[1]-a[1]);
 const hist=c.netsize_hist||[],d=hist.length>1?hist[hist.length-1]-hist[0]:0;
 s.innerHTML='<div>Geschätzt <strong>≈ '+nf(c.netsize)+'</strong> aktive Nodes im Netz, davon sind <strong>'+nf(c.dht_contacts||0)+'</strong> mit dir verbunden.</div>'+(hist.length>1?'<div style="margin:6px 0">'+spark(hist)+' <span style="display:inline;font-size:12px">'+(d>0?'+':'')+nf(d)+' seit Messbeginn</span></div>':'')+
  (rows.length?'<div style="margin-top:6px">Wo deine Kontakte sitzen:</div>'+rows.map(r=>'<div style="display:flex;align-items:center;gap:8px;margin:3px 0"><span style="display:inline;width:92px;font-size:12px">'+r[0]+'</span><i style="display:block;height:6px;border-radius:3px;background:var(--acc,#14b8a6);width:'+Math.max(4,Math.round(r[1]/tot*100))+'%"></i><span style="display:inline;font-size:12px">'+r[1]+'</span></div>').join(''):'<div class="mut">Standorte werden noch ermittelt.</div>')+
  '<div class="mut" style="margin-top:6px;font-size:11px">Die Gesamtzahl ist eine Schätzung aus der DHT-Dichte, keine Zählung.</div>'}
function show(s){cur=s;document.documentElement.classList.toggle('phone',!!(s.way&&s.way.phone));NSLIVE=s.netsize!=null?s.netsize:null;if(window.nlPaintNow)window.nlPaintNow();if(s.netsize!=null){$('d4').className='dot ok';$('l4').textContent='≈ '+nf(s.netsize)+' Nodes aktiv';if($('lt4').classList.contains('open'))net4()}else{$('d4').className='dot warn';$('l4').textContent='Nodes im Netz';$('s4').textContent='wird noch gemessen …'}showReflector(s);setTimeout(()=>{try{numPaint(s)}catch(e){}},0);
 // 1 DHT
 if(!s.dht_running)light(1,'warn','DHT startet…','Node wird gestartet');
 else if(s.dht_contacts>=5)light(1,'ok','DHT verbunden',s.dht_contacts+' Kontakte'+(s.netsize!=null?' · geschätzt ca. '+nf(s.netsize)+' aktive Nodes im Netz':' im Netz'));
 else if(s.dht_contacts>0)light(1,'warn','DHT schwach verbunden',s.dht_contacts+' Kontakte, Netz wird noch erkundet');
 else light(1,'bad','DHT ohne Kontakte','keine Seeds erreichbar, siehe dht_seeds.txt');
 // 2 Erreichbarkeit
 /*Handy: Die Lage kommt vom gewählten Weg, sie steht auch fest, solange das DHT noch startet*/
 const r=s.way&&s.way.phone?Object.assign({},s.reach,{state:{phone:'handy',bridge:'bruecke',search:'suche'}[s.way.giving]||'aus'}):s.reach;
 $('lt2').classList.toggle('ph0',r.state==='handy');
 if(r.state==='handy')light(2,'ok','Nicht im Netz eingetragen','Das Handy trägt sich nicht ins LBRY-Netz ein');
 else if(r.state!=='bruecke'&&r.state!=='suche'&&(!s.visible||r.state==='aus'))light(2,'warn','Nicht sichtbar','Sichtbarkeit ist aus, es wird nichts angekündigt');
 else if(r.state==='bruecke')light(2,'ok','Sichtbar über die Brücke','Die Brücke bietet deine Videos mit ihrer Adresse an');
 else if(r.state==='suche')light(2,'warn','Noch keine Brücke verbunden','Bis dahin kann niemand bei dir laden, dein Node sucht weiter');
 else if(r.state==='zu')light(2,'bad','Von außen nicht erreichbar','Dein Node gibt nichts ab. Port '+s.tcp_port+' öffnen oder unter „Netz“ die Rolle „Seeder“ wählen');
 else if((r.state==='ok'||r.state==='fehlt')&&r.ago>1800)light(2,'warn','Erreichbarkeit: Messung ist alt',ago(r.ago)+' zuletzt geprüft, die neue Prüfung läuft nach der Ankündigung ('+(r.state==='ok'?'zuletzt: auffindbar':'zuletzt: nicht auffindbar')+')');
 else if(r.state==='ok'&&s.way&&s.way.reach==='unknown')light(2,'warn','Im Netz eingetragen','Ob Port '+s.tcp_port+' von außen offen ist, konnte noch niemand prüfen ('+ago(r.ago)+' geprüft)');
 else if(r.state==='ok')light(2,'ok','Von außen auffindbar',r.detail+' ('+ago(r.ago)+' geprüft)');
 else if(r.state==='fehlt')light(2,'bad','Nicht auffindbar',r.detail+' ('+ago(r.ago)+' geprüft)');
 else if(r.state==='keine_sd')light(2,'warn','Noch nichts anzubieten',r.detail);
 else light(2,'warn','Erreichbarkeit wird geprüft',r.detail||'Test läuft nach der ersten Ankündigung');
 // 3 Abrufe
 const t=s.traffic,dy=t.day; // day: die letzten 24 Stunden, auch über einen Neustart hinweg
 if(dy.blobs>0)light(3,'ok','Abrufe von außen',nf(dy.blobs)+' Blobs in 24 Std, letzter '+ago(t.last_delivery_ago));
 else if(t.last_delivery_ago>=0)light(3,'warn','Abrufe von außen','In 24 Std kein Blob geholt, letzter '+ago(t.last_delivery_ago));
 else light(3,'warn','Abrufe von außen','noch kein Blob ausgeliefert ('+dy.scanner+' Verbindungen ohne Anfrage)');
 // Verkehr
 $('t_blobs').textContent=nf(dy.blobs);$('t_bytes').textContent=fmt(dy.bytes);$('t_peers').textContent=dy.peers;
 $('t_scan').textContent=dy.scanner;$('t_miss').textContent=dy.missed;
 const ch=$('chart');ch.textContent='';const mx=Math.max(1,...t.hours.map(h=>h[0]));
 t.hours.forEach((h,i)=>{const b=el('i',h[0]?'':'z');b.style.height=Math.max(3,Math.round(60*h[0]/mx))+'px';b.title=(24-i-1)+' h zurück: '+h[0]+' Blobs, '+fmt(h[1]);ch.appendChild(b)});
 const pl=$('plist');pl.textContent='';
 if(!t.peer_list.length){const tr=el('tr');const td=el('td','mut','noch keine Verbindungen');td.colSpan=5;tr.appendChild(td);pl.appendChild(tr)}
 t.peer_list.forEach(p=>{const tr=el('tr');tr.appendChild(el('td',null,p.ip));
  const tg=el('td'),tn=el('span','tag'+(p.oxide?' o':p.role==='peer'?' p':''),p.oxide?'LBRY Oxide':p.role==='peer'?'Peer':'Scanner');tn.translate=false;tg.appendChild(tn);tr.appendChild(tg);
  if(p.blobs){tr.appendChild(el('td',null,nf(p.blobs)));tr.appendChild(el('td',null,fmt(p.bytes)))}
  else{/*Nichts geholt: sagen, warum*/const w=el('td','mut',p.cut?'abgebrochen':p.missed?'nicht da':p.role==='peer'?'nur gefragt':p.oxide==='feed'?'Feed-Einstieg':p.oxide?'Zensus':'–');w.colSpan=2;tr.appendChild(w)}
  tr.appendChild(el('td',null,ago(p.ago)));pl.appendChild(tr)});
 // Ankündigung
 const a=s.announce;
 $('a_total').textContent=a.ok_total;
 $('a_open').textContent=a.wanted+' / '+a.open;
 $('a_last').textContent=a.ago<0?'noch keiner':a.last_ok+' von '+a.last_batch+' ('+ago(a.ago)+')';
 // Speicher
 {const dp=(id,cls)=>{const e=$(id);if(e)e.className='nd '+cls};const rf=s.reflector||{};
  $('nw_c').textContent=s.dht_contacts;$('nw_p').textContent=dy.peers;$('n_blobs').textContent=s.blobs.toLocaleString(LOC);$('n_used').textContent=fmt(s.used_bytes);
  $('n_state').textContent=s.dht_running?'Läuft':'DHT aus';$('n_sub').textContent='seit '+fmtUp(s.uptime);
  const on=s.dht_running&&(r.state==='ok'||r.state==='bruecke'||r.state==='handy');$('n_pill').textContent=on?'● online':s.dht_running?'● eingeschränkt':'● aus';$('n_pill').className='npill '+(on?'ok':s.dht_running?'warn':'bad');
  dp('nd_dht',s.dht_running?'ok':'bad');$('nv_dht').textContent=s.dht_running?(s.dht_contacts>=5?'verbunden':s.dht_contacts>0?'schwach':'keine Kontakte'):'aus';
  dp('nd_blob',r.state==='ok'&&!(s.way&&s.way.reach==='unknown')||r.state==='bruecke'?'ok':r.state==='fehlt'||r.state==='zu'?'bad':'warn');$('ns_blob').textContent='TCP '+s.tcp_port;
  $('nv_blob').textContent=r.state==='ok'?(s.way&&s.way.reach==='unknown'?'eingetragen, ungeprüft':'von außen ok'):r.state==='bruecke'?'über die Brücke':r.state==='suche'?'sucht eine Brücke':r.state==='fehlt'?'nicht auffindbar':r.state==='zu'?'nicht erreichbar':r.state==='aus'?'unsichtbar':'wird geprüft';
  dp('nd_refl',rf.listening?'ok':'warn');$('ns_refl').textContent=rf.port?'TCP '+rf.port:'';
  $('nv_refl').textContent=rf.listening?(rf.quota_bytes?fmt(rf.used_bytes)+' / '+fmt(rf.quota_bytes):'bereit'):'nicht aktiv';
  $('n_stor').textContent='Limit '+fmt(s.limit_bytes)+(s.limit_bytes>0?' · '+Math.round(100*s.used_bytes/s.limit_bytes)+' % voll':'');
  $('fill').style.width=Math.min(100,s.limit_bytes?100*s.used_bytes/s.limit_bytes:0)+'%'}
 $('set_vis').checked=!!s.visible;
 // Jobs
 ldJobs(s.jobs||[]);
 const jb=$('jobs');jb.textContent='';
 (s.jobs||[]).filter(j=>j.running||j.state!=='fertig').forEach(j=>{const d=el('div','sm');d.appendChild(el('span','dot '+(j.running?'warn':j.state==='fertig'?'ok':'bad')));
  d.appendChild(el('span',null,j.hash.slice(0,12)+'… '+j.state));jb.appendChild(d)});
}
