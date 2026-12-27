/* ---- Reflector-Netz ---- */
let rnData=null,rnBusy=false;
const gbTxt=g=>g>=1024?(g/1024).toFixed(g>=10240?0:1).replace('.',DEC)+' TB':g+' GB';
async function rnLoad(){try{const j=await (await fetch('/api/reflectors')).json();if(!j.ok)return;rnData=j;rnPaint()}catch(e){}}
function rnPaint(){const j=rnData;if(!j)return;
 const own=j.own_gb||0;
 const t=(j.online+(own?1:0))+' von '+(j.count+(own?1:0))+' · '+gbTxt(j.total_gb);
 if($('rn_on')){$('rn_on').textContent=(j.online+(own?1:0))+' von '+(j.count+(own?1:0));$('rn_tot').textContent='≈ '+gbTxt(j.total_gb);$('rn_free').textContent=j.free_gb?'≈ '+gbTxt(j.free_gb):'–';
  $('rn_hint').textContent=j.count?'Zählt dein eigener Reflector ('+(own?gbTxt(own):'aus')+') und alle erreichbaren Einträge. Zahlen mit * sind Angaben aus Claim oder Handeingabe, die anderen meldet der Reflector selbst beim Prüfen. „Noch frei“ zählt nur Reflectors mit eigener Meldung.':'Noch keine Einträge. Mit „Im Netz suchen“ findest du Reflectors anderer Betreiber.';
  const box=$('rn_list');box.textContent='';
  const row=(cls,a,b,c,del)=>{const r=el('div','rnr');r.style.cssText='display:flex;align-items:center;gap:8px;padding:6px 0;border-top:1px solid var(--bd)';
   const d=el('span','dot '+cls);d.style.cssText='flex:none;margin:0';const m=el('div');m.style.cssText='flex:1;min-width:0';const x=el('div','',a);x.style.cssText='overflow:hidden;text-overflow:ellipsis;white-space:nowrap';const y=el('div','sm mut',b);
   m.appendChild(x);m.appendChild(y);r.appendChild(d);r.appendChild(m);const cc=el('b','',c);cc.style.flex='none';r.appendChild(cc);if(del)r.appendChild(del);box.appendChild(r)};
  if(own)row('ok','Dieser Node','nimmt an auf Port 5566'+(j.own_public?' · '+j.own_public:''),gbTxt(own));
  const nowS=Math.floor(Date.now()/1000);
  j.items.forEach(e=>{const cls=e.state==='online'?'ok':e.state==='offline'?'bad':'warn';
   const sub=(e.state==='online'?e.ms+' ms'+(e.live?' · '+gbTxt(e.used_gb)+' von '+gbTxt(e.cap_gb)+' belegt':''):e.state==='offline'?'nicht erreichbar ('+e.fails+'×)':'noch nicht geprüft')+(e.last_try?' · geprüft '+ago(Math.max(0,nowS-e.last_try)):'')+(e.source==='manual'?' · von Hand':e.source==='dht'?' · DHT':' · Claim');
   const del=el('button','fc','✕');del.type='button';del.title='Entfernen';del.style.cssText='flex:none;padding:4px 9px';
   del.onclick=async()=>{await fetch('/api/reflectors/del?addr='+encodeURIComponent(e.addr),{method:'POST'});rnLoad()};
   row(cls,e.name||e.addr,(e.name?e.addr+' · ':'')+sub,e.cap_gb?gbTxt(e.cap_gb)+(e.live?'':'*'):'? GB',del)})}
 if($('rnb_t')){$('rnb_t').textContent=t;$('rnb_s').textContent='≈ '+gbTxt(j.total_gb)+' Kapazität insgesamt (Schätzung). Prüfung alle 15 Minuten.'}
 if($('rn_auto')&&!RN_BUSY)rnAutoShow(!!j.auto);
 if($('rn_pub')&&!$('rn_pub').value&&j.own_public&&document.activeElement!==$('rn_pub'))$('rn_pub').value=j.own_public}
