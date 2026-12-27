/*ROLEAPPLY-V1*/window.brRoleApply=function(k){const m=document.getElementById('br_msg'),T=x=>window.tr?window.tr(x):x;
 const b=k==='serve'?{offer_seed:'0',offer_dir:'1',offer_onramp:'1'}:k==='seed'?{offer_seed:'1',offer_dir:'0',offer_onramp:'0'}:{offer_seed:'0',offer_dir:'0',offer_onramp:'0'};
 if(m)m.textContent=T('Rolle wird umgeschaltet …');
 fetch('/api/settings',{method:'POST',body:JSON.stringify(b)}).then(x=>x.json()).then(()=>{window.BRDIRTY=0;[2500,6000].forEach(t=>setTimeout(()=>{try{brLoad()}catch(e){}if(m&&t===6000)m.textContent=T('Jetzt aktiv')+': '+({serve:T('Brücke'),seed:T('Seeder')}[k]||T('Nur direkt'))},t))}).catch(()=>{if(m)m.textContent=T('Umschalten fehlgeschlagen.')})};
async function brLoad(){if(!$('br_card'))return;
 try{const [st,se,pm,cp]=await Promise.all([fetch('/api/bridge').then(r=>r.json()),fetch('/api/settings').then(r=>r.json()),fetch('/api/portmap').then(r=>r.json()).catch(()=>null),fetch('/api/capabilities').then(r=>r.json()).catch(()=>null)]);
  window.BRST=st;window.BRPM=pm;window.BRCAP=cp;
  if(!st.available){$('br_na').hidden=false;$('br_body').hidden=true;return}
  $('br_na').hidden=true;$('br_body').hidden=false;
  const g=k=>{const x=((se&&se.settings)||[]).find(y=>y.key===k);return x?(x.value!==''&&x.value!=null?x.value:x.default):''};
  const lm=g('bridge_mode'),has=['offer_seed','offer_dir','offer_onramp'].some(k=>g(k)!=='');
  const on=(k,leg)=>has?g(k)==='1':leg;
  [['br_o_seed','offer_seed',lm==='seed'],['br_o_dir','offer_dir',lm==='serve'],['br_o_onr','offer_onramp',lm==='serve'],['br_o_direct','offer_direct_ok',false]].forEach(([i,k,l])=>{if(!window.BRDIRTY&&document.activeElement!==$(i))$(i).checked=k==='offer_direct_ok'?g(k)==='1':on(k,l)});
  if(!window.BRDIRTY&&document.activeElement!==$('br_dcl'))$('br_dcl').checked=g('direct_client')==='1';
  if(!window.BRDIRTY&&document.activeElement!==$('br_o_pm'))$('br_o_pm').checked=g('portmap')!=='0';
  if(!window.BRDIRTY&&document.activeElement!==$('br_omb'))$('br_omb').value=g('onramp_mb_day')||'20480';
  [['br_bwp','bridge_bw_pct','0'],['br_sbwp','bridge_seed_bw_pct','0'],['br_ms','bridge_max_seeders','256'],['br_cap','bridge_cap_hashes','1000000'],['br_bw','bridge_bw_kbit','0'],['br_sbw','bridge_seed_bw_kbit','0']].forEach(([i,k,d])=>{if(!window.BRDIRTY&&document.activeElement!==$(i)){const v=g(k)||d;/*20000 war die alte Voreinstellung*/$(i).value=k==='bridge_cap_hashes'&&v==='20000'?d:v}});
  [['br_keep','onramp_keep','0'],['br_cdays','onramp_cache_days','7'],['br_cgb','onramp_cache_gb','20']].forEach(([i,k,d])=>{if(!window.BRDIRTY&&document.activeElement!==$(i))$(i).value=g(k)!==''?g(k):d});
  if(st.cache&&$('br_cinfo'))$('br_cinfo').textContent='Im Zwischenspeicher: '+st.cache.files+' Blobs, '+fmt(st.cache.bytes);
  if(st.mode==='serve')brTab();
  if(!window.BRDIRTY&&document.activeElement!==$('br_id'))$('br_id').value=g('bridge_id')||'';
  if(document.activeElement!==$('br_mb'))$('br_mb').value=g('seed_mb_day')||'2048';
  if(document.activeElement!==$('br_scope'))$('br_scope').value=g('seed_scope')||'angeboten';
  brCan(st,g,has,lm)
  brPaint();
  const box0=$('br_stat'),box=document.createElement('div');
  const row=(k,v,cls)=>{const d=el('div');d.appendChild(el('span','mut',T0(k)+': '));const b=el('b',cls||null,v);d.appendChild(b);box.appendChild(d);return b};
  if(st.mode==='serve'){row('Status',T0('läuft als Brücke'));row('Angemeldete Seeder',String(st.seeders));if(st.videos)row('Angebotene Videos',String(st.videos));if(st.hashes||!st.videos)row('Angebotene Blobs',String(st.hashes));
   const b=row('Brücken-ID',st.id);b.style.cssText='font-family:monospace;word-break:break-all;user-select:all'}
  else if(st.mode==='seed'){row('Status',st.connected?T0('mit der Brücke verbunden'):T0('verbinde …'));const b=row('Eigene ID',st.id);b.style.cssText='font-family:monospace;word-break:break-all'}
  else row('Status',T0('aus'))
  if(st.mode==='seed'&&Array.isArray(st.links)&&st.links.length){row('Verbindungen',st.links.filter(x=>x.connected).length+' / '+st.links.length)}
  if(Array.isArray(st.found)&&st.found.length){box.appendChild(el('div','mut',T0('Gefundene Brücken')+':'));st.found.forEach(f=>{const d=el('div');d.style.cssText='font-family:monospace;word-break:break-all;font-size:12px';d.textContent=f.id.slice(0,16)+'… '+(f.addr||T0('manuell'))+(f.ms?' · '+f.ms+' ms':'')+((st.links||[]).some(l=>l.id===f.id&&l.connected)?' ●':'');box.appendChild(d)})}
  const hs=box.innerHTML;if(box0.__h!==hs){box0.__h=hs;box0.replaceChildren(...box.childNodes)}
 }catch(e){}}
