/* ---- Brücke (iroh) ---- */
function brSync(){const sd=$('br_o_seed').checked,sv=$('br_o_dir').checked||$('br_o_onr').checked;const m=!sd&&!sv?'aus':sd&&!sv?'seed':!sd&&sv?'serve':'mix';const e=$('br_mode');if(!e)return;if(document.activeElement!==e)e.value=m;e.querySelector('option[value=mix]').hidden=m!=='mix';
 const n={aus:'Dein Node gibt nur direkt ab, ohne Brücke.',seed:'Dein Node gibt direkt ab, wenn er von außen erreichbar ist, sonst über eine Brücke.',serve:'Seeder melden sich bei dir, deine Brücke liefert ihre Blobs an LBRY-Apps aus.',mix:'Die Einzelschalter passen zu keiner der drei Rollen. Du kannst sie unter „Einzelne Funktionen“ ändern.'};const t=$('br_modenote');if(t)t.textContent=T0(n[m])}
function brPaint(){$('br_seed').hidden=!$('br_o_seed').checked;$('br_onr').hidden=!$('br_o_onr').checked;$('br_srv').hidden=!($('br_o_dir').checked||$('br_o_onr').checked);$('br_adv2').hidden=false;{const no=$('br_srv').hidden&&$('br_onr').hidden;$('br_opno').hidden=!no;$('brtb_op').hidden=no;if(no&&typeof brPane==='function')brPane()}brSync();try{brVis();brTiles()}catch(e){}}
function mbit(k){return k>=1000?(k/1000).toFixed(k>=10000?0:1)+' Mbit/s':k+' kbit/s'}
async function brLine(){const e=$('br_line');if(!e)return;try{const j=await (await fetch('/api/line')).json();
 const b=$('br_meas');b.disabled=!!j.running;
 if(j.running){e.textContent=T0('misst')+' '+T0(j.phase||'')+' …';return}
 if(j.up_kbit||j.down_kbit){e.textContent=T0('Upload')+' '+mbit(j.up_kbit)+' · '+T0('Download')+' '+mbit(j.down_kbit)+(j.at?' ('+new Date(j.at*1000).toLocaleDateString()+')':'')}else e.textContent=T0('noch nicht gemessen');
 if(j.error)e.textContent+=' · '+j.error}catch(x){}}
async function brTab(){const box=$('br_tab');if(!box||box.contains(document.activeElement))return;
 try{const j=await (await fetch('/api/bridge/seeders')).json();const jk=JSON.stringify(j.seeders||[]);if(box.__j===jk)return;box.__j=jk;box.textContent='';
  if(!(j.seeders||[]).length){box.appendChild(el('div','sm mut',T0('Noch kein Seeder verbunden.')));return}
  const t=el('table');t.style.cssText='border-collapse:collapse;font-size:13px;width:100%';
  const hr=el('tr');['ID','Name','Blobs','Heute','Max. Blobs','kbit/s','Sperren',''].forEach(h=>{const c=el('th',null,T0(h));c.style.cssText='text-align:left;padding:4px 6px;white-space:nowrap';hr.appendChild(c)});t.appendChild(hr);
  j.seeders.forEach(x=>{const r=el('tr');const td=n=>{const c=el('td');c.style.cssText='padding:4px 6px;white-space:nowrap';if(n)c.appendChild(n);r.appendChild(c);return c};
   const idc=td(el('span',null,(x.connected?'● ':'○ ')+x.id.slice(0,10)+'…'));idc.title=x.id;idc.style.fontFamily='monospace';
   const mk=(v,w)=>{const i=document.createElement('input');i.value=v==null?'':v;i.style.cssText='width:'+w+';padding:4px;border-radius:8px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';return i};
   const nm=mk(x.name,'110px'),cp=mk(x.cap,'80px'),bw=mk(x.bw,'70px');bw.placeholder=x.eff?String(x.eff):'';bw.title=T0('Gemessen')+': '+mbit(x.peak||0)+' · '+T0('gilt jetzt')+': '+(x.eff?mbit(x.eff):T0('unbegrenzt'));const bl=document.createElement('input');bl.type='checkbox';bl.checked=!!x.blocked;
   td(nm);td(el('span',null,String(x.hashes)));td(el('span',null,fmt(x.bytes_today||0)));td(cp);td(bw);td(bl);
   const b=el('button',null,T0('Seeder speichern'));b.onclick=async()=>{b.disabled=true;try{const q=new URLSearchParams({id:x.id,name:nm.value,cap:cp.value,bw:bw.value,blocked:bl.checked?'1':'0'});const jj=await (await fetch('/api/bridge/seeder?'+q.toString(),{method:'POST'})).json();b.textContent=jj.ok?T0('gespeichert'):(jj.error||'Fehler')}catch(e){b.textContent=T0('Fehler')}finally{b.disabled=false}};td(b);
   t.appendChild(r)});box.appendChild(t)}catch(e){}}
