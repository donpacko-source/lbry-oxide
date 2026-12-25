/*KETTE-V1: Karte „Eigene Blockchain (lbcd)“ unter Wallet → Mehr. Infokasten, Prüfung des Geräts, Einrichten, Fortschritt, Anhalten, Entfernen*/
(function(){
const box=document.getElementById('lc_body');if(!box)return;box.translate=false;/*hier ist alles schon übersetzt, zusammengesetzte Texte nicht noch einmal*/
const T=x=>window.tr?window.tr(x):x,EN=()=>document.documentElement.lang==='en';
const mk=(t,x,st)=>{const e=document.createElement(t);if(x)e.textContent=x;if(st)e.style.cssText=st;return e};
const nf=(n,d)=>Number(n).toLocaleString(EN()?'en-US':'de-DE',{maximumFractionDigits:d||0});
const gb=b=>nf(b/1e9)+' GB';
const btn=(x,fn,alt)=>{const b=mk('button',T(x));b.type='button';if(alt)b.className='alt';b.onclick=fn;return b};
const st=mk('style');st.textContent='.lc-i{background:var(--soft);border-radius:14px;padding:14px 16px;margin-top:10px;line-height:1.55}.lc-i details{border-top:1px solid var(--bd);margin-top:10px;padding-top:10px}.lc-i summary{cursor:pointer;font-weight:600;min-height:24px}.lc-i p{margin:6px 0 0}.lc-g{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:8px;margin-top:12px}.lc-g div{background:var(--soft);border-radius:12px;padding:10px 12px}.lc-g b{display:block;font-size:16px;margin:2px 0}.lc-g small{color:var(--mut);font-size:12px}.lc-r{display:flex;justify-content:space-between;gap:12px;padding:9px 0;border-top:1px solid var(--bd);font-size:14px}.lc-f{width:100%;padding:11px 12px;border-radius:12px;border:1px solid var(--bd);background:var(--soft);color:var(--fg);margin-top:8px}';document.head.appendChild(st);
/*Erklärung*/
const QA=[['Was bringt mir das?','Dein Gerät prüft und verwahrt die ganze LBRY-Blockchain selbst und gibt sie an andere weiter. Im ganzen Netz waren im Dezember 2026 nur 11 solche Geräte erreichbar. Je mehr es sind, desto sicherer bleiben Kanäle, Guthaben und Veröffentlichungen erhalten.'],
['Was macht es nicht?','Es ist kein Wallet, enthält keine Videos und verdient kein Geld. Dein Guthaben und die Suche kommen auch danach noch von den Hubs.'],
['Wie groß wird es?','Ende November 2026 waren es 247 GB. Es kommt langsam etwas dazu. Eine SSD ist deutlich besser als eine alte Festplatte.'],
['Wie lange dauert es?','Auf einem Server mit 8 Kernen hat es 8 Tage gedauert. Auf einem schwächeren Gerät oder mit einer Festplatte dauert es länger. Du kannst jederzeit anhalten und später weitermachen.'],
['Was kostet es?','Das Programm ist frei und kostet keine LBC. Du bezahlst nur Strom, Speicherplatz und Internet. Mobiles Internet mit Datenlimit ist dafür nicht geeignet.'],
['Woher kommt das Programm?','Von den LBRY-Entwicklern (github.com/lbryio/lbcd, ISC-Lizenz). Der Node prüft die Datei mit einer festen Prüfsumme. Die Fassung ist von November 2022.'],
['Muss ich am Router etwas öffnen?','Nein. Wenn andere von dir laden sollen, gib Port 9246 (TCP) frei. Der Node öffnet ihn nicht von selbst.']];
function info(lead){const d=mk('div','');d.className='lc-i sm';
 if(lead){d.appendChild(mk('b',T('Worum geht es?')));d.appendChild(mk('p',T('Die Blockchain ist das Kassenbuch von LBRY. Darin stehen alle Zahlungen, Kanäle und Veröffentlichungen. lbcd ist das Programm, das eine vollständige Kopie davon auf dein Gerät lädt und prüft.')));
  const p=mk('p');p.appendChild(mk('b',T('Du brauchst es nicht.')));p.appendChild(document.createTextNode(' '+T('Wallet und Videos laufen auch ohne. Es ist für alle, die dem Netz helfen möchten und Platz übrig haben.')));d.appendChild(p)}
 QA.forEach(([q,a],i)=>{const x=mk('details');if(!lead&&!i)x.style.cssText='border-top:0;margin-top:0;padding-top:0';x.appendChild(mk('summary',T(q)));x.appendChild(mk('p',T(a)));d.appendChild(x)});return d}
const row=(a,b,c)=>{const r=mk('div','');r.className='lc-r';r.appendChild(mk('span',T(a)));const s=mk('span',b,c?'color:var('+c+')':'');s.style.textAlign='right';r.appendChild(s);return r};
let dir='',vols=null,sure=false,msg='',tm=0,sig='',busy=false;
async function post(o){if(busy)return;busy=true;msg='';try{const j=await (await fetch('/api/lbcd',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)})).json();if(!j.ok)msg=j.error||'Fehler'}catch(e){msg='nicht erreichbar'}busy=false;sig='';await load()}
/*Vor der Einrichtung*/
function start(j){
 box.appendChild(info(true));
 const g=mk('div');g.className='lc-g';[['Speicherplatz',T('etwa')+' '+j.chain_gb+' GB','wächst langsam weiter'],['Arbeitsspeicher',T('etwa')+' 10 GB','Gerät mit 16 GB empfohlen'],['Dauer beim ersten Mal',T('etwa 8 Tage'),'Server mit 8 Kernen, sonst länger'],['Kosten','0 LBC','nur Strom, Platz und Internet']].forEach(([a,b,c])=>{const d=mk('div');d.append(mk('small',T(a)),mk('b',b),mk('small',T(c)));g.appendChild(d)});box.appendChild(g);
 if(j.other!=null){const o=mk('div','','margin-top:14px');o.append(mk('b',T('Auf diesem Gerät läuft schon ein lbcd')),row('Block',nf(j.other)),mk('div',T('Du hilfst dem Netz also schon. Der Node hat es nicht selbst eingerichtet und verändert es deshalb nicht.')));o.lastChild.className='sm mut';box.appendChild(o);return}
 if(!j.can){const n=mk('div',T('Für dieses Gerät gibt es keine fertige Fassung von lbcd. Es läuft unter Windows und Linux (64 Bit), auch auf dem Raspberry Pi, aber nicht auf dem Handy.'),'margin-top:14px');n.className='sm mut';box.appendChild(n);return}
 const h=mk('b',T('Dein Gerät'),'display:block;margin:16px 0 6px');box.appendChild(h);
 const s=mk('select');s.className='lc-f';s.id='lc_dir';s.setAttribute('aria-label',T('Ordner für die Blockchain'));const op=(v,t)=>{const o=mk('option',t);o.value=v;s.appendChild(o)};op('',T('Ordner des Nodes'));(vols||[]).filter(v=>v.mount&&!v.readonly&&!v.system&&!v.network).forEach(v=>op(v.mount,(v.name||v.mount)+' ('+gb(v.avail)+' '+T('frei')+')'));op('*',T('Anderer Ordner …'));
 const inp=mk('input');inp.type='text';inp.className='lc-f';inp.id='lc_path';inp.placeholder=T('Vollständiger Pfad, zum Beispiel /mnt/platte');inp.value=dir;const known=[...s.options].some(o=>o.value===dir);s.value=known?dir:'*';inp.hidden=known;
 s.onchange=()=>{if(s.value==='*'){inp.hidden=false;inp.focus();return}dir=s.value;sure=false;sig='';load()};inp.onchange=()=>{dir=inp.value.trim();sure=false;sig='';load()};box.append(s,inp);
 box.appendChild(row('Freier Platz',j.free?gb(j.free)+(j.have?' + '+gb(j.have)+' '+T('schon geladen'):''):'–',j.free&&j.free+j.have>=j.want_gb*1e9?'--ac':'--bad'));
 box.appendChild(row('Arbeitsspeicher',j.ram?gb(j.ram):'–',j.ram>=15e9?'--ac':'--bad'));
 const n=mk('div','','margin-top:8px;line-height:1.5');n.className='sm';box.appendChild(n);
 if(j.block){n.textContent=T(j.block);n.style.color='var(--bad)';return}
 let c=null;if(j.warn){const l=mk('label','','display:flex;gap:10px;align-items:flex-start');c=mk('input');c.type='checkbox';c.id='lc_sure';c.checked=sure;c.onchange=()=>{sure=c.checked;sig=''};l.append(c,mk('span',EN()?'My device is below the recommendation ('+j.want_gb+' GB free, 16 GB memory). It may become very slow or not finish. I want to try anyway.':'Mein Gerät liegt unter der Empfehlung ('+j.want_gb+' GB frei, 16 GB Arbeitsspeicher). Es kann sehr langsam werden oder nicht fertig werden. Ich möchte es trotzdem versuchen.'));n.appendChild(l)}
 const b=btn('lbcd laden und starten',()=>{if(c&&!c.checked){msg='Bitte zuerst den Haken setzen.';sig='';load();return}post({do:'setup',dir:dir,sure:sure})});b.id='lc_go';b.style.cssText='margin-top:12px;padding:11px 18px;border:1px solid var(--ac,#2e9e5b)';box.appendChild(b);
 const q=mk('div',T('Geladen wird zuerst nur das Programm')+' ('+nf(j.size/1e6)+' MB, '+T('Version')+' '+j.version+'). '+T('Danach beginnt die Blockchain von selbst.'),'margin-top:8px');q.className='sm mut';box.appendChild(q)}
