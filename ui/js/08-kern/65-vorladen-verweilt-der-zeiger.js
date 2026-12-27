/* ---- Vorladen: Verweilt der Zeiger (Maus 0,5 s, Finger 0,3 s ohne Bewegung) auf einer kleinen Kachel, startet der Node den Download schon vor dem Klick.
   Grenzen: nur Besitzer, nur bis 120 MB, nicht bei Datensparmodus, nicht wenn „vorher nachfragen“ an ist, höchstens 6 pro Stunde. ---- */
(function(){
 if(GUEST)return;
 const MAXB=120*1024*1024,done=new Set(),stamps=[];let timer=0,cur=null;
 const ok=d=>{
  if(lsGet('prefetch','1')==='0'||lsGet('askwatch','0')==='1')return false;if(mobHold())return false;
  try{if(navigator.connection&&navigator.connection.saveData)return false}catch(e){}
  const sd=d.dataset.sd,sz=+d.dataset.sz||0;
  if(!sd||d.dataset.loc==='1'||done.has(sd)||sz<=0||sz>MAXB)return false;
  try{const have=(allStreams||[]).find(s=>s.sd===sd);if(have&&have.complete)return false}catch(e){}
  const now=Date.now();while(stamps.length&&now-stamps[0]>3600000)stamps.shift();
  return stamps.length<6};
 const go=d=>{if(!ok(d))return;const sd=d.dataset.sd;done.add(sd);stamps.push(Date.now());ldQuiet.add(sd);try{metaPush([sd])}catch(e){}fetch('/api/get/'+sd+'?watch=pre',{method:'POST'}).catch(()=>{})};
 const arm=(e,ms)=>{const d=e.target&&e.target.closest?e.target.closest('.vc[data-sd]'):null;if(!d||d===cur)return;disarm();cur=d;timer=setTimeout(()=>{timer=0;go(d)},ms)};
 const disarm=()=>{clearTimeout(timer);timer=0;cur=null};
 document.addEventListener('pointerover',e=>{if(e.pointerType==='mouse')arm(e,500)},{passive:true});
 document.addEventListener('pointerout',e=>{if(e.pointerType==='mouse'&&cur&&!(e.relatedTarget&&cur.contains(e.relatedTarget)))disarm()},{passive:true});
 document.addEventListener('pointerdown',e=>{if(e.pointerType!=='mouse')arm(e,300)},{passive:true});
 ['pointermove','pointerup','pointercancel','scroll'].forEach(ev=>document.addEventListener(ev,e=>{if(ev==='pointermove'&&e.pointerType==='mouse')return;disarm()},{passive:true,capture:true}));
})();