/* Was ist gerade möglich? Eine Zeile je Gerät mit Ampel, Rolle und Klartext. */
async function brCan(st,g,has,lm){const box0=$('br_can');if(!box0)return;const box=document.createElement('div');
 const pm=window.BRPM||null,P=brPoss();let se=[];
 if(st.mode==='serve'){try{se=(await (await fetch('/api/bridge/seeders')).json()).seeders||[]}catch(e){}}
 const on=(k,leg)=>has?g(k)==='1':leg;
 const det=document.createElement('details');det.className='mdet';det.style.marginTop='12px';{const sm=document.createElement('summary');sm.className='sm';const sb=el('b',null,T0('Alle Angaben und Geräte'));sm.appendChild(sb);det.appendChild(sm)}
 const dot=k=>{const d=el('span');d.style.cssText='width:10px;height:10px;border-radius:50%;flex:none;display:inline-block;'+(k==='ok'?'background:var(--ok,#2fb8b0)':k==='warn'?'background:#e3a93f':'border:2px solid var(--mut);box-sizing:border-box');d.setAttribute('aria-hidden','true');return d};

 const row=(ok,who,role,can,why)=>{const r=el('div');r.style.cssText='display:flex;gap:8px;align-items:baseline;flex-wrap:wrap;margin-top:6px;padding:8px 10px;border:1px solid var(--bd);border-radius:10px;background:var(--soft)';
  const d=el('span',null,ok===1?'●':ok===0?'○':'◌');d.style.color=ok===1?'var(--ok,#2fb8b0)':'var(--mut)';r.appendChild(d);
  const w=el('b',null,who);w.style.cssText='font-family:monospace';r.appendChild(w);r.appendChild(el('span','mut',role));
  const c=el('div','sm',can);c.style.cssText='flex-basis:100%';r.appendChild(c);if(why){const y=el('div','sm mut',why);y.style.cssText='flex-basis:100%';r.appendChild(y)}det.appendChild(r)};
 const links=st.links||[];let hk='off',ht,hs='';
 if(st.mode==='serve'){hk='ok';ht=T0('Die Brücke läuft');hs=T0('Verbundene Seeder: ')+(st.seeders||0)}
 else if(st.mode==='seed'){if(st.connected){hk='ok';ht=T0('Alles in Ordnung: LBRY-Apps können deine Blobs holen');hs=T0('Verbunden mit')+' '+links.filter(x=>x.connected).length+' '+T0('von')+' '+links.length+' '+T0('Brücken')}
  else{hk='warn';ht=T0('Noch keine Verbindung zu einer Brücke');hs=T0('Der Node versucht es alle 60 Sekunden.')}}
 else{ht=T0('iroh ist aus');hs=T0('Dein Node nimmt wie bisher am LBRY-Netz teil.')}
 const hero=el('div');hero.style.cssText='display:flex;gap:14px;align-items:center;padding:14px 16px;border-radius:12px;border:1px solid var(--bd);background:'+(hk==='ok'?'rgba(47,184,176,.12)':hk==='warn'?'rgba(227,169,63,.12)':'var(--soft)');
 hero.appendChild(dot(hk));const hc=el('div');hc.appendChild(el('div',null,ht)).style.cssText='font-weight:650';if(hs)hc.appendChild(el('div','sm mut',hs));hero.appendChild(hc);box.appendChild(hero);
 const tl=[];
 if(st.mode==='seed'){
  const up=!!st.connected;
  tl.push([T0('Brücke'),up?'ok':'warn',up?T0('Verbunden'):T0('Verbinde …'),up?T0('Sie kann Blobs bei dir abholen.'):T0('Bis dahin kann niemand über eine Brücke bei dir holen.')]);
  if(st.reach){const r=st.reach;let d;
   if(r.ok)d=T0('Die Brücke erreicht dich von außen auf Port')+' '+r.port+'.';
   else if(r.why==='privat')d=T0('Deine Adresse ist nicht öffentlich (Router mit NAT oder CGNAT)')+'. '+T0('Du bleibst Seeder.');
   else if(r.why==='zu')d=T0('Die Brücke kam nicht durch: Router oder Firewall blockiert Port')+' '+r.port+'. '+T0('Du bleibst Seeder.');
   else d=T0('Prüfung nicht möglich')+': '+(r.why||'');
   tl.push([T0('Von außen erreichbar'),r.ok?'ok':'off',r.ok?T0('Ja'):T0('Nein'),d])}}
 else if(st.mode==='serve'){
  const onr=on('offer_onramp',true),dir=on('offer_dir',true);
  tl.push([T0('Seeder annehmen'),'ok',String(st.seeders||0),T0('Verbundene Seeder: ')+(st.seeders||0)]);
  tl.push([T0('LBRY-Apps bedienen (Onramp)'),onr?'ok':'off',onr?T0('an'):T0('aus'),onr?T0('Blobs der Seeder gehen an LBRY-Apps.'):T0('aus: LBRY-Apps bekommen von dieser Brücke nichts. Schalte „Onramp sein“ ein.')]);
  tl.push([T0('Verzeichnis sein'),dir?'ok':'off',dir?T0('an'):T0('aus'),dir?T0('Andere Nodes können hier nach Brücken und Seedern fragen.'):T0('aus: diese Brücke beantwortet keine Fragen nach Seedern.')])}
 if(pm&&P.router){const pt=[];let pok=false;
  if(pm.v4==='ok'){pok=true;pt.push(T0('IPv4: Der Router hat den Port freigegeben.'))}
  else if(pm.v4==='unwirksam')pt.push(T0('IPv4: Der Router hat die Freigabe angenommen, aber seine Adresse ist nicht öffentlich (DS-Lite oder CGNAT). Über IPv4 kommt von außen nichts an.'));
  else if(pm.v4==='abgelehnt')pt.push(T0('IPv4: Der Router hat die Freigabe abgelehnt.')+(pm.v4_msg?' ('+pm.v4_msg+')':''));
  if(pm.v6==='ok'){pok=true;pt.push(T0('IPv6: Der Router lässt eingehende Verbindungen zu.'))}
  else if(pm.v6==='kein_pinhole')pt.push(T0('IPv6: Der Router kann keine IPv6-Freigabe per Programm. Trage sie im Router von Hand ein (zum Beispiel unter „IPv6 Host Exposure“).'));
  else if(pm.v6==='abgelehnt')pt.push(T0('IPv6: Der Router hat die Freigabe abgelehnt.')+(pm.v6_msg?' ('+pm.v6_msg+')':''));
  tl.push([T0('Port-Freigabe am Router'),pok?'ok':'warn',pok?T0('Freigegeben'):T0('Keine Freigabe'),pt.join(' ')])}
 if(tl.length){const gr=el('div');gr.style.cssText='display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:10px;margin-top:10px';
  tl.forEach(x=>{const c=el('div');c.style.cssText='padding:12px 14px;border:1px solid var(--bd);border-radius:12px;background:var(--soft)';
   const l=el('div','sm mut',x[0]);l.style.cssText='font-size:12px';c.appendChild(l);
   const v=el('div');v.style.cssText='display:flex;align-items:center;gap:8px;font-weight:650;margin-top:4px';v.appendChild(dot(x[1]));v.appendChild(el('span',null,x[2]));c.appendChild(v);
   const d=el('div','sm mut',x[3]);d.style.cssText='margin-top:4px;font-size:13px';c.appendChild(d);gr.appendChild(c)});det.appendChild(gr)}
 if(st.mode==='serve'||st.mode==='seed'){const head=el('div','sm mut',T0('Geräte'));head.style.cssText='margin-top:14px;font-weight:600';det.appendChild(head)}
 if(st.mode==='serve'){
  if(!se.length)det.appendChild(el('div','sm mut',T0('Noch kein Seeder verbunden.')));
  se.forEach(x=>{const why=[];let ok=x.connected?1:0;let can=x.connected?T0('Liefert Blobs an die Brücke (') + x.hashes+T0(' gemeldet).'):T0('Nicht verbunden: die Brücke kann von hier nichts holen.');
   if(x.blocked){ok=0;can=T0('Gesperrt: die Brücke holt nichts von diesem Seeder.');why.push(T0('Von dir gesperrt oder wegen Fehlern ausgeschlossen.'))}
   if(x.strikes>0)why.push(T0('Fehlpunkte: ')+x.strikes+' / 5 ('+T0('nur falsche Daten zählen')+')');
   if(x.cap!=null)why.push(T0('Höchstens ')+x.cap+T0(' Blobs erlaubt.'));
   if(x.eff)why.push(T0('Geschwindigkeit begrenzt auf ')+mbit(x.eff)+'.');
   row(ok,x.id.slice(0,12)+'…',x.name?'('+x.name+')':T0('Seeder'),can,why.join(' '))})}
 else if(st.mode==='seed'){
  const ls=st.links||[];if(!ls.length)det.appendChild(el('div','sm mut',T0('Noch keine Brücke gefunden.')));
  ls.forEach(x=>row(x.connected?1:0,x.id.slice(0,12)+'…',T0('Brücke'),x.connected?T0('Verbunden: sie kann Blobs bei mir abholen und an LBRY-Apps ausliefern.'):T0('Verbinde …: bis dahin kann niemand über diese Brücke bei mir holen.'),''))}
 
 if(st.mode==='serve'||st.mode==='seed'){const w=el('div','sm mut',T0('Ob eine Verbindung direkt oder über ein Relay läuft, zeigt diese Version noch nicht an.'));w.style.cssText='margin-top:8px';det.appendChild(w)}


 // ---- A: Weg der Daten, C: Checkliste + Wochenbilanz ----
 {const stt=st.stats||{},up=!!st.connected;const agoS=s=>s<90?s+' s':s<5400?Math.round(s/60)+' Min':s<172800?Math.round(s/3600)+' Std':Math.round(s/86400)+' T';
  const lastTxt=stt.last_get>=0?T0('vor')+' '+agoS(stt.last_get):T0('noch keiner seit dem Start');
  const nd=(ic,t,sub,on)=>{const n=el('div');n.style.cssText='flex:1 1 130px;min-width:120px;padding:12px;border-radius:14px;text-align:center;border:2px solid '+(on?'var(--ok,#2fb8b0)':'var(--bd)')+';background:'+(on?'rgba(47,184,176,.12)':'var(--soft)');
   const i=el('div',null,ic);i.style.cssText='font-size:28px';n.appendChild(i);const b=el('div',null,t);b.style.cssText='font-weight:650';n.appendChild(b);const u=el('div','sm mut',sub);u.style.cssText='font-size:12px;margin-top:2px';n.appendChild(u);return n};
  const ln=(t,sub,solid,on)=>{const l=el('div');l.style.cssText='flex:1 1 70px;min-width:64px;text-align:center;align-self:center;font-size:12px';
   const a1=el('div',null,t);a1.style.cssText='font-weight:650;color:'+(on?'var(--ok,#2fb8b0)':'var(--mut)');l.appendChild(a1);
   const bar=el('div');bar.style.cssText='border-top:4px '+(solid?'solid':'dashed')+' '+(on?'var(--ok,#2fb8b0)':'var(--bd)')+';margin:5px 0';l.appendChild(bar);
   const c1=el('div','mut',sub);l.appendChild(c1);return l};
  const stile=(k,v,sub)=>{const c=el('div');c.style.cssText='flex:1 1 150px;padding:10px 12px;border-radius:12px;background:var(--soft);border:1px solid var(--bd)';const a1=el('div','sm mut',k);a1.style.cssText='font-size:12px';c.appendChild(a1);const b1=el('div',null,v);b1.style.cssText='font-weight:700;font-size:18px';c.appendChild(b1);if(sub){const d1=el('div','sm mut',sub);d1.style.cssText='font-size:12px';c.appendChild(d1)}return c};
  if(st.mode==='seed'||st.mode==='serve'){
   const fl=el('div');fl.style.cssText='display:flex;align-items:stretch;flex-wrap:wrap;gap:6px;margin-top:14px';
   const tiles=el('div');tiles.style.cssText='display:flex;gap:10px;flex-wrap:wrap;margin-top:12px';
   if(st.mode==='seed'){
    fl.appendChild(nd('📱',T0('Du (Seeder)'),(stt.offered||0)+' '+T0('Blobs im Angebot'),true));
    fl.appendChild(ln(up?T0('verbunden'):T0('verbinde …'),(links.filter(x=>x.connected).length)+' / '+links.length,up,up));
    fl.appendChild(nd('🌉',T0('Brücke'),up&&st.bridge?st.bridge.slice(0,10)+'…':T0('wird gesucht'),up));
    fl.appendChild(ln(T0('LBRY-Apps'),stt.last_get>=0?T0('zuletzt')+' '+lastTxt.replace(T0('vor')+' ',''):'',false,stt.last_get>=0&&stt.last_get<600));
    fl.appendChild(nd('🖥️',T0('LBRY-Nutzer'),T0('Desktop-App, LBRY-Netz'),false));
    tiles.appendChild(stile(T0('Heute weitergegeben'),fmt(stt.today||0),stt.limit?T0('von')+' '+fmt(stt.limit)+' '+T0('Tageslimit'):T0('ohne Tageslimit')));
    tiles.appendChild(stile(T0('Letzter Abruf'),lastTxt,''));
    tiles.appendChild(stile(T0('Blobs im Angebot'),String(stt.offered||0),T0('der Brücke gemeldet')))}
   else{
    const onr=on('offer_onramp',true);
    fl.appendChild(nd('📱',T0('Seeder'),(st.seeders||0)+' '+T0('verbunden'),(st.seeders||0)>0));
    fl.appendChild(ln(T0('melden Blobs'),String(st.hashes||0)+' Hashes',true,(st.seeders||0)>0));
    fl.appendChild(nd('🌉',T0('Du (Brücke)'),T0('öffentliche Adresse'),true));
    fl.appendChild(ln(T0('LBRY-Apps'),onr?T0('werden bedient'):T0('aus'),false,onr));
    fl.appendChild(nd('🖥️',T0('LBRY-Nutzer'),T0('Desktop-App, LBRY-Netz'),false));
    tiles.appendChild(stile(T0('Seeder'),String(st.seeders||0),T0('gerade verbunden')));
    tiles.appendChild(stile(T0('Im LBRY-Netz angekündigt'),String(st.hashes||0),T0('Beschreibung + erster Blob je Stream')));
    tiles.appendChild(stile(T0('LBRY-Apps'),onr?T0('an'):T0('aus'),''))}
   box.appendChild(fl);box.appendChild(tiles);
   // C: Checkliste
   const cl=el('div');cl.style.cssText='margin-top:14px';const ch=el('div','sm mut',T0('So weit bist du'));ch.style.cssText='font-weight:600';cl.appendChild(ch);
   const step=(k,t,d,r)=>{const w=el('div');w.style.cssText='display:flex;gap:10px;align-items:flex-start;margin-top:6px;padding:9px 11px;border-radius:12px;background:var(--soft);border:1px solid var(--bd)';
    const c=el('div',null,k==='ok'?'✓':k==='warn'?'!':'–');c.style.cssText='flex:none;width:26px;height:26px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-weight:700;color:#fff;background:'+(k==='ok'?'var(--ok,#2fb8b0)':k==='warn'?'#e3a93f':'var(--mut)');w.appendChild(c);
    const m=el('div');m.style.cssText='flex:1';const a1=el('div',null,t);a1.style.cssText='font-weight:650';m.appendChild(a1);const b1=el('div','sm mut',d);b1.style.cssText='font-size:13px';m.appendChild(b1);w.appendChild(m);
    const rr=el('div',null,r);rr.style.cssText='font-size:13px;font-weight:700;white-space:nowrap;color:'+(k==='ok'?'var(--ok,#2fb8b0)':k==='warn'?'#c98515':'var(--mut)');w.appendChild(rr);cl.appendChild(w)};
   if(st.mode==='seed'){
    step(up?'ok':'warn',T0('Mit einer Brücke verbunden'),up?T0('Sie holt Blobs bei dir ab.'):T0('Der Node versucht es alle 60 Sekunden.'),up?T0('fertig'):T0('läuft'));
    step(up&&(stt.offered||0)>0?'ok':(up?'warn':'off'),T0('Brücke kennt dein Angebot'),(stt.offered||0)>0?(stt.offered+' '+T0('Blobs gemeldet. Im LBRY-Netz stehen nur Beschreibung und erster Blob jedes Streams.')):T0('Dein Angebot ist leer: es gibt nichts zu melden.'),up&&(stt.offered||0)>0?T0('fertig'):(up?T0('leer'):'–'));
    step(up?'ok':'off',T0('Direkter Weg über iroh'),up?T0('iroh baut die Verbindung selbst auf, auch hinter NAT und CGNAT (Hole-Punching, sonst über ein Relay). Ob direkt oder Relay, zeigt diese Version noch nicht an.'):T0('Sobald die Brücke verbunden ist, sucht iroh den besten Weg selbst.'),up?T0('ja'):'–');
    step(stt.last_get>=0&&stt.last_get<600?'ok':'off',T0('LBRY-Apps laden bei dir'),stt.last_get>=0?T0('Letzter Abruf')+' '+lastTxt+'.':T0('Seit dem Start hat noch niemand bei dir geholt.'),stt.last_get>=0&&stt.last_get<600?T0('aktiv'):T0('wartet'))}
   else{
    const onr=on('offer_onramp',true),dir=on('offer_dir',true);
    step('ok',T0('Läuft als Brücke'),T0('Deine Adresse ist öffentlich, Seeder können sich verbinden.'),T0('fertig'));
    step((st.seeders||0)>0?'ok':'warn',T0('Seeder verbunden'),(st.seeders||0)>0?(st.seeders+' '+T0('Seeder verbunden')+', '+(st.hashes||0)+' '+T0('Hashes im LBRY-Netz angekündigt.')):T0('Noch kein Seeder hat sich gemeldet.'),(st.seeders||0)>0?T0('fertig'):T0('wartet'));
    step(onr?'ok':'warn',T0('LBRY-Apps bedienen'),onr?T0('Blobs der Seeder gehen an LBRY-Apps.'):T0('Aus: LBRY-Apps bekommen nichts. Schalte „Onramp sein“ ein.'),onr?T0('an'):T0('aus'));
    step(dir?'ok':'off',T0('Verzeichnis sein'),dir?T0('Andere Nodes können hier nach Seedern fragen.'):T0('Aus: diese Brücke beantwortet keine Fragen nach Seedern.'),dir?T0('an'):T0('aus'))}
   box.appendChild(cl);
   if(st.mode==='seed'&&Array.isArray(stt.week)){const mx=Math.max(1,...stt.week),wk=stt.week.reduce((a,b)=>a+b,0);
    const sp=el('div');sp.style.cssText='margin-top:14px';const sh=el('div','sm mut',T0('Weitergegeben in 7 Tagen')+': '+fmt(wk));sh.style.cssText='font-weight:600';sp.appendChild(sh);
    const bars=el('div');bars.style.cssText='display:flex;align-items:flex-end;gap:6px;height:64px;margin-top:6px';
    stt.week.forEach((v,ix)=>{const bb=el('div');bb.title=fmt(v);bb.style.cssText='flex:1;border-radius:4px 4px 0 0;min-height:3px;height:'+Math.max(4,Math.round(v/mx*100))+'%;background:'+(ix===6?'var(--accent,#2f7fe0)':'var(--ok,#2fb8b0)');bars.appendChild(bb)});sp.appendChild(bars);
    const dl=el('div');dl.style.cssText='display:flex;gap:6px;font-size:11px;margin-top:2px';const dn=['So','Mo','Di','Mi','Do','Fr','Sa'];stt.week.forEach((v,ix)=>{const d=new Date(Date.now()-(6-ix)*86400000);const x=el('span','mut',ix===6?T0('Heute'):dn[d.getDay()]);x.style.cssText='flex:1;text-align:center';dl.appendChild(x)});sp.appendChild(dl);box.appendChild(sp)}}
  // Was ist möglich? (automatisch erkannt)
  {const P=brPoss();const rec=el('div','sm');rec.style.cssText='margin-top:12px;padding:10px 12px;border-radius:12px;background:rgba(227,169,63,.10);border:1px solid rgba(227,169,63,.35);font-size:13px';
   const want=P.serve?T0('Dein Node ist von außen erreichbar: Er kann direkt abgeben.'):T0('Dein Node ist von außen nicht erreichbar: Abgeben geht über eine Brücke.');
   const cur=st.mode==='serve'?'Brücke':st.mode==='seed'?'Seeder':'aus';
   rec.textContent='💡 '+want+' '+T0('Aktuell')+': '+T0(cur)+'.'+((st.mode==='off'||!st.mode)?' '+T0('Empfehlung')+': '+T0('Seeder')+' '+T0('(unter Einstellungen wählen)')+'.':'');
   box.appendChild(rec)}
  box.appendChild(det)}
 {const od=box0.querySelector('details.mdet');if(od&&od.open)det.open=true}
 const hh=box.innerHTML;if(box0.__h!==hh){box0.__h=hh;box0.replaceChildren(...box.childNodes)}}