var RN_BUSY=false;
function rnAutoShow(on){const c=$('rn_auto');if(!c)return;c.setAttribute('aria-checked',on?'true':'false');const t=$('rn_autot');if(t)t.textContent=on?'An: Dein Node sucht alle 15 Minuten und trägt neue Reflectors von selbst ein.':'Aus: Nichts wird von selbst eingetragen. Nur Einträge von Hand oder aus „Im Netz suchen“.'}
async function rnSearch(){const m=$('rn_msg'),box=$('rn_res');m.textContent='suche …';box.textContent='';
 try{const j=await (await fetch('/api/reflectors/search')).json();
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent=j.items.length?'':'Keine Reflector-Claims gefunden.';
  j.items.forEach(x=>{const r=el('div','');r.style.cssText='display:flex;align-items:center;gap:8px;padding:6px 0;border-top:1px solid var(--bd)';
   const mm=el('div');mm.style.cssText='flex:1;min-width:0';const a=el('div','',x.title||x.addr);a.style.cssText='overflow:hidden;text-overflow:ellipsis;white-space:nowrap';mm.appendChild(a);mm.appendChild(el('div','sm mut',x.addr+' · '+(x.cap_gb?gbTxt(x.cap_gb)+' (Angabe des Betreibers)':'Kapazität unbekannt')));
   const b=el('button','fc',x.added?'✓ geladen':'Laden');b.type='button';b.disabled=!!x.added;
   b.onclick=async()=>{b.disabled=true;b.textContent='…';
    const q='addr='+encodeURIComponent(x.addr)+'&cap='+x.cap_gb+'&src='+encodeURIComponent(x.claim_id)+'&name='+encodeURIComponent(x.title||'');
    try{const k=await (await fetch('/api/reflectors/add?'+q,{method:'POST'})).json();
     if(k.ok){b.textContent='✓ geladen';rnLoad();setTimeout(rnLoad,6000)}else{b.disabled=false;b.textContent='Laden';m.textContent=k.error||'Fehler'}}
    catch(e){b.disabled=false;b.textContent='Laden';m.textContent='nicht erreichbar'}};
   r.appendChild(mm);r.appendChild(b);box.appendChild(r)});
  if(j.skipped)box.appendChild(el('div','sm mut',j.skipped+' Claim(s) ohne gültige Adresse übersprungen.'))
 }catch(e){m.textContent='nicht erreichbar'}}
if($('rn')){
 $('rn_find').onclick=rnSearch;
 $('rn_auto').onclick=async()=>{const c=$('rn_auto'),m=$('rn_msg'),want=c.getAttribute('aria-checked')!=='true';RN_BUSY=true;rnAutoShow(want);c.disabled=true;m.textContent='speichere …';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({reflector_auto:want?'1':'0'})})).json();m.textContent=j.ok?'gespeichert':(j.error||'Fehler');if(!j.ok)rnAutoShow(!want)}catch(e){m.textContent='nicht erreichbar';rnAutoShow(!want)}c.disabled=false;RN_BUSY=false;setTimeout(()=>{m.textContent=''},3000)};
 $('rn_ping').onclick=async()=>{$('rn_msg').textContent='prüfe …';await fetch('/api/reflectors/ping',{method:'POST'});setTimeout(()=>{rnLoad();$('rn_msg').textContent=''},8000)};
 $('rn_hadd').onclick=async()=>{const a=$('rn_ha').value.trim(),c=parseInt($('rn_hc').value,10)||0,m=$('rn_msg');if(!a){m.textContent='Bitte Host:Port eintragen';return}
  const k=await (await fetch('/api/reflectors/add?addr='+encodeURIComponent(a)+'&cap='+c,{method:'POST'})).json();
  if(k.ok){$('rn_ha').value='';$('rn_hc').value='';m.textContent='hinzugefügt';rnLoad();setTimeout(rnLoad,6000)}else m.textContent=k.error||'Fehler'};
 $('rn_claim').onclick=async()=>{const m=$('rn_cmsg'),pub=$('rn_pub').value.trim(),cap=rnData?rnData.own_gb:0;
  if(!/^[A-Za-z0-9.-]+:\d{1,5}$/.test(pub)){m.textContent='Bitte Host:Port, z. B. 203.0.113.5:5566';return}
  if(!cap){m.textContent='Zuerst oben die Reflector-Quota einstellen';return}
  $('rn_claim').disabled=true;
  try{await fetch('/api/settings',{method:'POST',body:JSON.stringify({reflector_public:pub})});
   const suf=Date.now().toString(36).slice(-4),file='reflector-'+suf+'.txt';
   const text='reflector='+pub+' cap='+cap+'GB\n\nÖffentlicher Reflector eines LBRY Oxide. Nimmt Blobs von Publishern an, damit Inhalte auch bei ausgeschaltetem Rechner abrufbar bleiben.';
   m.textContent='lege Datei an …';
   const put=await (await fetch('/api/upload/put?name='+encodeURIComponent(file),{method:'POST',body:new Blob([text],{type:'text/plain'})})).json();
   if(!put.ok)throw new Error(put.error||'Datei konnte nicht angelegt werden');
   const name=put.name||file;
   const pr=await upPost('/api/upload/prepare?name='+encodeURIComponent(name)+'&del=1');
   if(pr&&pr.ok===false)throw new Error(pr.error||'Vorbereitung fehlgeschlagen');
   let sd='';
   for(let i=0;i<40&&!sd;i++){await new Promise(r=>setTimeout(r,750));
    const j=await (await fetch('/api/upload')).json();const job=(j.jobs||[]).find(x=>x.name===name);
    if(job&&job.state==='fertig')sd=job.sd_hash;else if(job&&job.state==='Fehler')throw new Error(job.error||'Vorbereitung fehlgeschlagen')}
   if(!sd)throw new Error('Das dauert zu lange, bitte später noch einmal');
   m.textContent='';crUp();window.scrollTo(0,0);
   await pubOpen({sd_hash:sd,name:name,size:new Blob([text]).size});
   $('pubtitle').value='LBRY Oxide Reflector '+pub;$('pubname').value='lbrynode-reflector-'+suf;pubNameTouched=true;$('pubdesc').value=text;
   if($('pubcat'))$('pubcat').value='';$('pubtags').value='lbrynode-reflector';
   $('pubwho').textContent='Reflector-Claim: '+pub+' ('+cap+' GB)'
  }catch(e){m.textContent=String(e&&e.message||e)}finally{$('rn_claim').disabled=false}}}