(function(){const bar=$('rf_tabs');if(!bar)return;
 function show(p){let l=p||'ue';try{if(!p)l=localStorage.getItem('rf_pane')||'ue'}catch(e){}
  bar.querySelectorAll('.brtb').forEach(b=>b.classList.toggle('on',b.dataset.rp===l));
  document.querySelectorAll('#rn [data-rp]:not(.brtb)').forEach(d=>{d.hidden=d.dataset.rp!==l});
  if(p){try{localStorage.setItem('rf_pane',p)}catch(e){}}}
 bar.onclick=e=>{const b=e.target.closest('.brtb');if(b)show(b.dataset.rp)};show()})();
(function(){const bar=$('br_tabs');if(!bar)return;
 function show(p){let l='nz';try{l=p||localStorage.getItem('br_pane')||'nz'}catch(e){}if(l==='ue')l='nz';
  if(l==='op'&&$('brtb_op').hidden)l='ue';
  bar.querySelectorAll('.brtb').forEach(b=>b.classList.toggle('on',b.dataset.bp===l));
  document.querySelectorAll('#br_body [data-bp]:not(.brtb)').forEach(d=>{d.hidden=d.dataset.bp!==l});
  $('br_savebar').style.display=(l==='ei'||l==='op')?'flex':'none';
  if(p){try{localStorage.setItem('br_pane',p)}catch(e){}}}
 bar.onclick=e=>{const b=e.target.closest('.brtb');if(b)show(b.dataset.bp)};
 window.brPane=()=>show();show();})();