/*Danach*/
const STEP={lade:'Programm wird geladen',entpacke:'Programm wird geprüft',beende:'lbcd wird sauber beendet, das kann einige Minuten dauern',loesche:'Die Blockchain wird gelöscht'};
function state(j){
 const a=j.step?T(STEP[j.step]||j.step)+(j.step==='lade'?' · '+j.pct+' %':''):!j.on?(j.run?T(STEP.beende):T('Angehalten')):!j.run?T('startet …'):!j.answers?T('fährt hoch, das kann einige Minuten dauern …'):j.synced?T('Fertig: Deine Blockchain ist auf dem neuesten Stand'):T('Blockchain wird geladen und geprüft');
 const h=mk('div','','display:flex;gap:8px;align-items:center;margin-top:8px');const p=mk('i','','width:9px;height:9px;border-radius:50%;flex:none;background:var('+(j.on&&j.run?'--ac':'--mut')+')');h.append(p,mk('b',a));h.id='lc_state';box.appendChild(h);
 if(j.target&&!j.synced){const g=mk('progress','','width:100%;margin-top:12px');g.max=1;g.value=j.part;g.setAttribute('aria-label',T('Fortschritt'));box.appendChild(g)}
 if(j.target){const w=mk('div','','margin-top:10px');w.appendChild(row('Block',nf(j.height)+' '+T('von')+' '+nf(j.target)));if(!j.synced&&j.on)w.appendChild(row('Restzeit',j.eta_h==null?T('wird nach etwa 20 Minuten geschätzt'):T('etwa')+' '+(j.eta_h<48?nf(Math.max(1,j.eta_h))+' '+T('Stunden'):nf(j.eta_h/24)+' '+T('Tage').toLowerCase().replace('tage','Tage'))));
  w.appendChild(row('Auf der Platte',j.bytes?(j.bytes<1e9?nf(j.bytes/1e6)+' MB':gb(j.bytes)):'–'));if(j.on)w.appendChild(row('Verbindungen',String(j.peers)));box.appendChild(w)}
 box.appendChild(row('Noch frei',gb(j.free),j.free<30e9?'--bad':''));const f=row('Ordner',j.dir);f.lastChild.style.wordBreak='break-all';f.lastChild.translate=false;box.appendChild(f);
 const r=mk('div','','margin-top:12px;gap:10px;flex-wrap:wrap');r.className='inl';const w=!!j.step;const m=j.on?btn('Anhalten',()=>post({do:'pause'}),true):btn('Fortsetzen',()=>post({do:'start'}));m.id='lc_toggle';m.disabled=w||(!j.on&&j.run);
 const d=btn('Entfernen',()=>{if(confirm(T('lbcd und die geladene Blockchain von diesem Gerät löschen?')+(j.bytes>1e9?' ('+gb(j.bytes)+')':'')+'\n'+T('Dein Wallet und deine Videos bleiben. Für einen neuen Versuch müsste alles noch einmal geladen werden.')))post({do:'remove',sure:true})},true);d.id='lc_del';d.style.color='var(--bad)';d.disabled=w;r.append(m,d);box.appendChild(r);
 const n=mk('div',T('Schließt du den Node, hält auch lbcd an. Beim nächsten Start geht es von selbst weiter.'),'margin-top:10px');n.className='sm mut';box.appendChild(n);
 const i=mk('details','','margin-top:12px');i.className='sm';i.id='lc_info';i.open=!!window.__lcInfo;i.ontoggle=()=>{window.__lcInfo=i.open};i.append(mk('summary',T('Worum geht es hier?')),info(true));box.appendChild(i)}