let dtTimer=0;
async function dtLoad(){clearTimeout(dtTimer);if(!$('dt_out'))return;
 try{const j=await (await fetch('/api/reflectors/dhttest')).json();const o=$('dt_out');o.textContent='';
  if(!j.ok||j.state==='idle'){$('dt_go').disabled=false;return}
  $('dt_go').disabled=j.state==='running';
  const L=(t,c)=>{const d=el('div',c||'',t);d.style.margin='2px 0';o.appendChild(d)};
  L('Angekündigt von '+j.ip+': '+j.stored+' von '+j.closest+' nächsten Nodes haben gespeichert'+(j.no_token?' ('+j.no_token+' ohne Token)':'')+'.'+(j.first_err&&!j.stored?' Fehler: '+j.first_err:''),'mut');
  (j.checks||[]).forEach(c=>L('Nach '+c.min+' Min: '+(c.hits>0?'✓ gefunden bei '+c.hits+' von '+c.asked:'✗ nicht gefunden (befragt '+c.asked+')'),c.hits>0?'':'mut'));
  const v=el('div','',j.verdict);v.style.cssText='margin-top:6px;font-weight:600';o.appendChild(v);
  if(j.state==='running')dtTimer=setTimeout(dtLoad,30000)
 }catch(e){}}
if($('dt_go')){$('dt_go').onclick=async()=>{$('dt_msg').textContent='starte …';
  try{const j=await (await fetch('/api/reflectors/dhttest',{method:'POST'})).json();$('dt_msg').textContent=j.ok?(j.note||''):(j.error||'Fehler');dtLoad()}catch(e){$('dt_msg').textContent='nicht erreichbar'}};
 $('dt').addEventListener('toggle',()=>{if($('dt').open)dtLoad()})}