/* Reiter „Netz“: Brückensuche und Zähler. Die Szene darüber (SCENE-V1) zeigt die Live-Werte. */
(function(){if(!$('nz_found'))return;const wd=()=>/^direct/.test((window.szWay?szWay():{}).giving||'');
 let live=true,last={mode:'?'};
 try{if(!localStorage.getItem('nz_info_seen')){$('nz_info').classList.remove('shut');$('nz_ih').setAttribute('aria-expanded','true');localStorage.setItem('nz_info_seen','1')}}catch(e){}
 const ih=$('nz_ih');const tg=()=>{const o=$('nz_info').classList.toggle('shut');ih.setAttribute('aria-expanded',o?'false':'true')};
 ih.onclick=tg;ih.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();tg()}};
 async function load(){
  let st=null,se=[];
  try{st=await (await fetch('/api/bridge')).json()}catch(e){}
  if(st&&st.available&&(!st.mode||st.mode==='off')&&window.szHeld&&window.szHeld())return;
  if(!st||!st.available||!st.mode||st.mode==='off'){$('nz_strip').hidden=true;$('nz_found').hidden=true;$('nz_s1').textContent='';$('nz_s2').textContent='';return}
  if(st.mode==='serve'){try{se=(await (await fetch('/api/bridge/seeders')).json()).seeders||[]}catch(e){}}
  last={mode:st.mode,st,se};paint()}
 function paint(){
  const {mode,st,se}=last;
  const pk=JSON.stringify([mode,(se||[]).map(x=>[x.id,x.connected,x.hashes]),st&&st.links,st&&st.found,st&&st.stats&&st.stats.offered]);if(paint._k===pk&&!$('nz_found').hidden)return;paint._k=pk;
  $('nz_found').hidden=false;$('nz_strip').hidden=false;
  if(mode==='serve'){
   const con=se.filter(x=>x.connected).length,hs=se.filter(x=>x.connected).reduce((n,x)=>n+(x.videos!=null?x.videos:x.hashes||0),0),vd=se.some(x=>x.connected&&x.videos!=null);
   $('nz_s1').innerHTML='';$('nz_s1').append(el('b',null,con+' '+T0('von')+' '+se.length),document.createTextNode(' '+T0('Seedern verbunden')));
   $('nz_s2').innerHTML='';$('nz_s2').append(el('b',null,String(hs)),document.createTextNode(' '+T0(vd?'Videos':'Teile')));
  }else{
   const links=st.links||[],con=links.filter(x=>x.connected).length,s=st.stats||{};
   $('nz_s1').innerHTML='';if(wd())$('nz_s1').append(el('b',null,T0('Direkt')),document.createTextNode(', '+T0('ohne Brücke')));else $('nz_s1').append(el('b',null,con+' '+T0('von')+' '+links.length),document.createTextNode(' '+T0('Brücken verbunden')));
   $('nz_s2').innerHTML='';$('nz_s2').append(el('b',null,String(s.videos||s.offered||0)),document.createTextNode(' '+T0(s.videos?'Videos angeboten':'Teile angeboten')));
  }
  fillFound(st)}
 function fillFound(st){const f=$('nz_found');const seedm=last.mode!=='serve';
  if(!f.dataset.init){f.dataset.init='1';f.textContent='';
   const hd=el('div','nz-fh');hd.appendChild(el('b',null,T0('Brücke finden')));const go=el('button','alt',T0('Jetzt suchen'));go.type='button';go.id='nz_fgo';hd.appendChild(go);f.appendChild(hd);
   f.appendChild(el('div','sm mut','')).id='nz_fs';f.appendChild(el('div',null,'')).id='nz_fl';
   const fm=el('div','nz-fm');fm.id='nz_fm';fm.appendChild(el('div','sm mut',T0('Du kennst eine Brücke? Trage ihre ID ein (64 Zeichen).')));fm.appendChild(el('div','sm mut',T0('Mit @IP:Port dahinter klappt es auch ohne die n0-Server, zum Beispiel ID@203.0.113.5:7843.')));
   const inp=el('input');inp.id='nz_fid';inp.type='text';inp.maxLength=120;inp.autocomplete='off';inp.spellcheck=false;inp.placeholder=T0('Brücken-ID oder ID@IP:Port');fm.appendChild(inp);
   const ad=el('button','alt',T0('Fest eintragen'));ad.type='button';ad.id='nz_fadd';ad.style.marginTop='6px';fm.appendChild(ad);fm.appendChild(el('div','sm mut','')).id='nz_fmsg';f.appendChild(fm);
   const setId=async id=>{if(!live)return;const m=$('nz_fmsg');m.textContent='…';try{const j=await (await fetch('/api/settings',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({bridge_id:id,seed_way:id?'bridge':'auto'})})).json();m.textContent=j.ok===false||j.error?(j.error||T0('Fehler')):T0('Gespeichert. Gilt in wenigen Sekunden.')}catch(e){m.textContent=T0('nicht erreichbar')}};
   ad.onclick=()=>setId($('nz_fid').value.trim().toLowerCase());f._set=setId;
   go.onclick=async()=>{if(!live)return;go.disabled=true;const t0=go.textContent;go.textContent=T0('Suche …');try{await fetch('/api/bridge/rescan',{method:'POST'})}catch(e){}
    setTimeout(load,4000);setTimeout(load,12000);setTimeout(()=>{go.disabled=false;go.textContent=t0},8000)}}
  $('nz_fgo').hidden=!seedm;$('nz_fm').hidden=!seedm;
  const links=(st&&st.links)||[],arr=(st&&st.found)||[],con=links.filter(x=>x.connected).length;
  $('nz_fs').textContent=seedm&&wd()?T0('Du gibst direkt ab und brauchst gerade keine Brücke.'):seedm?(con+' '+T0('von')+' 3 '+T0('Brücken verbunden')+' · '+T0('Der Node sucht von selbst, etwa jede Minute.')):T0('Andere Brücken, die dein Node im Netz gefunden hat.');
  const L=$('nz_fl');L.textContent='';
  if(!arr.length){L.appendChild(el('div','sm mut',T0('Noch keine Brücke gefunden.')));return}
  arr.slice(0,10).forEach(x=>{const r=el('div','r');const c=links.some(l=>l.id===x.id&&l.connected);r.appendChild(el('span',null,c?'●':'○'));const n=el('span',null,x.id.slice(0,12)+'…');n.style.fontFamily='monospace';r.appendChild(n);
   r.appendChild(el('span','mut',(x.addr?T0('gefunden'):T0('manuell'))+(x.ms?' · '+x.ms+' ms':'')));
   if(seedm&&!c){const pk=el('button','alt',T0('Fest wählen'));pk.type='button';pk.onclick=()=>{$('nz_fid').value=x.id;$('nz_found')._set(x.id)};r.appendChild(pk)}
   L.appendChild(r)})}
 load();setInterval(()=>{if(document.visibilityState==='visible'&&$('nz_strip').parentNode.offsetParent)load()},4000);
 const b=document.querySelector('#br_tabs [data-bp=nz]');if(b)b.addEventListener('click',()=>setTimeout(load,50));
})();
(function(){if(!$('br_card'))return;$('br_meas').onclick=async()=>{await fetch('/api/line/measure',{method:'POST'});brLine();const t=setInterval(async()=>{await brLine();if(!$('br_meas').disabled)clearInterval(t)},3000)};brLine();['br_o_seed','br_o_dir','br_o_onr'].forEach(i=>$(i).onchange=brPaint);$('br_mode').onchange=()=>{const v=$('br_mode').value;if(v==='mix')return;window.BRDIRTY=1;const set=(i,b)=>{$(i).checked=b};set('br_o_seed',v==='seed');set('br_o_dir',v==='serve');set('br_o_onr',v==='serve');brPaint();if(v==='seed'||v==='aus'){const cur=(window.BRST&&window.BRST.mode)||'off';if((v==='aus'?'off':v)===cur){window.BRDIRTY=0;return}const g=$('br_go');if(g&&!g.disabled&&g.onclick)g.onclick()}};
 $('br_card').addEventListener('input',()=>{window.BRDIRTY=1});$('br_card').addEventListener('change',()=>{window.BRDIRTY=1});
 $('br_go').onclick=async()=>{const m=$('br_msg'),sd=$('br_o_seed').checked;const B=x=>x?'1':'0';const body={offer_seed:B(sd),offer_dir:B($('br_o_dir').checked),offer_onramp:B($('br_o_onr').checked),offer_direct_ok:B($('br_o_direct').checked),direct_client:B($('br_dcl').checked),portmap:B($('br_o_pm').checked),onramp_mb_day:String(Math.max(0,parseInt($('br_omb').value,10)||0)),onramp_keep:$('br_keep').value,onramp_cache_days:String(Math.max(0,parseInt($('br_cdays').value,10)||0)),onramp_cache_gb:String(Math.max(0,parseInt($('br_cgb').value,10)||0)),bridge_max_seeders:String(Math.max(1,parseInt($('br_ms').value,10)||256)),bridge_cap_hashes:String(Math.max(1,parseInt($('br_cap').value,10)||20000)),bridge_bw_pct:$('br_bwp').value,bridge_seed_bw_pct:$('br_sbwp').value,bridge_bw_kbit:String(Math.max(0,parseInt($('br_bw').value,10)||0)),bridge_seed_bw_kbit:String(Math.max(0,parseInt($('br_sbw').value,10)||0))};
  body.seed_scope=$('br_scope').value;
  if(sd){const id=$('br_id').value.trim().toLowerCase();if(id&&!/^[0-9a-f]{64}$/.test(id)){m.textContent=T0('Die ID hat 64 Zeichen (0-9, a-f)');return}body.bridge_id=id;body.seed_mb_day=String(Math.max(0,parseInt($('br_mb').value,10)||0))}
  m.textContent=T0('speichere …');$('br_go').disabled=true;
  try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify(body)})).json();m.textContent=j.ok?T0('gespeichert, wird umgeschaltet'):(j.error||'Fehler');if(j.ok){window.BRDIRTY=0;[1500,4000,8000].forEach(t=>setTimeout(()=>{try{brLoad()}catch(e){}},t))}}catch(e){m.textContent=T0('nicht erreichbar')}finally{$('br_go').disabled=false}};
 brLoad();setInterval(()=>{if(document.visibilityState==='visible'&&$('br_card').offsetParent)brLoad()},8000)})();