function paint(j){const k=JSON.stringify([j,msg,EN()]);if(k===sig)return;const f=document.activeElement;if(f&&box.contains(f)&&f.id==='lc_path')return;
 /*offene Erklärungen bleiben beim Neuzeichnen offen*/
 const op=[...box.querySelectorAll('.lc-i details')].map(d=>d.open);sig=k;box.textContent='';if(j.installed)state(j);else if(j.step)state(Object.assign({},j,{on:true}));else start(j);[...box.querySelectorAll('.lc-i details')].forEach((d,i)=>{if(op[i])d.open=true});
 const e=msg||j.error;if(e){const m=mk('div',T(e),'color:var(--bad);margin-top:12px;line-height:1.5');m.className='sm';m.id='lc_err';m.setAttribute('role','alert');box.insertBefore(m,j.installed?box.children[1]:null)}}
async function load(){clearTimeout(tm);if(box.offsetParent===null||document.hidden)return;let j=null;
 if(!vols){try{const v=await (await fetch('/api/volumes')).json();vols=v.devices||[]}catch(e){vols=[]}}
 try{j=await (await fetch('/api/lbcd?dir='+encodeURIComponent(dir))).json()}catch(e){}
 if(j&&j.ok)paint(j);else if(!box.firstChild)box.textContent=T('nicht erreichbar');
 clearTimeout(tm);if(j&&(j.installed||j.step))tm=setTimeout(load,j.step?1200:5000)}
window.keLoad=load;document.addEventListener('visibilitychange',load);load()})();