let nlDays=7,nlTimer=0;
function nlDate(t){return new Date(t*1000).toLocaleDateString(LOC,{day:'2-digit',month:'2-digit'})+' '+new Date(t*1000).toLocaleTimeString(LOC,{hour:'2-digit',minute:'2-digit'})}
async function nlLoad(){clearTimeout(nlTimer);if(!$('nl_chart'))return;
 try{const j=await (await fetch('/api/netsize/history?days='+nlDays)).json();const box=$('nl_chart');box.textContent='';const T0=x=>window.tr?window.tr(x):x;
  if(!j.ok||!j.count){$('nl_cap').textContent=T0('Noch keine Messwerte. Die erste Stundenzeile kommt kurz nach dem Start.');$('nl_now').textContent='–';nlTimer=setTimeout(nlLoad,300000);return}
  const A=v=>'≈ '+nf(Math.round(v)),LN=()=>NSLIVE!=null?NSLIVE:j.now,nowTxt=A(LN());window.nlPaintNow=()=>{if(window.nlScrub)return;const e=$('nl_now');if(e&&e.offsetParent)e.textContent=A(LN())};window.nlScrub=false;
  $('nl_now').textContent=nowTxt;$('nl_when').textContent=T0('jetzt');$('nl_7').textContent=nf(Math.round(j.max7));$('nl_peak').textContent=nf(Math.round(j.peak));$('nl_peak').title=new Date(j.peak_ts*1000).toLocaleDateString(LOC);
  $('nl_cap').textContent=T0('Seit')+' '+new Date(j.first*1000).toLocaleDateString(LOC)+' · '+nf(j.count)+' '+T0('Messwerte, eine pro Stunde. Es ist eine Schätzung und schwankt.');
  const p=j.points;
  if(NSLIVE!=null&&p.length&&p[p.length-1][1]!==NSLIVE){const tn=Math.floor(Date.now()/1000);if(tn-p[p.length-1][0]>60)p.push([tn,NSLIVE])}
  const tr=$('nl_trend');tr.hidden=true;
  if(p.length>=2){const t1=p[p.length-1][0];let q=null;for(let i=p.length-1;i>=0;i--){if(p[i][0]<=t1-86400+1800){q=p[i];break}}
   if(q&&q[1]>0){const pc=(LN()-q[1])/q[1]*100;tr.hidden=false;tr.className='nltr'+(Math.abs(pc)<0.5?' eq':pc<0?' dn':'');tr.textContent=Math.abs(pc)<0.5?'≈ '+T0('wie gestern'):(pc>0?'▲ ':'▼ ')+Math.abs(pc).toFixed(Math.abs(pc)<10?1:0).replace('.',DEC)+' % '+T0('zu gestern')}}
  if(p.length>=2){
   // Der Server liefert höchstens 600 Punkte (Spitzen bleiben erhalten). Hier nicht noch einmal mitteln, sonst werden Spitzen flach.
   let d=p;if(p.length>600){const g=Math.ceil(p.length/600);d=[];for(let i=0;i<p.length;i+=g){const c=p.slice(i,i+g);let mxp=c[0];c.forEach(x=>{if(x[1]>mxp[1])mxp=x});d.push(c.length>1&&mxp[1]>c.reduce((a,x)=>a+x[1],0)/c.length*1.15?mxp:[c[c.length-1][0],c.reduce((a,x)=>a+x[1],0)/c.length])}}
   const W=Math.max(260,Math.round(box.clientWidth||320)),H=W>560?170:150,FS=W>560?11:10,P=6,t0=d[0][0],t1=d[d.length-1][0],vals=d.map(a=>a[1]),mx=Math.max(...vals),mn=Math.min(...vals),avg=p.reduce((a,x)=>a+x[1],0)/p.length;
   const lo=Math.max(0,Math.min(mn,avg)*0.97),hi=Math.max(lo+1,Math.max(mx,avg)*1.03);
   const X=t=>P+(W-2*P)*(t-t0)/Math.max(1,t1-t0),Y=v=>H-P-(H-2*P-12)*(v-lo)/(hi-lo);
   const xs=d.map(a=>X(a[0])),ys=d.map(a=>Y(a[1]));
   let ln='M'+xs[0].toFixed(1)+','+ys[0].toFixed(1);for(let i=1;i<d.length;i++){const c=(xs[i-1]+xs[i])/2;ln+=' C'+c.toFixed(1)+','+ys[i-1].toFixed(1)+' '+c.toFixed(1)+','+ys[i].toFixed(1)+' '+xs[i].toFixed(1)+','+ys[i].toFixed(1)}
   $('nl_avg').textContent=nf(Math.round(avg));$('nl_avgl').textContent=T0('Schnitt')+' '+(nlDays===1?T0('24 Std'):nlDays===7?T0('7 Tage'):nlDays===30?T0('30 Tage'):T0('Alles'));
   const ns='http://www.w3.org/2000/svg',svg=document.createElementNS(ns,'svg');svg.setAttribute('viewBox','0 0 '+W+' '+H);
   const add=(tag,at,txt)=>{const e=document.createElementNS(ns,tag);for(const k in at)e.setAttribute(k,at[k]);if(txt!==undefined)e.textContent=txt;svg.appendChild(e);return e};
   const df=add('defs',{});const lg=document.createElementNS(ns,'linearGradient');lg.setAttribute('id','nlg');lg.setAttribute('x1','0');lg.setAttribute('y1','0');lg.setAttribute('x2','0');lg.setAttribute('y2','1');
   [['0','.38'],['1','0']].forEach(o=>{const st=document.createElementNS(ns,'stop');st.setAttribute('offset',o[0]);st.setAttribute('stop-color','var(--ac)');st.setAttribute('stop-opacity',o[1]);lg.appendChild(st)});df.appendChild(lg);
   add('path',{d:ln+' L'+xs[xs.length-1].toFixed(1)+','+(H-P)+' L'+xs[0].toFixed(1)+','+(H-P)+'Z',fill:'url(#nlg)'});
   const ay=Y(avg);add('line',{x1:P,x2:W-P,y1:ay.toFixed(1),y2:ay.toFixed(1),stroke:'var(--mut)','stroke-opacity':'.7','stroke-dasharray':'4 4','stroke-width':'1'});
   add('text',{x:W-P,y:(ay-4).toFixed(1),'text-anchor':'end','font-size':String(FS),fill:'var(--mut)'},T0('Schnitt')+' '+nf(Math.round(avg)));
   add('path',{d:ln,fill:'none',stroke:'var(--ac)','stroke-width':'2.2','stroke-linecap':'round','stroke-linejoin':'round'});
   // Rekord im Zeitraum
   let mi=0;for(let i=1;i<vals.length;i++)if(vals[i]>vals[mi])mi=i;
   add('circle',{cx:xs[mi].toFixed(1),cy:ys[mi].toFixed(1),r:'3.3',fill:'#f4b740'});
   const last=d.length-1,cur=add('circle',{cx:xs[last].toFixed(1),cy:ys[last].toFixed(1),r:'4.5',fill:'var(--card)',stroke:'var(--ac)','stroke-width':'2.5'});
   add('text',{x:P,y:H-1,'font-size':String(FS),fill:'var(--mut)'},nlDate(t0));add('text',{x:W-P,y:H-1,'font-size':String(FS),'text-anchor':'end',fill:'var(--mut)'},T0('jetzt'));
   const cl=add('line',{x1:0,x2:0,y1:4,y2:H-P,stroke:'var(--fg)','stroke-opacity':'.35','stroke-width':'1'});cl.style.display='none';
   const dot=add('circle',{r:'5',fill:'var(--card)',stroke:'var(--ac)','stroke-width':'2.5'});dot.style.display='none';
   const rst=()=>{window.nlScrub=false;cl.style.display='none';dot.style.display='none';cur.style.display='';$('nl_now').textContent=A(LN());$('nl_when').textContent=T0('jetzt')};
   const mv=e=>{window.nlScrub=true;const r=svg.getBoundingClientRect();if(!r.width)return;const fx=(e.clientX-r.left)/r.width*W;let b=0,bd=1e9;for(let i=0;i<xs.length;i++){const dd=Math.abs(xs[i]-fx);if(dd<bd){bd=dd;b=i}}
    cl.setAttribute('x1',xs[b].toFixed(1));cl.setAttribute('x2',xs[b].toFixed(1));cl.style.display='';dot.setAttribute('cx',xs[b].toFixed(1));dot.setAttribute('cy',ys[b].toFixed(1));dot.style.display='';cur.style.display='none';
    $('nl_now').textContent=A(vals[b]);$('nl_when').textContent=nlDate(d[b][0])};
   svg.addEventListener('pointerdown',e=>{try{svg.setPointerCapture(e.pointerId)}catch(x){}mv(e)});svg.addEventListener('pointermove',e=>{if(e.pointerType!=='mouse'||e.buttons||true)mv(e)});
   svg.addEventListener('pointerleave',rst);svg.addEventListener('pointerup',e=>{if(e.pointerType!=='mouse')rst()});svg.addEventListener('pointercancel',rst);
   box.appendChild(svg)}
  else{$('nl_avg').textContent=A(j.avg24).replace('≈ ','');$('nl_avgl').textContent=T0('Schnitt 24 Std')}
  nlTimer=setTimeout(nlLoad,300000)
 }catch(e){}}
{let nlw=0,nlt=0;addEventListener('resize',()=>{clearTimeout(nlt);nlt=setTimeout(()=>{const b=$('nl_chart');if(b&&b.clientWidth&&Math.abs(b.clientWidth-nlw)>40&&b.offsetParent){nlw=b.clientWidth;nlLoad()}},300)})}
if($('nl_rng'))document.querySelectorAll('#nl_rng .fc').forEach(b=>{b.classList.toggle('on',+b.dataset.d===nlDays);b.onclick=()=>{nlDays=+b.dataset.d;document.querySelectorAll('#nl_rng .fc').forEach(x=>x.classList.toggle('on',x===b));nlLoad()}});
if($('rnb_go'))$('rnb_go').onclick=()=>{showTab('netz');window.scrollTo(0,0)};
setInterval(()=>{if(!document.hidden&&(tabNow==='netz'||tabNow==='blobs'))rnLoad()},30000);
/*Die Diagnose entsteht als Text, nicht auf der Seite. Der Übersetzer der Seite sieht sie nicht, deshalb hier*/
const NDEN=[["Zustand: ","State: "],["Brücke: ","Bridge: "],["LBRY Oxide Diagnose ·","LBRY Oxide diagnosis ·"],["Wallet-Server: ","Wallet server: "],["noch keiner benutzt","none used yet"],[" · Ersatz keiner"," · spare none"],[" · Ersatz aus"," · spare off"],[" · Ersatz "," · spare "],[", noch nicht gesucht",", not searched yet"],[", gesucht ",", searched "],["Windows-Firewall: offen","Windows Firewall: open"],["Windows-Firewall: zu","Windows Firewall: closed"],["Windows-Firewall: gesperrt","Windows Firewall: blocked"],["Windows-Firewall: alles blockiert","Windows Firewall: blocks everything"],["Windows-Firewall: aus","Windows Firewall: off"],["Android-App: verbunden, Akku-Ausnahme ","Android app: connected, battery exemption "],["Android-App: nein","Android app: no"],[", Mitteilung ",", notification "],[", Mobilnetz ",", mobile data "],[" · Stufe "," · level "],["exemption ja","exemption yes"],["exemption nein","exemption no"],["notification ja","notification yes"],["notification nein","notification no"],["mobile data ja","mobile data yes"],["mobile data nein","mobile data no"],["Speicher je Menge (Anzahl · geschaetzt):","Memory per set (count · estimated):"],["CPU-Zeit je Aufgabe (Name, Threads, gesamt s, zuletzt s in ","CPU time per task (name, threads, total s, recent s in "],["Threads nach Name (mehr als einer): ","Threads by name (more than one): "],["CPU-Zeit Prozess gesamt (s) · davon laufende Threads · davon bereits beendete Threads: ","CPU time of the process (s) · running threads · finished threads: "],["Beendete Threads nach Name (Name, Anzahl, CPU s; erfasst ","Finished threads by name (name, count, CPU s; recorded "],[" s von "," s of "],["Ankündigungen seit Start: neu ","Announcements since start: new "],[" · erneut "," · repeated "],[" · aus Merkzettel gestrichen "," · removed from the list "],["Blob-Index (Schwelle ab ","Blob index (from "],["): aktiv, ","): active, "],[" SD-Blobs, Alter "," SD blobs, age "],[" s, offene Änderungen "," s, pending changes "],["): wird aufgebaut","): being built"],["): nicht aktiv","): not active"],["Signaturprüfung, verschiedene Claims seit Start: gültig ","Signature check, distinct claims since start: valid "],[" · ungültig "," · invalid "],[" · nicht prüfbar "," · not checkable "],[" · Treffer je Form 1/2/3/4/5/6 (gültig zählt nur Form 5): "," · hits per form 1/2/3/4/5/6 (only form 5 counts as valid): "],["Anfragen an den Node nach Adresse, Server-Zeit (Adresse · Anzahl · Dauer gesamt s · CPU s):","Requests to the node by address, server time (address · count · total s · CPU s):"],["Arbeitsspeicher nach Bereich (gesamt ","Memory by area (total "],[" MB, davon Heap/anonym "," MB, heap/anonymous "],[" MB, Dateien "," MB, files "],["Anfragen der Oberfläche seit Seitenstart (","Requests of the interface since page start ("],[" min offen"," min open"],[", ZU KURZ: die ersten Sekunden nach dem Laden sind ein Stoß, bitte 10 min warten",", TOO SHORT: the first seconds after loading are a burst, please wait 10 min"],["): gesamt ","): total "],[" pro min, davon aus dem Zwischenspeicher "," per min, from the cache "],["Häufigste Adressen (Adresse · Aufrufe · aus Zwischenspeicher · pro min):","Most frequent addresses (address · calls · from cache · per min):"]];
$('ndiag').onclick=async()=>{const L=['LBRY Oxide Diagnose · '+new Date().toLocaleString(LOC)];if(lastRes&&lastRes.ver)L.push('Version '+verText(lastRes));
 /*Erst der Satz oben, dann jede Zeile der Seite, auch die zugeklappten. Knöpfe und leere Werte bleiben weg*/
 L.push('Zustand: '+$('n_state').textContent+' · '+$('n_sub').textContent);if(!$('nr_iroh').hidden)L.push('Brücke: '+($('iroh_sw').dataset.run||'')+' '+$('iroh_sw').textContent+' · '+$('ns_iroh').textContent);
 document.querySelectorAll('#ncard .nr').forEach(r=>{if(r.hidden)return;const a=[...r.children[0].childNodes].map(n=>n.textContent.trim()).filter(Boolean).join(' '),w=r.children[1].cloneNode(true);w.querySelectorAll('button').forEach(x=>x.remove());const b=w.textContent.replace(/\s+/g,' ').trim();if(b&&b!=='–')L.push(a+': '+b)});
 const hb=lastRes&&lastRes.hubs;if(hb)L.push('Wallet-Server: '+(hb.used||'noch keiner benutzt')+' · Ersatz '+(hb.on?(hb.list.filter(x=>!x.own).map(x=>x.a+' '+x.ms+' ms').join(', ')||'keiner')+(hb.at?', gesucht '+new Date(hb.at*1000).toLocaleString(LOC):', noch nicht gesucht'):'aus'));
 const fw=lastRes&&lastRes.fw;if(fw)L.push('Windows-Firewall: '+({open:'offen',closed:'zu',blocked:'gesperrt',locked:'alles blockiert',off:'aus'}[fw]||fw));
 const th=lastRes&&lastRes.thr;if(DROID)L.push('Android-App: '+(droid.app?'verbunden, Akku-Ausnahme '+(droid.bat?'ja':'nein')+', Mitteilung '+(droid.notif?'ja':'nein')+', Mobilnetz '+(droid.metered?'ja':'nein'):'nein')+' · Stufe '+enNow());const ds=lastRes&&lastRes.ds;if(ds&&ds.length){L.push('Speicher je Menge (Anzahl · geschaetzt):');ds.forEach(x=>L.push(' '+x[0]+' · '+x[1]+' · '+(x[2]/1048576).toFixed(1)+' MB'))}if(th&&th.top&&th.top.length){L.push('CPU-Zeit je Aufgabe (Name, Threads, gesamt s, zuletzt s in '+th.win+' s):');th.top.forEach(x=>L.push(' '+x[0]+' · '+x[1]+' · '+x[2]+' · '+x[3]));if(th.cnt&&th.cnt.length)L.push('Threads nach Name (mehr als einer): '+th.cnt.map(x=>x[0]+' ×'+x[1]).join(', '));if(th.proc>=0)L.push('CPU-Zeit Prozess gesamt (s) · davon laufende Threads · davon bereits beendete Threads: '+th.proc+' · '+th.live+' · '+Math.max(0,th.proc-th.live).toFixed(1));if(th.exited&&th.exited.length)L.push('Beendete Threads nach Name (Name, Anzahl, CPU s; erfasst '+th.exited_s+' s von '+Math.max(0,th.proc-th.live).toFixed(1)+' s):\n'+th.exited.map(x=>' '+x[0]+' · '+x[1]+' · '+x[2]).join('\n'));if(th.ann)L.push('Ankündigungen seit Start: neu '+th.ann[0]+' · erneut '+th.ann[1]+' · aus Merkzettel gestrichen '+th.ann[2]);if(th.bi)L.push('Blob-Index (Schwelle ab '+(th.bi[7]?nf(th.bi[7]):'?')+' Blobs): '+(th.bi[0]?'aktiv, '+th.bi[2]+' Blobs, '+(th.bi[3]/1073741824).toFixed(1)+' GB, '+th.bi[4]+' SD-Blobs, Alter '+th.bi[5]+' s, offene Änderungen '+th.bi[6]:(th.bi[1]?'wird aufgebaut':'nicht aktiv')));if(th.sig)L.push('Signaturprüfung, verschiedene Claims seit Start: gültig '+th.sig[0]+' · ungültig '+th.sig[1]+' · nicht prüfbar '+th.sig[2]+(th.sigf?' · Treffer je Form 1/2/3/4/5/6 (gültig zählt nur Form 5): '+th.sigf.join('/'):''));if(th.reqs&&th.reqs.length)L.push('Anfragen an den Node nach Adresse, Server-Zeit (Adresse · Anzahl · Dauer gesamt s · CPU s):\n'+th.reqs.map(x=>' '+x[0]+' · '+x[1]+' · '+x[2]+' · '+x[3]).join('\n'))}
 const mm=lastRes&&lastRes.mem;if(mm&&mm.top&&mm.top.length){L.push('Arbeitsspeicher nach Bereich (gesamt '+Math.round(mm.rss/1024)+' MB, davon Heap/anonym '+Math.round(mm.anon/1024)+' MB, Dateien '+Math.round(mm.file/1024)+' MB):');mm.top.forEach(x=>L.push(' '+x[0]+' · '+(x[1]/1024).toFixed(1)+' MB'))}
 try{const q=window.__fq;if(q){const mi=Math.max(.5,(Date.now()-q.t0)/60000),ks=Object.keys(q.m);let tot=0,cac=0;ks.forEach(k=>{tot+=q.m[k][0];cac+=q.m[k][1]});L.push('Anfragen der Oberfläche seit Seitenstart ('+mi.toFixed(1)+' min offen'+(mi<3?', ZU KURZ: die ersten Sekunden nach dem Laden sind ein Stoß, bitte 10 min warten':'')+'): gesamt '+tot+' = '+(tot/mi).toFixed(1)+' pro min, davon aus dem Zwischenspeicher '+cac);L.push('Häufigste Adressen (Adresse · Aufrufe · aus Zwischenspeicher · pro min):');ks.map(k=>[k,q.m[k][0],q.m[k][1]]).sort((a,b)=>b[1]-a[1]).slice(0,14).forEach(x=>L.push(' '+x[0]+' · '+x[1]+' · '+x[2]+' · '+(x[1]/mi).toFixed(1)))}}catch(e){}
 let t=L.join('\n');if(LANG==='en')NDEN.forEach(p=>{t=t.split(p[0]).join(p[1])});try{await navigator.clipboard.writeText(t);$('nmsg').textContent='kopiert'}catch(e){$('nraw').hidden=false;$('nraw').textContent=t;$('nmsg').textContent='bitte von Hand kopieren'}};