/* Systemanalyse: was dieses Gerät kann */
(function(){const d=$('nsys');if(!d||GUEST)return;const b=$('nsys_b');
 const gb=x=>x>=1073741824?(x/1073741824).toFixed(x>=10737418240?0:1)+' GB':Math.round(x/1048576)+' MB';
 const dur=s=>{const d=Math.floor(s/86400),h=Math.floor(s%86400/3600),m=Math.floor(s%3600/60),en=LANG==='en';return d?d+(en?' d ':' T ')+h+' h':h?h+' h '+m+' min':m+' min'};
 const E=(tag,cls,txt)=>{const e=document.createElement(tag);if(cls)e.className=cls;if(txt!=null)e.textContent=txt;return e};
 function row(k,v){const r=E('div');r.style.cssText='display:flex;justify-content:space-between;gap:10px;padding:4px 0;border-top:1px solid var(--bd)';r.appendChild(E('span',null,k));const s=E('b',null,v);s.style.cssText='font-weight:600;color:var(--fg);text-align:right;word-break:break-word';r.appendChild(s);return r}
 function note(kind,txt){const r=E('div');r.style.cssText='display:flex;gap:8px;margin:5px 0;color:var(--fg)';const c={ok:'var(--ac)',warn:'var(--warn)',bad:'var(--bad)',info:'var(--mut)'}[kind];const dot=E('span','',kind==='ok'?'✓':kind==='info'?'•':'!');dot.style.cssText='flex:none;width:16px;font-weight:700;color:'+c;r.appendChild(dot);r.appendChild(E('span',null,txt));return r}
 function kind(j,en){if(j.android)return en?'Android phone or tablet (Termux)':'Android-Handy oder Tablet (Termux)';if(/raspberry/i.test(j.model||''))return 'Raspberry Pi';if(j.ram_total<2*1073741824)return en?'small device':'Kleingerät';if(j.cores>=16&&j.ram_total>=32*1073741824)return en?'server':'Server';return en?'PC or virtual server':'PC oder virtueller Server'}
 async function pull(){let j;try{j=await (await fetch('/api/sysinfo')).json()}catch(e){return}if(!j||!j.ok)return;const en=LANG==='en';b.textContent='';
  b.appendChild(row(en?'Device type':'Gerätetyp',kind(j,en)));
  b.appendChild(row(en?'System':'System',(j.os||'')+' · '+j.arch+(j.kernel?' · '+j.kernel:'')));
  b.appendChild(row(en?'Processor':'Prozessor',(j.cpu||j.model||'?')+' · '+j.cores+(en?' cores':' Kerne')));
  if(j.known){b.appendChild(row(en?'Memory (total)':'Arbeitsspeicher (gesamt)',gb(j.ram_total)));
   b.appendChild(row('Swap',j.swap_total?gb(j.swap_free)+(en?' free of ':' frei von ')+gb(j.swap_total):(en?'none':'keiner')))}
  b.appendChild(row(en?'Open files':'Offene Dateien',j.fds_open+' / '+j.fds_limit));
  b.appendChild(row(en?'Device running for':'Gerät läuft seit',dur(j.uptime)));
  b.appendChild(row(en?'Connections allowed':'Erlaubte Verbindungen',j.max_sessions+' · '+(en?'per peer ':'je Gegenstelle ')+j.max_per_ip));b.appendChild(row(en?'Parallel channel counters':'Gleichzeitige Kanal-Zähler',j.workers));
  const h=E('div',null,en?'Assessment':'Bewertung');h.style.cssText='margin:12px 0 4px;font-weight:700;color:var(--fg)';b.appendChild(h);
  let bad=0;const add=(k,tx)=>{if(k==='warn'||k==='bad')bad++;b.appendChild(note(k,tx))};
  if(j.known){
   if(j.ram_total<1.5*1073741824)add('warn',en?'Little memory: the node works as a seeder with few connections.':'Wenig Speicher: Der Node arbeitet als Seeder mit wenigen Verbindungen.');
   if(!j.swap_total&&j.ram_total<4*1073741824)add('warn',en?'No swap: when memory runs short the system may end programs. A swap file of 1–2 GB helps.':'Kein Swap: Wird der Speicher knapp, kann das System Programme beenden. Eine Swap-Datei von 1–2 GB hilft.');
   if(j.swap_total&&j.swap_free<j.swap_total*.5)add('warn',en?'Swap is heavily used: the device is short of memory.':'Swap ist stark belegt: Dem Gerät fehlt Arbeitsspeicher.')}
  if(j.disk_total){const p=j.disk_free/j.disk_total;if(p<.1)add('bad',en?'Data disk almost full (under 10 % free). Lower the storage limit or free space.':'Datenplatte fast voll (unter 10 % frei). Speicherlimit senken oder Platz schaffen.');else if(p<.2)add('warn',en?'Data disk under 20 % free.':'Datenplatte unter 20 % frei.')}
  if(j.load1>j.cores)add('warn',en?'Load is above the number of cores: background work slows down on its own.':'Die Last liegt über der Kernzahl: Hintergrundarbeit bremst sich selbst.');
  if(j.fds_limit<4096)add('warn',en?'File limit is low ('+j.fds_limit+'). With many peers it runs out; raise LimitNOFILE.':'Dateilimit ist niedrig ('+j.fds_limit+'). Bei vielen Peers reicht es nicht; LimitNOFILE erhöhen.');
  if(j.pressure)add('warn',en?'The device is under load right now: counting and other background work pause.':'Das Gerät ist gerade stark ausgelastet: Zählen und andere Hintergrundarbeit pausieren.');
  if(j.cores<2)add('info',en?'One core: channel counting runs one at a time.':'Ein Kern: Die Kanalzählung läuft einzeln.');
  if(j.android)add('info',en?'Android may stop background apps: turn off battery optimisation for Termux and hold a wake lock.':'Android kann Hintergrund-Apps beenden: Akku-Optimierung für Termux ausschalten und Wakelock halten.');
  if(!bad)add('ok',en?'No problems found for this device.':'Für dieses Gerät wurden keine Probleme gefunden.');
  const g=E('div',null,en?'Suitable for':'Geeignet für');g.style.cssText='margin:12px 0 4px;font-weight:700;color:var(--fg)';b.appendChild(g);
  add('ok',en?'Seeder: yes':'Seeder: ja');
  const full=j.ram_total>=2*1073741824;add(full?'ok':'warn',(en?'Full node with interface: ':'Voller Node mit Oberfläche: ')+(full?(en?'yes':'ja'):(en?'only limited':'nur eingeschränkt')));
  const refl=j.ram_total>=1073741824&&j.disk_free>=50*1073741824;add(refl?'ok':'info',(en?'Reflector storage (50 GB+ free): ':'Reflector-Speicher (ab 50 GB frei): ')+(refl?(en?'yes':'ja'):(en?'not enough space':'zu wenig Platz')));
 }
 d.addEventListener('toggle',()=>{if(d.open)pull()});setInterval(qi(()=>{if(d.open&&tabNow==='node')pull()}),10000)})();