/* Kopfzeile: Abmelden / Anmelden. Abmelden sperrt das Wallet und blendet Kanal, Abos, Hochladen und Wallet in dieser Oberfläche aus. Der Node läuft weiter. */
(function(){const b=$('top_lg');if(!b||(typeof GUEST!=='undefined'&&GUEST))return;let ex=false;
 function paint(){if(!ex){b.hidden=true;return}b.hidden=false;const lo=loOn();b.textContent=T0(lo?'Anmelden':'Abmelden');b.title=T0(lo?'Mit dem Passwort anmelden':'Abmelden: Kanal ausblenden und Wallet sperren, der Node läuft weiter')}
 async function pull(){try{const w=await (await fetch('/api/wallet/state')).json();ex=!!(w&&w.exists);paint()}catch(e){}}
 window.topLgPull=pull;
 b.onclick=e=>{e.stopPropagation();if(loOn())loLogin();else loOut()};
 pull();setInterval(qi(()=>{if(document.visibilityState==='visible')pull()}),10000)})();
/* Start-Seite: iroh an/aus. Schreibt nur die Einstellungen; wirkt nach dem Neustart des Nodes. */
(function(){const sw=$('node_sw');if(!sw)return;const tsw=$('top_sw');
 if(typeof GUEST!=='undefined'&&GUEST){sw.hidden=true;return}
 let on=true,busy=false;
 function paint(){sw.textContent=T0(on?'An':'Aus');sw.setAttribute('aria-checked',on?'true':'false');NODEON=on;nodeHead();if(tsw){tsw.setAttribute('aria-checked',on?'true':'false');tsw.classList.remove('arm');tsw.title=T0(on?'Node ist an, zum Ausschalten tippen':'Node ist aus, zum Einschalten tippen')}}
 async function pull(){if(busy)return;try{const se=await (await fetch('/api/settings')).json();const x=((se&&se.settings)||[]).find(y=>y.key==='node_on');const v=x?(x.value!==''&&x.value!=null?x.value:x.default):'1';const n=v!=='0';if(n!==on||sw.textContent==='…'){on=n;paint()}}catch(e){}}
 const flip=async()=>{if(busy)return;busy=true;sw.disabled=true;if(tsw)tsw.disabled=true;const want=!on;
  try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({node_on:want?'1':'0'})})).json();if(j.ok){on=want;try{localStorage.setItem('node_on',want?'1':'0')}catch(e){}}}catch(e){}
  busy=false;sw.disabled=false;if(tsw)tsw.disabled=false;paint()};
 sw.onclick=flip;let arm=0;
 if(tsw){tsw.dataset.arm=T0('Aus?');tsw.onclick=async e=>{e.stopPropagation();if(on&&!arm){arm=1;tsw.classList.add('arm');setTimeout(()=>{arm=0;tsw.classList.remove('arm')},3000);return}arm=0;await flip()}}
 pull();setInterval(qi(()=>{if(document.visibilityState==='visible')pull()}),8000)})();