$('nrawb').onclick=()=>{const r=$('nrawj');if(!r.hidden){r.hidden=true;return}r.hidden=false;r.textContent=JSON.stringify({status:cur,resources:lastRes},null,1)};
$('lim_in').oninput=()=>{limDirty=true;$('lim_msg').textContent=''};
$('lim_go').onclick=async()=>{const m=$('lim_msg'),v=Math.floor(+$('lim_in').value);
 if(!(v>=1)){m.textContent='Bitte eine Zahl ab 1 eingeben';return}
 $('lim_go').disabled=true;m.textContent='…';
 try{const r=await fetch('/api/limit/'+v,{method:'POST'});const j=await r.json();
  if(!r.ok||!j.ok){m.textContent=j.error||'Nicht gespeichert'}else{limDirty=false;m.textContent='Gespeichert: '+j.limit_gb+' GB';loadRes()}
 }catch(e){m.textContent='nicht erreichbar'}finally{$('lim_go').disabled=false}};

let biBusy=false;
async function biLoad(){if(!$('bi_card')||biBusy)return;biBusy=true;try{const j=await (await fetch('/api/blobindex')).json();if(!j.ok)return;const st=j.stat||[0,0,0,0,0,-1,0];const d=$('bi_stat');d.textContent='';
 const inp=$('bi_min');if(document.activeElement!==inp)inp.value=j.min;
 let t;if(st[1])t='● '+T0('wird gerade aufgebaut');else if(st[0])t='● '+T0('aktiv')+' · '+nf(st[2])+' '+T0('Blobs')+' · '+fmt(st[3])+' · '+nf(st[4])+' '+T0('Stream-Beschreibungen')+' · '+T0('Stand vor')+' '+(st[5]<0?'?':st[5]>=3600?Math.floor(st[5]/3600)+' h':Math.max(1,Math.floor(st[5]/60))+' min')+(st[6]?' · '+nf(st[6])+' '+T0('offene Änderungen'):'');
 else t=T0('inaktiv')+' · '+nf(j.files)+' '+T0('Blobs')+' · '+T0('schaltet sich ein ab')+' '+nf(j.min);
 d.appendChild(el('div',null,t));if(st[0])d.appendChild(el('div','mut',T0('Arbeitsspeicher für den Index')+': ~'+fmt(st[2]*20)))}catch(e){}finally{biBusy=false}}