function brPoss(){const st=window.BRST||{},pm=window.BRPM||null,cp=window.BRCAP;
 return{serve:st.mode==='serve'||(cp?!!cp.serve.ok:st.mode==='serve'||!!(pm&&(pm.local_public||pm.v4==='ok'))||!!(st.reach&&st.reach.ok)),
  router:!!pm&&pm.v4!=='aus'&&pm.v4!=='suche'&&((!!pm.v4&&pm.v4!=='kein_router')||(!!pm.v6&&pm.v6!=='kein_router'))}}
function brVis(){const e=$('br_mode');if(!e)return;const v=e.value,P=brPoss();const sh=(i,b)=>{$(i).style.display=b?'block':'none'};
 sh('brl_pm',P.router);sh('brl_seed',v==='mix');sh('brl_dir',v==='serve'||v==='mix');sh('brl_onr',v==='serve'||v==='mix');sh('brl_direct',v==='seed'||v==='mix');sh('brl_dcl',v==='seed'||v==='mix');
 $('br_adv1').hidden=!['brl_pm','brl_seed','brl_dir','brl_onr','brl_direct','brl_dcl'].some(i=>$(i).style.display!=='none')}
function brTiles(){const box=$('br_roles'),e=$('br_mode');if(!box||!e)return;const v=e.value,P=brPoss();
 const defs=[['aus',T0('Nur direkt'),T0('Ohne Brücke. Geht nur mit offenem Port.')],['seed',T0('Seeder'),T0('Direkt, wenn ich erreichbar bin, sonst über eine Brücke.')]];
 if(P.serve||v==='serve')defs.push(['serve',T0('Brücke'),T0('Freiwillig: Ich reiche auch Daten anderer weiter.')]);
 const sig=v+'|'+defs.length;if(box.__s===sig)return;box.__s=sig;
 box.textContent='';const lb=el('div','sm mut',T0('Deine Rolle'));lb.style.cssText='font-weight:600;margin-bottom:6px';box.appendChild(lb);
 const gr=el('div');gr.style.cssText='display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:10px';
 defs.forEach(([k,t,d])=>{const b=document.createElement('button');b.type='button';const sel=v===k;
  b.style.cssText='text-align:left;padding:12px 14px;border-radius:12px;cursor:pointer;color:var(--fg);font:inherit;min-height:44px;'+(sel?'border:2px solid var(--ok,#2fb8b0);background:rgba(47,184,176,.12)':'border:1px solid var(--bd);background:var(--soft)');
  b.setAttribute('aria-pressed',sel?'true':'false');
  const h=el('div',null,t);h.style.cssText='font-weight:650';b.appendChild(h);const x=el('div','sm mut',d);x.style.cssText='margin-top:4px;font-size:13px';b.appendChild(x);
  b.onclick=()=>{e.value=k;e.onchange&&e.onchange();window.brRoleApply&&brRoleApply(k)};gr.appendChild(b)});
 box.appendChild(gr);
 if(v==='mix'){const n=el('div','sm mut',T0('Deine Einzelschalter passen zu keiner Rolle. Du kannst sie unter „Weitere Optionen“ ändern.'));n.style.cssText='margin-top:6px';box.appendChild(n)}
 else if(!P.serve){const n=el('div','sm mut',T0('Der Betrieb als Brücke braucht eine öffentliche Adresse und ist hier nicht möglich.'));n.style.cssText='margin-top:6px;font-size:13px';box.appendChild(n)}}