(function(){const sw=$('iroh_sw');if(!sw)return;
 const val=(se,k)=>{const x=((se&&se.settings)||[]).find(y=>y.key===k);return x?(x.value!==''&&x.value!=null?x.value:x.default):''};
 const cfg=se=>{const has=['offer_seed','offer_dir','offer_onramp'].some(k=>val(se,k)!=='');
  if(has){return val(se,'offer_dir')==='1'||val(se,'offer_onramp')==='1'?'serve':val(se,'offer_seed')==='1'?'seed':'aus'}
  const m=val(se,'bridge_mode');return m==='serve'?'serve':m==='seed'?'seed':'aus'};
 const name=m=>m==='serve'?T0('Brücke'):m==='seed'?T0('Seeder'):T0('aus');
 let busy=false,note='';
 async function pull(){if(busy)return;try{const [st,se]=await Promise.all([fetch('/api/bridge').then(r=>r.json()),fetch('/api/settings').then(r=>r.json())]);
  const row=$('nr_iroh');if(!st.available||(typeof GUEST!=='undefined'&&GUEST)){row.hidden=true;return}row.hidden=false;
  const run=st.mode==='serve'?'serve':st.mode==='seed'?'seed':'aus',want=cfg(se),on=want!=='aus';
  const diff=run!==want,gv=((typeof cur!=='undefined'&&cur&&cur.way)||{}).giving||'',dir=/^direct/.test(gv),zu=run==='serve'&&gv==='serve_closed';$('no_bri').className='noi '+(run==='aus'&&!diff?'off':diff||zu||run==='seed'&&!st.connected&&!dir?'warn':'ok');
  $('ns_iroh').textContent=note||(diff?T0('schaltet um: gewählt ist')+' '+name(want):zu?'dein Port ist zu, so hilft sie niemandem':run==='serve'?'hilft Nodes ohne offenen Port':run==='seed'?(dir?'gerade nicht nötig, du gibst direkt ab':st.connected?'gibt deine Videos über eine Brücke ab':'sucht eine Brücke'):'aus');
  sw.textContent=on?T0('An'):T0('Aus');sw.setAttribute('aria-checked',on?'true':'false');sw.dataset.want=want;sw.dataset.run=name(run);
 }catch(e){}}
 sw.onclick=async()=>{busy=true;sw.disabled=true;try{const se=await (await fetch('/api/settings')).json();const cur=cfg(se);let body;
  if(cur!=='aus'){try{localStorage.setItem('br_last',cur)}catch(e){}body={offer_seed:'0',offer_dir:'0',offer_onramp:'0'}}
  else{let last='seed';try{last=localStorage.getItem('br_last')||'seed'}catch(e){}
   body=last==='serve'?{offer_seed:'0',offer_dir:'1',offer_onramp:'1'}:{offer_seed:'1',offer_dir:'0',offer_onramp:'0'}}
  const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify(body)})).json();
  note=j.ok?T0('gespeichert, wird umgeschaltet'):(j.error||'Fehler')}catch(e){note=T0('nicht erreichbar')}finally{busy=false;sw.disabled=false;await pull();[2500,5000,9000].forEach(t=>setTimeout(()=>{note='';pull()},t))}};
 pull();setInterval(()=>{if(!document.hidden&&tabNow==='node')pull()},8000)})();