window.biLoad=biLoad;
if($('bi_save')){$('bi_save').onclick=async()=>{const m=$('bi_msg');m.textContent='…';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({blob_index_min:String($('bi_min').value||'')})})).json();m.textContent=j.ok?T0('gespeichert'):(j.error||'Fehler');biLoad()}catch(e){m.textContent=T0('nicht erreichbar')}};
 $('bi_scan').onclick=async()=>{const m=$('bi_msg');m.textContent='…';try{const j=await (await fetch('/api/blobindex/rescan',{method:'POST'})).json();m.textContent=j.ok?(j.msg||'ok'):(j.error||'Fehler');setTimeout(biLoad,1500)}catch(e){m.textContent=T0('nicht erreichbar')}}}
function resTick(){clearTimeout(rsTimer);if(!document.hidden&&(tabNow==='node'||tabNow==='speicher'||tabNow==='netz'))loadRes();if(!document.hidden&&tabNow==='speicher'&&++smN%12===0)smLoad();if(!document.hidden&&tabNow==='speicher'){volLoad();if(window.scLoad)scLoad();if(window.kpLoad)kpLoad()}if(!document.hidden&&tabNow==='blobs')biLoad();if(!document.hidden&&tabNow==='wallet'&&document.querySelector('section[data-tab=wallet]').dataset.wg==='trade')kdLoad();rsTimer=setTimeout(resTick,{low:15000,mid:10000,high:5000}[enNow()]||5000)}
resTick();

