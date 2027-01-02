
/* Abfragen im Takt pausieren, solange die Seite nicht sichtbar ist (Akku, Datenverkehr über den Tunnel). Ausnahme: Funktionen mit .always */
(function(){const si=window.setInterval;window.setInterval=function(f,t){const a=[].slice.call(arguments,2);if(typeof f!=='function')return si.apply(window,arguments);
 return si.apply(window,[function(){if(document.hidden&&!f.always)return;return f.apply(this,arguments)},t].concat(a))};
 document.addEventListener('visibilitychange',()=>{if(!document.hidden)try{window.dispatchEvent(new Event('lbry-visible'))}catch(e){}})})();
/*SETCACHE-V1*/(function(){const of=window.fetch.bind(window);let c=null,t=0;window.fetch=function(u,o){try{const m=((o&&o.method)||'GET').toUpperCase(),us=typeof u==='string'?u:(u&&u.url)||'';if(us.indexOf('/api/settings')===0&&us.indexOf('?')<0){if(m!=='GET'){c=null;return of(u,o)}if(c&&Date.now()-t<2500)return c.then(r=>r.clone());const q=of(u,o);c=q;t=Date.now();q.catch(()=>{if(c===q)c=null});return q.then(r=>r.clone())}}catch(e){}return of(u,o)}})();
/*NETCACHE-V1*/(function(){const raw=window.fetch.bind(window);
/*Abfragen, für die der Node einen Wallet-Server fragt, können lange dauern. Der Browser öffnet nur sechs Verbindungen zum Node: Höchstens drei
 davon dürfen solche Abfragen belegen, sonst kommen Skripte, Schriften und Videos nicht mehr durch. Die neueste Abfrage kommt zuerst dran,
 gleiche laufende Abfragen teilen sich eine Antwort.*/
const HUB=/^\/api\/(resolve|channel|discover|chantypes|followers|comments|search|claims|claims\/mine|supports|profile|meta|publish\/list|ai\/\w+)(\?|$)/,HQ=[],HR=new Map();let hn=0;
const hpump=()=>{while(hn<3&&HQ.length){const j=HQ.pop();if(j.o&&j.o.signal&&j.o.signal.aborted){j.no(new DOMException('Aborted','AbortError'));continue}hn++;raw(j.u,j.o).then(async r=>{const b=await r.arrayBuffer();j.ok(new Response(r.status===204||r.status===304?null:b,{status:r.status,headers:{'Content-Type':r.headers.get('Content-Type')||'application/json'}}))}).catch(j.no).finally(()=>{hn--;hpump()})}};
const of=(u,o)=>{const m=((o&&o.method)||'GET').toUpperCase();if(m!=='GET')HR.clear();if(m!=='GET'||typeof u!=='string'||!HUB.test(u))return raw(u,o);const go=()=>new Promise((ok,no)=>{HQ.push({u,o,ok,no});if(o&&o.signal)o.signal.addEventListener('abort',()=>{const i=HQ.findIndex(j=>j.ok===ok);if(i>=0){HQ.splice(i,1);no(new DOMException('Aborted','AbortError'))}});hpump()});
 if(o&&(o.signal||o.headers||o.body))return go();let p=HR.get(u);if(!p){p=go();HR.set(u,p);const d=()=>HR.delete(u);p.then(d,d)}return p.then(r=>r.clone())};const C=new Map(),P=new Map();let seq=0,timer=null;const FQ=window.__fq={t0:Date.now(),m:{}};/* Zähler für die Diagnose: Aufrufe je Adresse */
const TTL={'/api/status':2500,'/api/bridge':3000,'/api/bridge/seeders':3000,'/api/capabilities':4000,'/api/traffic':3000,'/api/wallet/state':4000,'/api/streams':2500,'/api/subs':3000,'/api/portmap':5000,'/api/discover':3000,'/api/pulse':3000};
/*Ruhige Werte: länger merken, wenn seit 30 s nichts geändert wurde (jede Änderung läuft über POST und leert den Speicher). Im Reiter „Node“ gilt weiter die kurze Zeit.*/
const CALM={'/api/status':7000,'/api/bridge':12000,'/api/wallet/state':15000,'/api/settings':30000,'/api/subs':20000,'/api/ring':9000,'/api/streams':9000,'/api/portmap':15000};let post=Date.now();
const calm=p=>{try{const l=document.getElementById('lights');return CALM[p]&&Date.now()-post>30000&&!(typeof tabNow!=='undefined'&&tabNow==='node')&&!(l&&!l.hidden)}catch(e){return false}};
const SKIP=/^\/(file\/|api\/events|api\/live|api\/plive\/(sig|stream|ws))/;
const ldrPlace=d=>{try{const t=d.parentNode;if(!t||t===document.body)return;const tr=t.getBoundingClientRect(),vis=e=>e&&e.offsetParent!==null,r=document.getElementById('ringw');let L=0;['whoami','swc','stl','top_sw','bell','top_lg'].forEach(i=>{const e=document.getElementById(i);if(vis(e))L=Math.max(L,e.getBoundingClientRect().right)});/* nur echte Inhalte messen: #who selbst füllt die ganze Zeile */const R=vis(r)?r.getBoundingClientRect().left:tr.right;if(L>0&&R>L){const want=(L+R)/2;d.style.left=(want-tr.left)+'px';const sv=d.firstChild;for(let i=0;i<3&&sv;i++){const q=sv.getBoundingClientRect();if(!q.width)break;const got=q.left+q.width/2;if(Math.abs(got-want)<.5)break;d.style.left=((parseFloat(d.style.left)||0)+(want-got))+'px'}}}catch(e){}};const box=()=>{let d=document.getElementById('ldr');if(!d&&document.body){d=document.createElement('div');d.id='ldr';d.setAttribute('role','status');d.innerHTML='<svg viewBox="0 0 310 230" aria-hidden="true"><path class="lb" d="M60 116 L152 160 L274 88 L272 80 L159 28 L34 101 L31 140 L153 197 L274 125 L266 116 L278 127 L277 135"/><path class="lm" pathLength="100" d="M60 116 L152 160 L274 88 L272 80 L159 28 L34 101 L31 140 L153 197 L274 125 L266 116 L278 127 L277 135"/></svg><span></span>';(document.querySelector('.top')||document.body).appendChild(d)}return d};
const en=()=>{try{return window.LANG==='en'}catch(e){return false}};
const tick=()=>{const now=Date.now();let slow=0,long=0;P.forEach(t0=>{const a=now-t0;if(a>1200&&a<25000){slow++;if(a>8000)long++}});
 const d=box();if(!d)return;
 if(slow){d.classList.add('on');ldrPlace(d);d.classList.toggle('lg',!!long);d.lastChild.textContent=long?(en()?'Taking longer than usual …':'Dauert länger als üblich …'):(en()?'Loading …':'Lädt …')}else d.classList.remove('on');
 if(!P.size&&timer){clearInterval(timer);timer=null;d.classList.remove('on')}};
let own=0;window.netBusy=()=>own>0;/*Abfragen, die der Node selbst beantwortet*/
const track=(pr,us)=>{if(us&&!HUB.test(us)){own++;const d=()=>{own--};pr.then(d,d)}const id=++seq;P.set(id,Date.now());if(!timer)timer=setInterval(tick,400);const done=()=>{P.delete(id)};pr.then(done,done)};
if(/(^|[#&])ladetest/.test(location.hash)){const id=++seq;P.set(id,Date.now()-9000);if(!timer)timer=setInterval(tick,400);setTimeout(()=>P.delete(id),6000)}/* Test: Adresse mit #ladetest zeigt das Ladezeichen 6 Sekunden lang */
window.fetch=function(u,o){try{const m=((o&&o.method)||'GET').toUpperCase(),us=typeof u==='string'?u:(u&&u.url)||'';
 const p0=(m==='GET'?'':m+' ')+us.split('?')[0],f0=FQ.m[p0]||(FQ.m[p0]=[0,0]);f0[0]++;
 if(m!=='GET'){C.clear();post=Date.now();const r=of(u,o);if(!SKIP.test(us))track(r,us);return r}
 if(o&&o.signal)return of(u,o);
 const q=us.indexOf('?'),pth=q<0?us:us.slice(0,q),ttl=calm(pth)?CALM[pth]:TTL[pth];
 if(!ttl){const r=of(u,o);if(!SKIP.test(us))track(r,us);return r}
 const now=Date.now(),e=C.get(us);
 if(e){if(e.p){f0[1]++;return e.p.then(r=>r.clone())}
  if(now-e.t<ttl||(document.hidden&&now-e.t<60000)){f0[1]++;return Promise.resolve(new Response(e.b,{status:e.s,headers:{'Content-Type':e.ct}}))}}
 const pr=of(u,o).then(async r=>{if(r.status!==200){C.delete(us);return r}const b=await r.clone().text();C.set(us,{t:Date.now(),b:b,s:r.status,ct:r.headers.get('Content-Type')||'application/json'});return r},err=>{C.delete(us);throw err});
 C.set(us,{p:pr});track(pr,us);return pr.then(r=>r.clone())}catch(e){}return of(u,o)}})();
let PQ=0,LASTIN=Date.now(),QC=0;
['pointerdown','keydown','touchstart','wheel','scroll'].forEach(ev=>window.addEventListener(ev,()=>{LASTIN=Date.now()},{passive:true,capture:true}));
/* Leerlauf-Bremse: 60 s ohne Eingabe, nicht im Tab "Node", kein Video läuft → nur jeder 4. Takt fragt ab */
const idleSlow=()=>{try{if(Date.now()-LASTIN<60000)return false;const _L=document.getElementById('lights');if(_L&&!_L.hidden)return false;if(typeof tabNow!=='undefined'&&tabNow==='node')return false;const v=document.getElementById('player');if(v&&!v.paused&&!v.ended)return false;return true}catch(e){return false}};
const qi=f=>function(){if(Date.now()<PQ||document.hidden)return;if(idleSlow()&&(++QC%4))return;return f.apply(this,arguments)};
let APPN=(()=>{try{const v=document.querySelector('meta[name=app-name]').content;return v&&v.indexOf('{{')<0?v:'LBRY Oxide'}catch(e){return'LBRY Oxide'}})();
const GUEST=window.GUEST_MODE===true;if(GUEST){const w=document.getElementById('whoami');if(w)w.textContent='bei LBRY';const h=document.getElementById('hello');if(h){const d=new Date(),b=document.createElement('b');b.textContent='['+String(d.getHours()).padStart(2,'0')+':'+String(d.getMinutes()).padStart(2,'0')+']';h.textContent='';h.appendChild(b);h.appendChild(document.createTextNode(' willkommen'))}}
if(GUEST){document.body.classList.add('guest');
 const rf=window.fetch.bind(window);
 const okGet=/^\/(\?.*)?$|^\/api\/(guest|meta|price|picks|profile)$|^\/api\/(resolve|search|discover|channel|comments|thumb)\?|^\/file\//;
 window.fetch=(u,o)=>{const p=String(u),m=((o&&o.method)||'GET').toUpperCase();
  if((m==='GET'&&okGet.test(p))||(m==='POST'&&p.startsWith('/api/get/')))return rf(u,o);
  (window.gblocked=window.gblocked||[]).push(m+' '+p);
  return Promise.resolve(new Response('{"ok":false,"error":"Im Gast-Zugang nicht verfügbar"}',{status:403,headers:{'Content-Type':'application/json'}}))}}
(function(){const i=document.querySelector('.logo img');if(i)(i.parentNode.style.setProperty('--logo','url('+i.src+')'),document.documentElement.style.setProperty('--lg','url('+i.src+')'))})();
const $=id=>document.getElementById(id);
const fmt=b=>(b>=1073741824?(b/1073741824).toFixed(2)+' GB':b>=1048576?(b/1048576).toFixed(1)+' MB':b>=1024?(b/1024).toFixed(0)+' KB':b+' B').replace('.',DEC);
const dur=s=>s<0?'nie':s<90?s+' s':s<5400?Math.round(s/60)+' min':s<172800?Math.round(s/3600)+' h':Math.round(s/86400)+' Tage';
const ago=s=>s<0?'noch nie':'vor '+dur(s).replace(/ Tage$/,' Tagen');
/*Große Bereiche (Handel, Studio) erst beim Öffnen laden. teil(gruppe) lädt einmal, ein Fehlversuch darf wiederholt werden*/
const TEILE={},UIV=(document.querySelector('meta[name=ui-v]')||{}).content||'';
/*Adresse eines Teils mit der Kennung dieser Seite. Ist die Seite älter als der Node, lädt sie sich einmal neu (lazy_script in ui.rs)*/
const teilUrl=g=>{let f=0;try{f=Date.now()-(+sessionStorage.getItem('ui_neu')||0)<60000}catch(e){}return'/ui/'+g+'.js?v='+encodeURIComponent(UIV)+(f?'&f=1':'')};
/*Der Node wurde aktualisiert, während die Seite offen war: Hinweis mit Knopf*/
setInterval(()=>{try{if(!UIV||!cur||!cur.uiv||cur.uiv===UIV||document.getElementById('uineu'))return;const b=document.createElement('div');b.id='uineu';b.style.cssText='position:fixed;left:12px;right:12px;bottom:calc(76px + env(safe-area-inset-bottom));z-index:9998;margin:auto;max-width:460px;display:flex;gap:12px;align-items:center;justify-content:space-between;padding:12px 14px;border-radius:14px;background:var(--card);border:1px solid var(--bd);box-shadow:0 6px 24px rgba(0,0,0,.35)';const t=document.createElement('span');t.className='sm';t.textContent=T0('Der Node wurde aktualisiert.');const n=document.createElement('button');n.type='button';n.textContent=T0('Neu laden');n.onclick=()=>location.reload();b.append(t,n);document.body.appendChild(b)}catch(e){}},5000);
window.teil=g=>TEILE[g]=TEILE[g]||new Promise((ok,no)=>{const s=document.createElement('script');s.src=teilUrl(g);s.onload=()=>ok();s.onerror=()=>{delete TEILE[g];s.remove();const t='Dieser Bereich ließ sich nicht laden. Ist der Node erreichbar?';try{rToast('<span class="x">'+(window.tr?window.tr(t):t)+'</span>')}catch(e){}no(new Error(t))};document.head.appendChild(s)});
/*Welche Gruppen ein Bereich braucht (in dieser Reihenfolge). Beim ersten Öffnen werden sie geladen, dann läuft showTab noch einmal*/
const LZT={upload:['creator','studio'],node:['netz'],netz:['netz'],speicher:['netz'],traffic:['netz'],blobs:['netz']},LZD={};
/*Wartet, bis ein Bereich fertig aussieht (eigene Abfragen durch und Höhe ruhig, höchstens ms): Dann erscheint er in einem Stück*/
const ruhe=(s,ms)=>new Promise(r=>{const t0=performance.now();let k=0,h=-1;const f=()=>{const n=s?s.offsetHeight:0;k=n===h&&!(window.netBusy&&netBusy()&&performance.now()-t0<ms-100)?k+1:0;h=n;if(k>2||performance.now()-t0>ms)r();else setTimeout(f,20)};setTimeout(f,0)});
const LZS={};
function lzGo(n){const g=GUEST?null:LZT[n];if(!g||LZS[n])return;const neu=!LZD[g[0]],s=document.querySelector('section[data-tab='+n+']');LZD[g[0]]=LZS[n]=1;
 /*Bis dahin dieselben ruhigen Platzhalter wie auf den anderen Seiten*/
 let w=null;const tm=[];if(s){s.style.visibility='hidden';w=document.createElement('div');w.id='lzwait';
  w.innerHTML='<div><p class="sm mut" hidden></p><i></i><i></i><i></i><i></i></div>';s.before(w);const p=w.querySelector('p'),f=()=>{if(w.isConnected){w.hidden=tabNow!==n;tm.push(setTimeout(f,200))}};f();
  tm.push(setTimeout(()=>{p.textContent=T0('Der Bereich wird geladen')+' …';p.hidden=false},1500));
  tm.push(setTimeout(()=>{p.textContent=T0('Die Verbindung zum Node ist gerade langsam.')+' ';const b=document.createElement('button');b.className='alt';b.type='button';b.textContent=T0('Seite neu laden');b.onclick=()=>location.reload();p.appendChild(b)},12000))}
 (neu?g.reduce((p,x)=>p.then(()=>teil(x)),Promise.resolve()).then(()=>{if(LZT[tabNow]&&LZT[tabNow][0]===g[0])window.showTab(tabNow)}):teil(g[0])).then(()=>ruhe(s,480)).catch(()=>{delete LZD[g[0]];delete LZS[n]}).then(()=>{tm.forEach(clearTimeout);if(w)w.remove();if(s)s.style.visibility=''})}
/*Die nachgeladenen Teile einmal je Version in Ruhe vorab holen: Danach liegen sie beim Browser, und jeder Bereich öffnet ohne Wartezeit*/
if(!GUEST)addEventListener('load',()=>setTimeout(()=>{let v='';try{v=localStorage.getItem('uiwarm')}catch(e){}if(v===UIV)return;
 ['netz','creator','studio','leser','feedkarte','handel','software','ordner','kette'].reduce((p,g)=>p.then(()=>TEILE[g]?0:fetch(teilUrl(g),{priority:'low'}).then(r=>r.text())),Promise.resolve()).then(()=>{try{localStorage.setItem('uiwarm',UIV)}catch(e){}}).catch(()=>{})},3000));
/*Platzhalter: tun nichts, bis die Gruppe da ist*/
['smLoad','volLoad','plLoad','rnLoad','nlLoad','pcClose','bkClose'].forEach(n=>{window[n]=()=>{}});
/*Platzhalter, die ihre Gruppe holen und den Aufruf weitergeben*/
['proRender','proCount','projOpen','chanProjView'].forEach(n=>{window[n]=function(){const a=arguments;return teil('leser').then(()=>window[n].apply(null,a)).catch(()=>{})}});
window.pcOpen=function(){const a=arguments;return teil('leser').then(()=>window.pcOpen.apply(null,a)).catch(()=>{})};
if(!GUEST){window.studioOpen=function(){const a=arguments;return teil('creator').then(()=>teil('studio')).then(()=>window.studioOpen.apply(null,a)).catch(()=>{})};
 window.crSet=function(){const a=arguments;if(!(a[0]==='pub'&&a[1]===false))window.crWant=a[0];return teil('creator').then(()=>window.crSet.apply(null,a)).catch(()=>{})};
 window.crUp=function(){showTab('upload');return window.crSet('up',false)};
 addEventListener('load',()=>{const st=window.showTab;window.showTab=function(n){const r=st.apply(this,arguments);lzGo(tabNow);return r};lzGo(tabNow);
  /*Veröffentlichen aus dem Feed oder dem Reflector: Das Formular bekommt erst im Creator-Bereich seine Extras*/
  const po=window.pubOpen;window.pubOpen=function(){const a=arguments;return teil('creator').then(()=>window.pubOpen.apply(null,a))};
  /*Der erste Teil der Gruppe ruft das: Ab hier gelten wieder die echten Funktionen*/
  window.lzCreator=()=>{window.pubOpen=po;delete window.crSet;delete window.crUp};
  const mb=document.querySelector('#side [data-go=upload]');if(mb)mb.addEventListener('click',()=>{if(!window.crCur)window.crSet('pub',false)},true)})}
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
const nf=n=>String(n).replace(/\B(?=(\d{3})+(?!\d))/g,DEC===','?'.':',');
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
 const r=s.way&&s.way.phone?Object.assign({},s.reach,{state:{phone:'handy',bridge:'bruecke',search:'suche',mesh:'mesh',share:'mesh'}[s.way.giving]||'aus'}):s.reach;
 $('lt2').classList.toggle('ph0',r.state==='handy');
 if(r.state==='handy')light(2,'ok','Nicht im Netz eingetragen','Das Handy trägt sich nicht ins LBRY-Netz ein');
 else if(r.state!=='bruecke'&&r.state!=='suche'&&r.state!=='mesh'&&(!s.visible||r.state==='aus'))light(2,'warn','Nicht sichtbar','Sichtbarkeit ist aus, es wird nichts angekündigt');
 else if(r.state==='bruecke')light(2,'ok','Sichtbar über die Brücke','Die Brücke bietet deine Videos mit ihrer Adresse an');
 else if(r.state==='mesh')light(2,'ok','Erreichbar ohne offenen Port',s.way&&s.way.giving==='share'?'Andere LBRY Oxide laden direkt bei dir, was vollständig hier liegt':'Andere LBRY Oxide laden direkt bei dir, für die übrigen LBRY-Apps sucht dein Node noch eine Brücke');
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
 // Node-Seite (43a-node-seite.js, kommt erst mit dem Bereich)
 s.rr=r;if(window.nodePaint)nodePaint();
 $('set_vis').checked=!!s.visible;
 // Jobs
 ldJobs(s.jobs||[]);
 const jb=$('jobs');jb.textContent='';
 (s.jobs||[]).filter(j=>j.running||j.state!=='fertig'&&j.state!=='angehalten').forEach(j=>{const d=el('div','sm');d.appendChild(el('span','dot '+(j.running?'warn':j.state==='fertig'?'ok':'bad')));
  d.appendChild(el('span',null,j.hash.slice(0,12)+'… '+j.state));jb.appendChild(d)});
}
/* ---- Bibliothek ---- */
let allStreams=[],libSig='',libFilter='all',selMode=false;const LIB_PAGE=60;let libNow=[];/*die Karten, die gerade dastehen*/let libShow=LIB_PAGE,libFk='';/* Bibliothek: nur die ersten 60 Karten im DOM, den Rest auf Knopfdruck (spart Speicher bei großen Bibliotheken) */const sel=new Set();
let seenMap={};try{seenMap=JSON.parse(localStorage.getItem('lib:seen')||'{}')||{}}catch(e){}
let libStat='all',libChan='',libSort='new';try{libSort=localStorage.getItem('lib:sort')||'new'}catch(e){}
function seenSave(){try{const k=Object.keys(seenMap);if(k.length>400)k.sort((a,b)=>seenMap[a].t-seenMap[b].t).slice(0,k.length-400).forEach(z=>delete seenMap[z]);localStorage.setItem('lib:seen',JSON.stringify(seenMap))}catch(e){}}
function seenState(sd){const s=seenMap[sd];if(!s)return'';if(s.d>0&&s.p>=s.d*.92)return'done';return s.p>5?'part':''}
function libTerms(q){const t={words:[],ch:'',min:0,max:0,year:0};(q||'').toLowerCase().split(/\s+/).filter(Boolean).forEach(w=>{let m;
 if((m=/^kanal:(.+)$/.exec(w)))t.ch=m[1];else if((m=/^>(\d+(?:[.,]\d+)?)(kb|mb|gb)$/.exec(w)))t.min=parseFloat(m[1].replace(',','.'))*({kb:1e3,mb:1e6,gb:1e9})[m[2]];
 else if((m=/^<(\d+(?:[.,]\d+)?)(kb|mb|gb)$/.exec(w)))t.max=parseFloat(m[1].replace(',','.'))*({kb:1e3,mb:1e6,gb:1e9})[m[2]];else if(/^(19|20)\d\d$/.test(w))t.year=+w;else t.words.push(w)});return t}
function libMatch(x,T,raw){const m=metaMap[x.sd]||{},title=(m.t||x.title||'').toLowerCase(),ch=(m.ch||'').toLowerCase();
 if(T.ch&&!ch.includes(T.ch))return false;if(T.min&&!(x.size>T.min))return false;if(T.max&&!(x.size<T.max))return false;
 if(T.year&&!(m.rt&&new Date(m.rt*1000).getFullYear()===T.year))return false;
 if(raw&&/^[0-9a-f]{8,}$/.test(raw)&&x.sd.startsWith(raw))return true;
 const hay=title+' '+ch+' '+(fext(x.title)||'').toLowerCase();return T.words.every(w=>hay.includes(w))}
function hlText(node,text,words){if(!words.length){node.textContent=text;return}
 const low=text.toLowerCase(),rg=[];words.forEach(w=>{let i=0;while((i=low.indexOf(w,i))>=0){rg.push([i,i+w.length]);i+=w.length}});
 if(!rg.length){node.textContent=text;return}rg.sort((a,b)=>a[0]-b[0]);const mg=[];rg.forEach(r=>{const l=mg[mg.length-1];if(l&&r[0]<=l[1])l[1]=Math.max(l[1],r[1]);else mg.push(r.slice())});
 let o='',p=0;mg.forEach(r=>{o+=esc(text.slice(p,r[0]))+'<mark class="hl">'+esc(text.slice(r[0],r[1]))+'</mark>';p=r[1]});node.innerHTML=o+esc(text.slice(p))}
let libWords=[];
const FT=[['video','Videos',/\.(mp4|m4v|webm|mkv|mov|avi|ogv|mpe?g|ts)$/i],['image','Fotos',/\.(jpe?g|png|gif|webp|avif|bmp)$/i],['audio','Audio',/\.(mp3|flac|ogg|opus|m4a|aac|wav)$/i],
 ['doc','Bücher & Dokumente',/\.(pdf|epub|mobi|azw3?|txt|md|docx?|odt|cbz|cbr)$/i],['model','3D-Modelle',/\.(stl|obj|glb|gltf|3mf|fbx|blend)$/i],['ai','KI-Modelle',/\.(gguf|ggml|ggla|safetensors|ckpt|pt|pth|onnx|tflite|mlmodel|pkl|pickle|joblib|h5|hdf5|keras|npz|npy|llamafile|engine|nemo|pb|parquet|arrow|jsonl|ipynb)$/i],['app','Software & Sonstiges',null]];
function ftype(name){for(const f of FT)if(f[2]&&f[2].test(name||''))return f[0];return /\.([a-z0-9]{2,5}|appimage|flatpak|flatpakref|msixbundle|appxbundle)$/i.test(name||'')?'app':'video'}
function fext(name){const m=/\.([a-z0-9]{2,5}|appimage|flatpak)$/i.exec(name||'');return m?m[1].toUpperCase().replace('APPIMAGE','APP').replace('FLATPAK','FLAT'):''}
/* gemerkte Angaben zu Streams (Titel, Bild, Kanal), sobald sie irgendwo angezeigt wurden */
let metaMap={};try{metaMap=JSON.parse(localStorage.getItem('smeta')||'{}')||{}}catch(e){}
let metaTimer=null;
/* Der Browser hebt nur die letzten 500 auf, die übrigen kennt der Node. Aus `metaMap` selbst fällt nichts heraus: Die Bibliothek braucht alle. */
function metaSave(){try{const k=Object.keys(metaMap);localStorage.setItem('smeta',JSON.stringify(k.length>500?Object.fromEntries(k.slice(-500).map(z=>[z,metaMap[z]])):metaMap))}catch(e){}}
function metaPut(x){
 if(!x||!x.sd_hash)return;
 const m={t:x.title||x.name||'',th:x.thumbnail||'',ch:chanOfUrl(x.url)||cleanName(x._chan),cid:x.channel_id||x._chanId||'',rt:x.release_time||0,id:x.claim_id||'',am:x.amount||0,ea:x.effective_amount||0,nm:x.name||''};
 const o=metaMap[x.sd_hash];if(o&&JSON.stringify(o)===JSON.stringify(m))return;
 delete metaMap[x.sd_hash];metaMap[x.sd_hash]=m;/*ans Ende, zu den zuletzt gesehenen*/clearTimeout(metaTimer);metaTimer=setTimeout(metaSave,1500)}
/* Standbilder aus dem Video selbst (nur lokal, nichts verlässt den Node) */
const posterMem={},posterFail=new Set();let posterQ=[],posterBusy=0;
function posterGet(sd){if(posterMem[sd])return posterMem[sd];try{const v=localStorage.getItem('poster:'+sd);if(v){posterMem[sd]=v;return v}}catch(e){}return null}
function posterSet(sd,url){posterMem[sd]=url;try{let idx=JSON.parse(localStorage.getItem('posterIdx')||'[]');idx=idx.filter(x=>x!==sd);idx.push(sd);
 while(idx.length>120){try{localStorage.removeItem('poster:'+idx.shift())}catch(e){}}
 localStorage.setItem('poster:'+sd,url);localStorage.setItem('posterIdx',JSON.stringify(idx))}catch(e){}}
const posterIO=('IntersectionObserver' in window)?new IntersectionObserver(es=>es.forEach(e=>{if(e.isIntersecting){posterIO.unobserve(e.target);posterQ.push(e.target);posterPump()}}),{rootMargin:'250px'}):null;
function posterPump(){
 if(posterBusy>=1||!posterQ.length)return;
 const th=posterQ.shift();if(!th.isConnected||th._done){posterPump();return}
 posterBusy++;const sd=th._sd;const v=document.createElement('video');v.muted=true;v.playsInline=true;v.preload='metadata';
 let end=false;const tm=setTimeout(()=>fin(null),15000);
 function fin(url){if(end)return;end=true;clearTimeout(tm);v.removeAttribute('src');v.load();
  if(url){posterSet(sd,url);if(th.isConnected)paintPoster(th,url)}else posterFail.add(sd);posterBusy--;posterPump()}
 v.onloadedmetadata=()=>{try{v.currentTime=Math.min(1,(v.duration||2)/4)}catch(e){fin(null)}};
 v.onseeked=()=>{try{const w=320,h=Math.max(1,Math.round(w*(v.videoHeight||9)/(v.videoWidth||16))),c=document.createElement('canvas');c.width=w;c.height=h;
  c.getContext('2d').drawImage(v,0,0,w,h);fin(c.toDataURL('image/jpeg',.72))}catch(e){fin(null)}};
 v.onerror=()=>fin(null);v.src='/file/'+sd}
function paintPoster(th,url){if(th._done)return;th._done=true;const i=new Image();i.alt='';i.decoding='async';i.onload=()=>{const ph=th.querySelector('.ph');if(ph)ph.remove();th.insertBefore(i,th.firstChild)};i.src=url}
function lazyPoster(th,sd,type){
 if(posterFail.has(sd))return;const c=posterGet(sd);if(c){paintPoster(th,c);return}
 if(type==='image'){paintPoster(th,'/file/'+sd);return}
 if(type!=='video'||!posterIO)return;th._sd=sd;posterIO.observe(th)}
let menuEl=null;
function closeMenu(){if(menuEl){menuEl.remove();menuEl=null}}
function openMenu(btn,items){closeMenu();const m=el('div','menu');
 items.forEach(it=>{const b=el('button',it[2]||'',it[0]);b.onclick=e=>{e.stopPropagation();closeMenu();it[1]()};m.appendChild(b)});
 document.body.appendChild(m);const r=btn.getBoundingClientRect();
 m.style.top=Math.min(window.innerHeight-m.offsetHeight-80,r.bottom+4)+'px';m.style.left=Math.max(8,Math.min(window.innerWidth-m.offsetWidth-8,r.right-m.offsetWidth))+'px';menuEl=m}
document.addEventListener('click',e=>{if(menuEl&&!menuEl.contains(e.target))closeMenu()});window.addEventListener('scroll',closeMenu,{passive:true});
function copyText(t,msg){const done=()=>{$('scount').textContent=msg};try{navigator.clipboard.writeText(t).then(done,done)}catch(e){done()}}
async function delStreams(list,label){
 const pin=new Set((allStreams||[]).filter(x=>x.pin).map(x=>x.sd)),np=list.filter(h=>pin.has(h)).length;
 if(!confirm((list.length===1?'„'+label+'“':list.length+' Einträge')+' wirklich löschen? Die Dateien werden vom Server entfernt.'+(np?'\n\n'+(list.length===1?T0('Achtung: Es ist langfristig gesichert.'):T0('Achtung, davon langfristig gesichert:')+' '+np):'')))return;
 let freed=0;
 for(const h of list){try{const j=await (await fetch('/api/streams/del/'+h+(pin.has(h)?'?pinned=1':''),{method:'POST'})).json();if(j.ok)freed+=j.bytes;else if(j.pinned)rToast('<span class="x">'+T0(j.error)+'</span>');sel.delete(h)}catch(e){}}
 selMode=false;libSig='';$('scount').textContent=fmt(freed)+' freigegeben';loadStreams();load();
}
function selInfo(){const b=$('delsel');b.style.display=selMode?'':'none';b.textContent='Löschen ('+sel.size+')';b.disabled=!sel.size;{const p=$('pinsel');p.style.display=b.style.display;p.textContent=T0('Langfristig sichern')+' ('+sel.size+')';p.disabled=!sel.size}
 $('selmode').textContent=selMode?'Fertig':'Auswählen';$('streams').classList.toggle('selmode',selMode)}
let rTimer=0;
function esc(t){return String(t).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
/* Node neu starten (Rollen und Einstellungen, die nur beim Start gelesen werden). Wartet, bis er wieder antwortet, und lädt die Seite neu. */
let nrBusy=false;
async function nodeRestart(){if(nrBusy)return;nrBusy=true;const T=x=>window.tr?window.tr(x):x;rToast(T('Node startet neu …'),true);
 try{await fetch('/api/restart',{method:'POST'})}catch(e){}
 let down=false;
 for(let i=0;i<80;i++){await new Promise(r=>setTimeout(r,1500));
  try{const r=await fetch('/api/status',{cache:'no-store'});if(r.ok&&(down||i>=4)){location.reload();return}}catch(e){down=true}}
 nrBusy=false;rToast(T('Der Neustart dauert länger. Starte den Node von Hand, falls das Fenster zu ist.'))}
function rToast(html,keep){let t=$('rtoast');if(!t){t=el('div');t.id='rtoast';document.body.appendChild(t)}t.innerHTML=html;t.style.display='block';clearTimeout(rTimer);if(!keep)rTimer=setTimeout(()=>{t.style.display='none'},8000)}
async function reflectStart(sd,label){
 let j;try{j=await (await fetch('/api/reflect/'+sd,{method:'POST'})).json()}catch(e){j={ok:false,error:String(e)}}
 if(!j.ok){rToast('<span class="x">'+esc(j.error||'Fehler')+'</span>');return}
 if(j.note){rToast(esc(j.note));return}
 reflectWatch(sd,label)}
async function reflectWatch(sd,label){
 let j;try{j=await (await fetch('/api/reflect')).json()}catch(e){return}
 const x=(j.jobs||[]).find(v=>v.sd_hash===sd);if(!x)return;
 const n=esc(label||sd.slice(0,12)+'…');
 if(x.state==='läuft'){const pc=x.total?Math.floor(100*x.done/x.total):0;
  rToast('An Reflector <b>'+esc(j.upstream)+'</b>: '+n+' – '+x.done+' von '+x.total+' Blobs<div class="pgb"><i style="width:'+pc+'%"></i></div>',true);setTimeout(()=>reflectWatch(sd,label),1000)}
 else if(x.state==='fertig'){rToast(x.sent||x.sd_sent?'✓ '+n+' an den Reflector gesendet ('+x.sent+' Blobs, '+fmt(x.bytes)+')':'✓ '+n+': Der Reflector hatte schon alles')}
 else rToast('<span class="x">Reflector-Upload fehlgeschlagen:</span> '+esc(x.error||'unbekannt'))}
function libOpenItem(x,title,m){if(/\.(md|markdown|txt)$/i.test(x.title||'')){readOpen({sd_hash:x.sd,title:title,claim_id:m.id,size:x.size,name:m.nm||'',thumbnail:m.th||'',channel_id:m.cid||'',url:m.ch?'@'+m.ch+'/':'',file_name:x.title,release_time:m.rt});return}play(x.sd,title,m.id)}
function libTile(x){
 const m=metaMap[x.sd]||{};const type=ftype(x.title||m.t);
 const title=m.t||x.title||('Stream '+x.sd.slice(0,8));
 const d=el('div','vc lib'+(selMode?' sel':'')+(sel.has(x.sd)?' picked':''));d.dataset.sd=x.sd;
 const th=el('div','th');const ph=el('div','ph',type==='video'&&!fext(x.title)?([...title.trim()][0]||'?').toUpperCase():(fext(x.title)||[...title.trim()][0]||'?').toUpperCase());th.appendChild(ph);
 const tryPoster=()=>lazyPoster(th,x.sd,x.complete?type:'');
 if(thumbs&&m.th&&thumbSrc(m.th)){const i=new Image();i.alt='';i.decoding='async';
  i.onload=()=>{th._done=true;ph.remove();th.insertBefore(i,th.firstChild)};i.onerror=tryPoster;i.src=thumbSrc(m.th)}else tryPoster();
 const pct=x.total?Math.round(100*x.have/x.total):0;
 if(!x.complete){const pg=el('div','pg');const f=el('i');f.style.width=pct+'%';pg.appendChild(f);th.appendChild(pg)}
 const ck=el('div','ck','✓');th.appendChild(ck);if(x.pin){const p=el('div','pnbadge');p.innerHTML=PNS;p.title=T0('Langfristig gesichert');th.appendChild(p)}
 if(type!=='video'){const e=(fext(x.title)||({audio:'AUDIO',image:'FOTO',doc:'DOK',model:'3D',ai:'KI',app:'SOFTWARE'})[type]||'').toUpperCase();const tb=el('div','tb'+(type==='app'?' w':''),e);th.appendChild(tb)}
 {const ss=seenState(x.sd),sm=seenMap[x.sd];if(ss==='done'){d.classList.add('seen');th.appendChild(el('div','seenb','✓ gesehen'))}else if(ss==='part'&&sm&&sm.d>0){const w=el('div','wp'),i=el('i');i.style.width=Math.min(100,100*sm.p/sm.d)+'%';w.appendChild(i);th.appendChild(w)}}
 if(x.complete){const pl=el('div','play');pl.innerHTML='<svg viewBox="0 0 24 24"><path d="M6 4l14 8-14 8z"/></svg>';th.appendChild(pl)}
 else{const run=ldIs(x.sd,'run'),fb=el('button','fetch',(run?ldAn():ldIs(x.sd,'hold')?ldAuf():T0('Nachladen'))+' · '+pct+' %');fb.onclick=e=>{e.stopPropagation();run?ldHold(x.sd):start(x.sd)};th.appendChild(fb)}
 th.onclick=()=>{if(selMode){sel.has(x.sd)?sel.delete(x.sd):sel.add(x.sd);d.classList.toggle('picked',sel.has(x.sd));selInfo()}else if(x.complete)libOpenItem(x,title,m)};
 d.appendChild(th);
 const goCh=()=>{if(selMode||!m.ch)return;showTab('suchen');window.scrollTo(0,0);if(m.cid){$('chead').textContent='Kanal';loadChannel(m.cid,0,m.ch)}else doSearch('@'+m.ch,'channel')};
 const meta=el('div','meta');if(m.ch){const av=avatar(m.ch,'av',m.cid);av.style.cursor='pointer';av.title=m.ch;av.onclick=e=>{e.stopPropagation();goCh()};meta.appendChild(av)}
 const tx=el('div');tx.style.minWidth='0';const tt=el('div','tt');hlText(tt,title,libWords);tt.onclick=()=>{if(!selMode&&x.complete)libOpenItem(x,title,m)};tx.appendChild(tt);
 const sub=[];if(m.ch)sub.push(m.ch);sub.push(fmt(x.size));if(!x.complete)sub.push(x.have+' von '+x.total+' Blobs');if(x.seen)sub.push(T0('nur angesehen'));if(m.rt)sub.push(relDate(m.rt));
 const sl=subLine(sub,m.am?['Einsatz ',lbcS(m.am),m.ea>m.am?T0('Einsatz mit Support: ')+lbcS(m.ea):'']:null);
 if(m.ch&&sl.firstChild&&sl.firstChild.nodeType===3){const t0=sl.firstChild,txt=t0.textContent,k=txt.indexOf(m.ch);if(k===0){const a=el('a','chlink',m.ch);a.href='#';a.onclick=e=>{e.preventDefault();e.stopPropagation();goCh()};t0.textContent=txt.slice(m.ch.length);sl.insertBefore(a,t0)}}
 tx.appendChild(sl);
 {const acts=el('div','acts');acts.style.marginTop='8px';
  if(!GUEST&&m.id){const tb=el('button','alt','Tip');tb.onclick=e=>{e.stopPropagation();tipOpen(m.nm||'',m.id,title)};acts.appendChild(tb)}
  if(x.complete){const sh=el('button','alt','Teilen');sh.onclick=e=>{e.stopPropagation();shareOpen({sd:x.sd,title:title,claim_id:m.id,size:x.size,name:m.nm||'',thumb:m.th||''})};acts.appendChild(sh)}
  if(acts.children.length)tx.appendChild(acts)}
 meta.appendChild(tx);
 const dots=el('button','dots','⋯');dots.title='Mehr';
 dots.onclick=e=>{e.stopPropagation();const it=[];
  if(x.complete)it.push([/\.(md|markdown|txt)$/i.test(x.title||'')?'Lesen':'Abspielen',()=>libOpenItem(x,title,m)]);else if(ldIs(x.sd,'run'))it.push([ldAn(),()=>ldHold(x.sd)]);else it.push([ldIs(x.sd,'hold')?ldAuf():'Fehlende Blobs nachladen',()=>start(x.sd)]);
  if(x.seen)it.push([T0('Behalten'),()=>{delete x.seen;start(x.sd);libSig='';showStreams();rToast('<span class="x">'+T0('Bleibt auf deinem Node')+'</span>')}]);
  it.push(x.pin?[T0('Nicht mehr sichern'),()=>pnDel(x.sd)]:[T0('Langfristig sichern'),()=>pnAdd([x.sd])]);
  if(x.complete)it.push(['An Reflector senden',()=>reflectStart(x.sd,title)]);
  if(m.ch)it.push(['Zum Kanal '+m.ch,goCh]);
  if(m.id)it.push(['Tip / Unterstützen',()=>tipOpen('',m.id,title)]);
  it.push(['Hash kopieren',()=>copyText(x.sd,'Hash kopiert')]);
  it.push(['Löschen',()=>delStreams([x.sd],title),'d']);openMenu(dots,it)};
 meta.appendChild(dots);d.appendChild(meta);return d}
function showStreams(list){
 if(list){allStreams=list;ldKeep(list)}
 const q=$('q').value.trim().toLowerCase();
 const sig=JSON.stringify([allStreams.map(x=>x.sd+x.have+x.total+x.title+(x.pin||'')+(x.seen||'')+(x.complete?'':(LD.get(x.sd)||{}).s||'')),q,libFilter,libStat,libChan,libSort,selMode,thumbs,Object.keys(seenMap).length,Object.values(seenMap).map(s=>Math.round(s.p/20)).join()]);
 if(sig===libSig)return;libSig=sig;
 const box=$('streams');box.textContent='';box.classList.remove('mut');
 // Filterleiste mit Zahlen
 const cnt={all:allStreams.length};allStreams.forEach(x=>{const t=ftype(x.title||(metaMap[x.sd]||{}).t);cnt[t]=(cnt[t]||0)+1});
 const fc=$('fchips');fc.textContent='';
 if(libFilter!=='all'&&!cnt[libFilter])libFilter='all';
 {const nOther=allStreams.length-(cnt.video||0);const isOther=libFilter!=='all'&&libFilter!=='video';
  const add=(k,l,n,on,fn)=>{const b=el('button','fc'+(on?' on':''),l+' '+n);b.onclick=fn;fc.appendChild(b)};
  add('all',T0('Alle'),allStreams.length,libFilter==='all',()=>{libFilter='all';showStreams()});
  if(cnt.video)add('video','Videos',cnt.video,libFilter==='video',()=>{libFilter='video';showStreams()});
  if(nOther>0)add('other',T0('Andere'),nOther,isOther,()=>{libFilter=isOther?'all':(FT.map(f=>f[0]).find(k=>k!=='video'&&cnt[k])||'all');showStreams()});
  if(isOther)FT.forEach(f=>{if(f[0]==='video'||!cnt[f[0]])return;add(f[0],'· '+f[1],cnt[f[0]],libFilter===f[0],()=>{libFilter=f[0];showStreams()})})}
 fc.style.display=Object.keys(cnt).length>2?'':'none';
 const T=libTerms(q);libWords=T.words;const now=Date.now()/1000,metaOf=x=>metaMap[x.sd]||{};
 const base=allStreams.filter(x=>(libFilter==='all'||ftype(x.title||(metaMap[x.sd]||{}).t)===libFilter)&&(!q||libMatch(x,T,q)));
 // Status-Chips mit Zahlen
 const sc={all:base.length,unseen:0,seen:0,part:0,incomplete:0,fresh:0};base.forEach(x=>{const s=seenState(x.sd);if(s==='done')sc.seen++;else sc.unseen++;if(!x.complete)sc.incomplete++;if(metaOf(x).rt&&now-metaOf(x).rt<7*86400)sc.fresh++});
 const fs=$('fstat');fs.textContent='';[['all','Alle'],['unseen','Ungesehen'],['seen','Gesehen'],['incomplete','Unvollständig'],['fresh','Neu (7 Tage)']].forEach(f=>{if(f[0]!=='all'&&!sc[f[0]]&&libStat!==f[0])return;const b=el('button','fc'+(libStat===f[0]?' on':''),f[1]);const sm=el('small',null,String(sc[f[0]]));b.appendChild(sm);b.onclick=()=>{libStat=f[0];showStreams()};fs.appendChild(b)});
 fs.style.display=allStreams.length>3?'':'none';
 const st=base.filter(x=>libStat==='all'||(libStat==='unseen'&&seenState(x.sd)!=='done')||(libStat==='seen'&&seenState(x.sd)==='done')||(libStat==='incomplete'&&!x.complete)||(libStat==='fresh'&&metaOf(x).rt&&now-metaOf(x).rt<7*86400));
 // Kanal-Leiste
 const cc={};st.forEach(x=>{const c=metaOf(x).ch;if(c)cc[c]=(cc[c]||0)+1});const cl=Object.keys(cc).sort((a,b)=>cc[b]-cc[a]||a.localeCompare(b));
 const fch=$('fchan');fch.textContent='';if(libChan&&!cc[libChan]&&!allStreams.some(x=>metaOf(x).ch===libChan))libChan='';
 if(cl.length>1||libChan){cl.slice(0,40).forEach(c=>{const b=el('button','fc ch'+(libChan===c?' on':''),c);b.appendChild(el('small',null,String(cc[c])));b.onclick=()=>{libChan=libChan===c?'':c;showStreams()};fch.appendChild(b)});fch.style.display=''}else fch.style.display='none';
 const shown=st.filter(x=>!libChan||metaOf(x).ch===libChan);
 const ttl=x=>(metaOf(x).t||x.title||'').toLowerCase();
 shown.sort(libSort==='az'?(a,b)=>ttl(a).localeCompare(ttl(b),'de'):libSort==='chan'?(a,b)=>(metaOf(a).ch||'~').localeCompare(metaOf(b).ch||'~','de')||ttl(a).localeCompare(ttl(b),'de'):libSort==='big'?(a,b)=>b.size-a.size:libSort==='small'?(a,b)=>a.size-b.size:libSort==='seen'?(a,b)=>((seenMap[b.sd]||{}).t||0)-((seenMap[a.sd]||{}).t||0)||(metaOf(b).rt||0)-(metaOf(a).rt||0):(a,b)=>(metaOf(b).rt||0)-(metaOf(a).rt||0));
 // Weiterschauen (nur ohne Suche und Filter)
 {const lr=$('lresume');lr.textContent='';const rs=(!q&&libFilter==='all'&&libStat==='all'&&!libChan)?allStreams.filter(x=>x.complete&&seenState(x.sd)==='part').sort((a,b)=>seenMap[b.sd].t-seenMap[a.sd].t).slice(0,8):[];
  if(rs.length){lr.appendChild(el('h4',null,'Weiterschauen'));const row=el('div','rrow');rs.forEach(x=>{const m=metaOf(x),sm=seenMap[x.sd],c=el('div','rc'),th=el('div','rth');const u=(thumbs&&m.th&&thumbSrc(m.th))||posterGet(x.sd);if(u)th.style.backgroundImage='url("'+u+'")';
   const left=Math.max(1,Math.round((sm.d-sm.p)/60));th.appendChild(el('span',null,'noch '+left+' Min'));const bar=el('b');bar.style.width=Math.min(100,100*sm.p/sm.d)+'%';th.appendChild(bar);c.appendChild(th);c.appendChild(el('div','rt',m.t||x.title||''));
   c.onclick=()=>{resumeSd=x.sd;resumeT=sm.p;play(x.sd,m.t||x.title||'',m.id)};row.appendChild(c)});lr.appendChild(row);lr.style.display=''}else lr.style.display='none'}
 const done=shown.filter(x=>x.complete).length;
 $('scount').textContent=shown.length+(shown.length===1?' Eintrag':' Einträge')+(done<shown.length?' · '+(shown.length-done)+' unvollständig':'');
 if(!allStreams.length){box.classList.add('mut');box.textContent='Noch nichts in der Bibliothek. Lade ein Video über die Suche oder per Hash.';selInfo();return}
 if(!shown.length){box.classList.add('mut');box.textContent='Nichts gefunden.';selInfo();return}
 {const fk=JSON.stringify([q,libFilter,libStat,libChan,libSort]);if(fk!==libFk){libFk=fk;libShow=LIB_PAGE}
  libNow=shown.slice(0,libShow);libNow.forEach(x=>box.appendChild(libTile(x)));libFill();
  if(shown.length>libShow){const mb=el('button','alt','Mehr anzeigen ('+(shown.length-libShow)+' weitere)');mb.style.cssText='grid-column:1/-1;margin:8px 0';mb.onclick=()=>{libShow+=LIB_PAGE;libSig='';showStreams()};box.appendChild(mb)}}
 selInfo()}

/* ---- Bibliothek: Kopf, Reiter, Übersicht, Kanäle, Lädt ---- */
let libTab='ov';try{libTab=localStorage.getItem('lib:tab')||'ov'}catch(e){}
function libSetTab(t){libTab=t;try{localStorage.setItem('lib:tab',t)}catch(e){}libExSig='';libExtra();if(t==='pn')pnList();if(t==='all')libFill()}
let libExSig='',pnAll=0;/*Zahl aller gesicherten Einträge, sobald der Reiter sie geholt hat*/
function libCard(x){const m=metaMap[x.sd]||{},type=ftype(x.title||m.t),title=m.t||x.title||('Stream '+x.sd.slice(0,8));
 const c=el('div','lc'),th=el('div','lth');th.appendChild(el('div','ph',(fext(x.title)&&type!=='video'?fext(x.title):[...title.trim()][0]||'?').toUpperCase()));
 const tryP=()=>lazyPoster(th,x.sd,x.complete?type:'');
 if(thumbs&&m.th&&thumbSrc(m.th)){const i=new Image();i.alt='';i.decoding='async';i.onload=()=>{th._done=true;const p=th.querySelector('.ph');if(p)p.remove();th.insertBefore(i,th.firstChild)};i.onerror=tryP;i.src=thumbSrc(m.th)}else tryP();
 const sm=seenMap[x.sd];if(sm&&sm.d>0&&seenState(x.sd)==='part'){const left=Math.max(1,Math.round((sm.d-sm.p)/60));th.appendChild(el('span','lb','noch '+left+' Min'));const p=el('i','lp');p.style.width=Math.min(100,100*sm.p/sm.d)+'%';th.appendChild(p)}
 else if(!x.complete){const p=(x.total?Math.round(100*x.have/x.total):0)+' %';th.appendChild(el('span','lb',ldIs(x.sd,'hold')?ldW('angehalten','paused')+' · '+p:ldIs(x.sd,'run')?'lädt '+p:T0('unvollständig')+' · '+p))}
 else if(seenState(x.sd)==='done')th.appendChild(el('span','lb','✓ gesehen'));
 c.appendChild(th);c.appendChild(el('div','ltt',title));c.appendChild(el('div','lss',[m.ch,fmt(x.size)].filter(Boolean).join(' · ')));
 c.onclick=()=>{if(x.complete)libOpenItem(x,title,m);else if(ldIs(x.sd,'run'))ldHold(x.sd);else start(x.sd)};if(!x.complete)c.title=ldIs(x.sd,'run')?ldAn():ldAuf();return c}
function libShelf(title,list,more){if(!list.length)return null;const w=el('div');const h=el('div','lsec');h.appendChild(el('b',null,title));
 if(more){const b=el('button',null,more[0]);b.onclick=more[1];h.appendChild(b)}w.appendChild(h);const r=el('div','lsh');list.forEach(x=>r.appendChild(libCard(x)));w.appendChild(r);return w}
function libChanStats(){const cc={};allStreams.forEach(x=>{const m=metaMap[x.sd]||{};if(!m.ch)return;const c=cc[m.ch]||(cc[m.ch]={n:m.ch,id:m.cid||'',k:0,b:0});c.k++;c.b+=x.size||0;if(!c.id&&m.cid)c.id=m.cid});
 return Object.values(cc).sort((a,b)=>b.k-a.k||a.n.localeCompare(b.n))}
function libGoChan(n){libChan=n;libStat='all';libFilter='all';libSig='';libSetTab('all');showStreams()}

let libHdSig='';
function libHead(all,inc,bytes,chs){
 const top=all.filter(x=>x.complete).slice().sort((a,b)=>((metaMap[b.sd]||{}).rt||0)-((metaMap[a.sd]||{}).rt||0)).slice(0,4);
 const sig=JSON.stringify([all.length,bytes,chs.length,inc.length,top.map(x=>x.sd),thumbs,Object.keys(metaMap).length>0]);if(sig===libHdSig)return;libHdSig=sig;
 $('libsub').textContent=all.length?'Alles, was dein Node geladen hat':'Noch leer. Lade ein Video über die Suche oder per Hash.';
 const st=$('libst');st.textContent='';[[nf(all.length),'Einträge'],[fmt(bytes),'belegt'],[nf(chs.length),'Kanäle']].concat(inc.length?[[nf(inc.length),'lädt']]:[]).forEach(a=>{const d=el('span');d.appendChild(el('b',null,a[0]));d.appendChild(document.createTextNode(' '+T0(a[1])));st.appendChild(d)});
 const mo=$('libmos');mo.textContent='';
 for(let k=0;k<4;k++){const x=top[k],m=x?(metaMap[x.sd]||{}):{},c=el('i');const u=(thumbs&&m.th&&thumbSrc(m.th))||(x&&posterGet(x.sd))||'';
  if(u)c.style.backgroundImage='url("'+u+'")';else c.style.background='linear-gradient(135deg,'+avColor(m.ch||String(k))+'55,#0b1118)';mo.appendChild(c)}}
function libExtra(){
 const all=allStreams||[];const sig=JSON.stringify([all.length,all.reduce((a,x)=>a+(x.size||0),0),all.filter(x=>!x.complete).length,all.filter(x=>x.pin).length,pnAll,libTab,Object.keys(seenMap).length,Object.values(seenMap).map(s=>Math.round(s.p/20)).join(),Object.keys(metaMap).length,thumbs,all.filter(x=>!x.complete).map(x=>(libTab==='dl'?x.have:'')+((LD.get(x.sd)||{}).s||'')).join()]);
 if(sig===libExSig)return;libExSig=sig;
 const inc=all.filter(x=>!x.complete),bytes=all.reduce((a,x)=>a+(x.size||0),0),chs=libChanStats();
 libHead(all,inc,bytes,chs);
 const tb=$('libtabs');tb.textContent='';[['ov','Übersicht',0],['all','Alles',all.length],['ch','Kanäle',chs.length],['dl','Lädt',inc.length],...(GUEST?[]:[['pn',T0('Gesichert'),Math.max(pnAll,all.filter(x=>x.pin).length)]])].forEach(t=>{const b=el('button',(libTab===t[0]?'on':''),t[1]);b.type='button';if(t[2]){b.appendChild(el('small',null,String(t[2])))}b.onclick=()=>libSetTab(t[0]);tb.appendChild(b)});
 $('libov').hidden=libTab!=='ov';$('libal').hidden=libTab!=='all';$('libch').hidden=libTab!=='ch';$('libdl').hidden=libTab!=='dl';$('libpn').hidden=libTab!=='pn';
 if(libTab==='ov'){const sh=$('libshelves');sh.textContent='';const done=all.filter(x=>x.complete);
  const rt=x=>(metaMap[x.sd]||{}).rt||0;
  const neu=done.slice().sort((a,b)=>rt(b)-rt(a)).slice(0,12);
  const a=libShelf('Neueste',neu,['Alle ›',()=>{libSort='new';libSetTab('all')}]);if(a)sh.appendChild(a);
  if(chs.length){const w=el('div');const h=el('div','lsec');h.appendChild(el('b',null,'Meine Kanäle'));const b=el('button',null,'Alle ›');b.onclick=()=>libSetTab('ch');h.appendChild(b);w.appendChild(h);
   const r=el('div','lchr');chs.slice(0,14).forEach(c=>{const d=el('div','lchb');d.appendChild(avatar(c.n,'av',c.id));d.appendChild(el('span',null,c.n));d.onclick=()=>libGoChan(c.n);r.appendChild(d)});w.appendChild(r);sh.appendChild(w)}
  const big=done.slice().sort((a,b)=>b.size-a.size).slice(0,10);const g=libShelf('Größte Dateien',big,['Aufräumen ›',()=>{libSort='big';libSetTab('all')}]);if(g)sh.appendChild(g);
  if(!all.length)sh.appendChild(el('div','sm mut','Noch nichts in der Bibliothek.'))}
 if(libTab==='ch'){const b=$('libch');b.textContent='';const g=el('div','lchg');chs.forEach(c=>{const d=el('div','lchc');d.appendChild(avatar(c.n,'av',c.id));const t=el('div');t.style.minWidth='0';t.appendChild(el('b',null,c.n));t.appendChild(el('span',null,c.k+' · '+fmt(c.b)));d.appendChild(t);d.onclick=()=>libGoChan(c.n);g.appendChild(d)});
  b.appendChild(chs.length?g:el('div','sm mut','Noch keine Kanäle erkannt.'))}
 if(libTab==='dl'){const b=$('libdl');b.textContent='';if(!inc.length)b.appendChild(el('div','sm mut','Nichts in Arbeit. Alles ist vollständig geladen.'));else{const run=inc.filter(x=>ldIs(x.sd,'run')),hold=inc.filter(x=>ldIs(x.sd,'hold')),w=el('div','inl');w.style.cssText='gap:8px;flex-wrap:wrap;margin-bottom:12px';
   const k=(t,f)=>{const q=el('button','alt',t);q.type='button';q.onclick=async()=>{q.disabled=true;await f();load();loadStreams()};w.appendChild(q)};
   if(run.length>1)k(ldW('Alle anhalten','Pause all'),()=>fetch('/api/pause/all',{method:'POST'}).catch(()=>{}));if(hold.length>1)k(ldW('Alle fortsetzen','Resume all'),async()=>{for(const x of hold)await start(x.sd)});if(w.children.length)b.appendChild(w);
   const r=el('div','lchg');inc.forEach(x=>r.appendChild(libCard(x)));b.appendChild(r)}
  const jb=$('jobs');if(jb&&jb.parentNode!==b)b.appendChild(jb)}
 else{const jb=$('jobs');if(jb&&$('libal')&&jb.parentNode!==$('libal'))$('libal').insertBefore(jb,$('streams'))}}
{const _ss=showStreams;showStreams=function(l){_ss(l);try{libExtra()}catch(e){}}}
$('libmore').onclick=e=>{e.stopPropagation();openMenu($('libmore'),[['Stream per Hash laden',()=>{libSetTab('all');const d=document.querySelector('#libal details.more');if(d){d.open=true;d.scrollIntoView({block:'center'})}}],['Größte zuerst (Aufräumen)',()=>{libSort='big';$('lsort').value='big';libSetTab('all');libSig='';showStreams()}],['Neueste zuerst',()=>{libSort='new';$('lsort').value='new';libSetTab('all');libSig='';showStreams()}]])};

$('q').oninput=()=>showStreams();
$('lsort').value=libSort;$('lsort').onchange=e=>{libSort=e.target.value;try{localStorage.setItem('lib:sort',libSort)}catch(x){}showStreams()};
$('selmode').onclick=()=>{selMode=!selMode;if(!selMode)sel.clear();libSig='';showStreams()};
$('delsel').onclick=()=>delStreams([...sel],'');
$('pinsel').onclick=async()=>{const l=[...sel];if(!await pnAdd(l))return;selMode=false;sel.clear();libSig='';showStreams();rToast('<span class="x">✓</span> '+T0('Langfristig gesichert')+': '+l.length)};
let askFn=null;
/*Gibt der Nutzer weiter, was er schaut? Dann bleibt es nach dem Ansehen liegen, bis der Platz gebraucht wird*/
const shareOn=()=>!!(cur&&cur.way&&cur.way.share&&cur.way.share.set==='1');
function askLoadWatch(title,size,fn){askFn=fn;$('adt').textContent=title||'Video';$('adinfo').textContent=shareOn()?'Das Video wird abgespielt'+(size?' ('+fmt(size)+')':'')+'. Danach können es andere bei dir laden, bis dein Node den Platz braucht.':'Das Video wird abgespielt'+(size?' ('+fmt(size)+')':'')+' und danach wieder gelöscht. Mit „Behalten“ im Player bleibt es auf deinem Node.';$('adnever').checked=false;$('adyes').textContent='Abspielen';$('adnever').parentNode.style.display='none';$('askdlg').style.display='flex'}
function askLoad(title,size,fn,subscribed){let skip=!!subscribed;try{skip=skip||localStorage.getItem('askload')==='0'}catch(e){}
 const mx=parseFloat(lsGet('askmax',''));if(mx>0&&size>mx*1048576)skip=false;
 if(skip){fn();return}
 askFn=fn;$('adt').textContent=title||'Video';$('adinfo').textContent='Das Video wird auf deinen Node geladen'+(size?' ('+fmt(size)+')':'')+' und dort auch für andere angeboten. Das belegt Speicher.';$('adnever').checked=false;$('adyes').textContent='Laden';$('adnever').parentNode.style.display='';$('askdlg').style.display='flex'}
$('adno').onclick=()=>{$('askdlg').style.display='none';askFn=null};
$('askdlg').onclick=e=>{if(e.target===$('askdlg'))$('adno').onclick()};
$('adyes').onclick=()=>{if($('adnever').checked){try{localStorage.setItem('askload','0')}catch(e){}askmShow()}$('askdlg').style.display='none';const f=askFn;askFn=null;if(f)f()};
async function start(h,w){$('gomsg').textContent='';/*w: nur zum Ansehen*/
 metaPush([h]);const me=ldMine.has(h);if(me){ldPend.add(h);ldSet(h,{s:'run'})}
 try{const r=await fetch('/api/get/'+h+(w?'?watch=1':''),{method:'POST'});const j=await r.json();
  if(!j.ok){$('gomsg').textContent=j.error||'Fehler';if(me)ldFail(h,j.error||'Fehler');return}
  if(j.seen&&window.tmpMark)tmpMark(h);else if(!w&&window.tmpKeep)tmpKeep(h);
  if(me&&LD.has(h))LD.get(h).t=Date.now();
  $('gomsg').textContent=j.note||'gestartet';if(!GUEST){load();loadStreams()}}catch(e){$('gomsg').textContent='nicht erreichbar';if(me)ldFail(h,'nicht erreichbar')}finally{ldPend.delete(h)}}
$('go').onclick=()=>{const h=$('hash').value.trim().toLowerCase();
 if(!/^[0-9a-f]{96}$/.test(h)){$('gomsg').textContent='Der Hash muss 96 Hex-Zeichen haben';return}
 start(h);$('hash').value=''};

function claimMsg(t){$('cmsg').textContent=t}
const PAGE=12;let chanCtx=null;let chanOrder='release_time';
let thumbs=true;try{if(localStorage.getItem('thumbs2')==='0')thumbs=false}catch(e){}
const AVC=['#19c9b8','#3b82f6','#a78bfa','#f472b6','#fbbf24','#34d399','#fb923c','#60a5fa'];
function avColor(s){let h=0;for(const c of String(s||''))h=(h*31+c.charCodeAt(0))>>>0;return AVC[h%AVC.length]}
function chanOfUrl(u){u=String(u||'').replace(/^lbry:\/\//,'');return u.indexOf('/')>0?cleanName(u.split('/')[0]):''}
function cleanName(n){return String(n||'').replace(/^lbry:\/\//,'').replace(/^@/,'').split('#')[0].split(':')[0]}
function avatar(name,cls,id,known){const n=cleanName(name);const a=el('div',cls||'av',([...n][0]||'?').toUpperCase());a.style.background=avColor(n);
 /*known: das Bild steht schon in der Antwort (leer: Der Kanal hat keins)*/
 if(id){if(known!==undefined&&chCache[id]!==known){chCache[id]=known;chSave()}chanAvatar(a,id,n)}return a}
/* Kanalbilder: kommen aus dem Kanal-Claim, laufen über den Bild-Proxy des Nodes und werden gemerkt */
let chCache={};try{chCache=JSON.parse(localStorage.getItem('chthumb')||'{}')||{}}catch(e){}
const chWait={},chQ=[];let chBusy=0;
function chSave(){try{const k=Object.keys(chCache);if(k.length>400)k.slice(0,k.length-400).forEach(x=>delete chCache[x]);localStorage.setItem('chthumb',JSON.stringify(chCache))}catch(e){}}
function paintAv(a,url){const src=thumbSrc(url);if(!src)return;const i=new Image();i.alt='';i.decoding='async';
 const show=()=>{a.textContent='';a.style.background='none';a.appendChild(i)};i.src=src;if(i.complete&&i.naturalWidth)show();else i.onload=show}
function chanAvatar(a,id,name){
 if(!thumbs)return;const c=chCache[id];
 if(c!==undefined){if(c)paintAv(a,c);return}
 const w=chWait[id]=chWait[id]||[];w.push(a);if(w.length>1)return;chQ.push({id:id,name:name});chPump()}
function chPump(){
 while(chBusy<2&&chQ.length){const j=chQ.shift();chBusy++;
  (async()=>{let url=null;
   try{const r=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://@'+j.name+'#'+j.id))).json();
    if(r.ok){const it=(r.items||[]).find(x=>x.kind==='channel');url=it&&it.thumbnail?it.thumbnail:''}}catch(e){}
   const w=chWait[j.id]||[];delete chWait[j.id];
   if(url!==null){chCache[j.id]=url;chSave();if(url)w.forEach(a=>paintAv(a,url))}
   chBusy--;chPump()})()}}
let chInfo={};try{chInfo=JSON.parse(localStorage.getItem('chinfo')||'{}')||{}}catch(e){}
const ciQ=[];let ciBusy=0;
function chanInfo(id,name,cb){const c=chInfo[id];if(c){cb(c);if(Date.now()-(c.t||0)<6*3600e3)return}ciQ.push({id:id,name:name,cb:cb});ciPump()}
function ciPump(){while(ciBusy<2&&ciQ.length){const j=ciQ.shift();ciBusy++;
 (async()=>{try{const r=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://@'+j.name+'#'+j.id))).json();
  if(r.ok){const it=(r.items||[]).find(x=>x.kind==='channel');if(it){const c={am:it.amount||0,ea:it.effective_amount||0,v:it.videos||0,t:Date.now()};chInfo[j.id]=c;
   try{const k=Object.keys(chInfo);if(k.length>300)k.slice(0,k.length-300).forEach(z=>delete chInfo[z]);localStorage.setItem('chinfo',JSON.stringify(chInfo))}catch(e){}
   if(chCache[j.id]===undefined&&typeof it.thumbnail==='string'){chCache[j.id]=it.thumbnail;chSave()}j.cb(c)}}}catch(e){}
  ciBusy--;ciPump()})()}}
function chanAmt(c){const t=c&&(c.ea||c.am);return t?['Unterstützt mit ',lbcS(t)]:null}
function thumbSrc(u){return(typeof u==='string'&&/^https:\/\//.test(u))?'/api/thumb?u='+encodeURIComponent(u):null}
function thumbBox(x,onclick){
 const th=el('div','th');const ph=el('div','ph',([...(x.title||x.name||'').trim()][0]||'?').toUpperCase());th.appendChild(ph);
 const src=thumbs?thumbSrc(x.thumbnail):null;
 if(src){const i=el('img');i.alt='';i.loading='lazy';i.decoding='async';i.onload=()=>ph.remove();i.onerror=()=>i.remove();i.src=src;if(i.complete&&i.naturalWidth)ph.remove();th.appendChild(i)}
 const pl=el('div','play');pl.innerHTML='<svg viewBox="0 0 24 24"><path d="M6 4l14 8-14 8z"/></svg>';th.appendChild(pl);
 th.onclick=onclick;return th}
function skel(box,n){for(let i=0;i<(n||6);i++){const d=el('div','vc skel');d.appendChild(el('div','th'));d.appendChild(el('div','l'));d.appendChild(el('div','l s'));box.appendChild(d)}}
function relDate(t){if(!t)return'';const d=Math.floor(Date.now()/1000-t);if(d<0){const D=new Date(t*1000);return (window.tr||function(x){return x})('Premiere am')+' '+D.toLocaleDateString(LOC)+' '+D.toLocaleTimeString(LOC,{hour:'2-digit',minute:'2-digit'})}
 /* Englisch gleich fertig bauen: „vor 5 Tagen“ mitten in einer Zeile würde sonst zu „ago 5 days“ */
 const en=/^en/.test(LOC),ag=(n,u,v)=>en?n+' '+(v||u)+' ago':'vor '+n+' '+u,dy=Math.round(d/86400);
 if(d<3600)return ag(Math.max(1,Math.round(d/60)),'min');if(d<86400)return ag(Math.round(d/3600),'h');if(d<86400*30)return ag(dy,dy===1?'Tag':'Tagen',dy===1?'day':'days');
 return new Date(t*1000).toLocaleDateString(LOC)}
function fmtDur(n){n=Math.round(n);if(!(n>0))return'';const h=Math.floor(n/3600),m=Math.floor(n%3600/60),sc=n%60,z=v=>String(v).padStart(2,'0');return h?h+':'+z(m)+':'+z(sc):m+':'+z(sc)}
function subLine(parts,amt){const d=el('div','sub');d.appendChild(document.createTextNode(parts.join(' · ')));if(amt){if(parts.length)d.appendChild(document.createTextNode(' · '));const w=el('span','amt');if(amt[2])w.title=amt[2];{const a0=el('span','al',amt[0]);w.appendChild(a0);w.appendChild(document.createTextNode(amt[1]))}d.appendChild(w)}return d}
function vTile(x){
 if(x.kind==='channel'){
  const d=el('div','vc chan');d.appendChild(avatar(x.name,'av',x.claim_id,x.thumbnail));const b=el('div','body');
  b.appendChild(el('div','tt',x.title||x.name));b.appendChild(subLine([(x.url||x.name)+(x.videos?' · '+x.videos+' '+T0('Beiträge'):'')],chanAmt({am:x.amount,ea:x.effective_amount})));
  const acts=el('div','acts');acts.style.marginTop='8px';
  const vb=el('button','','Videos ansehen');vb.onclick=()=>loadChannel(x.claim_id,0,x.url||x.name);acts.appendChild(vb);
  if(!GUEST){const sb=el('button','alt',subIds.has(x.claim_id)?'Abonniert ✓':'Abonnieren');sb.disabled=subIds.has(x.claim_id);sb.onclick=()=>subAdd(x.claim_id,x.url||x.name,true,true,0,sb);acts.appendChild(sb);const tc=el('button','alt','Unterstützen');tc.onclick=()=>tipOpen(x.name,x.claim_id,x.title||x.name,'support');acts.appendChild(tc)}
  b.appendChild(acts);d.appendChild(b);return d}
 metaPut(x);
 const d=el('div','vc');if(x.sd_hash){d.dataset.sd=x.sd_hash;d.dataset.sz=x.size||0;if(x.local)d.dataset.loc='1'}
 const open=()=>{if(!x.sd_hash)return;if(x.release_time>Date.now()/1000+60){claimMsg(T0('Dieses Video hat noch keine Premiere gehabt')+': '+relDate(x.release_time));return}watch(x)};
 const th=thumbBox(x,open);
 if(x.local)th.appendChild(el('div','badge','lokal'));
 if(x.fee)th.appendChild(window.feeBadge(x));
 if(isSoftItem(x)){const pl=th.querySelector('.play');if(pl)pl.innerHTML='<svg viewBox="0 0 24 24"><path d="M12 3v11m0 0l-4-4m4 4l4-4M5 19h14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>';const b=el('div','dur','Software · '+softExt(x));th.appendChild(b)}
 {const dt=fmtDur(x.duration);if(dt)th.appendChild(el('div','dur',dt))}
 {const tb=typeBadge(x);if(tb)th.appendChild(tb)}
 d.appendChild(th);
 const cn=chanOfUrl(x.url)||cleanName(x._chan);
 const cid=x.channel_id||x._chanId;
 const meta=el('div','meta');const av=avatar(cn||'?','av',cid,x.channel_thumb);if(cid){av.onclick=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(cid,0,cn)}}meta.appendChild(av);
 const tx=el('div');tx.style.minWidth='0';const tt=el('div','tt',x.title||x.name);tt.onclick=open;if(x.description)tt.title=x.description.slice(0,300);tx.appendChild(tt);
 const sub=[];if(cn&&!cid)sub.push(cn);if(x.release_time)sub.push(relDate(x.release_time));if(x.size)sub.push(fmt(x.size));
 if(cid&&cn){const kb=el('button','chip');kb.type='button';kb.title='Kanal öffnen';kb.appendChild(document.createTextNode(cn+' '));kb.appendChild(el('span','chv','›'));kb.onclick=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(cid,0,cn)};tx.appendChild(kb)}
 tx.appendChild(subLine(sub,x.amount?['Einsatz ',lbcS(x.amount),x.effective_amount>x.amount?T0('Einsatz mit Support: ')+lbcS(x.effective_amount):'']:null));
 {const acts=el('div','acts');acts.style.marginTop='8px';if(!GUEST&&x.sd_hash&&(!x.local||LD.has(x.sd_hash)))acts.appendChild(ldBtn(x));
  if(!GUEST&&x.claim_id&&x.name){const tb=el('button','alt','Tip');tb.onclick=()=>tipOpen(x.name,x.claim_id,x.title||x.name);acts.appendChild(tb)}
  if(x.sd_hash){const sh=el('button','alt','Teilen');sh.onclick=()=>shareOpen({sd:x.sd_hash,title:x.title||x.name,claim_id:x.claim_id,size:x.size,name:x.name,thumb:x.thumbnail||''});acts.appendChild(sh)}
  if(!GUEST&&x.claim_id&&x.name)acts.appendChild(pickBtn({kind:'stream',id:x.claim_id,name:x.name,author:cn,title:x.title||x.name}));
  if(acts.children.length)tx.appendChild(acts)}
 meta.appendChild(tx);if(!GUEST&&x.claim_id&&x.name){const mb=el('button','vmore');mb.type='button';mb.title='Mehr';mb.setAttribute('aria-label','Mehr');mb.innerHTML=LSI.more;mb.onclick=e=>{e.stopPropagation();lsMenu(x)};meta.appendChild(mb)}d.appendChild(meta);if(LD.has(x.sd_hash))ldTile(d,LD.get(x.sd_hash));return d}
/*Karten einer Liste setzen. Was schon dasteht und sich nicht geändert hat, bleibt stehen: Sonst laden alle Bilder neu, und die Seite blitzt*/
const CARDKEY=['claim_id','title','thumbnail','sd_hash','size','local','duration','amount','effective_amount','channel_thumb','release_time'];
const cardKey=x=>LANG+JSON.stringify(CARDKEY.map(f=>x[f])),cardOld=box=>{const m=new Map();[...box.children].forEach(e=>{if(e._k)m.set(e._k,e)});return m};
function cardFor(old,x,make){const k=cardKey(x),e=old.get(k);if(e){old.delete(k);return e}const n=(make||vTile)(x);n._k=k;return n}
function vCards(box,items,make){const old=cardOld(box),l=items.map(x=>cardFor(old,x,make));
 if(l.length!==box.children.length||l.some((e,i)=>box.children[i]!==e))box.replaceChildren(...l)}
/*Weiter zählt kein Suchserver: ältere bis 10.000, neuere bis 1.000. Steht eine dieser Zahlen da, können es mehr sein*/
const capped=t=>t>=10000||t===1000;
/*Blättern. So weit hinten eine Seite auch liegt, der Node findet sie. Nur nach Datum: in anderer Reihenfolge endet die Liste beim Suchserver*/
function pager(box,j){
 if(!chanCtx||j.noPager)return;
 const all=j.ytotal||(/^release_time/.test(chanOrder)&&capped(j.total)?chTabNum(chanCtx.id):j.total),last=Math.ceil(all/PAGE),cur=Math.floor(j.offset/PAGE)+1;
 if(last===1&&cur===1)return;
 const r=el('div','acts full');r.style.cssText='margin:10px 0;align-items:center;flex-wrap:wrap';
 const to=p=>loadChannel(chanCtx.id,(p-1)*PAGE,chanCtx.name),pn=el('span','mut sm');
 const prev=el('button','alt','← Neuere');prev.disabled=cur<=1;prev.onclick=()=>to(cur-1);
 const next=el('button','alt','Ältere →');next.disabled=!!last&&cur>=last;next.onclick=()=>to(cur+1);
 pn.dataset.pn=cur;chPageNum(pn,last);r.append(prev,pn,next);
 const jw=el('span');jw.style.cssText='display:inline-flex;gap:6px;align-items:center;flex-basis:100%;margin-top:6px';const inp=el('input');inp.type='number';inp.min=1;inp.inputMode='numeric';inp.placeholder=T0('Seite');inp.style.cssText='width:84px;padding:9px;border:1px solid var(--bd);border-radius:10px';
 const go=el('button','alt','Gehe zu Seite');go.type='button';go.onclick=()=>{const p=parseInt(inp.value)||0,l=+pn.dataset.last;if(p>0)to(l?Math.min(p,l):p)};inp.onkeydown=e=>{if(e.key==='Enter')go.click()};jw.append(inp,go);r.appendChild(jw);box.appendChild(r)}
/*last: letzte Seite, 0 = noch nicht gezählt*/
function chPageNum(e,last){e.dataset.last=last;e.textContent='Seite '+(+e.dataset.pn).toLocaleString(LOC)+(last?' von '+last.toLocaleString(LOC):'')}
/* Anzahl je Typ im Kanal: Kopfzeile sagt Videos, Beiträge (gemischt) oder Artikel */
const CHT=(()=>{try{return JSON.parse(localStorage.getItem('chtyp')||'{}')}catch(e){return{}}})(),CHTF={};
/*Einträge im ganzen Kanal. `n` aus einer Liste zählt nur deren Art*/
function chAll(id,n){const c=CHT[id];return Math.max(c&&c.total||0,n|0)}
const chType=()=>chanTab==='p'?'document':'media';
/*Zahl eines Kanals zum Hinschreiben. Ab 10.000 weiß sie erst die eigene Zählung des Nodes, bis dahin steht ein „+“ dahinter*/
const chNum=(id,n)=>{const c=CHT[id],open=!c||c.more!==false;return(c&&c.approx&&n>=10000?'≈ ':'')+(+n).toLocaleString(LANG==='en'?'en':'de')+(open&&capped(n)?'+':'')};
/*Einträge, die der gewählte Reiter zeigt. 0: noch nicht gezählt*/
function chTabNum(id){const c=CHT[id];return !c||c.more!==false?0:chanTab==='p'?c.doc:c.list||0}
/*Zeile über der Liste: wie viele davon, und wovon*/
function chanMsg(j){const id=chanCtx.id,c=CHT[id];return chanCtx.name+': '+chNum(id,capped(j.total)&&chTabNum(id)||j.total)+' '+T0(chanTab==='p'?'Artikel':c&&c.doc?'Videos':chLabel(id))}
function chLabel(id){const c=CHT[id];if(!c||!c.total)return'Videos';const o=c.doc+c.audio+c.image;return!o&&c.video>=c.total?'Videos':c.doc>=c.total?'Artikel':'Beiträge'}
function chTotText(id,n){const c=CHT[id],lab=chLabel(id);let s=chNum(id,n)+' '+T0(lab);
 if(lab==='Beiträge'){const p=[],f=v=>chNum(id,v).replace('≈ ','');if(c.doc)p.push(f(c.doc)+' '+T0('Artikel'));if(c.video)p.push(f(c.video)+' Videos');if(c.audio)p.push(f(c.audio)+' Audio');if(c.image)p.push(f(c.image)+' '+T0('Bilder'));const o=c.total-c.doc-c.video-c.audio-c.image;if(o>0)p.push(f(o)+' '+T0('Sonstige'));if(p.length)s+=' · '+p.join(' · ')}return s}
function chTotSet(e,id,n){e.textContent=chTotText(id,n)+(e.dataset.srv||'')}
function chTabPaint(id){const c=CHT[id];document.querySelectorAll('[data-chtab]').forEach(b=>{const k=b.dataset.chtab;if(k==='i'||k==='f'||k==='r')return;if(k==='sw'){/*nur fragen, wenn der Kanal mehr als Videos hat*/if(c&&c.total>c.video&&b.style.display==='none')relChan(id).then(a=>{if(b.isConnected&&chanCtx&&chanCtx.id===id&&a.some(relShow))b.style.display=''}).catch(()=>{});return}const n=c?(k==='p'?c.doc:c.video):0;if(k==='d')return;b.textContent=T0(k==='p'?'Artikel':'Videos')+(c&&c.total&&c.doc&&c.video?' '+chNum(id,n):'');if(k==='p')b.style.display=(c&&c.total&&!c.doc&&chanTab!=='p')?'none':''})}
function chTypes(id){if(!CHTF[id])CHTF[id]=fetch('/api/chantypes?id='+encodeURIComponent(id)).then(r=>r.json()).then(j=>{if(j&&j.ok){CHT[id]=j;try{localStorage.setItem('chtyp',JSON.stringify(CHT))}catch(e){}}return j}).catch(()=>{delete CHTF[id];return null});
 return CHTF[id].then(j=>{if(j&&j.ok){document.querySelectorAll('[data-chtot="'+id+'"]').forEach(e=>{if(j.total)chTotSet(e,id,j.total)});chTabPaint(id);{const e=document.querySelector('#cres-list [data-pn]'),n=chTabNum(id);if(e&&!+e.dataset.last&&n&&chanCtx&&chanCtx.id===id)chPageNum(e,Math.ceil(n/PAGE))}if(chanCtx&&chanCtx.id===id&&chanLast&&chanLast._id===id&&chanLast._tab===chanTab&&chanLast.total&&$('cmsg').textContent.startsWith(chanCtx.name+': '))claimMsg(chanMsg(chanLast))}})}
/* ---- Laden-Knopf der Kacheln: zeigt, wie weit ein Video ist, und wenn es fertig ist. Antippen hält an und macht weiter. Die Zahlen kommen mit den
   Aufträgen aus /api/status. ---- */
const LD=new Map(); /* sd → {s:'run'|'hold'|'ok'|'err', h, n: Stücke da und gesamt, t: seit wann} */
const ldW=(de,en)=>LANG==='de'?de:en,ldAn=()=>ldW('Anhalten','Pause'),ldAuf=()=>ldW('Fortsetzen','Resume'),ldIs=(sd,s)=>(LD.get(sd)||{}).s===s;
const ldMine=new Set(),ldQuiet=new Set(),ldPend=new Set();let ldTimer=0; /* hier angetippt; nur vorgeladen, danach hat niemand gefragt; Anfrage unterwegs */
const LDI={neu:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v11"/><path d="M7 11l5 5 5-5"/><path d="M5 20h14"/></svg>',
 run:'<svg viewBox="0 0 24 24" aria-hidden="true"><circle class="r" cx="12" cy="12" r="9.5"/><circle class="p" cx="12" cy="12" r="9.5" pathLength="100"/><path d="M9.700 9.300v5.400M14.300 9.300v5.400"/></svg>',
 hold:'<svg viewBox="0 0 24 24" aria-hidden="true"><circle class="r" cx="12" cy="12" r="9.5"/><circle class="p" cx="12" cy="12" r="9.5" pathLength="100"/><path d="M12 7.800v8M8.800 12.800l3.200 3.200 3.200-3.200"/></svg>',
 ok:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.6 4.6L19 7.5"/></svg>',
 err:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 11.5a8 8 0 1 0-2.4 6.2"/><path d="M20 5.5v6h-6"/></svg>'};
const ldPc=o=>o.n?Math.min(99,Math.floor(100*o.h/o.n)):0;
function ldFace(b,o){const k=o?o.s:'neu',on=k==='run'||k==='hold',p=on?ldPc(o):0;
 if(b._k!==k){b._k=k;b.className='alt ld ld-'+k;b.innerHTML=LDI[k];b.appendChild(el('span'));b.disabled=k==='ok'}
 b.classList.toggle('wait',k==='run'&&!p);if(on)b.querySelector('.p').style.strokeDasharray=(p||(k==='run'?28:0))+' 100';
 const t=k==='run'?p+' %':k==='hold'?ldAuf():k==='ok'?'Fertig':k==='err'?'Nochmal':'Laden';if(b._t!==t){b._t=t;b.lastChild.textContent=t}
 b.title=on?(k==='run'?ldAn():ldW('Angehalten bei ','Paused at ')+p+' %')+(o.n?' ('+o.h+' / '+o.n+' Blobs)':''):'';if(k==='run')b.setAttribute('aria-label',ldAn()+', '+p+' %');else b.removeAttribute('aria-label')}
function ldTile(d,o){const b=d.querySelector('.ld'),th=d.querySelector('.th');if(b)ldFace(b,o);if(!th)return;
 let g=th.querySelector('.ldb');if(o&&(o.s==='run'||o.s==='hold')){if(!g){g=el('div','badge g ldb');th.appendChild(g)}g.classList.toggle('hold',o.s==='hold');g.textContent=ldPc(o)+' %'}else if(g)g.remove();
 g=th.querySelector('.badge.here');if(o&&o.s==='ok'){d.dataset.loc='1';if(!g&&!th.querySelector('.badge:not(.fee)'))th.appendChild(el('div','badge here','lokal'))}else if(g&&!o){g.remove();delete d.dataset.loc}}
let ldRt=0;/*die Bibliothek zeigt es auch, dort zeichnet sie selbst neu*/
function ldSet(sd,o){const a=LD.get(sd);if((a&&a.s)!==(o&&o.s)&&tabNow==='videos'){clearTimeout(ldRt);ldRt=setTimeout(()=>showStreams(),60)}if(o){o.t=a&&a.s===o.s?a.t:Date.now();LD.set(sd,o)}else LD.delete(sd);
 document.querySelectorAll('.vc[data-sd="'+sd+'"]:not(.lib)').forEach(d=>ldTile(d,o))}
/* Knopf für eine Kachel */
function ldBtn(x){const sd=x.sd_hash,b=el('button');b.type='button';ldFace(b,LD.get(sd));
 b.onclick=()=>{const go=()=>{ldMine.add(sd);start(sd)},o=LD.get(sd);o&&o.s==='run'?ldHold(sd):o&&(o.s==='err'||o.s==='hold')?go():askLoad(x.title||x.name,x.size,go,!!(x.channel_id&&subIds.has(x.channel_id)))};return b}
function ldFail(sd,msg){ldSet(sd,{s:'err'});const m=msg.match(/^unvollständig: (\d+) von (\d+)/);
 rToast('<span class="x">'+T0('Nicht fertig geladen')+':</span> '+(m?T0('Ein Teil des Videos ist gerade nirgends zu finden')+' ('+m[1]+' / '+m[2]+'). '+T0('Mit „Nochmal“ geht es an derselben Stelle weiter.'):/^Fehler: |^keine Peers|^SD-Blob/.test(msg)&&!/speicher|space|denied/i.test(msg)?T0('Gerade bietet niemand dieses Video an. Versuch es später noch einmal.'):esc(T0(msg.replace(/^Fehler: /,'')))))}
/* Anhalten: Was da ist, bleibt liegen, „Fortsetzen“ macht an derselben Stelle weiter */
async function ldHold(sd){const o=LD.get(sd)||{};if(ldPend.has(sd))return;ldPend.add(sd);ldSet(sd,{s:'hold',h:o.h||0,n:o.n||0});
 try{const j=await (await fetch('/api/pause/'+sd,{method:'POST'})).json();if(!j.ok)ldSet(sd,null)}catch(e){ldSet(sd,o.s?{s:o.s,h:o.h,n:o.n}:null);rToast(T0('nicht erreichbar'))}finally{ldPend.delete(sd);load();loadStreams()}}
function ldJobs(l){let run=false;const seen=new Set(),now=Date.now();
 l.forEach(j=>{const sd=j.hash,o=LD.get(sd);seen.add(sd);
  if(j.state==='angehalten'){if(!ldPend.has(sd)&&!(o&&o.s==='hold'&&o.h===j.have&&o.n===j.total))ldSet(sd,{s:'hold',h:j.have,n:j.total});return}
  if(!o&&(ldQuiet.has(sd)||window.tmpPlay&&tmpPlay(sd)))return;
  if(j.running){run=true;ldSet(sd,{s:'run',h:j.have,n:j.total})}
  else if(!o||o.s==='ok'||o.s==='err'||ldPend.has(sd))return;
  else if(j.state==='fertig'){ldSet(sd,{s:'ok'});ldDone(allStreams||[])}
  else if(now-o.t>2500){if(ldMine.has(sd))ldFail(sd,j.state);else ldSet(sd,null)}});
 LD.forEach((o,sd)=>{if((o.s==='run'||o.s==='hold')&&!seen.has(sd)&&!ldPend.has(sd)&&now-o.t>2500)ldSet(sd,null)}); /* gelöscht, oder der Node hat neu gestartet */
 clearTimeout(ldTimer);if(run)ldTimer=setTimeout(()=>{if(!document.hidden)load()},idleSlow()?6000:1200)}
/* Die Liste vom Node ist bis zu zehn Sekunden alt: Was eben fertig wurde, stünde in der Bibliothek noch als unvollständig */
function ldDone(l){l.forEach(x=>{const o=x.complete?null:LD.get(x.sd);if(o&&o.s==='ok'&&Date.now()-o.t<25000){x.complete=true;x.have=x.total}})}
/* Inzwischen wieder gelöscht? Dann gibt es wieder etwas zu laden */
function ldKeep(l){ldDone(l);let c=null;LD.forEach((o,sd)=>{if(o.s!=='ok'||Date.now()-o.t<25000)return;if(!c)c=new Set(l.filter(x=>x.complete).map(x=>x.sd));if(!c.has(sd))ldSet(sd,null)})}
/* ---- Livestream von Odysee (aus, bis man ihn je Kanal einschaltet) ---- */
const liveOn=id=>lsGet('live:'+id,'0')==='1';let liveT=0;
function liveStop(){clearInterval(liveT);liveT=0}
const LIVEBAD={};
function liveChat(j,d){
 const box=el('div');box.style.cssText='width:min(96vw,900px);margin-top:8px;border:1px solid #2c3e55;border-radius:10px;overflow:hidden;color:#e8eef5;background:rgba(255,255,255,.05)';
 const hd=el('div','sm');hd.style.cssText='display:flex;align-items:center;gap:8px;padding:6px 10px;border-bottom:1px solid #2c3e55';
 const ti=el('b',null,T0('Chat'));const st=el('span','mut');st.style.cssText='flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:12px;opacity:.75';
 const tg=el('button','alt','▼');tg.type='button';tg.style.cssText='padding:2px 12px;min-height:0';hd.appendChild(ti);hd.appendChild(st);hd.appendChild(tg);box.appendChild(hd);
 const list=el('div');list.style.cssText='height:150px;overflow-y:auto;padding:6px 10px';box.appendChild(list);
 const ft=el('div','sm mut');ft.style.cssText='padding:5px 10px;font-size:12px;opacity:.7;border-top:1px solid #2c3e55';ft.textContent=T0('Nur Lesen · aktualisiert alle 6 s');box.appendChild(ft);
 let seen='',coll=false,timer=0,lastTxt='',first=true;
 if(!j.claim){list.appendChild(el('div','sm mut',T0('Kein Chat: Odysee nennt keine Stream-ID.')));d._chatStop=()=>{};return box}
 const poll=async()=>{if(document.hidden||coll||!box.isConnected)return;
  try{const r=await (await fetch('/api/comments?claim_id='+encodeURIComponent(j.claim)+'&page=1')).json();
   if(!r.ok){st.textContent=r.error||T0('Chat nicht erreichbar');return}
   const it=(r.items||[]).slice().reverse();const key=it.map(c=>c.id).join();st.textContent='';if(key===seen)return;seen=key;
   const near=first||list.scrollHeight-list.scrollTop-list.clientHeight<50;list.textContent='';
   if(!it.length)list.appendChild(el('div','sm mut',T0('Noch keine Nachrichten.')));
   it.forEach(c=>{const m=el('div','sm');m.style.cssText='margin:4px 0;line-height:1.35;word-break:break-word';const b=el('b',null,(c.channel_name||T0('anonym'))+' ');b.style.color='#5fe0cf';authorLink(b,c.channel_id,c.channel_name);m.appendChild(b);m.appendChild(document.createTextNode(c.text||''));list.appendChild(m);lastTxt=(c.channel_name||'')+' '+(c.text||'')});
   if(near)list.scrollTop=list.scrollHeight;first=false}catch(e){st.textContent=T0('Chat nicht erreichbar')}};
 tg.onclick=()=>{coll=!coll;list.hidden=coll;ft.hidden=coll;tg.textContent=coll?'▲':'▼';st.textContent=coll?lastTxt:'';if(!coll){first=true;seen='';poll()}};
 timer=setInterval(poll,6000);setTimeout(poll,0);d._chatStop=()=>clearInterval(timer);return box}
function livePlay(j,name,cid){const old=document.getElementById('livedlg');if(old)old.remove();
 const d=el('div');d.id='livedlg';d.style.cssText='position:fixed;inset:0;z-index:9999;background:rgba(0,0,0,.88);display:flex;flex-direction:column;align-items:center;justify-content:center;padding:12px';
 const top=el('div');top.style.cssText='width:min(96vw,900px);display:flex;justify-content:space-between;align-items:center;margin-bottom:8px;color:#fff';
 const tt=el('div');tt.style.cssText='display:flex;align-items:center;gap:8px;font-weight:700';const lv=el('span','','LIVE');lv.style.cssText='background:#e5253a;color:#fff;font-size:12px;font-weight:800;padding:3px 9px;border-radius:999px';tt.appendChild(lv);tt.appendChild(document.createTextNode(cleanName(name)||name||''));
 const x=el('button','alt','Schließen');x.type='button';x.onclick=()=>{try{if(d._chatStop)d._chatStop();if(v._h)v._h.destroy();v.pause();v.removeAttribute('src');v.load()}catch(e){}d.remove()};top.appendChild(tt);top.appendChild(x);d.appendChild(top);
 const v=document.createElement('video');v.controls=true;v.autoplay=false;v.playsInline=true;v.style.cssText='width:min(96vw,900px);max-height:70vh;background:#000;border-radius:12px';d.appendChild(v);d.appendChild(liveChat(j,d));
 const nt=el('div','sm');nt.style.cssText='color:#9fb2bd;margin-top:10px;text-align:center;max-width:min(96vw,900px)';
 const nat=v.canPlayType('application/vnd.apple.mpegurl');const src='/api/livehls?u='+encodeURIComponent(j.url);
 const er=el('div','sm');er.style.cssText='color:#ff9b8a;margin-top:8px;text-align:center;max-width:min(96vw,900px)';
 const codes={1:'abgebrochen',2:'Netzwerkfehler',3:'Dekodierfehler',4:'Format oder Adresse nicht abspielbar'};
 v.addEventListener('error',()=>{LIVEBAD[cid]=Date.now();const e=v.error;er.textContent=T0('Abspielen nicht möglich: ')+T0(codes[e&&e.code]||'unbekannter Fehler')+(e&&e.code?' (Code '+e.code+')':'')+T0('. Mögliche Ursache: Odysee gibt den Stream nur auf odysee.com frei. Nutze dann den Link unten.')});
 const dg=el('div','sm');dg.style.cssText='color:#9fb2bd;margin-top:6px;text-align:center;max-width:min(96vw,900px);word-break:break-all';
  let dgDone=0;v.addEventListener('error',async()=>{if(dgDone)return;dgDone=1;let u=null;try{u=new URL(j.url)}catch(e){}
   let t=u?u.host+u.pathname.slice(0,40):'?';
   try{const r=await fetch(src,{cache:'no-store'});const b=(await r.text()).slice(0,60).replace(/\s+/g,' ');t+=' · HTTP '+r.status+' · '+(r.headers.get('content-type')||'?')+' · "'+b+'"'}catch(e){t+=' · '+T0('Abruf vom Browser blockiert (CORS oder Netzwerk)')}
   dg.textContent=T0('Diagnose: ')+t});
  d.appendChild(dg);
  v.addEventListener('playing',()=>{er.textContent='';dg.textContent='';delete LIVEBAD[cid]});
 nt.textContent=T0('Der Stream läuft über deinen Node: Er holt ihn von Odysee und reicht ihn an dich weiter. Zum Starten auf Play tippen.');
  const a2=el('a','','In Odysee öffnen');a2.href='https://odysee.com/'+encodeURIComponent(name||'')+':'+String(cid||'').slice(0,1);a2.target='_blank';a2.rel='noopener noreferrer';a2.style.cssText='color:#5fe0cf;margin-left:8px';nt.appendChild(a2);d.appendChild(er);
  const loadHls=()=>window.Hls?Promise.resolve():new Promise((ok,no)=>{const sc=document.createElement('script');sc.src='/hls.min.js';sc.onload=ok;sc.onerror=()=>no(new Error('hls'));document.head.appendChild(sc)});
  loadHls().then(()=>{
   if(window.Hls&&window.Hls.isSupported()){const h=new window.Hls({maxBufferLength:30,liveSyncDurationCount:4,backBufferLength:30});v._h=h;
    h.on(window.Hls.Events.ERROR,(ev,dat)=>{if(dat&&dat.fatal){LIVEBAD[cid]=Date.now();er.textContent=T0('Abspielen nicht möglich: ')+(dat.type||'')+' / '+(dat.details||'')}});
    h.loadSource(src);h.attachMedia(v)}
   else if(nat)v.src=src;
   else er.textContent=T0('Dieser Browser spielt den Live-Stream nicht ab (HLS).')
  }).catch(()=>{if(nat)v.src=src;else er.textContent=T0('Der Player (hls.js) konnte nicht geladen werden. Dein Node muss ihn einmalig von cdn.jsdelivr.net holen können.')});
 d.appendChild(nt);d.onclick=e=>{if(e.target===d)x.click()};document.body.appendChild(d)}
async function liveCheck(id,bar,name){if(!liveOn(id)){bar.hidden=true;return}
 let j=null;try{j=await (await fetch('/api/live?id='+encodeURIComponent(id))).json()}catch(e){}
 if(!chanCtx||chanCtx.id!==id||!bar.isConnected)return;bar.textContent='';
 if(!j||!j.ok){bar.hidden=false;bar.style.cssText='margin:10px 0 0;padding:8px 14px;font-size:12px;opacity:.7';bar.appendChild(el('div','sm mut',T0('Live-Abfrage nicht möglich: ')+(j&&j.error?T0(j.error):T0('nicht erreichbar'))));return}
 if(!j.live){bar.hidden=true;return}
 const bad=LIVEBAD[id]&&Date.now()-LIVEBAD[id]<600000;bar.hidden=false;bar.style.cssText='margin:12px 0 0;padding:10px 14px;display:flex;gap:10px;align-items:center;'+(bad?'background:rgba(120,140,160,.12);border-top:1px solid rgba(120,140,160,.4);border-bottom:1px solid rgba(120,140,160,.4)':'background:rgba(229,37,58,.10);border-top:1px solid rgba(229,37,58,.35);border-bottom:1px solid rgba(229,37,58,.35)');
 const th=el('div');th.style.cssText='position:relative;width:96px;flex:none;aspect-ratio:16/9;border-radius:8px;background:#0b1220 center/cover no-repeat;overflow:hidden';
 if(j.thumb){try{const ts=thumbSrc(j.thumb);if(ts)th.style.backgroundImage='url("'+ts+'")'}catch(e){}}
 const lv=el('span','','LIVE');lv.style.cssText='position:absolute;left:5px;top:5px;background:#e5253a;color:#fff;font-size:10px;font-weight:800;padding:2px 7px;border-radius:999px';th.appendChild(lv);bar.appendChild(th);
 const tx=el('div');tx.style.cssText='flex:1;min-width:0';const tl=el('div','tt',T0('Livestream'));tl.style.cssText='font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap';tx.appendChild(tl);
 tx.appendChild(el('div','sm mut',(j.viewers!=null?nf(j.viewers)+' '+T0('Zuschauer'):T0('läuft gerade'))));if(bad){const bi=el('div','sm mut',T0('Abspielen hier nicht möglich. Das geht nur, wenn dein Node den Stream von Odysee holen kann: auf dem VPS oder an einem Heimanschluss mit Internet.'));bi.style.cssText='font-size:12px;margin-top:4px;white-space:normal';tx.appendChild(bi)}bar.appendChild(tx);
 const b=el('button','','Ansehen');b.type='button';b.onclick=()=>livePlay(j,name,id);bar.appendChild(b);
 if(j.claim){fetch('/api/claims?ids='+j.claim).then(r=>r.json()).then(k=>{const it=k&&k.items&&k.items[0];if(it&&(it.title||it.name)&&bar.isConnected)tl.textContent=it.title||it.name}).catch(()=>{})}}
function liveInit(id,name,bar,acts){liveStop();
 const lb=el('div','sm');lb.style.cssText='display:flex;align-items:center;gap:10px;margin:6px 0 0 4px;flex-wrap:wrap;width:100%';
 const sw=el('button');sw.type='button';sw.setAttribute('role','switch');
 const paintSw=()=>{const on=liveOn(id);sw.setAttribute('aria-checked',on?'true':'false');sw.style.cssText='width:44px;height:26px;border-radius:99px;border:0;padding:0;position:relative;flex:none;cursor:pointer;background:'+(on?'#1e9e8c':'#33425a');sw.textContent='';const k=el('span');k.style.cssText='position:absolute;top:3px;width:20px;height:20px;border-radius:50%;background:#fff;transition:left .15s;left:'+(on?'21px':'3px');sw.appendChild(k)};
 paintSw();lb.appendChild(sw);lb.appendChild(el('span',null,T0('Live von Odysee')));
 const ib=el('button','alt','i');ib.type='button';ib.style.cssText='width:24px;height:24px;min-height:0;padding:0;border-radius:50%;font-size:13px';lb.appendChild(ib);
 const ibox=el('div','sm mut');ibox.hidden=true;ibox.style.cssText='flex-basis:100%;padding:9px 11px;border:1px solid var(--bd);border-radius:10px;background:var(--card);white-space:normal;line-height:1.4';
 ibox.textContent=T0('Dein Node fragt alle 90 Sekunden bei Odysee, ob der Kanal live ist. Zum Ansehen holt er den Stream und reicht ihn an dich weiter, Odysee sieht die IP deines Servers. Das geht nur, wenn dein Node Odysee erreicht: auf dem VPS oder an einem Heimanschluss mit Internet. Der Schalter steuert nur die Anzeige im Kanal. Ein geöffnetes Video läuft weiter, bis du es schließt.');
 lb.appendChild(ibox);ib.onclick=()=>{ibox.hidden=!ibox.hidden};
 sw.onclick=()=>{const on=liveOn(id);if(!on){if(lsGet('liveok','0')!=='1'){if(!confirm(T0('Für die Live-Anzeige fragt dein Node bei Odysee (api.odysee.live) nach, ob der Kanal live ist. Zum Abspielen holt dein Node den Stream von Odysee und reicht ihn an dich weiter, Odysee sieht dann die IP deines Servers, nicht deine. Einschalten?')))return;lsSet('liveok','1')}lsSet('live:'+id,'1')}else lsSet('live:'+id,'0');paintSw();liveCheck(id,bar,name)};
 acts.appendChild(lb);liveCheck(id,bar,name);liveT=setInterval(()=>{if(document.hidden)return;if(!chanCtx||chanCtx.id!==id||!bar.isConnected){liveStop();return}liveCheck(id,bar,name)},90000)}
/* Jahresleiste für große Kanäle */
let chanYear=0;const CHY={},CHYF={};
function chYears(id){if(!CHYF[id])CHYF[id]=fetch('/api/chanyears?id='+encodeURIComponent(id)+'&type=media').then(r=>r.json()).then(j=>{if(j&&j.ok){CHY[id]=j;/*Mit den Jahren kennt der Node auch die ganze Zahl*/if(CHT[id]&&CHT[id].more!==false){delete CHTF[id];chTypes(id)}}else delete CHYF[id];return j}).catch(()=>{delete CHYF[id];return null});return CHYF[id]}
function yearPaint(bar,id){const c=CHY[id];if(!c||!c.years||c.years.length<2||c.total<100||!chanCtx||chanCtx.id!==id||chanTab==='i'||chanTab==='p'||chanTab==='r'||chanTab==='f'||chanTab==='sw'||chanTab==='d'){bar.hidden=true;return}
 bar.hidden=false;bar.textContent='';
 const f=v=>v.toLocaleString(LANG==='en'?'en':'de');
 [[0,T0('Alle')]].concat(c.years.map(y=>[y[0],y[0]+' ('+f(y[1])+')'])).forEach(o=>{const b=el('button','fc'+(o[0]===chanYear?' on':''),o[1]);b.type='button';
  b.onclick=()=>{chanYear=(o[0]&&o[0]===chanYear)?0:o[0];if(chanYear&&chanOrder!=='release_time'&&chanOrder!=='release_time_asc')chanOrder='release_time';loadChannel(id,0,chanCtx.name)};bar.appendChild(b)})}
let chanTab='v';
function chanHeader(j){
 const mine=!GUEST&&!loOn()&&(chans||[]).some(x=>x.claim_id===chanCtx.id);
 const h=el('div','card mc full');
 {const bar=el('div','chbar');const bb=el('button','chbk','←');bb.type='button';bb.title='Zurück';bb.setAttribute('aria-label','Zurück');bb.onclick=()=>$('cback').onclick();bar.appendChild(bb);bar.appendChild(el('span','chbt',cleanName(chanCtx.name)||chanCtx.name));
  if(!GUEST&&!loOn()){const mb=el('button','vmore');mb.type='button';mb.title='Mehr';mb.setAttribute('aria-label','Mehr');mb.innerHTML=LSI.more;const cid=chanCtx.id,cnm=chanCtx.name;mb.onclick=()=>chanMenu(cid,cnm);bar.appendChild(mb);window._gaCid=cid}
  h.appendChild(bar)}
 const ban=el('div','mban');h.appendChild(ban);
 const hd=el('div','mhd');hd.appendChild(avatar(chanCtx.name,'av',chanCtx.id));
 hd.appendChild(el('div','mnm',cleanName(chanCtx.name)||chanCtx.name));
 const st=el('div','mst');const tsp=el('span',null,'Kanal');tsp.dataset.chtot=chanCtx.id;tsp.dataset.srv='';{const n=chAll(chanCtx.id,j.total);if(n)chTotSet(tsp,chanCtx.id,n);else tsp.textContent='Kanal'}st.appendChild(tsp);chTypes(chanCtx.id);
 hd.appendChild(st);
 {const fo=el('span');fo.style.cssText='margin-left:6px';st.appendChild(fo);const fid=chanCtx.id;fetch('/api/followers?ch='+encodeURIComponent(fid)).then(r=>r.json()).then(f=>{if(f&&f.ok&&f.count>0)fo.textContent=' · '+f.count.toLocaleString(LANG==='en'?'en':'de')+' '+T0('Follower')}).catch(()=>{})}
 if(mine){const pb=el('button','alt mpen','✎ Bearbeiten');pb.type='button';pb.onclick=()=>{mySel=chanCtx.id;try{localStorage.setItem('mych',mySel)}catch(e){}myEdit=true;showTab('kanal');window.scrollTo(0,0);mychPaint()};hd.appendChild(pb)}
 h.appendChild(hd);
 {const idc=chanCtx.id;chanProfile(idc,chanCtx.name).then(p=>{if(!p||!chanCtx||chanCtx.id!==idc)return;paintBanner(ban,p.cover);profInfo(hd,chanTab==='i'?Object.assign({},p,{description:'',website:''}):p)})}
 const livebar=el('div');livebar.hidden=true;h.appendChild(livebar);
 const acts=el('div','acts');acts.style.cssText='padding:10px 14px 4px';
 const has=subIds.has(chanCtx.id);
 if(!GUEST&&!mine){const sb=el('button',has?'alt':'',has?'Abonniert ✓':'Abonnieren');sb.disabled=has;sb.onclick=()=>subAdd(chanCtx.id,chanCtx.name,true,true,0,sb);acts.appendChild(sb);const ub=el('button','alt','Unterstützen');ub.onclick=()=>tipOpen('',chanCtx.id,cleanName(chanCtx.name)||chanCtx.name,'support');acts.appendChild(ub)}
 const sel2=el('select');sel2.style.cssText='padding:9px;border:1px solid var(--bd);max-width:100%';
 [['release_time','Neueste zuerst'],['release_time_asc','Älteste zuerst'],['effective_amount','Höchster Einsatz (mit Support)'],['support_amount','Meister Support'],['creation_height','Nach Eintrag in der Kette']].forEach(o=>{const op=el('option',null,o[1]);op.value=o[0];if(o[0]===chanOrder)op.selected=true;sel2.appendChild(op)});
 sel2.onchange=()=>{chanOrder=sel2.value;loadChannel(chanCtx.id,0,chanCtx.name)};const ctl=el('div','acts');ctl.style.cssText='padding:2px 14px 8px';ctl.appendChild(sel2);ctl.appendChild(vsw());const lva=el('div','acts');chanLva=lva;if(!GUEST)liveInit(chanCtx.id,chanCtx.name,livebar,lva);
 h.appendChild(acts);
 const tb=el('div','fchips');tb.style.cssText='padding:4px 14px 12px';
 [['v','Videos'],['p','Artikel'],['sw','Projekte'],['r','Reposts'],['d','Diskussion'],['f','Feed'],['i','Info']].forEach(o=>{const b=el('button','fc'+(o[0]===chanTab?' on':''),o[1]);b.type='button';b.dataset.chtab=o[0];if(o[0]==='sw'&&chanTab!=='sw')b.style.display='none';b.onclick=()=>chanGo(o[0]);tb.appendChild(b)});
 h.appendChild(tb);chTabPaint(chanCtx.id);if(chanTab==='v'||chanTab==='p')h.appendChild(ctl);
 {const sz=el('div','mszrow');try{chanSize(chanCtx.id,chAll(chanCtx.id,j.total),sz)}catch(e){}
  if(!GUEST&&!loOn()){const cid=chanCtx.id;const ga=el('div','sm mut');ga.style.cssText='padding:0 14px 8px';ga.hidden=true;h.appendChild(ga);window._gaEl=ga;gaPoll(cid)}
  chanSzRow=sz}
 return h}
let chanLast=null,chanLva=null,chanSzRow=null;
/*Reiter wechseln. Videos und Artikel sortiert der Suchserver, jede Liste wird deshalb eigens geholt. Der Kopf bleibt stehen*/
function chanGo(k){if(!chanCtx)return;chanTab=k;if((k==='v'||k==='p')&&!(chanLast&&chanLast._id===chanCtx.id&&chanLast._tab===k)){loadChannel(chanCtx.id,0,chanCtx.name);return}showClaims(chanLast)}
/* Zeile mit dem eigenen Stand: wie viel dieses Kanals auf dem Node liegt und ob neue Videos automatisch geladen werden */
function chanNode(id,nd){
 const sub=(subList||[]).find(x=>x.id===id);
 const put=loc=>{nd.textContent='';nd.append(el('span',null,loc?chSzFmt(loc)+' '+T0('auf deinem Node'):T0('Noch nichts auf deinem Node')));
  if(sub)nd.append(' · ',el('span',null,T0('Neue automatisch laden')+': '+(sub.auto?T0('an'):T0('aus'))));
  else if(!GUEST&&!loOn())nd.append(' · ',el('span',null,T0('nicht abonniert')))};
 put(0);if(GUEST)return;
 fetch('/api/chansize?ids='+id).then(r=>r.json()).then(j=>{const v=j&&j.ok&&j.sizes&&j.sizes[id];if(v&&v.local&&nd.isConnected)put(v.local)}).catch(()=>{})}
/* Reiter Diskussion: Kommentare unter dem Kanal selbst, Namen führen zum Verfasser */
async function chanDiscView(box){
 const id=chanCtx.id,c=el('div','card full');c.style.cssText='padding:14px';box.appendChild(c);
 const alive=()=>chanCtx&&chanCtx.id===id&&chanTab==='d'&&c.isConnected;
 let page=1,items=[];
 const list=el('div'),more=el('button','alt',T0('Mehr laden'));more.hidden=true;
 if(!GUEST&&!loOn()&&(chans||[]).length){
  const ta=el('textarea');ta.rows=2;ta.placeholder=T0('Kommentar schreiben');ta.style.cssText='width:100%;padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';
  const sel=el('select');(chans||[]).forEach(x=>{const o=el('option',null,x.name);o.value=x.name;sel.appendChild(o)});
  const row=el('div','inl');row.style.marginTop='6px';const sd=el('button',null,T0('Senden'));sd.type='button';const ms=el('span','sm mut');ms.style.alignSelf='center';
  row.appendChild(sel);row.appendChild(sd);row.appendChild(ms);c.appendChild(ta);c.appendChild(row);
  sd.onclick=async()=>{const t=ta.value.trim();if(!t)return;sd.disabled=true;ms.textContent='…';
   try{const j=await (await fetch('/api/comments/create',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({channel:sel.value,claim_id:id,text:t,parent_id:''})})).json();
    if(!j.ok){ms.textContent=/gesperrt/.test(j.error||'')?T0('Wallet gesperrt. Entsperre sie zuerst.'):(j.error||'Fehler');return}
    ta.value='';ms.textContent=T0('Gesendet');items=[];page=1;load()}catch(e){ms.textContent=T0('nicht erreichbar')}finally{sd.disabled=false}}}
 c.appendChild(list);c.appendChild(more);
 function paint(){list.textContent='';if(!items.length){list.appendChild(el('div','sm mut',T0('Noch keine Kommentare.')));return}
  const top=items.filter(x=>!x.parent_id),kids={};items.filter(x=>x.parent_id).forEach(x=>{(kids[x.parent_id]=kids[x.parent_id]||[]).push(x)});
  const row=(x,rep)=>{const d=el('div');d.style.cssText='margin:8px 0;padding:8px 10px;border-radius:8px;border:1px solid var(--bd);'+(rep?'margin-left:18px':'');
   const h=el('div','sm mut');h.style.cssText='display:flex;flex-wrap:wrap;gap:4px 8px;align-items:center';
   if(/^[0-9a-f]{40}$/i.test(x.channel_id||'')&&x.channel_name){const kb=el('button','cmname');kb.type='button';kb.title=T0('Kanal öffnen');kb.appendChild(document.createTextNode(x.channel_name+' '));kb.appendChild(el('span','chv','›'));kb.onclick=()=>goAuthor(x.channel_id,x.channel_name);h.appendChild(kb)}
   else h.appendChild(document.createTextNode(x.channel_name||'anonym'));
   if(x.time)h.appendChild(document.createTextNode(new Date(x.time*1000).toLocaleString()));d.appendChild(h);
   const t=el('div',null,x.text);t.style.cssText='white-space:pre-wrap;word-break:break-word;margin:4px 0 0';d.appendChild(t);return d};
  top.forEach(x=>{list.appendChild(row(x,false));(kids[x.id]||[]).slice().reverse().forEach(k=>list.appendChild(row(k,true)))});
  items.filter(x=>x.parent_id&&!items.some(p=>p.id===x.parent_id)).forEach(x=>list.appendChild(row(x,true)))}
 let tp=1;
 async function load(){list.textContent='';list.appendChild(el('div','sm mut',T0('lade …')));
  try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(id)+'&page='+page)).json();if(!alive())return;
   if(!j.ok){list.textContent=j.error||'Fehler';return}items=items.concat(j.items||[]);tp=j.total_pages||1;paint();more.hidden=page>=tp}
  catch(e){if(alive())list.textContent=T0('Kommentar-Server nicht erreichbar')}}
 more.onclick=()=>{page++;load()};load()}
function chanInfoView(box,j){
 const id=chanCtx.id,nm=chanCtx.name,c=el('div','card full');c.style.cssText='padding:14px;line-height:1.6';box.appendChild(c);
 c.appendChild(el('div','sm mut',T0('lade Kanalinfo …')));
 chanProfile(id,nm).then(p=>{if(!chanCtx||chanCtx.id!==id||chanTab!=='i')return;c.textContent='';
  if(chanSzRow)c.appendChild(chanSzRow);
  if(chanLva&&!GUEST)c.appendChild(chanLva);
  if(!GUEST&&!loOn()){const dt=el('details');dt.style.margin='6px 0';dt.appendChild(el('summary','sm mut',T0('Abo-Optionen')));dt.appendChild(subRow(id,nm));c.appendChild(dt)}
  if(!p){c.appendChild(el('div','mut',T0('Keine Kanalinfo gefunden.')));return}
  if(p.description){const d=el('div','mdesc');d.style.cssText='display:block;-webkit-line-clamp:unset;overflow:visible;font-size:14px;margin:0';mdLines(p.description,d);c.appendChild(d)}
  else c.appendChild(el('div','sm mut',T0('Der Kanal hat keine Beschreibung.')));
  const rows=[];
  if(/^https?:\/\//i.test(p.website||'')){const a=el('a',null,p.website.replace(/^https?:\/\//i,'').replace(/\/$/,''));a.href=p.website;a.target='_blank';a.rel='noopener noreferrer nofollow';rows.push(['Website',a])}
  if(p.email)rows.push(['E-Mail',p.email]);
  if(p.tags&&p.tags.length){const w=el('span');p.tags.forEach(t=>{const b=el('button','fc','#'+t);b.type='button';b.style.margin='0 4px 4px 0';b.onclick=()=>doSearch(t,'stream');w.appendChild(b)});rows.push(['Tags',w])}
  if(p.url||p.short_url)rows.push(['Adresse',p.short_url||p.url]);
  rows.push([chLabel(id),chNum(id,chAll(id,j.total)||p.videos||0)]);
  {const nd=el('span');chanNode(id,nd);rows.unshift(['Auf deinem Node',nd])}
  const am=chanAmt({ea:p.effective_amount,am:p.amount});if(am)rows.push(['Unterstützt mit',am[1]]);
  {const nd=el('span',null,'…');rows.push(['Zuletzt aktualisiert',nd]);chFetch(id,0,1).then(k=>{const t=k&&k.ok&&k.items&&k.items[0]&&k.items[0].release_time;nd.textContent=t?new Date(t*1000).toLocaleDateString(LOC):'–'})}
  if(p.release_time)rows.push(['Erstellt',new Date(p.release_time*1000).toLocaleDateString()]);
  if(p.height)rows.push(['Block',String(p.height)]);
  rows.push(['Kanal-ID',p.claim_id||id]);
  const g=el('div');g.style.cssText='display:grid;grid-template-columns:max-content 1fr;gap:6px 16px;margin-top:14px;font-size:14px;overflow-wrap:anywhere';
  rows.forEach(r=>{const k=el('div','mut',T0(r[0]));const v=el('div');if(typeof r[1]==='string')v.textContent=r[1];else v.appendChild(r[1]);g.appendChild(k);g.appendChild(v)});
  c.appendChild(g)})}
let resLen='',lastClaims=null;
function lenChips(){const w=el('div','fchips full');w.style.padding='4px 0 2px';w.appendChild(el('span','sm mut','Länge'));w.lastChild.style.cssText='align-self:center;margin-right:2px';
 [['','Alle'],['s','bis 5 Min'],['m','5–20 Min'],['l','20–60 Min'],['xl','über 1 Std']].forEach(o=>{const b=el('button','fc'+(o[0]===resLen?' on':''),o[1]);b.type='button';
  b.onclick=()=>{resLen=o[0];if(chanCtx)loadChannel(chanCtx.id,0,chanCtx.name);else if(lastClaims)showClaims(lastClaims)};w.appendChild(b)});return w}
/*Zuletzt geöffnete Listen: Wer zurückkommt, sieht sie sofort. Sind sie älter als eine Minute, schaut die Seite nebenher nach, ob es Neues gibt*/
const LST=new Map();let lstNo=0;
const lstGet=k=>{const e=LST.get(k);return e&&Date.now()-e.t<900000?e:null},lstPut=(k,j)=>{LST.delete(k);LST.set(k,{t:Date.now(),j:j});if(LST.size>20)LST.delete(LST.keys().next().value)},lstSame=(a,b)=>a.total===b.total&&a.items.map(cardKey).join()===b.items.map(cardKey).join();
function showClaims(j0){
 try{document.querySelector('section[data-tab=suchen]').classList.toggle('inch',!!chanCtx)}catch(e){}
 let j=j0;if(!chanCtx)lastClaims=j0;
 if(!chanCtx&&resLen&&j0.ok){j=Object.assign({},j0,{items:(j0.items||[]).filter(x=>x.kind==='channel'||lenMatch(resLen,x))})}
 const box=$('cres-list');
 /*Derselbe Kanal, derselbe Reiter: den Kopf stehen lassen, sonst flackert er bei jeder Seite*/
 let hd=chanCtx&&box.querySelector(':scope>.mc');if(hd&&(hd._id!==chanCtx.id||hd._tab!==chanTab))hd=null;const oldC=cardOld(box);box.textContent='';
 /*Der Kopf stand schon, bevor die Zahl bekannt war*/
 if(hd&&j.total){const t=hd.querySelector('[data-chtot]');if(t&&!t.dataset.srv)chTotSet(t,chanCtx.id,chAll(chanCtx.id,j.total))}
 if(chanCtx){if(j.ok)chanLast=j0;if(!hd){hd=chanHeader(j);hd._id=chanCtx.id;hd._tab=chanTab}box.appendChild(hd)}
 if(!j.ok){claimMsg(j.error||'Fehler');if(chanCtx){const e=el('div','full mut',j.error||'Fehler'),b=el('button','alt','Nochmal versuchen');b.type='button';b.style.marginTop='10px';b.onclick=()=>loadChannel(chanCtx.id,0,chanCtx.name);e.append(document.createElement('br'),b);box.appendChild(e)}return}
 let m=(j.items.length?j.items.length+' Treffer':'nichts gefunden')+' von '+j.server;
 if(chanCtx&&j.total)m=chanMsg(j);
 if(j.rejected)m+=' · '+j.rejected+' wegen Prüffehler verworfen';
 if(j.notes&&j.notes.length)m+=' · '+j.notes.join(', ');
 claimMsg(m);
 if(chanCtx&&chanTab==='d'){chanDiscView(box);return}
 if(chanCtx&&chanTab==='f'){const fc=el('div','card full');fc.style.cssText='padding:14px';box.appendChild(fc);if(window.fdChanFeed)window.fdChanFeed(chanCtx.id,fc);return}
 if(chanCtx&&chanTab==='r'){window.chanReposts(box,chanCtx.id,0);return}
 if(chanCtx&&chanTab==='sw'){chanProjView(box,chanCtx.id,chanCtx.name);return}
 if(chanCtx&&chanTab==='i'){chanInfoView(box,j);return}
 let fbox=box;if(chanCtx&&chanTab==='v'){const fd=el('details','full');fd.appendChild(el('summary','sm mut',T0('Filter')));box.appendChild(fd);fbox=fd}
 if(chanCtx){const yb=el('div','fchips full');yb.style.cssText='padding:4px 0 6px;flex-wrap:nowrap;overflow-x:auto;scrollbar-width:thin';yb.hidden=true;fbox.appendChild(yb);const yid=chanCtx.id;yearPaint(yb,yid);if(!CHY[yid])chYears(yid).then(()=>{if(yb.isConnected)yearPaint(yb,yid)})}
 if(j0.ok&&(chanCtx?chanTab==='v':(j0.items||[]).some(x=>x.kind!=='channel')))fbox.appendChild(lenChips());
 if(j._wait){skel(box);return}
 if(!j.items.length){const e=el('div','full mut',resLen&&chanTab!=='p'?'Nichts in dieser Länge gefunden.':!chanCtx||chanYear?'Nichts gefunden.':chanTab==='p'?'Noch keine Artikel.':'Noch keine Videos.');box.appendChild(e)}
 const only=j.items;
 let softN=0;
 only.forEach(x=>{if(!chanCtx&&isHidden(x))return;if(!chanCtx&&!showSoft&&x.kind!=='channel'&&isSoftItem(x)){softN++;return}if(chanCtx){x._chan=chanCtx.name;x._chanId=chanCtx.id}box.appendChild(cardFor(oldC,x))});
 if(softN){const n=el('div','full softnote');n.appendChild(el('span','sm','⚠ '+softN+' '+T0(softN===1?'Programm ausgeblendet. Programme können Schadcode enthalten.':'Programme ausgeblendet. Programme können Schadcode enthalten.')));const b=el('button','alt',T0('Anzeigen'));b.onclick=()=>{showSoft=true;showClaims(j0)};n.appendChild(b);box.insertBefore(n,box.firstChild)}
 else if(showSoft&&!chanCtx){const n=el('div','full sm mut');n.appendChild(document.createTextNode(T0('Programme werden angezeigt.')+' '));const b=el('button','alt',T0('Ausblenden'));b.onclick=()=>{showSoft=false;showClaims(j0)};n.appendChild(b);if(only.some(isSoftItem))box.insertBefore(n,box.firstChild)}
 pager(box,j);
}
/* Kanalbanner: Gesamtgröße aller Inhalte. Gezählt wird auf dem Node. Bis er fertig ist, steht eine Schätzung aus sechs Stichproben da (≈). */
function chSzFmt(b){const f=(v,d)=>v.toFixed(d).replace('.',DEC);return b>=1099511627776?f(b/1099511627776,2)+' TB':b>=1073741824?f(b/1073741824,b>=10737418240?0:1)+' GB':b>=1048576?f(b/1048576,0)+' MB':b>=1024?Math.round(b/1024)+' KB':b+' B'}
const chSzRun={},chSzUI={},chSzST={};const chSleep=ms=>new Promise(r=>setTimeout(r,ms));
function chRetry(id,o,n,before,tries,typ){return (async()=>{for(let k=0;k<(tries||4);k++){const r=await chFetch(id,o,n,before,'',typ);if(r&&r.ok)return r;await chSleep(900*(k+1))}return null})()}
/*typ: nur diese Art („media“ = alles außer Artikeln und anderen Dokumenten), leer = alles*/
function chFetch(id,o,n,before,ord,typ){return fetch('/api/channel?id='+encodeURIComponent(id)+'&offset='+o+'&n='+n+'&order='+(ord||'release_time')+(typ?'&type='+typ:'')+(before?'&before='+before:'')).then(r=>r.json()).catch(()=>null)}
function chanSize(id,total,ban){
 const bd=el('div','mbadge'),big=el('big'),s1=el('small'),s2=el('small','loc');bd.appendChild(big);bd.appendChild(s1);bd.appendChild(s2);ban.appendChild(bd);
 if(GUEST||(!total&&CHT[id]&&!CHT[id].total)){bd.hidden=true;return}
 chSzUI[id]={big:big,s1:s1,s2:s2};/* der laufende Zähler schreibt immer in das aktuell sichtbare Banner */
 const en=LANG==='en',nf=v=>v.toLocaleString(en?'en':'de');
 let st=chSzST[id];if(!st)st=chSzST[id]={est:0,cnt:0,srv:null};
 function ago(t){const d=Math.max(0,(st.now||Date.now()/1000)-t);return d<90?(en?'just now':'gerade eben'):d<5400?(en?Math.round(d/60)+' min ago':'vor '+Math.round(d/60)+' Min.'):d<172800?(en?Math.round(d/3600)+' h ago':'vor '+Math.round(d/3600)+' Std.'):(en?Math.round(d/86400)+' days ago':'vor '+Math.round(d/86400)+' Tagen')}
 function paint(){const u=chSzUI[id]||{big:big,s1:s1,s2:s2},sv=st.srv;
  /*Fertig gezählt: jetzt kennt der Node auch bei großen Kanälen die ganze Zahl*/
  if(sv&&sv.upd){if(sv.cnt&&!st.re&&CHT[id]&&CHT[id].more!==false){st.re=1;delete CHTF[id];chTypes(id)}
   u.big.textContent=(sv.approx?'≈ ':'')+chSzFmt(sv.bytes);
   u.s1.textContent=(en?'of all content · '+nf(sv.cnt)+' '+({Videos:'videos',Artikel:'articles','Beiträge':'posts'})[chLabel(id)]:'aller Inhalte · '+nf(sv.cnt)+' '+chLabel(id))+(sv.zero?(en?' · '+nf(sv.zero)+' without size in claim (e.g. live streams)':' · '+nf(sv.zero)+' ohne Größenangabe im Claim (z. B. Livestreams)'):'')+(sv.approx?(en?' · extrapolated, the hub did not return every entry':' · hochgerechnet, der Hub liefert nicht alle Einträge'):'')+(sv.counting?(en?' · updating …':' · aktualisiere …'):(en?' · as of '+ago(sv.upd):' · Stand: '+ago(sv.upd)));
   u.s2.textContent=sv.local?chSzFmt(sv.local)+(en?' on your node':' auf deinem Node'):'';return}
  if(sv&&sv.part&&sv.part.cnt){u.big.textContent='≥ '+chSzFmt(sv.part.bytes);u.s1.textContent=(en?'counted so far: ':'bisher gezählt: ')+nf(sv.part.cnt)+(en?' posts · the node keeps counting':' Beiträge · der Node zählt weiter');u.s2.textContent='';return}
  if(st.cnt){u.big.textContent='≈ '+chSzFmt(st.est);u.s1.textContent='≈ '+nf(st.cnt)+(en?' posts · node is counting exactly …':' Beiträge · der Node zählt genau …');u.s2.textContent='';return}
  u.big.textContent='…';u.s1.textContent=en?'estimating …':'schätze …';u.s2.textContent=''}
 paint();
 if(chSzRun[id])return;chSzRun[id]=1;
 const alive=()=>chanCtx&&chanCtx.id===id,sizeOf=k=>(k&&k.ok)?(k.items||[]).filter(x=>x.kind!=='channel'):null;
 async function pull(){try{const j=await (await fetch('/api/chansize?ids='+id+'&want=1')).json();if(j&&j.ok&&j.sizes&&j.sizes[id]){st.srv=j.sizes[id];st.now=j.now;if(!st.srv.upd&&!(st.srv.part&&st.srv.part.cnt)&&false)st.srv=null}}catch(e){}if(alive())paint();return st.srv}
 (async()=>{try{
  let sv=await pull();
  /* Kein gespeicherter Stand: schnelle Schätzung aus einer Stichprobe, solange der Node noch zählt */
  if(!(sv&&sv.upd)&&!(sv&&sv.part&&sv.part.cnt)){
   const ct=await chTypes(id).then(()=>CHT[id]).catch(()=>null),ty=ct&&ct.doc?'media':'';/*Artikel wiegen fast nichts und verfälschten die Stichprobe*/
   const first=await chRetry(id,0,20,0,3,ty),t=!first?0:capped(first.total)?((await chYears(id))||{}).total||0:first.total;
   if(t&&alive()){const offs=new Set(t>20?[1,2,3,4,5].map(k=>Math.floor(t*k/6/20)*20).filter(o=>o>0):[]),rs=[first].concat(await Promise.all([...offs].map(o=>chFetch(id,o,20,0,'',ty))));
    let sn=0,sb=0;rs.forEach(k=>{const a=sizeOf(k);if(a)a.forEach(x=>{sn++;sb+=+x.size||0})});st.est=sn?t*sb/sn:0;st.cnt=ty?t+ct.doc:t;if(alive())paint()}
  }
  /* Der Node zählt und speichert. Hier nur den Stand abfragen, solange gezählt wird. */
  for(let k=0;k<2000&&alive();k++){sv=await pull();if(sv&&sv.upd&&!sv.counting)break;await chSleep(sv&&sv.counting?4000:8000)}
 }finally{chSzRun[id]=0}})()}
async function loadChannel(id,offset,name){
 try{document.querySelector('section[data-tab=suchen]').classList.add('inch')}catch(e){}
 const same=chanCtx&&chanCtx.id===id;if(!same){chanTab='v';chanYear=0}
 /*Jahresauswahl: Die Liste beginnt am Ende des Jahres (älteste zuerst: am Anfang), was nicht hineingehört, fällt weg*/
 const yi=chanYear&&chanTab!=='p'&&CHY[id]?CHY[id].years.find(y=>y[0]===chanYear):null,ya=Date.UTC(chanYear,0,1)/1000,yb=Date.UTC(chanYear+1,0,1)/1000;
 const cut=yi?chanOrder==='release_time_asc'?ya:yb:0;
 chanCtx={id:id,name:name};{const h=$('chead');if(h&&!/^Kanal/.test(h.textContent))h.textContent='Kanal'}
 const tab=chanTab,typ=chType(),no=++lstNo,key=[id,offset,tab,chanOrder,chanYear,resLen,cut].join('|'),old=lstGet(key);
 const show=j=>{j._id=id;j._tab=tab;showClaims(j)};
 if(old){show(old.j);if(Date.now()-old.t<60000)return}
 try{const get=async o=>{const k=await chFetch(id,o,PAGE,cut,chanOrder,typ);if(!k)throw 0;
   if(yi&&k.ok){k.ytotal=yi[1];k.items=(k.items||[]).filter(x=>x.release_time>=ya&&x.release_time<yb)}return k};
  /*Erst fragen, dann den Kopf zeichnen: Er fragt selbst einiges, die Liste hat Vorrang*/
  const first=get(offset);first.catch(()=>{});if(!old){showClaims({ok:true,items:[],total:0,offset:0,_wait:1});claimMsg('lade Kanal …')}
  const j=await first;
  if(resLen&&typ==='media'&&j.ok){let all=(j.items||[]).slice(),o=offset+PAGE,n=0;
   while(o<Math.min(j.ytotal||Infinity,capped(j.total)?Infinity:j.total)&&n<9&&chanCtx&&chanCtx.id===id){claimMsg('lade Kanal … '+Math.min(o,j.total)+' von '+j.total);let k;try{k=await get(o)}catch(e){break}if(!k.ok)break;all=all.concat(k.items||[]);o+=PAGE;n++}
   j.items=all.filter(x=>lenMatch(resLen,x));j.noPager=true}
  if(j.ok&&j.total)lstPut(key,j);
  if(no!==lstNo||!chanCtx||chanCtx.id!==id||chanTab!==tab&&(chanTab==='v'||chanTab==='p'))return;
  if(old&&(!j.ok||lstSame(old.j,j)))return;
  /*Nur Artikel im Kanal: gleich die zeigen*/
  if(!same&&tab==='v'&&j.ok&&!j.total){const c=await chTypes(id).then(()=>CHT[id]);if(chanCtx&&chanCtx.id===id&&chanTab==='v'&&c&&c.doc){chanTab='p';return loadChannel(id,0,name)}}
  show(j)}catch(e){if(!old&&no===lstNo&&chanCtx&&chanCtx.id===id)showClaims({ok:false,error:'nicht erreichbar'})}
}
let lastQ='',lastMode='stream';
async function claimGo(path,v){
 try{document.querySelector('section[data-tab=suchen]').classList.remove('inch')}catch(e){}
 v=(v||lastQ||'').trim();if(!v){claimMsg('Bitte etwas eingeben');return}
 lastQ=v;chanCtx=null;const no=++lstNo,key=path+v,old=lstGet(key);
 if(old){showClaims(old.j);if(Date.now()-old.t<60000)return}else{claimMsg('frage Server …');$('cres-list').textContent='';skel($('cres-list'))}
 try{const j=await (await fetch(path+encodeURIComponent(v))).json();if(j.ok&&j.items.length)lstPut(key,j);if(no!==lstNo||old&&(!j.ok||lstSame(old.j,j)))return;showClaims(j)}catch(e){if(!old&&no===lstNo)claimMsg('nicht erreichbar')}}
function qKind(v){v=v.trim();return /^(lbry:\/\/|@|https?:\/\/(www\.)?odysee\.com\/[^$])/.test(v)?'resolve':'stream'}
function doSearch(v,mode){v=(v||'').trim();if(!v)return;mode=mode||qKind(v);lastQ=v;lastMode=mode;
 showTab('suchen');window.scrollTo(0,0);$('chead').textContent='Ergebnisse für „'+v+'“';$('rq').value=v;cmodePaint();
 const o=$('csort').value;
 claimGo(mode==='resolve'?'/api/resolve?u=':'/api/search?type='+mode+'&order='+o+'&q=',v)}
function cmodePaint(){document.querySelectorAll('#cmode .fc').forEach(b=>b.classList.toggle('on',b.dataset.m===lastMode))}
document.querySelectorAll('#cmode .fc').forEach(b=>b.onclick=()=>doSearch(lastQ,b.dataset.m));
$('csort').addEventListener('change',()=>{if(lastQ)doSearch(lastQ,lastMode)});
$('cback').onclick=()=>{chanCtx=null;showTab('abos')};
$('thumbtog').checked=thumbs;$('thumbtog').onchange=e=>{thumbs=e.target.checked;try{localStorage.setItem('thumbs2',thumbs?'1':'0')}catch(x){}};

function subRow(id,name){
 const r=el('div','stream');
 const l1=el('label','sm');const c1=el('input');c1.type='checkbox';c1.checked=lsGet('subauto','1')!=='0';l1.appendChild(c1);l1.appendChild(document.createTextNode(' neue Videos automatisch laden '));
 const l2=el('label','sm');const c2=el('input');c2.type='checkbox';c2.checked=lsGet('subann','1')!=='0';l2.appendChild(c2);l2.appendChild(document.createTextNode(' im Netz anbieten '));
 const l3=el('label','sm');const n=el('input');n.type='number';n.min=0;n.max=12;n.value=0;n.style.width='52px';l3.appendChild(document.createTextNode(' die neuesten '));l3.appendChild(n);l3.appendChild(document.createTextNode(' jetzt laden '));
 const b=el('button','','Kanal abonnieren');b.onclick=()=>subAdd(id,name,c1.checked,c2.checked,parseInt(n.value)||0,b);
 const a=el('div','acts');a.appendChild(l1);a.appendChild(l2);a.appendChild(l3);a.appendChild(b);r.appendChild(a);return r;
}
async function subAdd(id,name,auto,ann,back,btn){
 btn.disabled=true;
 try{const j=await (await fetch('/api/subs/add?id='+encodeURIComponent(id)+'&name='+encodeURIComponent(name)+'&auto='+(auto?1:0)+'&announce='+(ann?1:0)+'&backfill='+back,{method:'POST'})).json();
  if(!j.ok){claimMsg(j.error||'Fehler');btn.disabled=false;return}
  btn.textContent='abonniert';showSubs(j)}catch(e){claimMsg('nicht erreichbar');btn.disabled=false}
}
/*Noch nicht bekannt: undefined. Erst wenn alles feststeht, erscheinen die ersten Schritte, sonst blitzten sie bei jedem Öffnen auf*/
const wiz={};let wizSig='',chipSig='',subBoxSig='';
function renderWiz(){
 const box=$('wiz');let hide=false;try{hide=localStorage.getItem('wizHide')==='1'}catch(e){}
 const all=wiz.w&&wiz.c&&wiz.p&&wiz.s;if(hide||all||['w','c','p','s'].some(k=>wiz[k]===undefined)){box.style.display='none';wizSig='';return}
 const wsg=[wiz.w,wiz.c,wiz.p,wiz.s,document.documentElement.lang].join();if(wsg===wizSig&&box.style.display===''&&$('wizsteps').childElementCount)return;wizSig=wsg;
 box.style.display='';const L=$('wizsteps');L.textContent='';
 [[wiz.w,'Wallet anlegen','12 Wörter und Passwort, damit du senden und veröffentlichen kannst','wallet'],
  [wiz.c,'Kanal anlegen','Dein Name im Netz, unter dem alles erscheint','kanal'],
  [wiz.p,'Erstes Video veröffentlichen','Datei hochladen, vorbereiten, veröffentlichen','upload'],
  [wiz.s,'Einen Kanal abonnieren',(DROID?'Neue Videos automatisch laden':'Videos von anderen automatisch laden und weitergeben'),'abos']].forEach((st,i)=>{
  const d=el('div','step'+(st[0]?' done':''));d.appendChild(el('div','n',st[0]?'✓':String(i+1)));
  const x=el('div','x');x.appendChild(el('b',null,st[1]));x.appendChild(el('span',null,st[2]));d.appendChild(x);
  if(!st[0]){const b=el('button','alt','Los');b.style.padding='6px 12px';b.onclick=()=>{showTab(st[3]);window.scrollTo(0,0)};d.appendChild(b)}
  L.appendChild(d)})}
$('wizx').onclick=()=>{try{localStorage.setItem('wizHide','1')}catch(e){}renderWiz()};
let subIds=new Set(),subList=[],subsKnown=false,feedAt=0,feedBusy=false,feedItems=[],tabNow='abos';
function renderChips(){
 for(const cid of ['chips','chips2']){const c=$(cid);if(!c)continue;c.textContent='';
  subList.forEach(x=>{const d=el('div','chip');d.dataset.cid=x.id;d.appendChild(avatar(x.name||x.id,'av',x.id));d.appendChild(el('span',null,cleanName(x.name)||x.id.slice(0,6)));
   d.onclick=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(x.id,0,x.name||x.id.slice(0,8))};c.appendChild(d)})}
 try{if(window.chipBadges)chipBadges()}catch(e){}
 const fo=$('fol');if(fo)fo.hidden=!subList.length}
/* Zwischenspeicher: letzte Liste sofort zeigen, im Hintergrund neu laden. Nur klein halten (localStorage). */
function snapGet(k){try{const j=JSON.parse(localStorage.getItem('snap:'+k)||'null');if(j&&Array.isArray(j.items)&&Date.now()-(j.t||0)<7*86400000)return j.items}catch(e){}return null}
function snapPut(k,items){try{if(!items||!items.length)return;const slim=items.slice(0,30).map(x=>{const o={};for(const f in x){if(f==='description'||f==='_prep')continue;o[f]=x[f]}return o});const t=JSON.stringify({t:Date.now(),items:slim});if(t.length<400000)localStorage.setItem('snap:'+k,t)}catch(e){}}
function discSnapKey(){return 'disc:'+[disc.order,disc.days,disc.lang?1:0,disc.lp,disc.len||'',disc.tags||'',GUEST?1:0].join('|')}
function renderFeed(){
 const box=$('feed');
 const seen=new Set();const items=feedItems.filter(x=>{if(!x.claim_id||seen.has(x.claim_id))return false;seen.add(x.claim_id);return true})
  .sort((a,b)=>(b.release_time||0)-(a.release_time||0)).slice(0,36);
 if(items.length||!feedBusy)vCards(box,items);else{box.textContent='';skel(box,3)}}
async function loadFeed(force){
 if(feedBusy)return;
 if(!subsKnown){await loadSubs();if(!subsKnown||feedBusy||feedItems.length)return}
 const msg=$('feedmsg'),box=$('feed');
 if(!subList.length){box.textContent='';msg.textContent='Noch keine Abos. Suche einen Kanal und tippe auf „Abonnieren“.';return}
 if(!force&&feedItems.length&&Date.now()-feedAt<600000){renderFeed();return}
 feedBusy=true;const snap=snapGet('feed'),fresh=[];let shown=false;
 if(snap&&snap.length&&!feedItems.length){feedItems=snap;shown=true;renderFeed();msg.textContent='aktualisiere …'}else{feedItems=[];box.textContent='';skel(box,3);msg.textContent='lade neueste Videos …'}
 const q=subList.slice(0,10);let done=0;
 const worker=async()=>{while(q.length){const sb=q.shift();
  try{const j=await (await fetch('/api/channel?id='+encodeURIComponent(sb.id)+'&offset=0&order=release_time')).json();
   if(j.ok)j.items.forEach(x=>{if(x.kind!=='channel'){x._chan=sb.name||'';x._chanId=sb.id;fresh.push(x);if(!shown)feedItems.push(x)}})}catch(e){}
  done++;msg.textContent='lade … '+done+' von '+Math.min(10,subList.length);if(!shown)renderFeed()}};
 await Promise.all([worker(),worker()]);
 if(shown&&fresh.length)feedItems=fresh;if(fresh.length)snapPut('feed',fresh.slice().sort((a,b)=>(b.release_time||0)-(a.release_time||0)));
 feedAt=Date.now();feedBusy=false;msg.textContent=feedItems.length?'':'Keine Videos gefunden.';renderFeed()}
$('feedreload').onclick=()=>loadFeed(true);
/* ---- Entdecken: Feed ohne Abos ---- */
let disc={kind:'video',ptags:'',order:'trend',days:30,lang:false,len:'',tags:'',offset:0,busy:false,items:[],seen:new Set(),more:false,hideSeen:true,mix:null,_mr:0,lp:'auto',phase:1},feedMode='';
try{Object.assign(disc,JSON.parse(localStorage.getItem('disc')||'{}'));disc.busy=false;disc.items=[];disc.seen=new Set()}catch(e){}
try{feedMode=localStorage.getItem('feedmode')||''}catch(e){}
function discPaint(){
 disc.kind='video';
 document.querySelectorAll('#discord .fc').forEach(b=>b.classList.toggle('on',b.dataset.o===disc.order));
 $('fdaysw').style.display=disc.order==='top'?'':'none';$('discdays').value=String(disc.days);document.querySelectorAll('#flen .fc').forEach(b=>b.classList.toggle('on',b.dataset.l===(disc.len||'')));const fn=(disc.lang?1:0)+(disc.len?1:0);$('fcnt').textContent=fn?String(fn):'';$('fbtn').classList.toggle('on',fn>0);$('disclang').checked=!!disc.lang;$('disclangl').classList.toggle('on',!!disc.lang);tickPaint()}
/* Sprache für Entdecken: 'auto' nimmt die Sprache des Geräts (nur der Sprachcode, nichts wird gesendet außer dem Filter selbst), '' = alle */
function discLangCode(){let c=disc.lp;if(c==='auto'){try{c=String((navigator.languages&&navigator.languages[0])||navigator.language||'').slice(0,2).toLowerCase()}catch(e){c=''}}return /^[a-z]{2}$/.test(c||'')?c:''}
async function discLoad(more){
 if(disc.busy)return;
 const g=$('discgrid'),msg=$('discmsg');
 if(!more){disc.offset=0;disc.items=[];disc.seen=new Set();disc.phase=1;
  const sn=disc.kind==='video'?snapGet(discSnapKey()):null;
  if(sn&&sn.length){try{vCards(g,sn.slice(0,12));g.classList.add('stale')}catch(e){g.textContent='';skel(g,3)}}else{g.textContent='';skel(g,3)}}
 disc.busy=true;msg.textContent='';$('discmore').disabled=true;let add=0;if(!more)disc._auto=0;
 let qo=disc.order,qd=disc.days,qoff=disc.offset;
 if(disc.order==='mix'){if(!more||!disc.mix){const P=[['top',7],['top',30],['top',90],['top',365],['trend',0]];const pk=P[Math.floor(Math.random()*P.length)];disc.mix={o:pk[0],d:pk[1],base:Math.floor(Math.random()*(pk[0]==='trend'?15:40))*12};disc._mr=0}qo=disc.mix.o;qd=disc.mix.d;qoff=disc.mix.base+disc.offset}
 const q='/api/discover?order='+qo+'&days='+qd+'&lang='+(disc.kind==='video'&&disc.phase!==2?discLangCode():'')+'&tags='+encodeURIComponent(disc.kind==='video'?topicQ(disc.tags||'',disc.phase!==2?discLangCode():''):(disc.ptags||''))+'&kind='+encodeURIComponent(disc.kind||'video')+'&offset='+qoff;
 try{const j=await (await fetch(q)).json();
  g.classList.remove('stale');g.querySelectorAll('.skel').forEach(x=>x.remove());
  if(!j.ok){msg.textContent=j.error||'Fehler';disc.more=false}
  else{add=0;(j.items||[]).forEach(x=>{if(x.kind==='channel'||!x.claim_id||disc.seen.has(x.claim_id)||isHidden(x)||!lenOk(x))return;if(disc.kind==='video'&&disc.hideSeen&&(x.local||seenState(x.sd_hash)==='done'))return;disc.seen.add(x.claim_id);disc.items.push(x);add++});
   vCards(g,disc.items,disc.kind==='video'?vTile:pcTile);
   if(!more&&disc.kind==='video'&&disc.items.length>=6&&disc.phase===1)snapPut(discSnapKey(),disc.items);
   disc.offset+=12;disc.more=(j.items||[]).length>=1;
   if(!disc.items.length)msg.textContent=disc.kind==='video'?'Nichts gefunden. Probiere andere Themen oder schalte „nur Deutsch“ aus.':'Hier gibt es noch nichts. Tipp: Veröffentliche selbst etwas mit passender Kategorie, oder suche nach einem anderen Tag.'}
 }catch(e){if(!g.classList.contains('stale'))g.textContent='';msg.textContent='nicht erreichbar'}
 disc.busy=false;if(disc.order==='mix'&&disc.mix&&!disc.items.length&&!disc._mr&&!disc.more&&!/nicht|\bnot\b/i.test(msg.textContent)){disc._mr=1;disc.mix.base=0;disc.offset=0;return discLoad(true)}
 if(disc.kind==='video'&&disc.phase!==2&&!disc.lang&&discLangCode()&&!disc.more&&!/nicht|\bnot\b/i.test(msg.textContent)){disc.phase=2;disc.offset=0;return discLoad(true)}
 if((disc.len||(disc.hideSeen&&disc.kind==='video'))&&disc.more&&add===0&&(disc._auto||0)<6){disc._auto=(disc._auto||0)+1;return discLoad(true)}
 $('discmore').style.display=disc.more&&disc.items.length?'':'none';$('discmore').disabled=false}
function lenMatch(l,x){if(!l)return true;const d=x.duration|0;if(!d)return false;return l==='s'?d<300:l==='m'?d>=300&&d<1200:l==='l'?d>=1200&&d<3600:d>=3600}
function lenOk(x){return disc.kind!=='video'||lenMatch(disc.len,x)}
function discSave(){try{localStorage.setItem('disc',JSON.stringify({kind:disc.kind,order:disc.order,days:disc.days,lang:disc.lang,lp:disc.lp,len:disc.len,tags:disc.tags}))}catch(e){}}

/* ---- PC-Bereich: Software, Dateien ---- */
const PC_ZIP=new Set(['zip','cbz','jar','apk','3mf','docx','xlsx','pptx','odt','epub','whl','aab','xpi']),PC_IMG=new Set(['png','jpg','jpeg','gif','webp','avif','bmp']),PC_TXT=new Set(['txt','md','log','json','csv','xml','ini','cfg','yml','yaml','py','js','ts','c','h','cpp','rs','go','java','sh','bat','html','css','gcode','nfo']);
const PC_EXE=new Set(['exe','msi','bat','cmd','scr','com','ps1','vbs','sh','run','jar','apk','dmg','pkg','deb','rpm','appimage','appx','msix','lnk','js','bin']);
const PC_WEAP=/\b(ar-?15|ar-?10|ak-?47|ak-?74|fgc-?9|fgc-?2|ghost[\s_-]?gun|firearms?|handguns?|pistol|rifle|shotgun|suppressor|silencer|glock|lower[\s_-]?receiver|fosscad|fcg|auto[\s_-]?sear|lightning[\s_-]?link|full[\s_-]?auto|liberator|schusswaffe|waffen?|3d2a|sbr|smg|9\s?mm|\.223|5\.56)\b/i;
function pcWeapHide(){try{return localStorage.getItem('pcweap')!=='0'}catch(e){return true}}
function pcIsWeap(x){return PC_WEAP.test([x.title,x.name,x.file_name,(x.tags||[]).join(' ')].join(' '))}
/* Vor jedem Laden/Vorschau: Datei nicht anbieten, außer sie liegt schon auf dem Node oder du hast sie bereitgestellt */
async function pcPrep(x){if(x.local||x._prep||!x.sd_hash)return;x._prep=true;try{await fetch('/api/offer?sd='+x.sd_hash+'&on=0',{method:'POST'})}catch(e){}}
/* 3D-Druck-Dateien sind in dieser Version nicht vorgesehen und werden in allen PC-Listen übersprungen */
function pcIs3d(x){const e=(/\.([a-z0-9]{1,8})$/i.exec(x.file_name||'')||[])[1]||'';if(['stl','3mf','obj','step','stp','iges','igs','glb','gltf','fbx','blend','amf','scad','f3d','gcode'].includes(e.toLowerCase()))return true;return (x.tags||[]).some(t=>/^(3d|3d-print|3d-druck|3dprint|3dprinting|stl|3mf|3d-model)$/i.test(String(t)))}
function pcExt(x){const m=/\.([a-z0-9]{1,8})$/i.exec(x.file_name||'');return m?m[1].toLowerCase():''}
function amtText(x){const a=+x.amount||0,s=Math.max(0,(+x.effective_amount||0)-a);return[a?'Einlage '+lbcS(a):'',s?'Support '+lbcS(s):''].filter(Boolean).join(' · ')}
function amtLine(x){const t=amtText(x);return t?el('div','pcamt',t):null}
function tipBtns(x,into){if(GUEST||!x.claim_id||!x.name)return;const t=x.title||x.name;const a=el('button','alt','Tip');a.type='button';a.onclick=e=>{e.stopPropagation();tipOpen(x.name,x.claim_id,t)};into.appendChild(a);const b=el('button','alt','Unterstützen');b.type='button';b.onclick=e=>{e.stopPropagation();tipOpen(x.name,x.claim_id,t,'support')};into.appendChild(b)}
function pcTile(x,kind){metaPut(x);const e=pcExt(x),d=el('div','pct k-'+({software:'sw','3d':'3d',ai:'ai'}[kind]||'o'));
 {const pi=el('div','pci',(e==='appimage'?'app':e||'FILE').toUpperCase().slice(0,5)),ts=thumbSrc(x.thumbnail);if(ts){const im=new Image();im.alt='';im.decoding='async';im.onload=()=>{pi.textContent='';pi.style.backgroundImage='url('+ts+')';pi.classList.add('has')};im.src=ts}d.appendChild(pi)}
 const m=el('div','pcm');m.appendChild(el('div','tt',x.title||x.name));
 const cn=chanOfUrl(x.url),cid=x.channel_id,sub=[];if(x.size)sub.push(fmt(x.size));if(pcIsAi(x)){const ai=pcAiInfo(x);if(ai.params)sub.push(ai.params);if(ai.quant)sub.push(ai.quant)}if(x.release_time)sub.push(relDate(x.release_time));
 {const l=el('div','pcs');l.style.cssText='display:flex;flex-wrap:wrap;align-items:center;gap:4px 8px';if(cn&&cid)l.appendChild(pcChanChip(cid,cn));else if(cn)sub.unshift(cn);l.appendChild(document.createTextNode(sub.join(' · ')));m.appendChild(l)}
 {const al=amtLine(x);if(al)m.appendChild(al)}
 const rl=kind==='software'?relOf(x):relParse(x.description);if(rl){const g=el('div','pcg');[rl.version,[rl.os,rl.cpu].filter(Boolean).join(' ')].filter(Boolean).forEach(t=>g.appendChild(el('i','',t)));m.appendChild(g)}
 const tg=rl?[]:(x.tags||[]).slice(0,3);if(tg.length){const g=el('div','pcg');tg.forEach(t=>g.appendChild(el('i','',t)));m.appendChild(g)}
 d.appendChild(m);d.onclick=()=>pcOpen(x);return d}
function pcGoChan(cid,cn){rdClose();pcClose();showTab('suchen');window.scrollTo(0,0);loadChannel(cid,0,cn)}
function pcChanChip(cid,cn){const kb=el('button','chip');kb.type='button';kb.title='Kanal öffnen';kb.appendChild(document.createTextNode(cn+' '));kb.appendChild(el('span','chv','›'));kb.onclick=e=>{e.stopPropagation();pcGoChan(cid,cn)};return kb}

/* ---- Artikel lesen (Text-Beiträge) ---- */
function isSoftItem(x){const m=String(x.media_type||'');return !!x.sd_hash&&m!==''&&!/^(video|audio|image|text)\//.test(m)&&!/pdf|epub/i.test(m)&&!/\.(md|markdown|txt|pdf|epub)$/i.test(x.file_name||'')}
function xKind(x){const n=x.file_name||'',m=String(x.media_type||'');if(/\.[a-z0-9]{2,5}$/i.test(n)){const k=ftype(n);return k}
 if(/^video\//.test(m))return'video';if(/^audio\//.test(m))return'audio';if(/^image\//.test(m))return'image';if(/pdf|epub|^text\//.test(m))return'doc';return m?'app':''}
function typeBadge(x){const k=xKind(x);if(!k||k==='video')return null;const n=x.file_name||'';const e=(fext(n)||{audio:'AUDIO',image:'FOTO',doc:'DOK',model:'3D',app:'SOFTWARE'}[k]||'').toUpperCase();const b=el('div','tb'+(k==='app'?' w':''),e);b.title=(FT.find(f=>f[0]===k)||[0,''])[1];return b}
let showSoft=false;
function softExt(x){const m=/\.([A-Za-z0-9]{1,6})$/.exec(x.file_name||'');return m?m[1].toUpperCase():'Software'}
function isTextItem(x){return /^text\//.test(x.media_type||'')||/\.(md|markdown|txt)$/i.test(x.file_name||'')}
/*Beim Zeichnen eines Textes: base = GitHub-Projekt für relative Adressen, ask = Bilder erst auf Tipp laden*/
let MDO={};
function mdUrl(u,img){if(/^https?:\/\//i.test(u))return u;const g=/^https:\/\/github\.com\/([\w.-]+)\/([\w.-]+?)\/?$/.exec(MDO.base||'');if(!g||/^[a-z][a-z0-9+.-]*:|^#|^\/\//i.test(u))return'';const r=(img?'https://raw.githubusercontent.com/':'https://github.com/')+g[1]+'/'+g[2]+(img?'/HEAD/':'/blob/HEAD/');try{const x=new URL(u.replace(/^\//,''),r).href;return x.startsWith(r)?x:''}catch(e){return''}}
/*Verweise wie [name]: adresse einsammeln und einsetzen. Bilder als data:-Adresse bleiben draußen und werden erst beim Zeichnen geholt*/
const MDDATA=/^data:image\/(png|jpeg|webp|gif);base64,[A-Za-z0-9+/]+=*$/;
function mdRefs(src,o){const m=new Map();o.refs=[];let t=mdParts(src).map((p,i)=>i%2?p:p.replace(/^ {0,3}\[([^\]\n]{1,100})\]:[ \t]*<?([^\s>]+)>?[^\n]*$/gm,(a,k,u)=>{m.set(k.toLowerCase(),MDDATA.test(u)?'ref:'+(o.refs.push(u)-1):u);return''})).join('');if(!m.size)return t;
 return mdParts(t).map((p,i)=>i%2?p:p.replace(/(!?)\[([^\]\n]*)\](?:\[([^\]\n]*)\])?(?!\(|:)/g,(a,b,x,k)=>{if(k===undefined&&!b)return m.has(x.toLowerCase())?'['+x+']('+m.get(x.toLowerCase())+')':a;const u=m.get((k||x).toLowerCase());return u?b+'['+x+']('+u+')':a})).join('')}
function mdImg(alt,u,par){const own=/^ref:(\d+)$/.exec(u),d=own?(MDO.refs||[])[+own[1]]:/^bild:/.test(u)&&MDO.img?MDO.img(u.slice(5)):MDDATA.test(u)?u:'';if(d){const im=new Image();im.alt=alt;im.onerror=()=>im.replaceWith(document.createTextNode(alt||T0('Bild nicht erreichbar')));im.src=d;par.appendChild(im);return}const s=thumbSrc(mdUrl(u,true));if(!s){if(alt)par.appendChild(document.createTextNode(alt));return}
 const show=()=>{const im=new Image();im.loading='lazy';im.alt=alt;im.onerror=()=>im.replaceWith(document.createTextNode(alt||T0('Bild nicht erreichbar')));im.src=s;return im};
 if(!MDO.ask){par.appendChild(show());return}const b=el('button','chip',T0('Bild laden')+(alt?': '+alt.slice(0,60):''));b.type='button';b.translate=false;b.onclick=()=>b.replaceWith(show());par.appendChild(b)}
/*HTML in Markdown übersetzen. Es wird nie als HTML eingesetzt, alles Unbekannte fällt weg. Code bleibt, wie er ist*/
function mdPlain(s){const at=(t,n)=>{const m=new RegExp('\\s'+n+'\\s*=\\s*("([^"]*)"|\'([^\']*)\'|([^\\s>]+))','i').exec(t);return m?(m[2]||m[3]||m[4]||''):''};
 return s.replace(/<!--[\s\S]*?-->/g,'').replace(/<(script|style)\b[\s\S]{0,20000}?<\/\1>/gi,'').replace(/\[!\[([^\]]*)\]\(([^)\s]+)[^)]*\)\]\(([^)\s]+)[^)]*\)/g,(m,a,i,u)=>MDO.ask?'['+(a||'Link')+']('+u+') ':'!['+a+']('+i+')').replace(/\]\(<?([^)\s>]+)>?\s+["'][^)]*\)/g,']($1)')
  .replace(/<img\b[^>]*>/gi,t=>{const u=at(t,'src');return u?'!['+at(t,'alt').replace(/[\[\]\n]/g,' ')+']('+u.replace(/[()\s]/g,c=>encodeURIComponent(c).replace('(','%28').replace(')','%29'))+')':''})
  .replace(/<a\b([^>]*)>([^<]{0,2000})<\/a>/gi,(m,t,x)=>{const u=at(' '+t,'href');return u&&x.trim()&&!/!\[/.test(x)?'['+x.replace(/[\[\]\n]/g,' ').trim()+']('+u.replace(/[()\s]/g,'')+')':x})
  .replace(/<h([1-6])\b[^>]*>([^\n]*?)<\/h\1>/gi,(m,n,x)=>'\n'+'#'.repeat(n)+' '+x.trim()+'\n').replace(/<(b|strong)>([^<\n]*)<\/\1>/gi,'**$2**').replace(/<(i|em)>([^<\n]*)<\/\1>/gi,'*$2*').replace(/<(code|kbd|tt)>([^<`\n]*)<\/\1>/gi,'`$2`').replace(/<summary>([^<\n]*)<\/summary>/gi,'\n**$1**\n').replace(/<li\b[^>]*>/gi,'\n- ')
  .replace(/<br\s*\/?>/gi,(m,o,all)=>/^\s*\|/.test(all.slice(all.lastIndexOf('\n',o)+1,o+1))?' ':'\n').replace(/<hr\b[^>]*>/gi,'\n---\n').replace(/<\/?(p|div|center|details|ul|ol|table|tr|section|h[1-6]|picture)\b[^>]*>/gi,'\n').replace(/<\/?(a|b|strong|i|em|span|font|sub|sup|u|s|small|big|li|td|th|tbody|thead|source|summary|code|kbd|tt|ins|del|video|align)\b[^>]*>/gi,'')
  .replace(/&nbsp;/g,' ').replace(/&lt;/g,'<').replace(/&gt;/g,'>').replace(/&quot;/g,'"').replace(/&copy;/g,'©').replace(/&amp;/g,'&')}
const mdParts=src=>src.split(/(^[ \t]*(?:```|~~~)[^\n]*\n[\s\S]*?^[ \t]*(?:```|~~~)[ \t]*$|`[^`\n]+`)/m);
function mdPre(src){return mdParts(src).map((p,i)=>i%2?p:mdPlain(p)).join('')}
/*Relative Adressen einer README von GitHub ausschreiben, damit Links und Bilder überall gehen*/
function mdAbs(src,base){const old=MDO;MDO={base};const f=(u,img)=>mdUrl(u,img)||u;try{return mdParts(src).map((p,i)=>i%2?p:p.replace(/(!?)(\[[^\]]*\]\()([^)\s]+)/g,(m,b,a,u)=>b+a+f(u,!!b)).replace(/(\]\([^)\s]+\)\]\()([^)\s]+)/g,(m,a,u)=>a+f(u)).replace(/(<img\b[^>]*?\ssrc=["'])([^"'>]+)/gi,(m,a,u)=>a+f(u,true)).replace(/(<a\b[^>]*?\shref=["'])([^"'>]+)/gi,(m,a,u)=>a+f(u))).join('')}finally{MDO=old}}
/*Lange Texte: in Stücken an Leerzeilen, das nächste kommt beim Weiterblättern*/
function mdLong(src,box,o){o=Object.assign({},o);box.textContent='';const L=mdPreOpt(mdRefs(src.replace(/\r\n?/g,'\n'),o),o).split('\n');let i=0;
 const next=()=>{const a=[];let n=0,code=false;while(i<L.length){const l=L[i++];a.push(l);n+=l.length+1;if(/^\s*(```|~~~)/.test(l))code=!code;if((n>60000&&!code&&!l.trim())||n>400000)break}const old=MDO;MDO=o;try{mdRender(a.join('\n'),box)}finally{MDO=old}
  if(i<L.length){const b=el('button','alt',T0('Weiterlesen'));b.type='button';b.translate=false;const go=()=>{if(!b.isConnected)return;b.remove();next()};b.onclick=go;box.appendChild(b);if(window.IntersectionObserver){const w=new IntersectionObserver(e=>{if(e.some(x=>x.isIntersecting)){w.disconnect();go()}},{rootMargin:'800px'});w.observe(b)}}};next()}
function mdPreOpt(s,o){const old=MDO;MDO=o||{};try{return mdPre(s)}finally{MDO=old}}
function mdInline(t,par){const re=/!\[([^\]]*)\]\((\S+?)\)|\[([^\]]+)\]\((\S+?)\)|\*\*([^*]+)\*\*|__([^_]+)__|\*([^*\n]+)\*|`([^`]+)`|(https?:\/\/[^\s<)\]]+)/g;let p=0,m;
 const txt=z=>par.appendChild(document.createTextNode(z));
 while((m=re.exec(t))){if(m.index>p)txt(t.slice(p,m.index));p=m.index+m[0].length;
  if(m[2]!==undefined)mdImg(m[1]||'',m[2],par);
  else if(m[4]!==undefined){const u=mdUrl(m[4]);if(/^lbry:\/\/\S{3,300}$/i.test(m[4])){const a=el('a','',m[3].replace(/[*`]/g,''));a.href=m[4];a.onclick=e=>{e.preventDefault();mdLbry(m4)};const m4=m[4];par.appendChild(a)}else if(u){const a=el('a','',m[3].replace(/[*`]/g,''));a.href=u;a.target='_blank';a.rel='noopener noreferrer';par.appendChild(a)}else txt(m[3])}
  else if(m[5]!==undefined||m[6]!==undefined){const b=el('strong','');mdInline(m[5]||m[6],b);par.appendChild(b)}
  else if(m[7]!==undefined){const b=el('em','');mdInline(m[7],b);par.appendChild(b)}
  else if(m[8]!==undefined)par.appendChild(el('code','',m[8]));
  else{const a=el('a','',m[9]);a.href=m[9];a.target='_blank';a.rel='noopener noreferrer';par.appendChild(a)}}
 if(p<t.length)txt(t.slice(p))}
/*Beschreibungen: Zeilen bleiben, wie sie sind, nur Links, Fettes und Bilder (auf Tipp) werden umgesetzt*/
function mdLines(t,box){const old=MDO;MDO={ask:true};box.translate=false;try{String(t).replace(/\r\n?/g,'\n').split('\n').forEach((l,i)=>{if(i)box.appendChild(document.createTextNode('\n'));mdInline(l,box)})}finally{MDO=old}}
/*Verweis auf einen Eintrag im LBRY-Netz: gleich hier öffnen*/
async function mdLbry(u){try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent(u))).json(),x=j.ok&&(j.items||[])[0];if(x&&x.sd_hash){pcOpen(x);return}}catch(e){}pcClose();showTab('suchen');window.scrollTo(0,0);doSearch(u,'resolve')}
function mdRender(src,box){const L=src.replace(/\r\n?/g,'\n').split('\n');let i=0,para=[];
 const flush=()=>{if(para.length){const p=el('p','');mdInline(para.join(' '),p);box.appendChild(p);para=[]}};
 while(i<L.length){const l=L[i];
  if(/^\s*(```|~~~)/.test(l)){flush();const code=[],fe=l.trim().slice(0,3);i++;while(i<L.length&&!L[i].trim().startsWith(fe)){code.push(L[i]);i++}i++;const pr=el('pre','');pr.appendChild(el('code','',code.join('\n')));box.appendChild(pr);continue}
  let m=/^(#{1,6})\s+(.*)$/.exec(l);if(m){flush();const h=el('h'+Math.min(4,m[1].length),'');mdInline(m[2],h);box.appendChild(h);i++;continue}
  if(para.length===1&&/^\s{0,3}(=+|-+)\s*$/.test(l)){const h=el(l.trim()[0]==='='?'h1':'h2','');mdInline(para[0],h);para=[];box.appendChild(h);i++;continue}
  if(/^\s*([-*_])(\s*\1){2,}\s*$/.test(l)){flush();box.appendChild(el('hr',''));i++;continue}
  if(/^>\s?/.test(l)){flush();const q=[];while(i<L.length&&/^>\s?/.test(L[i])){q.push(L[i].replace(/^>\s?/,''));i++}const bq=el('blockquote','');mdRender(q.join('\n'),bq);box.appendChild(bq);continue}
  if(l.includes('|')&&i+1<L.length&&L[i+1].includes('-')&&/^[\s|:-]+$/.test(L[i+1])&&L[i+1].includes('|')){flush();const cells=x=>x.trim().replace(/\\\|/g,'\u0001').replace(/^\||\|$/g,'').split('|').map(c=>c.replace(/\u0001/g,'|').trim()),w=el('div','mdt'),tb=el('table',''),row=(x,k)=>{const tr=el('tr','');cells(x).forEach(c=>{const d=el(k,'');mdInline(c,d);tr.appendChild(d)});tb.appendChild(tr)};row(l,'th');i+=2;while(i<L.length&&L[i].includes('|')&&L[i].trim()){row(L[i],'td');i++}w.appendChild(tb);box.appendChild(w);continue}
  m=/^(\s*)([-*+]|\d+[.)])\s+(.*)$/.exec(l);if(m){flush();const ord=/\d/.test(m[2]),ul=el(ord?'ol':'ul','');while(i<L.length&&(m=/^(\s*)([-*+]|\d+[.)])\s+(.*)$/.exec(L[i]))){const li=el('li',''),lv=Math.min(5,Math.floor(m[1].replace(/\t/g,'    ').length/2));let t=m[3].replace(/^\[ \]\s/,'☐ ').replace(/^\[x\]\s/i,'☑ ');i++;while(i<L.length&&/^\s{2,}\S/.test(L[i])&&!/^\s*([-*+]|\d+[.)])\s|^\s*(```|~~~)/.test(L[i]))t+=' '+L[i++].trim();if(lv)li.style.marginLeft=lv*14+'px';mdInline(t,li);ul.appendChild(li)}box.appendChild(ul);continue}
  if(!l.trim()){flush();i++;continue}
  para.push(l.trim());i++}
 flush()}
/* Kommentare unter dem Artikel: derselbe Kasten wie unter dem Video, solange der Artikel offen ist. Danach kommt er an seinen Platz zurück. */
let rdAt=null,rdPrev='';
function rdTalk(x){const c=$('cmbox');if(!rdAt){rdPrev=cmClaim;rdAt=document.createComment('cm');c.parentNode.insertBefore(rdAt,c);$('rdbody').after(c);c.style.marginTop='24px'}
 if(cmClaim!==(x.claim_id||'')||!x.claim_id)cmOpen(x.claim_id||'',1)}
function rdClose(){$('rddlg').hidden=true;$('rdbody').textContent='';$('rdmeta').textContent='';if(!rdAt)return;const c=$('cmbox');c.style.marginTop='12px';rdAt.replaceWith(c);rdAt=null;if(rdPrev)cmOpen(rdPrev);else cmClose()}
$('rdclose').onclick=rdClose;$('rddlg').onclick=e=>{if(e.target===$('rddlg'))rdClose()};
async function readOpen(x){const b=$('rdbody'),mt=$('rdmeta');b.textContent='';mt.textContent='';{const h=$('rdtitle');h.translate=false;h.textContent=x.title||x.name||T0('Artikel')}$('rddlg').hidden=false;
 const cn=chanOfUrl(x.url),cid=x.channel_id;
 const sub=el('div','sm mut');sub.style.cssText='display:flex;flex-wrap:wrap;align-items:center;gap:4px 8px';
 if(cn&&cid)sub.appendChild(pcChanChip(cid,cn));
 sub.appendChild(document.createTextNode([cn&&!cid?cn:'',x.release_time?relDate(x.release_time):'',x.size?fmt(x.size):''].filter(Boolean).join(' · ')));mt.appendChild(sub);{const al=amtLine(x);if(al)mt.appendChild(al)}
 const acts=el('div','acts');acts.style.cssText='display:flex;gap:6px;flex-wrap:wrap;margin-top:8px';
 if(!GUEST&&x.claim_id&&x.name){tipBtns(x,acts);acts.appendChild(pickBtn({kind:'stream',id:x.claim_id,name:x.name,author:cn||'',title:x.title||x.name}))}
 if(x.sd_hash){const sh=el('button','alt','Teilen');sh.type='button';sh.onclick=()=>shareOpen({sd:x.sd_hash,title:x.title||x.name,claim_id:x.claim_id,size:x.size,name:x.name,thumb:x.thumbnail||''});acts.appendChild(sh)}
 mt.appendChild(acts);
 /*Das Vorschaubild ist meist dasselbe wie das erste Bild im Text, nur unter anderer Adresse. Es bleibt, solange der Text lädt, und wenn er kein eigenes Bild zeigen kann*/
 const cov=(ts=>{if(!ts)return null;const im=new Image();im.alt='';im.src=ts;im.style.cssText='width:100%;max-height:220px;object-fit:cover;border-radius:12px;margin:10px 0 0;display:block';mt.appendChild(im);return im})(thumbSrc(x.thumbnail));
 rdTalk(x);
 if(!x.sd_hash){const w=el('div',null,x.description||'');w.translate=false;b.appendChild(w);return}
 if(x.size>8388608){b.appendChild(el('div','sm mut','Dieser Text ist zu groß für die Ansicht ('+fmt(x.size)+').'));return}
 const wait=el('div','sm mut','lädt …');b.appendChild(wait);
 let tm=0,to=0;
 try{if(!(allStreams||[]).find(z=>z.sd===x.sd_hash))metaPush&&metaPush([x.sd_hash]);
  /* Erst dem Node sagen, dass er den Text aus dem Netz holen soll (sonst wartet /file/ nur, ohne dass etwas geladen wird) */
  try{await pcPrep(x);await fetch('/api/get/'+x.sd_hash+'?watch=1',{method:'POST'})}catch(e){}
  const t0=Date.now();tm=setInterval(()=>{if($('rddlg').hidden){clearInterval(tm);return}wait.textContent='lädt … '+Math.round((Date.now()-t0)/1000)+' s'},1000);
  const ac=new AbortController();to=setTimeout(()=>ac.abort(),120000);
  const r=await fetch('/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):''),{signal:ac.signal});clearTimeout(to);clearInterval(tm);if(!r.ok)throw 0;const t=await r.text();
  if($('rddlg').hidden)return;b.textContent='';
  if(!t.trim()){b.appendChild(el('div','sm mut','Der Text ist leer.'));return}
  const w=el('div');w.translate=false;b.appendChild(w);mdLong(t,w);
  /*Ein Bild, das nicht lädt, nimmt sich selbst aus dem Text. Ist keins mehr übrig, kommt das Vorschaubild zurück*/
  if(cov&&w.querySelector('img')){cov.style.display='none';w.addEventListener('error',()=>setTimeout(()=>{if(!w.querySelector('img'))cov.style.display='block'}),true)}}
 catch(e){clearTimeout(to);clearInterval(tm);if($('rddlg').hidden)return;b.textContent='';b.appendChild(el('div','sm mut','Der Text konnte nicht geladen werden. Vielleicht fehlen gerade Peers, versuche es gleich noch einmal.'));const rt=el('button','alt','Nochmal versuchen');rt.type='button';rt.style.marginTop='8px';rt.onclick=()=>readOpen(x);b.appendChild(rt)}}

/* ---- Medien: Entdecken ---- */
const MD_KINDS=['article','book','photo','audio','comic'];
const mds={kind:'article',order:'new',tags:'',offset:0,busy:false,seen:new Set(),more:false,init:false,items:[],auto:0};
try{const k=localStorage.getItem('mdkind');if(MD_KINDS.includes(k))mds.kind=k}catch(e){}
const MD_NOTE={article:'Texte und Beiträge zum Lesen.',book:'PDF, EPUB und andere Bücher. EPUB liest du direkt hier.',photo:'Fotos und Bilder. Antippen für Vollbild, wischen zum Blättern.',audio:'Musik, Hörbücher und Podcasts. Antippen zum Abspielen.',comic:'CBZ-Comics mit Seitenleser. CBR (RAR) kannst du nur herunterladen.'};
function mdMatch(x,k){const t=isTextItem(x);return k==='article'?t:k==='book'?!t:true}
function mdPaint(){document.querySelectorAll('#mdkinds button').forEach(b=>b.classList.toggle('on',b.dataset.k===mds.kind));document.querySelectorAll('#mdord .fc').forEach(b=>b.classList.toggle('on',b.dataset.o===mds.order));$('mdnote').textContent=MD_NOTE[mds.kind]+(mds.tags?' Suche: '+mds.tags+'.':'');$('mdgrid').className=mds.kind==='photo'?'ph':''}
function mdTile(x,kind){metaPut(x);x._calm=true;
 if(kind==='photo'){const d=el('div','mph');const ts=thumbSrc(x.thumbnail);const im=new Image();im.alt=x.title||'';im.loading='lazy';
  if(ts)im.src=ts;else if(x.size&&x.size<=2000000)im.src='/file/'+x.sd_hash+'?live=1&size='+Math.round(x.size);else d.textContent=(pcExt(x)||'IMG').toUpperCase();
  if(im.src)d.appendChild(im);d.onclick=()=>{const l=mds.items;lbOpen(l,Math.max(0,l.indexOf(x)))};return d}
 const d=pcTile(x,'other');
 if(kind==='article')d.onclick=()=>readOpen(x);
 else if(kind==='audio')d.onclick=()=>watch(x);
 return d}
async function mdLoad(more){if(mds.busy)return;const g=$('mdgrid'),msg=$('mdmsg');
 if(!more){mds.offset=0;mds.seen=new Set();mds.items=[];mds.auto=0;g.textContent='';skel(g,3)}
 mds.busy=true;msg.textContent='';$('mdmore').disabled=true;let add=0;const kind=mds.kind;
 try{const j=await (await fetch('/api/discover?order='+mds.order+'&days=0&lang=&tags='+encodeURIComponent(mds.tags)+'&kind='+kind+'&offset='+mds.offset)).json();
  if(kind!==mds.kind){mds.busy=false;return}
  g.querySelectorAll('.skel').forEach(x=>x.remove());
  if(!j.ok){msg.textContent=j.error||'Fehler';mds.more=false}
  else{(j.items||[]).forEach(x=>{if(x.kind==='channel'||!x.claim_id||mds.seen.has(x.claim_id)||isHidden(x)||!mdMatch(x,kind))return;mds.seen.add(x.claim_id);mds.items.push(x);g.appendChild(mdTile(x,kind));add++});
   mds.offset+=12;mds.more=(j.items||[]).length>=1;
   if(!mds.items.length&&!(mds.more&&mds.auto<6))msg.textContent='Hier gibt es noch nichts. Tipp: Veröffentliche selbst etwas oder suche nach einem anderen Tag.'}
 }catch(e){g.textContent='';msg.textContent='nicht erreichbar'}
 mds.busy=false;if(mds.more&&add===0&&mds.auto<6&&!msg.textContent){mds.auto++;return mdLoad(true)}
 $('mdmore').style.display=mds.more&&mds.items.length?'':'none';$('mdmore').disabled=false}
function mdTab(){mdModePaint();if(mdMode==='lib')mdLib();mdPaint();if(!mds.init){mds.init=true;mdLoad(false)}}
document.querySelectorAll('#mdkinds button').forEach(b=>b.onclick=()=>{if(mds.kind===b.dataset.k)return;mds.kind=b.dataset.k;mds.tags='';$('mdtags').value='';try{localStorage.setItem('mdkind',mds.kind)}catch(e){}mdPaint();mdLoad(false)});
document.querySelectorAll('#mdord .fc').forEach(b=>b.onclick=()=>{mds.order=b.dataset.o;mdPaint();mdLoad(false)});
$('mdgo').onclick=()=>{mds.tags=$('mdtags').value.trim().toLowerCase().split(/[\s,;]+/).filter(Boolean).slice(0,6).join(', ');$('mdtags').blur();mdPaint();mdLoad(false)};
$('mdtags').onkeydown=e=>{if(e.key==='Enter')$('mdgo').click()};$('mdmore').onclick=()=>mdLoad(true);$('mdup').onclick=()=>{crUp();window.scrollTo(0,0)};
document.querySelectorAll('#mdmode .fc').forEach(b=>b.onclick=()=>{mdMode=b.dataset.m;mdModePaint();if(mdMode==='lib'){$('mdlist')._sig='';mdLib()}});
/* ---- Foto-Vollbild ---- */
const LB={list:[],i:0};
const lbUrl=x=>'/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):'');
function lbOpen(list,i){LB.list=list||[];LB.i=Math.max(0,Math.min(i|0,LB.list.length-1));$('lbdlg').hidden=false;lbShow()}
function lbClose(){$('lbdlg').hidden=true;$('lbimg').removeAttribute('src')}
function lbShow(){const x=LB.list[LB.i];if(!x)return;const im=$('lbimg'),w=$('lbwait');
 $('lbcnt').textContent=(LB.i+1)+' / '+LB.list.length;{const t=$('lbtt');t.textContent=x.title||x.name||'';const at=amtText(x);if(at)t.appendChild(el('small','',at))}
 w.textContent='lädt …';w.style.display='';im.style.visibility='hidden';
 im.onload=()=>{w.style.display='none';im.style.visibility=''};im.onerror=()=>{w.textContent='Bild konnte nicht geladen werden'};
 /* Erst dem Node sagen, dass er das Bild holen soll, sonst wartet /file/ nur */
 const lbGet=async z=>{if(z.local||z._got||GUEST||!z.sd_hash)return;z._got=true;try{await pcPrep(z);await fetch('/api/get/'+z.sd_hash+'?watch=1',{method:'POST'})}catch(e){z._got=false}};
 lbGet(x).then(()=>{if(LB.list[LB.i]===x&&!$('lbdlg').hidden)im.src=lbUrl(x)});
 for(const k of [1,-1]){const n=LB.list[LB.i+k];if(n&&(n.local||n._got)&&(!n.size||n.size<8e6)){const p=new Image();p.src=lbUrl(n)}}
 $('lbprev').style.display=LB.i>0?'':'none';$('lbnext').style.display=LB.i<LB.list.length-1?'':'none';
 const bt=$('lbbot');bt.textContent='';const cn=chanOfUrl(x.url);
 if(cn&&x.channel_id){const c=el('button','chip',cn+' ›');c.type='button';c.onclick=()=>{lbClose();pcGoChan(x.channel_id,cn)};bt.appendChild(c)}
 if(!GUEST&&x.claim_id&&x.name){const tb=el('button','alt','Tip');tb.type='button';tb.onclick=()=>tipOpen(x.name,x.claim_id,x.title||x.name);bt.appendChild(tb)}
 {const sh=el('button','alt','Teilen');sh.type='button';sh.onclick=()=>shareOpen({sd:x.sd_hash,title:x.title||x.name,claim_id:x.claim_id,size:x.size,name:x.name,thumb:x.thumbnail||''});bt.appendChild(sh)}
 {const a=el('a','alt','Speichern');a.href=lbUrl(x);a.setAttribute('download',x.file_name||x.name||'bild');bt.appendChild(a)}}
function lbGo(d){const n=LB.i+d;if(n<0||n>=LB.list.length)return;LB.i=n;lbShow()}
$('lbtip').onclick=()=>{const x=LB.list[LB.i];if(x&&x.claim_id&&x.name)tipOpen(x.name,x.claim_id,x.title||x.name)};$('lbx').onclick=lbClose;$('lbprev').onclick=()=>lbGo(-1);$('lbnext').onclick=()=>lbGo(1);
document.addEventListener('keydown',e=>{if($('lbdlg').hidden)return;if(e.key==='Escape')lbClose();else if(e.key==='ArrowLeft')lbGo(-1);else if(e.key==='ArrowRight')lbGo(1)});
{let sx=0,sy=0,on=false;const st=$('lbstage');st.addEventListener('touchstart',e=>{if(e.touches.length!==1){on=false;return}on=true;sx=e.touches[0].clientX;sy=e.touches[0].clientY},{passive:true});
 st.addEventListener('touchend',e=>{if(!on)return;on=false;const t=e.changedTouches[0],dx=t.clientX-sx,dy=t.clientY-sy;if(Math.abs(dx)>50&&Math.abs(dx)>Math.abs(dy)*1.5)lbGo(dx<0?1:-1)},{passive:true})}
/* ---- PC-Seite ---- */
const pcs={kind:'software',order:'new',tags:'',offset:0,busy:false,seen:new Set(),more:false,init:false};
pcs.flt='';pcs.size='';pcs.auto=0;
try{const k=localStorage.getItem('pckind');if(['software','ai','other'].includes(k))pcs.kind=k}catch(e){}
const PC_NOTE={ai:'KI-Modelle, LoRAs und Datensätze. Bevorzuge .safetensors und .gguf. Dateien wie .ckpt oder .pt können beim Laden in manchen Programmen Code ausführen.',software:'Programme und Apps. Alles ohne Gewähr: nur öffnen, wenn du dem Kanal vertraust.','3d':'Modelle für den 3D-Druck. STL-Dateien kannst du vor dem Laden drehen und ansehen.',other:'Alle Dateien, die keine Videos sind.'};
function pcPaint(){pcFltPaint();$('pcsize').value=pcs.size;document.querySelectorAll('#pckinds button').forEach(b=>b.classList.toggle('on',b.dataset.k===pcs.kind));document.querySelectorAll('#pcord .fc').forEach(b=>b.classList.toggle('on',b.dataset.o===pcs.order));$('pcnote').textContent=PC_NOTE[pcs.kind]+(pcs.tags?' Suche: '+pcs.tags+'.':'')}
/*Dateien desselben Projekts teilen sich eine Kachel mit der neuesten Version. null = steht schon da*/
function pcProj(x){const r=pcs.kind==='software'&&x.channel_id?relOf(x):null;if(!r)return pcTile(x,pcs.kind);if(r.type)return null;
 const k=x.channel_id+'|'+relKey(r.project),o=pcs.proj.get(k),better=o&&(relDead(o.r)&&!relDead(r)||relDead(o.r)===relDead(r)&&relCmp(r.version,o.r.version)>0);if(o&&!better)return null;
 const t=pcTile(Object.assign({},x,{title:r.project}),pcs.kind);t.onclick=()=>projOpen(x.channel_id,r.project,chanOfUrl(x.url));{const g=t.querySelector('.pcg');if(g){const b=el('i','',T0('Projekt'));b.translate=false;g.insertBefore(b,g.firstChild);if(relDead(r))g.appendChild(el('i','',T0('zurückgezogen')))}}
 if(o)o.t.replaceWith(t);pcs.proj.set(k,{r,t});return o?null:t}
async function pcLoad(more){if(pcs.busy)return;const g=$('pcgrid'),msg=$('pcmsg');
 if(!more){pcs.offset=0;pcs.seen=new Set();pcs.proj=new Map();pcs.weap=0;pcs.auto=0;g.textContent='';skel(g,3)}
 pcs.busy=true;msg.textContent='';$('pcmore').disabled=true;
 try{const j=await (await fetch('/api/discover?order='+pcs.order+'&days=0&lang=&tags='+encodeURIComponent(pcEffTags())+'&kind='+pcs.kind+'&offset='+pcs.offset)).json();
  g.querySelectorAll('.skel').forEach(x=>x.remove());
  if(!j.ok){msg.textContent=j.error||'Fehler';pcs.more=false}
  else{pcs.addn=0;(j.items||[]).forEach(x=>{if(x.kind==='channel'||!x.claim_id||pcs.seen.has(x.claim_id)||isHidden(x)||pcIs3d(x)||!pcSizeOk(x))return;if(pcWeapHide()&&pcIsWeap(x)){pcs.weap=(pcs.weap||0)+1;return}pcs.seen.add(x.claim_id);pcs.addn++;const t=pcProj(x);if(t)g.appendChild(t)});
   pcs.offset+=12;pcs.more=(j.items||[]).length>=1;
   if(!pcs.seen.size&&!(pcs.size&&pcs.more&&pcs.auto<6))msg.textContent='Hier gibt es noch nichts. Tipp: Veröffentliche selbst etwas mit passender Kategorie, oder suche nach einem anderen Tag.'}
 }catch(e){g.textContent='';msg.textContent='nicht erreichbar'}
 {const wn=$('pcwnote');if(pcs.weap&&pcWeapHide()){wn.style.display='';wn.textContent='';wn.appendChild(document.createTextNode(pcs.weap+' waffenbezogene Dateien ausgeblendet. '));const a=el('button','alt','Anzeigen');a.style.cssText='padding:3px 10px;font-size:12px';a.onclick=()=>{try{localStorage.setItem('pcweap','0')}catch(e){}$('set_pcweap').value='0';pcLoad(false)};wn.appendChild(a)}else wn.style.display='none'}
 pcs.busy=false;if(pcs.size&&pcs.more&&!pcs.addn&&pcs.auto<6&&!msg.textContent){pcs.auto++;return pcLoad(true)}
 $('pcmore').style.display=pcs.more&&pcs.seen.size?'':'none';$('pcmore').disabled=false}
function pcTab(){pcModePaint();pcColCount();if(pcMode==='lib')pcLib();if(pcMode==='col')pcColRender();if(pcMode==='pro')proRender();if(!GUEST&&Date.now()-(pcs.pro||0)>1800000){pcs.pro=Date.now();proCount(1)}pcPaint();if(!pcs.init){pcs.init=true;pcLoad(false)}}


/* ---- PC: Filter (Betriebssystem, Art, KI-Gruppen), Größe, KI-Info ---- */
function pcDev(){const u=navigator.userAgent||'';if(/Android/i.test(u))return['android','Android'];if(/Windows/i.test(u))return['windows','Windows'];if(/iPhone|iPad|iPod/i.test(u))return null;if(/Mac OS X|Macintosh/i.test(u))return['macos','macOS'];if(/Linux|X11/i.test(u))return['linux','Linux'];return null}
const PC_FLT={
 software:[['windows','Windows',['windows','exe','msi','win64','win']],['linux','Linux',['linux','appimage','deb','rpm','flatpak']],['android','Android',['android','apk']],['macos','macOS',['macos','mac','dmg','osx']],['games','Spiele',['game','games','spiel','gaming']],['tools','Werkzeuge',['tool','tools','utility','utilities']],['foss','Open Source',['foss','opensource','open-source','gpl']]],
 ai:[['llm','Sprachmodelle',['llm','gguf','llama','mistral','ollama']],['img','Bild',['stable-diffusion','sdxl','flux','lora','comfyui']],['aud','Sprache & Audio',['whisper','tts','rvc','voice','speech']],['emb','Embeddings',['embedding','embeddings','tokenizer','bert']],['ds','Datensätze',['dataset','datasets','parquet','jsonl']],['tool','Werkzeuge',['onnx','tflite','notebook','jupyter','webui']]],
 other:[['doc','Dokumente',['pdf','docs','documentation','dokument']],['arc','Archive',['archive','zip','backup']],['data','Daten',['data','csv','database','datenbank']],['font','Schriften',['font','fonts','schrift','typeface']],['tpl','Vorlagen',['template','templates','vorlage']],['script','Skripte & Configs',['script','scripts','config','dotfiles','bash']],['mod','Mods',['mod','mods','modding','minecraft','skyrim']]]};
function pcFltList(){const l=(PC_FLT[pcs.kind]||[]).slice();if(pcs.kind==='software'){const d=pcDev();if(d){const f=PC_FLT.software.find(z=>z[0]===d[0]);if(f)l.unshift(['dev',T0('Für mein Gerät')+' ('+d[1]+')',f[2]])}}return l}
function pcEffTags(){if(pcs.tags)return pcs.tags;const f=pcFltList().find(z=>z[0]===pcs.flt);return f?f[2].join(', '):''}
function pcFltPaint(){const b=$('pcflt');b.textContent='';const l=pcFltList();if(!l.length)return;
 const mk=(id,label)=>{const x=el('button','fc'+((pcs.flt===id&&!pcs.tags)?' on':''),T0(label));x.type='button';x.onclick=()=>{pcs.flt=id;pcs.tags='';$('pctags').value='';pcPaint();pcLoad(false)};b.appendChild(x)};
 mk('','Alle');l.forEach(z=>mk(z[0],z[1]))}
function pcSizeOk(x){const z=pcs.size;if(!z)return true;const n=+x.size||0;if(!n)return false;return z==='s'?n<=100*1048576:z==='m'?n>100*1048576&&n<=2048*1048576:n>2048*1048576}
const PC_AIX=/\.(gguf|ggml|ggla|safetensors|ckpt|pt|pth|onnx|tflite|mlmodel|pkl|pickle|joblib|h5|hdf5|keras|npz|npy|llamafile|engine|nemo|pb|parquet|arrow|jsonl|ipynb)$/i;
function pcIsAi(x){const n=x.file_name||x.name||'';return PC_AIX.test(n)||/(^|[\\/])(pytorch_model[^\\/]*\.bin|tokenizer\.(json|model))$/i.test(n)}
const PC_PICKLE=new Set(['ckpt','pt','pth','pkl','pickle','joblib','bin','h5','hdf5','keras']);
function pcAiPickle(x){const e=pcExt(x),n=x.file_name||x.name||'';return PC_PICKLE.has(e)&&(e!=='bin'||/pytorch_model|adapter_model|model/i.test(n))&&pcIsAi({file_name:n})||(e==='bin'&&/pytorch_model/i.test(n))}
const PC_AIF={gguf:['GGUF','läuft mit llama.cpp, Ollama, LM Studio, KoboldCpp'],ggml:['GGML (alt)','altes Format, neuere Programme erwarten GGUF'],ggla:['GGLA (LoRA für llama.cpp)',''],safetensors:['Safetensors','für Transformers, ComfyUI, Automatic1111, Kohya'],onnx:['ONNX','läuft mit ONNX Runtime auf vielen Geräten'],tflite:['TensorFlow Lite','für Handy und kleine Geräte'],ckpt:['Checkpoint (Pickle)',''],pt:['PyTorch (Pickle)',''],pth:['PyTorch (Pickle)',''],bin:['PyTorch-Gewichte (Pickle)',''],pkl:['Python-Pickle',''],pickle:['Python-Pickle',''],joblib:['Joblib (Pickle)',''],h5:['Keras/HDF5',''],hdf5:['Keras/HDF5',''],keras:['Keras',''],llamafile:['Llamafile (ausführbar)','enthält ein Programm: nur starten, wenn du dem Kanal vertraust'],mlmodel:['Core ML','für Apple-Geräte'],engine:['TensorRT-Engine','läuft nur auf der GPU, für die sie gebaut wurde'],nemo:['NVIDIA NeMo',''],pb:['TensorFlow',''],parquet:['Datensatz (Parquet)','lesbar mit pandas, DuckDB, Hugging Face datasets'],arrow:['Datensatz (Arrow)',''],jsonl:['Datensatz (JSON Lines)','eine Zeile pro Beispiel'],ipynb:['Jupyter-Notebook','enthält Code, der erst läuft, wenn du ihn selbst startest'],npz:['NumPy-Archiv',''],npy:['NumPy-Array','']};
function pcAiInfo(x){const n=x.file_name||x.name||'',e=pcExt(x),o={};
 const f=PC_AIF[e]||(/tokenizer/i.test(n)?['Tokenizer','gehört zu einem Modell']:null);if(f){o.fmt=f[0];o.use=f[1]}
 const pm=/(?:^|[^a-z0-9])(\d+x)?(\d+(?:[.,]\d+)?)\s?([bm])(?![a-z0-9])/i.exec(n);if(pm)o.params=(pm[1]||'')+pm[2]+pm[3].toUpperCase();
 const qm=/(?:^|[^a-z0-9])((?:IQ|Q)\d(?:_[A-Z0-9]+){0,2}|F16|F32|BF16|FP16|FP8|INT8|INT4|AWQ|GPTQ)(?![a-z0-9])/i.exec(n);if(qm)o.quant=qm[1].toUpperCase();
 if(x.size&&/^(gguf|ggml|safetensors|onnx|pt|pth|ckpt|bin)$/.test(e))o.mem=fmt(Math.round(x.size*1.15));
 o.pickle=pcAiPickle(x);o.safe=e==='safetensors'||e==='gguf';return o}
function pcAiBox(x){const i=pcAiInfo(x),box=el('div','pcai');box.appendChild(el('div','sm',T0('KI-Datei')));
 if(i.fmt)box.appendChild(pcKV(T0('Format'),i.fmt));if(i.use)box.appendChild(pcKV(T0('Läuft mit'),T0(i.use)));if(i.params)box.appendChild(pcKV(T0('Parameter (laut Name)'),i.params));if(i.quant)box.appendChild(pcKV(T0('Quantisierung'),i.quant));
 if(i.mem)box.appendChild(pcKV(T0('Speicherbedarf (grob)'),'≈ '+i.mem+' RAM/VRAM'));
 if(i.safe)box.appendChild(el('div','okn',T0('Dieses Format enthält nur Zahlen (Gewichte) und führt keinen Code aus.')));
 return box}
/* ---- Release-Angaben: gut lesbarer Block am Ende der Beschreibung (docs/RELEASES) ---- */
const REL_MARK='--- Release ---';
function relParse(desc){const s=String(desc||''),i=s.lastIndexOf(REL_MARK);if(i<0||(i>0&&s[i-1]!=='\n'))return null;
 const r={text:s.slice(0,i).trim(),project:'',version:'',os:'',cpu:'',sha256:'',source:'',type:'',status:'',reason:'',commit:'',mirror:'',changes:''},l=s.slice(i+REL_MARK.length).replace(/^\s*\n/,'').split('\n');
 const K={project:'project',version:'version',os:'os',cpu:'cpu','sha-256':'sha256',source:'source',type:'type',status:'status',reason:'reason',commit:'commit',mirror:'mirror'};
 for(let k=0;k<l.length;k++){if(/^changes:\s*$/i.test(l[k])){r.changes=l.slice(k+1).join('\n').trim();break}
  const m=/^([A-Za-z0-9-]{2,8}):\s*(.*)$/.exec(l[k]),f=m&&K[m[1].toLowerCase()];if(f)r[f]=m[2].trim().slice(0,f==='sha256'?64:f==='source'||f==='reason'?200:60)}
 if(!/^[0-9a-f]{64}$/i.test(r.sha256))r.sha256='';r.sha256=r.sha256.toLowerCase();if(!/^https:\/\/[a-z0-9.-]+\.[a-z]{2,}(\/[^\s"<>]*)?$/i.test(r.source))r.source='';
 return r.project&&(r.version||r.type)?r:null}
function relBuild(text,r){const c=s=>String(s||'').replace(/\s+/g,' ').trim().slice(0,60);
 return [String(text||'').trim(),[REL_MARK,'Project: '+c(r.project),r.version?'Version: '+c(r.version):'',r.type?'Type: '+c(r.type):'',r.os?'OS: '+c(r.os):'',r.cpu?'CPU: '+c(r.cpu):'',r.sha256?'SHA-256: '+r.sha256:'',r.source?'Source: '+String(r.source).trim().slice(0,200):'',r.commit?'Commit: '+c(r.commit):'',r.mirror?'Mirror: '+c(r.mirror):'',r.status?'Status: '+c(r.status):'',r.reason?'Reason: '+String(r.reason).replace(/\s+/g,' ').trim().slice(0,200):'',r.changes?'Changes:\n'+String(r.changes).trim():''].filter(Boolean).join('\n')].filter(Boolean).join('\n\n')}
/* Vom Kanal zurückgezogen? */
const relDead=r=>/^withdrawn$/i.test(r.status||'');
/* Beschreibung mit oder ohne diese Markierung. Passt sie nicht in 1500 Zeichen, werden die Neuerungen gekürzt */
function relMark(desc,on,reason,r0){const r=relParse(desc)||(r0?Object.assign({},r0,{text:String(desc||'').trim()}):null);if(!r)return null;r.status=on?'withdrawn':'';r.reason=on?reason||'':'';let t=relBuild(r.text,r);const over=[...t].length-1500;if(over>0){const c=[...r.changes];if(c.length<over+3)return null;r.changes=c.slice(0,c.length-over-3).join('').trim()+' …';t=relBuild(r.text,r)}return [...t].length<=1500?t:null}
/* Versionen vergleichen: Zahlen als Zahlen, eine Vorabversion (1.0-beta) liegt vor der fertigen (1.0) */
function relCmp(a,b){const sp=v=>{const m=/^v?([0-9.]*)(.*)$/i.exec(String(v).trim());return[m[1].split('.').filter(Boolean).map(Number),m[2].replace(/^[-+_ ]/,'').toLowerCase()]};const[x,p]=sp(a),[y,q]=sp(b);
 for(let i=0;i<Math.max(x.length,y.length);i++){const d=(x[i]||0)-(y[i]||0);if(d)return d<0?-1:1}
 if(p===q)return 0;if(!p)return 1;if(!q)return -1;return p.localeCompare(q,'en',{numeric:true})<0?-1:1}
/* Betriebssystem und Prozessor aus dem Dateinamen */
function relGuess(n){n=String(n||'').toLowerCase();const e=(/\.([a-z0-9]{1,8})$/.exec(n)||[])[1]||'',o={os:'',cpu:'',version:''};
 if(['exe','msi','msix','appx'].includes(e)||/win(dows|32|64)?(?![a-z])/.test(n)&&!/darwin/.test(n))o.os='Windows';else if(e==='apk'||/android/.test(n))o.os='Android';else if(['dmg','pkg'].includes(e)||/mac ?os|darwin|osx/.test(n))o.os='macOS';else if(['deb','rpm','appimage','run'].includes(e)||/linux|debian|ubuntu|raspberry/.test(n))o.os='Linux';
 if(/aarch64|arm64/.test(n))o.cpu='ARM64';else if(/armv7|armhf/.test(n))o.cpu='ARM';else if(/x86[_-]?64|amd64|x64|win64/.test(n))o.cpu='x86-64';else if(/i[36]86|x86|win32/.test(n))o.cpu='x86';
 const v=/(?:^|[^0-9a-z])v?(\d+(?:\.\d+){1,3}(?:-(?:alpha|beta|rc)[.0-9]*\d|-(?:alpha|beta|rc))?)(?![0-9])/.exec(n.replace(/x86[_-]64/g,''));if(v)o.version=v[1];return o}
/* Gerät, auf dem diese Seite offen ist */
function relDevice(){const d=pcDev(),u=navigator.userAgent||'';return{os:d?d[0]:'',cpu:/aarch64|arm64/i.test(u)?'arm64':/x86_64|x86-64|win64|x64|amd64/i.test(u)?'x86-64':d&&d[0]==='android'?'arm64':''}}
function relFits(r){const d=relDevice(),o=r.os.toLowerCase(),c=r.cpu.toLowerCase();if(!d.os||!o||o!==d.os)return 0;return !c?2:c===d.cpu?3:d.cpu?0:1}
/* Gleiches Projekt, auch wenn Groß- und Kleinschreibung, Leer- und Bindestriche abweichen */
const relKey=p=>String(p||'').toLowerCase().replace(/[-_\s]+/g,' ').trim();
/* Ältere Software ohne Angaben: Projekt, Version und System aus dem Dateinamen, nur wenn eine Version zu erkennen ist */
function relAuto(x){const n=x.file_name||'',e=(/\.([a-z0-9]{1,10})$/i.exec(n)||[])[1]||'',prog=/^(exe|msi|msix|appx|apk|dmg|pkg|deb|rpm|appimage|flatpak|run|jar)$/i.test(e),arch=/^(zip|7z|rar|gz|xz|bz2|zst|tgz)$/i.test(e);if(!prog&&!arch)return null;
 const g=relGuess(n),gt=relGuess(x.title||''),v=g.version||gt.version;if(!v||(arch&&!g.os&&!gt.os))return null;const cut=s=>String(s||'').split(/(?:^|[\s_.(-]+)v?\d+\.\d|[-_ .(](?:win(?:dows|32|64)?|linux|mac(?:os)?|osx|android|darwin|x86|x64|amd64|arm\w*|i[36]86|setup|installer|portable|version)(?![a-z])/i)[0].replace(/[-_\s]+/g,' ').replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}+#]+$/gu,'').trim();
 const p=[cut(n),cut(x.title)].find(s=>s.length>1&&s.length<=60&&/\p{L}/u.test(s));if(!p)return null;
 return{text:String(x.description||'').trim(),project:p,version:v,os:g.os||gt.os,cpu:g.cpu||gt.cpu,sha256:'',source:'',type:'',status:'',reason:'',changes:'',auto:true}}
const relOf=x=>relParse(x.description)||relAuto(x);
/* Alle Dateien desselben Projekts im selben Kanal, neueste Version zuerst */
const relMem={};
/* Alle Software-Einträge eines Kanals (die 100 neuesten Dateien), 5 Minuten gemerkt. Gleichzeitige Anfragen teilen sich eine Antwort */
function relChan(cid,age){const m=relMem[cid];if(m&&Date.now()-m.t<(age||300000))return m.p;
 const p=(async()=>{const out=[],seen=new Set();for(let o=0;o<100;o+=20){const j=await (await fetch('/api/channel?id='+cid+'&type=files&n=20&offset='+o)).json();if(!j.ok)throw new Error(j.error||'');const it=j.items||[];
  it.forEach(x=>{const r=relOf(x);if(r&&x.sig!==0&&!seen.has(x.claim_id)){seen.add(x.claim_id);out.push({x,r})}});if(it.length<20)break}return out})();
 relMem[cid]={t:Date.now(),p};p.catch(()=>{if(relMem[cid]&&relMem[cid].p===p)delete relMem[cid]});return p}
async function relList(cid,project){const out=(await relChan(cid)).filter(z=>!z.r.type&&relKey(z.r.project)===relKey(project));
 return out.sort((a,b)=>relCmp(b.r.version,a.r.version)||relFits(b.r)-relFits(a.r)||(b.x.release_time||0)-(a.x.release_time||0))}
/* READMEs eines Projekts, neueste zuerst */
async function relReadmes(cid,project){return(await relChan(cid)).filter(z=>/^readme$/i.test(z.r.type)&&z.x.sd_hash&&relKey(z.r.project)===relKey(project)).sort((a,b)=>(b.x.release_time||0)-(a.x.release_time||0))}
/* Quellcode eines Projekts, neuester Stand zuerst */
async function relSources(cid,project){return(await relChan(cid)).filter(z=>/^source$/i.test(z.r.type)&&z.x.sd_hash&&relKey(z.r.project)===relKey(project)).sort((a,b)=>(b.x.release_time||0)-(a.x.release_time||0))}
/* Zählt dieser Eintrag als Projekt? READMEs allein nicht */
const relShow=z=>!z.r.type||/^source$/i.test(z.r.type);
/* Text einer Datei holen, der Node lädt ihn vorher */
async function relText(x){if((x.size||0)>8388608)throw new Error('big');await pcPrep(x);try{await fetch('/api/get/'+x.sd_hash+'?watch=1',{method:'POST'})}catch(e){}const ac=new AbortController(),t=setTimeout(()=>ac.abort(),120000);try{const r=await fetch('/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):''),{signal:ac.signal});if(!r.ok)throw new Error('laden');return await r.text()}finally{clearTimeout(t)}}
/* Neuere Version zu einer geladenen Datei: gleiches Projekt, gleicher Kanal, gleiches System. null = keine */
async function relNewer(cid,claim){try{const all=await relChan(cid,1800000),me=all.find(z=>z.x.claim_id===claim);if(!me||me.r.type)return null;
  const l=all.filter(z=>!z.r.type&&!relDead(z.r)&&relKey(z.r.project)===relKey(me.r.project)&&z.r.os===me.r.os&&z.r.cpu===me.r.cpu&&relCmp(z.r.version,me.r.version)>0&&(/-/.test(me.r.version)||!/-/.test(z.r.version))).sort((a,b)=>relCmp(b.r.version,a.r.version));
  return{newer:l[0]||null,gone:relDead(me.r)?me.r:null}}catch(e){return null}}
/*CSV mit Anführungszeichen*/
window.csvRows=t=>{const rows=[];let r=[],c='',q=false;t=String(t).replace(/^\ufeff/,'');const d=(t.split('\n')[0].match(/;/g)||[]).length>(t.split('\n')[0].match(/,/g)||[]).length?';':/\t/.test(t.split('\n')[0])&&!/,/.test(t.split('\n')[0])?'\t':',';
 for(let i=0;i<t.length;i++){const x=t[i];if(q){if(x==='"'){if(t[i+1]==='"'){c+='"';i++}else q=false}else c+=x}else if(x==='"'&&!c)q=true;else if(x===d){r.push(c);c=''}else if(x==='\n'){r.push(c.replace(/\r$/,''));rows.push(r);r=[];c=''}else c+=x}
 if(c||r.length){r.push(c);rows.push(r)}return rows};
/* ---- Sammlungen (lokal, mit Links teilbar) ---- */
function pcColGet(){try{const o=JSON.parse(localStorage.getItem('pccol')||'{}');return o&&typeof o==='object'?o:{}}catch(e){return{}}}
function pcColSet(o){try{localStorage.setItem('pccol',JSON.stringify(o))}catch(e){}}
function pcSnap(x){return{claim_id:x.claim_id||'',name:x.name||'',title:x.title||x.name||'',sd_hash:x.sd_hash||'',file_name:x.file_name||'',size:x.size||0,url:x.url||'',channel_id:x.channel_id||'',release_time:x.release_time||0,tags:(x.tags||[]).slice(0,5),thumbnail:x.thumbnail||'',media_type:x.media_type||'',amount:x.amount||0,effective_amount:x.effective_amount||0}}
function pcColAdd(name,x){name=(name||'').trim().slice(0,40);if(!name||!x.claim_id)return false;const o=pcColGet();const l=o[name]||(o[name]=[]);if(!l.some(z=>z.claim_id===x.claim_id)){l.push(pcSnap(x));if(l.length>500)l.shift()}pcColSet(o);pcColCount();return true}
function pcColCount(){const o=pcColGet(),n=Object.values(o).reduce((a,l)=>a+l.length,0);const c=$('pccoln');if(c)c.textContent=n?'· '+n:''}
function pcColPicker(x,into){const o=pcColGet(),names=Object.keys(o);const box=el('div','pcgc');box.appendChild(el('div','sm',T0('Zu Sammlung hinzufügen')));
 const row=el('div','inl');row.style.cssText='gap:6px;margin-top:6px;flex-wrap:wrap';const sel=document.createElement('select');
 names.forEach(n=>{const op=el('option','',n);op.value=n;sel.appendChild(op)});const nw=el('option','',T0('Neue Sammlung …'));nw.value='\u0000new';sel.appendChild(nw);
 const inp=document.createElement('input');inp.maxLength=40;inp.placeholder=T0('Name der Sammlung');inp.style.display=names.length?'none':'';sel.onchange=()=>{inp.style.display=sel.value==='\u0000new'?'':'none'};if(!names.length)sel.value='\u0000new';
 const go=el('button','alt',T0('Hinzufügen'));const msg=el('span','sm mut');
 go.onclick=()=>{const nm=sel.value==='\u0000new'?inp.value:sel.value;if(!nm.trim()){msg.textContent=T0('Bitte einen Namen eingeben');return}msg.textContent=pcColAdd(nm,x)?'✓ '+T0('Gespeichert in')+' „'+nm.trim().slice(0,40)+'“':T0('Nicht möglich')};
 row.appendChild(sel);row.appendChild(inp);row.appendChild(go);box.appendChild(row);box.appendChild(msg);if(into.parentNode)into.after(box);else into.appendChild(box)}
function pcColRender(){const box=$('pccol');box.textContent='';const o=pcColGet(),names=Object.keys(o);pcColCount();
 const top=el('div','sm mut',names.length?T0('Deine Sammlungen liegen nur in diesem Browser. Zum Teilen kopierst du die Links.'):T0('Noch keine Sammlung. Öffne eine Datei und wähle „Zu Sammlung“.'));top.style.margin='10px 0 6px';box.appendChild(top);
 names.forEach(nm=>{const l=o[nm],c=el('div','pccol');c.appendChild(el('h3','',nm+'  ·  '+l.length));
  const h=el('div','pch');
  const cp=el('button','alt',T0('Links kopieren'));cp.onclick=async()=>{const t=l.filter(z=>z.name&&z.claim_id).map(z=>'lbry://'+z.name+'#'+z.claim_id).join('\n');try{await navigator.clipboard.writeText('# '+nm+'\n'+t);cp.textContent=T0('Kopiert')+' ✓'}catch(e){cp.textContent=T0('Nicht kopiert')}};h.appendChild(cp);
  const dl=el('button','alt',T0('Sammlung löschen'));dl.onclick=()=>{if(dl.dataset.s!=='1'){dl.dataset.s='1';dl.textContent=T0('Wirklich löschen?');return}const q=pcColGet();delete q[nm];pcColSet(q);pcColRender()};h.appendChild(dl);c.appendChild(h);
  l.forEach(z=>{const w=el('div');w.appendChild(pcTile(z,'other'));const rm=el('button','alt',T0('Entfernen'));rm.style.cssText='padding:3px 10px;font-size:12px;margin:0 0 8px';rm.onclick=()=>{const q=pcColGet();q[nm]=(q[nm]||[]).filter(y=>y.claim_id!==z.claim_id);if(!q[nm].length)delete q[nm];pcColSet(q);pcColRender()};w.appendChild(rm);c.appendChild(w)});
  box.appendChild(c)});
 const imp=el('div','pcgc');imp.appendChild(el('div','sm',T0('Sammlung importieren')));const ta=document.createElement('textarea');ta.rows=4;ta.style.cssText='width:100%;margin-top:6px;padding:8px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);font:12px ui-monospace,monospace';ta.placeholder='# Meine Tools\nlbry://name#claimid';imp.appendChild(ta);
 const r=el('div','inl');r.style.cssText='gap:6px;margin-top:6px;align-items:center;flex-wrap:wrap';const gb=el('button','alt',T0('Importieren'));const im=el('span','sm mut');
 gb.onclick=async()=>{const lines=ta.value.split(/\r?\n/).map(z=>z.trim()).filter(Boolean);let nm=T0('Importiert'),n=0;gb.disabled=true;
  for(const ln of lines.slice(0,60)){if(ln[0]==='#'){nm=ln.replace(/^#+\s*/,'').slice(0,40)||nm;continue}if(!/^lbry:\/\//i.test(ln))continue;
   im.textContent=T0('lädt')+' … '+(n+1);try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent(ln))).json();const it=(j.items||[])[0];if(j.ok&&it&&it.claim_id&&it.kind!=='channel'){if(pcColAdd(nm,it))n++}}catch(e){}}
  gb.disabled=false;im.textContent=n+' '+T0('übernommen');ta.value='';pcColRender()};
 r.appendChild(gb);r.appendChild(im);imp.appendChild(r);box.appendChild(imp)}
/* ---- Neue Version erkennen (Claim hat dieselbe ID, aber einen neuen sd_hash) ---- */
const pcUpd={};let pcUpdBusy=0;
async function pcUpdCheck(nm,id,sd){const k=id,now=Date.now(),c=pcUpd[k];if(c&&now-c.t<1800000)return c.sd&&c.sd!==sd?c.item:null;
 if(pcUpdBusy>=2)return null;pcUpdBusy++;try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://'+nm+'#'+id))).json();const it=j.ok&&(j.items||[])[0];pcUpd[k]={t:now,sd:it&&it.sd_hash||'',item:it||null};return it&&it.sd_hash&&it.sd_hash!==sd?it:null}catch(e){pcUpd[k]={t:now,sd:'',item:null};return null}finally{pcUpdBusy--}}

/* ---- Bibliotheken (PC und Medien): alles Geladene, anbieten oder löschen ---- */
let pcMode='disc',mdMode='disc';
function pcModePaint(){document.querySelectorAll('#pcmode .fc').forEach(b=>b.classList.toggle('on',b.dataset.m===pcMode));$('pcdisc').hidden=pcMode!=='disc';$('pclib').hidden=pcMode!=='lib';$('pccol').hidden=pcMode!=='col';$('pcpro').hidden=pcMode!=='pro'}
function mdModePaint(){document.querySelectorAll('#mdmode .fc').forEach(b=>b.classList.toggle('on',b.dataset.m===mdMode));$('mddisc').hidden=mdMode!=='disc';$('mdlib').hidden=mdMode!=='lib'}
const LIBPC={tab:'pc',mode:()=>pcMode,box:'pclist',sum:'pcsum',vis:'pcvis',n:'pclibn',t:0,
 filter:x=>{const t=ftype(x.title||(metaMap[x.sd]||{}).t);return t==='doc'||t==='model'||t==='app'||t==='ai'},
 open:(x,title,m,name)=>pcOpen({sd_hash:x.sd,title:title,file_name:name,size:x.size,media_type:'',local:true,tags:[],description:'',channel_id:m.cid||'',url:m.ch?'@'+m.ch+'/':'',thumbnail:m.th||''}),
 empty:'Noch nichts geladen. Öffne unter „Entdecken“ eine Datei und tippe auf „Für andere bereithalten“.'};
const LIBMD={tab:'medien',mode:()=>mdMode,box:'mdlist',sum:'mdsum',vis:'mdvis',n:'mdlibn',t:0,
 filter:x=>{const n=x.title||(metaMap[x.sd]||{}).t||'';const t=ftype(n);return t==='image'||t==='audio'||(t==='doc'&&!/\.(stl|obj)$/i.test(n))},
 open:(x,title,m,name)=>{const t=ftype(name),it={sd_hash:x.sd,title:title,name:m.nm||'',claim_id:m.id,file_name:name,size:x.size,media_type:'',local:true,_calm:true,tags:[],description:'',channel_id:m.cid||'',url:m.ch?'@'+m.ch+'/':'',thumbnail:m.th||'',release_time:m.rt};
  if(t==='image'){const l=(window._mdLibImgs||[]).filter(z=>z.sd_hash);lbOpen(l.length?l:[it],Math.max(0,l.findIndex(z=>z.sd_hash===x.sd)));return}
  if(t==='audio'){play(x.sd,title,m.id,x.size,false);return}
  if(isTextItem(it)){readOpen(it);return}
  pcOpen(it)},
 empty:'Noch nichts geladen. Öffne unter „Entdecken“ ein Foto, Buch oder Lied.'};
async function libRun(cfg){clearTimeout(cfg.t);if(cfg.mode()!=='lib'||tabNow!==cfg.tab)return;
 let l=[];try{const j=await (await fetch('/api/streams')).json();if(Array.isArray(j))l=j}catch(e){}
 const mine=l.filter(cfg.filter);
 const box=$(cfg.box),sig=JSON.stringify(mine.map(x=>[x.sd,x.have,x.total,x.offer]));
 $(cfg.n).textContent=mine.length?'· '+mine.length:'';
 if(cfg===LIBMD)window._mdLibImgs=mine.filter(x=>ftype(x.title||(metaMap[x.sd]||{}).t)==='image'&&x.complete).map(x=>{const m=metaMap[x.sd]||{};return{sd_hash:x.sd,title:m.t||x.title,name:m.nm||'',claim_id:m.id,size:x.size,channel_id:m.cid||'',url:m.ch?'@'+m.ch+'/':'',thumbnail:m.th||''}});
 if(box._sig!==sig){box._sig=sig;box.textContent='';
  const tot=mine.reduce((a,x)=>a+(x.have&&x.total?x.size*x.have/x.total:x.size),0),off=mine.filter(x=>x.complete&&x.offer).length;
  const sm=$(cfg.sum);sm.textContent=mine.length?mine.length+' Dateien · '+fmt(tot)+' · '+off+' im Netz angeboten':'';
  if(off){const nb=el('button','alt','Alle nicht anbieten');nb.style.cssText='margin-left:8px;padding:3px 10px;font-size:12px';nb.onclick=async()=>{nb.disabled=true;for(const z of mine)if(z.offer)try{await fetch('/api/offer?sd='+z.sd+'&on=0',{method:'POST'})}catch(e){}box._sig='';libRun(cfg)};sm.appendChild(nb)}
  if(!mine.length)box.appendChild(el('div','sm mut',cfg.empty));
  mine.forEach(x=>box.appendChild(pcLibItem(x,cfg)))}
 $(cfg.vis).style.display=cur&&cur.visible===false?'':'none';
 cfg.t=setTimeout(()=>libRun(cfg),4000)}
function pcLib(){return libRun(LIBPC)}
function mdLib(){return libRun(LIBMD)}
function pcLibItem(x,cfg){cfg=cfg||LIBPC;const m=metaMap[x.sd]||{},name=x.title||m.t||'Datei',title=m.t||name,e=(fext(name)||'FILE'),t=ftype(name);
 const d=el('div','pct k-'+(t==='model'?'3d':t==='app'?'sw':t==='ai'?'ai':'o'));d.style.cursor='default';
 const pi=el('div','pci',e.slice(0,5));if(thumbs&&m.th&&thumbSrc(m.th)){const im=new Image();im.onload=()=>{pi.textContent='';pi.style.backgroundImage='url('+thumbSrc(m.th)+')';pi.classList.add('has')};im.src=thumbSrc(m.th)}d.appendChild(pi);
 const c=el('div','pcm');c.appendChild(el('div','tt',title));
 const pct=x.total?Math.round(100*x.have/x.total):0;
 {const l=el('div','pcs');l.style.cssText='display:flex;flex-wrap:wrap;align-items:center;gap:4px 8px';if(m.ch&&m.cid)l.appendChild(pcChanChip(m.cid,m.ch));l.appendChild(document.createTextNode([m.ch&&!m.cid?m.ch:'',fmt(x.size),x.complete?T0('komplett'):'lädt '+pct+' %'].filter(Boolean).join(' · ')));c.appendChild(l)}
 const st=el('div','pcs');st.style.marginTop='4px';st.style.color=x.complete&&x.offer?'var(--ac)':'var(--mut)';st.textContent=!x.complete?'Wird erst angeboten, wenn sie komplett ist':x.offer?'✓ Wird im Netz angeboten':'Nicht angeboten (nur für dich)';c.appendChild(st);
 const acts=el('div','acts');acts.style.cssText='display:flex;gap:6px;flex-wrap:wrap;margin-top:8px';
 if(x.complete&&m.id&&m.cid&&t!=='ai'&&t!=='model')relNewer(m.cid,m.id).then(q=>{if(!q||!d.isConnected)return;if(q.gone){const w=el('div','warn bad',T0('Der Kanal hat diese Version zurückgezogen.')+(q.gone.reason?' '+q.gone.reason:''));w.translate=false;w.style.cssText='margin-top:6px;padding:8px 10px;border-radius:10px;background:rgba(255,90,90,.13);font-size:12.5px;line-height:1.5';st.after(w)}const z=q.newer;if(!z)return;st.appendChild(el('span','pcupd',T0('Neue Version')+' '+z.r.version));const ub=el('button','alt',T0('Öffnen')+' '+z.r.version);ub.translate=false;ub.onclick=()=>pcOpen(z.x);acts.appendChild(ub)});
 if(x.complete&&m.id&&m.nm){pcUpdCheck(m.nm,m.id,x.sd).then(it=>{if(!it||!d.isConnected)return;const bd=el('span','pcupd',T0('Neue Version'));st.appendChild(bd);const ub=el('button','alt',T0('Neue Version laden'));ub.onclick=()=>{ub.disabled=true;ub.textContent=T0('lädt')+' …';try{metaPut(it)}catch(e){}start(it.sd_hash)};acts.appendChild(ub)})}
 if(x.complete){const o=el('button','alt',x.offer?'Nicht anbieten':'Anbieten');o.onclick=async()=>{o.disabled=true;try{await fetch('/api/offer?sd='+x.sd+'&on='+(x.offer?0:1),{method:'POST'})}catch(er){}$(cfg.box)._sig='';libRun(cfg)};acts.appendChild(o);
  const ob=el('button','alt','Öffnen');ob.onclick=()=>cfg.open(x,title,m,name);acts.appendChild(ob)}
 else{const nb=el('button','alt','Nachladen');nb.onclick=()=>{start(x.sd);nb.disabled=true};acts.appendChild(nb)}
 const dl=el('button','alt','Löschen');dl.onclick=async()=>{await delStreams([x.sd],title);$(cfg.box)._sig='';libRun(cfg)};acts.appendChild(dl);
 c.appendChild(acts);d.appendChild(c);return d}
document.querySelectorAll('#pcmode .fc').forEach(b=>b.onclick=()=>{pcMode=b.dataset.m;pcModePaint();if(pcMode==='lib'){$('pclist')._sig='';pcLib()}if(pcMode==='col')pcColRender();if(pcMode==='pro')proRender()});
document.querySelectorAll('#pckinds button').forEach(b=>b.onclick=()=>{if(pcs.kind===b.dataset.k)return;pcs.kind=b.dataset.k;pcs.tags='';pcs.flt='';$('pctags').value='';try{localStorage.setItem('pckind',pcs.kind)}catch(e){}pcPaint();pcLoad(false)});
document.querySelectorAll('#pcord .fc').forEach(b=>b.onclick=()=>{pcs.order=b.dataset.o;pcPaint();pcLoad(false)});
$('pcsize').onchange=e=>{pcs.size=e.target.value;pcLoad(false)};
$('pcgo').onclick=()=>{pcs.flt='';pcs.tags=$('pctags').value.trim().toLowerCase().split(/[\s,;]+/).filter(Boolean).slice(0,6).join(', ');$('pctags').blur();pcPaint();pcLoad(false)};
$('pctags').onkeydown=e=>{if(e.key==='Enter')$('pcgo').click()};$('pcmore').onclick=()=>pcLoad(true);$('pcup').onclick=()=>{crUp();window.scrollTo(0,0)};
document.querySelectorAll('#discord .fc').forEach(b=>b.onclick=()=>{disc.order=b.dataset.o;discSave();discPaint();discLoad(false)});
$('discdays').onchange=()=>{disc.days=parseInt($('discdays').value)||0;discSave()};
{let hs=true;try{hs=localStorage.getItem('discseen')!=='0'}catch(e){}disc.hideSeen=hs;$('discseen').checked=hs;$('discseenl').classList.toggle('on',hs)}
$('discseen').onchange=()=>{disc.hideSeen=$('discseen').checked;$('discseenl').classList.toggle('on',disc.hideSeen);try{localStorage.setItem('discseen',disc.hideSeen?'1':'0')}catch(e){}discLoad(false)};
function discLpPaint(){const c=discLangCode();$('disclp').value=disc.lp;$('disclpn').textContent=c?(disc.lang?'Es werden nur Videos mit dieser Sprachangabe gezeigt.':'Videos in dieser Sprache kommen zuerst, danach alle anderen.')+' (Die Sprache stellen die Veröffentlicher selbst ein, manche Videos haben keine Angabe.)':'Es werden Videos in allen Sprachen gezeigt.'}
$('disclp').onchange=()=>{disc.lp=$('disclp').value;discSave();discLpPaint();discPaint();discLoad(false)};
discLpPaint();
$('disclang').onchange=()=>{disc.lang=$('disclang').checked;$('disclangl').classList.toggle('on',disc.lang);discSave();discLpPaint();discPaint()};
let fSig='';const fSigNow=()=>[disc.len,disc.lang,disc.days].join('|');
function fOpen(){fSig=fSigNow();$('fdlg').hidden=false}
function fClose(){$('fdlg').hidden=true;if(fSig!==fSigNow()){discSave();discLoad(false)}}
$('fbtn').onclick=fOpen;$('fclose').onclick=fClose;$('fok').onclick=fClose;$('fdlg').onclick=e=>{if(e.target===$('fdlg'))fClose()};
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&!$('fdlg').hidden)fClose()});
document.querySelectorAll('#flen .fc').forEach(b=>b.onclick=()=>{disc.len=b.dataset.l;discSave();discPaint()});
$('freset').onclick=()=>{disc.len='';disc.lang=false;disc.lp='auto';disc.days=30;discSave();discLpPaint();discPaint()};
$('discgo').onclick=()=>{const v=$('disctags').value.trim();sdropHide();if(v){$('disctags').value='';$('disctags').blur();tickAct();doSearch(v);return}disc.tags=tagList().join(', ');discSave();tickPaint();discLoad(false)};
$('disctags').onkeydown=e=>{if(e.key==='Enter')$('discgo').click()};
$('rgo').onclick=()=>{const v=$('rq').value.trim();if(v){$('rq').blur();doSearch(v)}};$('rq').onkeydown=e=>{if(e.key==='Enter')$('rgo').click()};
/* Themen-Chips unter der Suchleiste */
const TOPICS=['krypto','politik','gaming','musik','natur','geschichte','technik','dokus','humor','gesundheit','kochen','sport','wissenschaft'];
function topicQ(s,c){const M={krypto:'crypto',politik:'politics',gaming:'gaming',musik:'music',natur:'nature',geschichte:'history',technik:'technology',dokus:'documentary',humor:'humor',gesundheit:'health',kochen:'cooking',sport:'sports',wissenschaft:'science'};const l=String(s).split(/[,;]+/).map(x=>x.trim().toLowerCase()).filter(Boolean);if(!l.length)return s;const en=l.map(x=>M[x]||x);if(c==='en')return en.join(', ');if(c==='de')return l.join(', ');const both=l.concat(en.filter(x=>!l.includes(x)));return (both.length<=5?both:(LANG==='en'?en:l)).join(', ')}
function topicLabel(x){const E={krypto:'Crypto',politik:'Politics',gaming:'Gaming',musik:'Music',natur:'Nature',geschichte:'History',technik:'Tech',dokus:'Docs',humor:'Humor',gesundheit:'Health',kochen:'Cooking',sport:'Sports',wissenschaft:'Science'};return LANG==='en'&&E[x]?E[x]:x[0].toUpperCase()+x.slice(1)}
function tagList(){return (disc.tags||'').split(/[,;]+/).map(x=>x.trim().toLowerCase()).filter(Boolean)}
disc.tags=(disc.tags||'').split(/[,;]+/).map(x=>x.trim().toLowerCase()).filter(x=>TOPICS.includes(x)).join(', ');
function tickPaint(){const l=tagList();document.querySelectorAll('#trk .tc').forEach(c=>c.classList.toggle('on',l.includes(c.dataset.t)));tickAct()}
function tickAct(){const w=$('disctags').closest('.sin');w.classList.toggle('act',!!$('disctags').value.trim())}
(function(){const t=$('trk');
 TOPICS.forEach(x=>{const b=document.createElement('span');b.setAttribute('role','button');b.tabIndex=0;b.className='tc';b.dataset.t=x;b.textContent=topicLabel(x);
  b.onclick=()=>{let l=tagList();l=l.includes(x)?l.filter(y=>y!==x):l.concat(x);disc.tags=l.join(', ');discSave();tickPaint();discLoad(false)};t.appendChild(b)});
 $('sbar').querySelector('.sico').addEventListener('click',()=>$('disctags').focus());$('disctags').addEventListener('focus',tickAct);$('disctags').addEventListener('blur',tickAct);$('disctags').addEventListener('input',tickAct)})();
/* Live-Vorschläge unter der Leiste */
let sdT=0,sdN=0;const sdrop=$('sdrop');
function sdropHide(){clearTimeout(sdT);sdrop.hidden=true;sdrop.textContent="";sdN++}
function sdGroup(t){return el('div','g',t)}
function sdItem(av,title,sub,fn){const d=el('div','it');d.appendChild(av);const b=el('div');b.appendChild(el('b',null,title));if(sub)b.appendChild(el('small',null,sub));d.appendChild(b);d.onclick=()=>{sdropHide();$('disctags').value='';$('disctags').blur();tickAct();fn()};return d}
function sdIcon(t){const a=el('div','av',t);a.style.background='var(--soft)';a.style.color='var(--ac)';return a}
async function sdLive(v){
 const n=++sdN;
 if(/^lbry:\/\//i.test(v)){sdrop.textContent='';sdrop.appendChild(sdGroup('Direkt'));sdrop.appendChild(sdItem(sdIcon('↗'),'Link öffnen',v,()=>doSearch(v,'resolve')));sdrop.hidden=false;return}
 const get=t=>fetch('/api/search?type='+t+'&q='+encodeURIComponent(v)).then(r=>r.json()).catch(()=>null);
 const [ch,vi]=await Promise.all([get('channel'),get('stream')]);
 if(n!==sdN||!$('disctags').value.trim())return;
 sdrop.textContent='';
 const cs=((ch&&ch.items)||[]).filter(x=>x.claim_id).slice(0,3),vs=((vi&&vi.items)||[]).filter(x=>x.claim_id&&!isHidden(x)).slice(0,3);
 if(cs.length){sdrop.appendChild(sdGroup('Kanäle'));cs.forEach(x=>{const nm=cleanName(x.name);const a=avatar(x.name,'av',x.claim_id,x.thumbnail);a.style.width=a.style.height='30px';a.style.flex='none';
  sdrop.appendChild(sdItem(a,x.title||nm,(x.url||x.name)+(x.videos?' · '+x.videos+' '+T0('Beiträge'):''),()=>{showTab('suchen');window.scrollTo(0,0);$('chead').textContent='Kanal';loadChannel(x.claim_id,0,x.url||x.name)}))})}
 if(vs.length){sdrop.appendChild(sdGroup('Videos'));vs.forEach(x=>{const t=el('div','th');if(x.thumbnail){t.style.cssText='width:52px;height:30px;border-radius:7px;flex:none;background:var(--soft) center/cover url('+JSON.stringify(x.thumbnail)+')'}
  const cn=chanOfUrl(x.url);sdrop.appendChild(sdItem(t,x.title||x.name,cn,()=>{if(x.sd_hash)watch(x);else doSearch(v,'stream')}))})}
 sdrop.appendChild(sdGroup('Direkt'));sdrop.appendChild(sdItem(sdIcon('↵'),'Nach „'+v+'“ suchen','alle Treffer anzeigen',()=>doSearch(v)));
 sdrop.hidden=false}
$('disctags').addEventListener('input',()=>{clearTimeout(sdT);const v=$('disctags').value.trim();if(v.length<2){sdropHide();return}sdT=setTimeout(()=>sdLive(v),380)});
$('disctags').addEventListener('keydown',e=>{if(e.key==='Escape')sdropHide()});
$('disctags').addEventListener('blur',()=>setTimeout(sdropHide,220));
sdrop.addEventListener('pointerdown',e=>e.preventDefault());
$('discmore').onclick=()=>discLoad(true);
function setFeedMode(m,store){
 if(loOn()&&m==='abos')m='disc';feedMode=m;if(store){try{localStorage.setItem('feedmode',m)}catch(e){}}
 $('feedabos').style.display=m==='abos'?'':'none';$('feeddisc').style.display=m==='disc'?'':'none';$('feedresume').style.display=m==='resume'?'':'none';
 document.querySelectorAll('#feedmode .fc').forEach(b=>b.classList.toggle('on',b.dataset.m===m));
 if(m==='disc'){discPaint();if(!disc.items.length&&!disc.busy)discLoad(false)}else if(m==='resume'){resPaint()}else if(!feedItems.length&&!feedBusy)loadFeed()}
document.querySelectorAll('#feedmode .fc').forEach(b=>b.onclick=()=>setFeedMode(b.dataset.m,true));

let modeInit=false;
var subSzT=0;
async function subSizes(ids){clearTimeout(subSzT);if(!ids.length||GUEST)return;let j=null;try{j=await (await fetch('/api/chansize?ids='+ids.join(',')+'&want=1')).json()}catch(e){}
 if(j&&j.ok){let open=0;const en=LANG==='en';ids.forEach(id=>{const r=j.sizes[id],e=document.querySelector('[data-szid="'+id+'"]');if(!r||!e)return;const lb=(typeof CHT!=='undefined'&&CHT[id]&&CHT[id].total)?chLabel(id):'Beiträge',lbe=({Videos:'videos',Artikel:'articles','Beiträge':'posts'})[lb]||'posts';if(r.upd){window.SUBSZ=window.SUBSZ||{};SUBSZ[id]=r;e.textContent=(r.local>0?(en?'on your node ':'bei dir ')+chSzFmt(r.local)+(en?' of ':' von '):'')+(r.approx?'≈ ':'')+chSzFmt(r.bytes)+' · '+r.cnt.toLocaleString(en?'en':'de')+' '+(en?lbe:lb)+(r.counting?(en?' · updating …':' · aktualisiere …'):'');if(r.counting)open++;{const bar=document.querySelector('[data-szbar="'+id+'"] i');if(bar)bar.style.width=(r.bytes>0?Math.min(100,Math.max(r.local>0?2:0,r.local*100/r.bytes)):0)+'%'}}else{open++;e.textContent=(r.part&&r.part.cnt)?(en?'counting: ':'zähle: ')+r.part.cnt.toLocaleString(en?'en':'de')+(en?' '+lbe+' so far':' '+lb+' bisher'):(en?'waiting to be counted':'wartet auf Zählung')}});
  if(open&&document.querySelector('[data-szid]'))subSzT=setTimeout(()=>subSizes(ids),6000)}}
/* Startseite, Reiter "Weiterschauen": angefangene, nicht zu Ende gesehene Videos. Quelle ist nur der Speicher dieses Geraets (lib:seen). */
function resItems(){const lib={};try{(allStreams||[]).forEach(x=>{lib[x.sd]=x})}catch(e){}
 const out=[];let hidden=0;Object.entries(seenMap).forEach(([sd,s])=>{if(!s||!(s.d>0)||seenState(sd)!=='part')return;let ti=s.ti||'',id=s.id||'',th=s.th||'',ch=s.ch||'';const x=lib[sd];if(x){const m=metaOf(x);ti=ti||m.t||x.title||'';id=id||m.id||'';th=th||m.th||'';ch=ch||m.ch||''}if(!ti){hidden++;return}out.push({sd,s,ti,id,th,ch})});
 out.sort((a,b)=>b.s.t-a.s.t);return{list:out.slice(0,60),hidden}}
function resPaint(){const g=$('resgrid'),msg=$('resmsg');if(!g)return;g.textContent='';const R=resItems();
 msg.textContent=R.list.length?'':T0('Nichts zum Weiterschauen. Videos, die du nicht zu Ende gesehen hast, erscheinen hier.');
 R.list.forEach(it=>{const s=it.s;const c=el('div','rc');c.style.cssText='width:auto;position:relative';const th=el('div','rth');th.style.height='112px';const u=(typeof thumbs!=='undefined'&&thumbs&&it.th&&thumbSrc(it.th))||posterGet(it.sd);if(u)th.style.backgroundImage='url("'+u+'")';const left=Math.max(1,Math.round((s.d-s.p)/60));th.appendChild(el('span',null,'noch '+left+' Min'));const bar=el('b');bar.style.width=Math.min(100,100*s.p/s.d)+'%';th.appendChild(bar);c.appendChild(th);c.appendChild(el('div','rt',it.ti));if(it.ch){const ch=el('div','mut',it.ch);ch.style.cssText='font-size:12px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap';c.appendChild(ch)}
  const x=el('button','alt','✕');x.type='button';x.title=T0('Aus der Liste entfernen');x.setAttribute('aria-label',T0('Aus der Liste entfernen'));x.style.cssText='position:absolute;top:4px;right:4px;padding:0 7px;font-size:12px;line-height:20px;border-radius:99px;opacity:.85';x.onclick=e=>{e.stopPropagation();delete seenMap[it.sd];seenSave();resPaint()};c.appendChild(x);
  c.onclick=()=>{resumeSd=it.sd;resumeT=s.p;play(it.sd,it.ti,it.id)};g.appendChild(c)});
 if(R.hidden){const n=el('div','mut',T0('Ältere Einträge ohne Titel werden nicht angezeigt')+' ('+R.hidden+'). '+T0('Neue erscheinen mit Titel.'));n.style.cssText='font-size:12px;margin-top:8px;grid-column:1/-1';g.appendChild(n)}}
let subsLast=null;
function showSubs(j){
 subsLast=j;subList=j.subs||[];subsKnown=true;subIds=new Set(subList.map(x=>x.id));wiz.s=subList.length>0;
 /* nur neu zeichnen, wenn sich wirklich etwas geändert hat: sonst blinken Kanalbilder und Abo-Leiste bei jedem Abruf (alle 8 s) */
 {const sg=JSON.stringify(subList.map(x=>[x.id,x.name]))+document.documentElement.lang;if(sg!==chipSig){chipSig=sg;renderChips()}}
 renderWiz();
 if(!modeInit){modeInit=true;setFeedMode(feedMode||(subList.length?'abos':'disc'),false)}
 else if(!feedAt&&!feedBusy&&tabNow==='abos'&&feedMode==='abos')loadFeed();
 const box=$('subs');
 subTools(j);const bsg=JSON.stringify([j.subs,j.busy,j.status,Math.floor((j.now||0)/60),document.documentElement.lang,subSt(),[...pnChans],SUBLIVE,SUBGRP(),subSort==='size'||subSort==='mine'?Object.keys(window.SUBSZ||{}).length:0]);
 if(!box.offsetParent){subBoxSig='';$('submsg').textContent=j.busy?(j.status||'prüfe …'):'';return}
 if(bsg===subBoxSig&&box.childElementCount){$('submsg').textContent=j.busy?(j.status||'prüfe …'):'';return}
 subBoxSig=bsg;box.textContent='';
 if(!j.subs.length){box.textContent='Noch keine Abos.'}
 subOrder(j.subs).forEach(x=>{
  const d=el('div','subcard sc2');const nm0=cleanName(x.name)||x.name||x.id.slice(0,8);
  const open=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(x.id,0,x.name||x.id.slice(0,8))};
  const hd=el('div','shd');hd.onclick=open;hd.appendChild(avatar(nm0,'av',x.id));
  const tx=el('div');tx.style.minWidth='0';tx.style.flex='1';
  const l1=el('div','sl1');l1.appendChild(el('span','t',nm0));
  if(x.last_new>0)l1.appendChild(el('span','sbadge',x.last_new+' '+T0('neu')));
  if(SUBLIVE[x.id])l1.appendChild(el('span','slive','● Live'));
  tx.appendChild(l1);
  {const sz=el('div','sm mut');sz.dataset.szid=x.id;sz.style.minHeight='1.4em';tx.appendChild(sz)}
  {const br=el('div','sbar');br.dataset.szbar=x.id;br.appendChild(document.createElement('i'));tx.appendChild(br);const r=window.SUBSZ&&SUBSZ[x.id];if(r&&r.bytes>0)br.firstChild.style.width=Math.min(100,Math.max(r.local>0?2:0,r.local*100/r.bytes))+'%'}
  const rule=subRuleOf(x),g=SUBGRP()[x.id];
  tx.appendChild(el('div','sm mut sl3',[T0(rule==='all'?'Alles sichern':rule==='new'?'Neue behalten':'Nur ansehen'),g?g:'',(x.last_check?T0('geprüft')+' '+ago(j.now-x.last_check):T0('noch nicht geprüft'))].filter(Boolean).join(' · ')));
  hd.appendChild(tx);
  const mb=el('button','alt sdots','⋯');mb.title='Mehr';mb.setAttribute('aria-label','Mehr');
  mb.onclick=e=>{e.stopPropagation();openMenu(mb,[
   [T0('Videos ansehen'),open],
   ...(GUEST?[]:[[T0('Unterstützen'),()=>tipOpen('',x.id,nm0,'support')]]),
   [(rule==='view'?'✓ ':'○ ')+T0('Nur ansehen'),()=>subRuleSet(x,'view',j)],
   [(rule==='new'?'✓ ':'○ ')+T0('Neue behalten'),()=>subRuleSet(x,'new',j)],
   [(rule==='all'?'✓ ':'○ ')+T0('Alles sichern'),()=>subRuleSet(x,'all',j)],
   [(x.announce?'✓ ':'○ ')+T0('Im Netz anbieten'),()=>{x.announce=!x.announce;subSet(x.id,'announce',x.announce);showSubs(j)}],
   [T0('Gruppe')+(g?': '+g:'')+' …',()=>subGroupAsk(x,j,mb)],
   [T0('Abo entfernen'),async()=>{showSubs(await (await fetch('/api/subs/del?id='+x.id,{method:'POST'})).json())},'d']])};
  hd.appendChild(mb);d.appendChild(hd);box.appendChild(d)});

 $('submsg').textContent=j.busy?(j.status||'prüfe …'):'';
 subSizes((j.subs||[]).map(x=>x.id));
}
/* ABOS-V2: Sortieren, Filtern, Gruppen, Regel pro Abo, Live-Punkt */
var SUBLIVE={};
let subSort=lsGet('subsort','new'),subFlt=lsGet('subflt','all'),subGrpSel=lsGet('subgrpsel','');
function subSt(){return [subSort,subFlt,subGrpSel]}
function SUBGRP(){try{return JSON.parse(localStorage.getItem('subgroups')||'{}')||{}}catch(e){return{}}}
/*„Alles sichern“ merkt sich der Node selbst (67b-sichern.js), die anderen beiden stehen im Abo*/
function subRuleOf(x){return pnChans.has(x.id)?'all':x.auto?'new':'view'}
async function subRuleSet(x,r,j){
 if(r==='all'){if(!pnChans.has(x.id))pnChan(x.id,x.name||'',()=>subRuleSet(x,'all+',j));return}
 if(r!=='all+'&&pnChans.has(x.id)&&!await pnChanDel(x.id))return;
 x.auto=r!=='view';await subSet(x.id,'auto',x.auto);
 showSubs(j)}
function subGroupAsk(x,j,anchor){
 const o=SUBGRP(),names=[...new Set(Object.values(o))].sort();
 const sv=()=>{try{localStorage.setItem('subgroups',JSON.stringify(o))}catch(e){}showSubs(j)};
 const it=names.map(n=>[(o[x.id]===n?'✓ ':'○ ')+n,()=>{o[x.id]=n;sv()}]);
 it.push([T0('Neue Gruppe …'),()=>{const n=(prompt(T0('Name der Gruppe'),'')||'').trim().slice(0,24);if(!n)return;o[x.id]=n;sv()}]);
 if(o[x.id])it.push([T0('Aus Gruppe entfernen'),()=>{delete o[x.id];sv()},'d']);
 setTimeout(()=>openMenu(anchor||document.body,it),30)}
function subOrder(list){
 const g=SUBGRP(),sz=window.SUBSZ||{};let a=list.slice();
 if(subFlt==='new')a=a.filter(x=>x.last_new>0);
 if(subGrpSel)a=a.filter(x=>g[x.id]===subGrpSel);
 const nm=x=>(cleanName(x.name)||x.name||'').toLowerCase();
 const cmp={new:(p,q)=>(q.last_new-p.last_new)||nm(p).localeCompare(nm(q)),az:(p,q)=>nm(p).localeCompare(nm(q)),
  size:(p,q)=>((sz[q.id]&&sz[q.id].bytes)||0)-((sz[p.id]&&sz[p.id].bytes)||0),mine:(p,q)=>((sz[q.id]&&sz[q.id].local)||0)-((sz[p.id]&&sz[p.id].local)||0)};
 return a.sort(cmp[subSort]||cmp.new)}
function subTools(j){
 let tb=$('subtools');if(!tb){tb=el('div','subtools');tb.id='subtools';$('subs').parentNode.insertBefore(tb,$('subs'))}
 const g=SUBGRP(),names=[...new Set(Object.values(g))].sort();
 const nn=j.subs.filter(x=>x.last_new>0).length;
 const sg=JSON.stringify([subSt(),names,nn,document.documentElement.lang]);if(tb._sg===sg)return;tb._sg=sg;tb.textContent='';
 const SN={new:'Neu zuerst',az:'A–Z',size:'Größe',mine:'Auf deinem Node'};
 const sb=el('button','fc','↕ '+T0(SN[subSort]||SN.new));sb.type='button';
 sb.onclick=e=>{e.stopPropagation();openMenu(sb,Object.keys(SN).map(k=>[(subSort===k?'✓ ':'○ ')+T0(SN[k]),()=>{subSort=k;lsSet('subsort',k);subBoxSig='';showSubs(j)}]))};
 tb.appendChild(sb);
 const nb=el('button','fc'+(subFlt==='new'?' on':''),T0('Nur Neues')+(nn?' ('+nn+')':''));nb.type='button';
 nb.onclick=()=>{subFlt=subFlt==='new'?'all':'new';lsSet('subflt',subFlt);subBoxSig='';showSubs(j)};tb.appendChild(nb);
 names.forEach(n=>{const b=el('button','fc'+(subGrpSel===n?' on':''),n);b.type='button';b.onclick=()=>{subGrpSel=subGrpSel===n?'':n;lsSet('subgrpsel',subGrpSel);subBoxSig='';showSubs(j)};tb.appendChild(b)})}
async function subLiveCheck(){
 if(GUEST||document.visibilityState!=='visible'||!$('subs')||!$('subs').offsetParent)return;
 const ids=(subList||[]).map(x=>x.id).slice(0,25);let ch=false;
 for(const id of ids){try{const k=await (await fetch('/api/live?id='+id)).json();const v=!!(k&&k.ok&&k.live);if(!!SUBLIVE[id]!==v){SUBLIVE[id]=v;ch=true}}catch(e){}}
 if(ch){subBoxSig='';loadSubs()}}
setTimeout(subLiveCheck,6000);setInterval(subLiveCheck,300000);
async function subSet(id,k,v){try{await fetch('/api/subs/set?id='+id+'&'+k+'='+(v?1:0),{method:'POST'})}catch(e){}}
async function loadSubs(){try{const j=await (await fetch('/api/subs')).json();showSubs(j);if(!GUEST&&await pnChanLoad(60000))showSubs(j)}catch(e){}}
$('subchk').onclick=async()=>{try{showSubs(await (await fetch('/api/subs/check',{method:'POST'})).json())}catch(e){}};

function lbcS(n){const v=n/1e8;return (v>=1000?Math.round(v).toLocaleString(LOC):v.toLocaleString(LOC,{maximumFractionDigits:8}))+' LBC'}
function lbc(n){const s=n<0?'-':'';n=Math.abs(n);return s+Math.floor(n/1e8)+'.'+String(n%1e8).padStart(8,'0')+' LBC'}

// ---- Explorer-Links und Adress-Ansicht
let wExplorer='https://explorer.lbry.com';
function txLink(txid,short){const a=el('a',null,short?txid.slice(0,10)+'…'+txid.slice(-6):txid);a.href=wExplorer+'/tx/'+encodeURIComponent(txid);a.target='_blank';a.rel='noopener noreferrer';a.title='Im Explorer öffnen';return a}
/*Art einer Zahlung, der Node nennt sie auf Deutsch*/
const payKind=k=>LANG==='de'?k:({Empfangen:'Received',Gesendet:'Sent',Verkauf:'Sale',Kauf:'Purchase',Trinkgeld:'Tip','Zurückgeholt':'Taken back',Intern:'Internal','Claim-Update':'Claim update'}[k]||k);
function histRows(items,b){
 if(!items.length){b.appendChild(el('div','mut sm','Noch keine Zahlungen.'));return}
 items.forEach(x=>{const d=el('div','stream');
  /*Trinkgeld gehört dir schon, ist aber noch am Eintrag gebunden. Zum freien Guthaben zählt es erst, wenn du es zurückholst*/
  const top=el('div','sm');top.appendChild(el('b',null,payKind(x.kind)));top.appendChild(el('span',null,' '+(x.tip?'+'+lbc(x.tip):(x.net>0?'+':'')+lbc(x.net))));
  if(x.fee!==null&&x.net<0)top.appendChild(el('span','mut',' · Gebühr '+lbc(x.fee)));if(x.tip)top.appendChild(el('span','mut',' · '+T0('noch am Eintrag gebunden')));d.appendChild(top);
  if(x.name){const n=el('div','sm mut');n.appendChild(rawEl(x.name));d.appendChild(n)}
  const when=x.height<=0?'unbestätigt':(x.time?new Date(x.time*1000).toLocaleString()+' · ':'')+'Block '+x.height;
  d.appendChild(el('div','sm mut',when));
  if(x.height>0){const pr={ok:['✓ Beweis geprüft, '+x.conf+' Bestätigungen',''],fail:['⚠ Beweis passt NICHT zum Block – dieser Eintrag ist nicht vertrauenswürdig','color:#c0392b;font-weight:600'],nohdr:['Header werden noch geladen, noch nicht geprüft','opacity:.7'],none:['kein Beweis vom Server, ungeprüft','opacity:.7']}[x.proof]||['',''];
   if(pr[0]){const e=el('div','sm',pr[0]);e.style.cssText=pr[1];d.appendChild(e)}}
  const q=el('div','sm');q.style.cssText='word-break:break-all;font-size:11px';q.appendChild(txLink(x.txid));d.appendChild(q);b.appendChild(d)});
}
async function addrGo(a){
 const box=$('wres'),wm=$('wmsg');box.textContent='';wm.textContent='frage Server …';$('wgo').disabled=true;
 try{const j=await (await fetch('/api/wallet/address?addr='+encodeURIComponent(a))).json();
  if(!j.ok){wm.textContent=j.error||'Fehler';return}
  wm.textContent='';
  const t=el('div','tile');t.appendChild(el('b',null,lbc(j.confirmed)));t.appendChild(el('span',null,'Guthaben'+(j.unconfirmed?' (unbestätigt '+lbc(j.unconfirmed)+')':'')));box.appendChild(t);
  const r=el('div','sm');r.style.cssText='margin-top:8px;font-family:ui-monospace,monospace;word-break:break-all';const al=el('a',null,j.address);al.href=wExplorer+'/address/'+encodeURIComponent(j.address);al.target='_blank';al.rel='noopener noreferrer';r.appendChild(al);box.appendChild(r);
  const h=el('div');h.style.marginTop='8px';histRows(j.items,h);box.appendChild(h);
  box.appendChild(el('div','sm mut','Claims auf dieser Adresse und deren LBC werden hier nicht gezählt.'));
 }catch(e){wm.textContent='nicht erreichbar'}finally{$('wgo').disabled=false}
}
/*Das eigene Guthaben sieht der Node von selbst wieder nach, solange die Seite offen ist: Eine Einzahlung muss erscheinen, ohne dass man neu lädt.
Jede Abfrage geht an einen öffentlichen Server, bei vielen Adressen deshalb seltener*/
let wNext=Infinity,wSeen='',wNews=false;
/*Der klassische Look zeigt das Guthaben auf jeder Seite, dort reicht es seltener*/
function walTick(){if(document.hidden||Date.now()<PQ||!wXpub||wXpub!==wShownXpub)return;if(Date.now()>=wNext+(tabNow==='wallet'||wNews?0:document.documentElement.classList.contains('kl')?27e4:Infinity))walletGo(wXpub,'wbal','whmsg',true)}
setInterval(walTick,3000);
async function walletGo(xin,boxid,msgid,still){
 const x=(xin||$('wx').value).trim(),own=boxid==='wbal';const box=$(boxid||'wres');if(!still)box.textContent='';const wm=$(msgid||'wmsg');
 if(!xin&&x&&!/^xpub/i.test(x)){try{localStorage.removeItem('xpub')}catch(e){}return addrGo(x)}
 if(!/^xpub[1-9A-HJ-NP-Za-km-z]{100,120}$/.test(x)){wm.textContent='Das sieht weder nach Adresse noch nach xpub aus (xpub beginnt mit „xpub“).';return}
 if(!still){wm.textContent='frage Server … (kann eine halbe Minute dauern)';$('wgo').disabled=true}
 let warte=30;if(own){wNext=Infinity;wNews=false}
 try{const j=await (await fetch('/api/wallet/view?xpub='+encodeURIComponent(x))).json();
  if(own&&x!==wXpub)return;/*inzwischen auf ein anderes Wallet umgeschaltet*/
  if(!j.ok){wm.textContent=j.error||'Fehler';return}
  wm.textContent='';
  if(own){warte=Math.min(600,Math.max(30,j.scanned/4));const s=JSON.stringify([x,j.confirmed,j.unconfirmed,j.next_receive,j.addresses]);if(still&&s===wSeen)return;wSeen=s;if(still)loadHist('still')}
  box.textContent='';
  if(!xin)try{localStorage.setItem('xpub',x)}catch(e){}
  const t=el('div','tile');t.appendChild(el('b',null,lbc(j.confirmed)));t.appendChild(el('span',null,'Guthaben'+(j.unconfirmed?' (unbestätigt '+lbc(j.unconfirmed)+')':'')));box.appendChild(t);
  const r=el('div','sm');r.style.marginTop='8px';r.appendChild(el('div','mut','Nächste freie Empfangsadresse'));const a=el('div',null,j.next_receive);if(boxid==='wbal')recvPaint(j.next_receive);a.style.cssText='font-family:ui-monospace,monospace;word-break:break-all';r.appendChild(a);{const qh=el('div');r.appendChild(qh);qrPut(qh,j.next_receive)}const cb=el('button','alt','Adresse kopieren');cb.style.marginTop='6px';cb.onclick=async()=>{try{await navigator.clipboard.writeText(j.next_receive);cb.textContent='kopiert'}catch(e){cb.textContent='bitte von Hand markieren'}};r.appendChild(cb);box.appendChild(r);
  const h=el('div','sm mut',j.addresses.length+' benutzte Adressen, '+j.scanned+' geprüft, Server '+j.server);h.style.marginTop='8px';box.appendChild(h);
  const l=el('div','slist');j.addresses.forEach(x=>{const d=el('div','stream');d.appendChild(el('div','sm',(x.chain?'Wechselgeld ':'Empfang ')+x.index+' · '+lbc(x.confirmed)));const q=el('div','sm mut',x.address);q.style.wordBreak='break-all';d.appendChild(q);l.appendChild(d)});box.appendChild(l);
 }catch(e){wm.textContent='nicht erreichbar'}finally{if(own&&x===wXpub)wNext=Date.now()+warte*1000;if(!still)$('wgo').disabled=false}
}
$('wgo').onclick=()=>walletGo();
$('wforget').onclick=()=>{$('wx').value='';$('wres').textContent='';$('wmsg').textContent='';try{localStorage.removeItem('xpub')}catch(e){}};
try{const sx=localStorage.getItem('xpub');if(sx)$('wx').value=sx}catch(e){}

async function wpost(path,pw){const r=await fetch('/api/wallet/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(pw===undefined?{}:{pw:pw})});return r.json()}
let wShownXpub='';
function showWords(phrase,box){box.textContent='';phrase.split(' ').forEach((w,i)=>{const d=el('div',null,(i+1)+'. '+w);d.style.cssText='padding:6px 8px;background:var(--soft);border-radius:8px';box.appendChild(d)})}
/*Weiteres Wallet: dieselben Formulare wie beim ersten, das bisherige bleibt unberührt*/
let wMore=false;
function walMore(on){wMore=on;showTab('wallet');window.scrollTo(0,0);wstate()}
$('wmoreno').onclick=()=>{$('wrcancel').onclick();['wpw1','wpw2'].forEach(i=>{$(i).value=''});$('wcmsg').textContent='';walMore(false)};
async function wstate(){
 let j;try{j=await (await fetch('/api/wallet/state')).json()}catch(e){return}
 if(!j.ok)return;
 wiz.w=!!j.exists;renderWiz();
 const creating=$('wwords').style.display!=='none';
 const on=j.exists&&!creating&&!wMore;$('wnone').parentNode.classList.toggle('wadd',wMore);
 $('wnone').style.display=(!j.exists||wMore)&&!creating?'':'none';$('wmoreinfo').hidden=!(wMore&&j.exists&&!creating);$('wrshow').parentNode.style.display=on||creating||$('wrest').style.display!=='none'?'none':'';
 ['whave','wsec','wrecv','wsup','wsend','wrm','whist','wlist2'].forEach(i=>{$(i).style.display=on?'':'none'});{const a=$('wadr');if(a)a.hidden=!on||!$('wadrbox').childElementCount}
 if(!on)return;
 const st=$('wstate');st.textContent=j.unlocked?'entsperrt':'gesperrt';st.className='tag'+(j.unlocked?' p':'');
 $('wexp').textContent=j.unlocked?(j.expires>86400*365?'bleibt offen bis zum Neustart oder Sperren':'sperrt automatisch in '+Math.ceil(j.expires/60)+' Min.'):'';
 $('wunlock').style.display=j.unlocked?'none':'';$('wlock').style.display=j.unlocked?'':'none';$('wpw').style.display=j.unlocked?'none':'';
 if(!j.unlocked)$('wrevbox').style.display=$('wrevbox').style.display;
 if(j.explorer)wExplorer=j.explorer;
 walList();
 loadSpv();
 if(j.xpub&&j.xpub!==wShownXpub){wShownXpub=j.xpub;wXpub=j.xpub;walletGo(j.xpub,'wbal','whmsg');loadHist()}
}
$('wcreate').onclick=async()=>{
 const a=$('wpw1').value,b=$('wpw2').value,m=$('wcmsg');
 if(a.length<12){m.textContent='Mindestens 12 Zeichen';return}
 if(a!==b){m.textContent='Die Passwörter sind nicht gleich';return}
 m.textContent='erzeuge … (dauert einen Moment)';$('wcreate').disabled=true;
 try{const j=await walPost('create',{pw:a,...(wMore?{more:1}:{})});
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';$('wpw1').value='';$('wpw2').value='';
  showWords(j.phrase,$('wlist'));$('wnone').style.display='none';$('wwords').style.display='';
 }catch(e){m.textContent='nicht erreichbar'}finally{$('wcreate').disabled=false}
};
$('wrshow').onclick=()=>{$('wrest').style.display='';$('wrshow').parentNode.style.display='none'};
function toastWr(t){let d=$('wrdone');if(!d){d=document.createElement('div');d.id='wrdone';d.className='card sm';$('wrest').parentNode.insertBefore(d,$('wrest'))}d.textContent=T0('Wallet übernommen.')+' '+t}
$('wrcancel').onclick=()=>{$('wrold').value='';$('wrfile').value='';$('wrest').style.display='none';$('wrshow').parentNode.style.display='';$('wrsrc').value='';$('wrpw1').value='';$('wrpw2').value='';$('wrmsg').textContent=''};
/*Wallet-Datei lesen; nur die Konten gehen an den Node (Einstellungen der alten App bleiben draußen)*/
async function wFile(inp){const f=inp.files&&inp.files[0];if(!f)return'';const t=await f.text();try{const j=JSON.parse(t);return JSON.stringify({accounts:j.accounts||[]})}catch(e){return t}}
function chFound(j){if(!j.ok)return j.error||'Fehler';const p=[];if(j.added.length)p.push(T0('Gefunden')+': '+j.added.join(', '));if(j.missing.length)p.push(T0('Schlüssel fehlt')+': '+j.missing.join(', ')+'. '+T0('Dafür brauchst du die alte Wallet-Datei.'));if((j.confirmed||[]).length)p.push(T0('Schon da und bestätigt')+': '+j.confirmed.join(', '));if(!p.length)p.push(j.known?T0('Alle Kanäle sind schon da.'):T0('In dieser Wallet wurde kein Kanal gefunden.'));return p.join(' · ')}
async function chFind(m){m.textContent=T0('suche Kanäle …');try{const j=await (await fetch('/api/wallet/channels/find',{method:'POST'})).json();m.textContent=chFound(j);if(j.ok&&j.added.length)loadChannels()}catch(e){m.textContent=T0('nicht erreichbar')}}
$('chfind').onclick=async()=>{$('chfind').disabled=true;await chFind($('chfindmsg'));$('chfind').disabled=false};
$('chkgo').onclick=async()=>{const m=$('chfindmsg'),b=$('chkgo');const src=await wFile($('chkfile'));if(!src){m.textContent=T0('Bitte die Wallet-Datei auswählen');return}if(!$('chkpw').value){m.textContent=T0('Bitte das Passwort eingeben');return}
 b.disabled=true;m.textContent=T0('lese …');try{const j=await (await fetch('/api/wallet/channels/import',{method:'POST',body:JSON.stringify({pw:$('chkpw').value,src:src})})).json();m.textContent=chFound(j);if(j.ok){$('chkpw').value='';$('chkfile').value='';loadChannels()}}catch(e){m.textContent=T0('nicht erreichbar')}b.disabled=false};
$('wrgo').onclick=async()=>{
 const src=(await wFile($('wrfile')))||$('wrsrc').value,a=$('wrpw1').value,b=$('wrpw2').value,m=$('wrmsg');
 if(!src.trim()){m.textContent='Bitte Wörter oder Dateiinhalt einfügen';return}
 if(a.length<12){m.textContent='Passwort: mindestens 12 Zeichen';return}
 if(a!==b){m.textContent='Die Passwörter sind nicht gleich';return}
 m.textContent='stelle her … (dauert einen Moment)';$('wrgo').disabled=true;
 try{const j=await (await fetch('/api/wallet/restore',{method:'POST',body:JSON.stringify({pw:a,src:src,oldpw:$('wrold').value,...(wMore?{more:1}:{})})})).json();
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  $('wrsrc').value='';$('wrpw1').value='';$('wrpw2').value='';$('wrold').value='';$('wrfile').value='';
  await chFind(m);if((j.notes||[]).length)m.textContent+=' · '+j.notes.map(x=>T0(x)).join(' · ');toastWr(m.textContent);m.textContent='';$('wrest').style.display='none';$('wrshow').parentNode.style.display='';if(wMore){walFresh();return}wShownXpub='';wstate()
 }catch(e){m.textContent='nicht erreichbar'}finally{$('wrgo').disabled=false}};
/*Ein neues Wallet ist da und aktiv*/
async function walFresh(){wMore=false;try{const j=await (await fetch('/api/wallet/state')).json();walClear(j.nr)}catch(e){}try{localStorage.setItem('tab','wallet')}catch(e){}setTimeout(()=>location.reload(),$('wrdone')?3500:0)}
/*Alle Wallets dieses Nodes*/
async function walList(){const b=$('wl2');let j;try{j=await (await fetch('/api/wallet/list')).json()}catch(e){return}if(!j.ok||b.querySelector('input'))return;b.textContent='';
 j.wallets.forEach(w=>{const r=el('div','wlr'),t=el('div','wlt'),n=el('b',null,w.name.replace(/^@/,'')),s=el('small','mut');t.translate=false;
  const ch=w.channels.map(c=>c.name.replace(/^@/,'')).filter(x=>x!==n.textContent);s.textContent=[T0(w.active?'aktiv':w.unlocked?'entsperrt':'gesperrt'),ch.join(', ')].filter(Boolean).join(' · ');t.append(n,s);r.appendChild(t);
  const k=(x,f)=>{const q=el('button','alt',x);q.type='button';q.onclick=()=>f(q);r.appendChild(q)};
  k('Umbenennen',q=>{const i=el('input','pf');i.type='text';i.maxLength=40;i.value=w.own;i.placeholder=w.name;i.setAttribute('aria-label',T0('Name des Wallets'));const save=async()=>{const x=await walPost('name',{nr:w.nr,name:i.value.trim()});if(!x.ok)rToast(T0(x.error||'Fehler'));i.remove();walList();paintWho()};n.replaceWith(i);s.hidden=true;q.textContent=T0('Speichern');q.onclick=save;i.onkeydown=e=>{if(e.key==='Enter')save();if(e.key==='Escape'){i.remove();walList()}};i.focus()});
  if(!w.active)k('Umschalten',q=>{q.disabled=true;walSwitch(w.nr).finally(()=>{q.disabled=false})});b.appendChild(r)})}
$('wlmore').onclick=()=>walMore(true);
$('wack').onchange=()=>{$('wdone').disabled=!$('wack').checked};
$('wdone').onclick=()=>{$('wlist').textContent='';$('wack').checked=false;$('wdone').disabled=true;$('wwords').style.display='none';if(wMore){walFresh();return}wShownXpub='';wstate()};
document.querySelectorAll('.acc>h2').forEach(h=>{h.tabIndex=0;h.setAttribute('role','button');
 const tg=()=>{const c=h.parentNode,was=c.classList.contains('open');document.querySelectorAll('.acc.open').forEach(x=>x.classList.remove('open'));if(!was){c.classList.add('open');c.scrollIntoView({behavior:'smooth',block:'nearest'})}};
 h.onclick=tg;h.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();tg()}}});
/* QR-Code (Byte-Modus, Fehlerkorrektur M, Version 1-10, bis 213 Bytes). Ohne Fremdbibliothek. */
const QR=(function(){
const ECPB=[10,16,26,18,24,16,18,22,22,26],NB=[1,1,1,2,2,4,4,4,5,5];
const EXP=new Array(512),LOG=new Array(256);
(function(){let x=1;for(let i=0;i<255;i++){EXP[i]=x;LOG[x]=i;x<<=1;if(x&256)x^=0x11d}for(let i=255;i<512;i++)EXP[i]=EXP[i-255]})();
const gmul=(a,b)=>a&&b?EXP[LOG[a]+LOG[b]]:0;
function rsGen(n){let g=[1];for(let i=0;i<n;i++){const h=new Array(g.length+1).fill(0);for(let j=0;j<g.length;j++){h[j]^=g[j];h[j+1]^=gmul(g[j],EXP[i])}g=h}return g}
function rsRem(data,n){const g=rsGen(n),r=new Array(n).fill(0);for(const b of data){const f=b^r.shift();r.push(0);for(let i=0;i<n;i++)r[i]^=gmul(g[i+1],f)}return r}
function rawMods(v){let r=(16*v+128)*v+64;if(v>=2){const a=Math.floor(v/7)+2;r-=(25*a-10)*a-55;if(v>=7)r-=36}return r}
function alignPos(v){if(v===1)return[];const a=Math.floor(v/7)+2,size=v*4+17,step=Math.ceil((v*4+4)/(a*2-2))*2,r=[6];for(let p=size-7;r.length<a;p-=step)r.splice(1,0,p);return r}
function encode(text){
 const bytes=Array.from(new TextEncoder().encode(text));let v=0;
 for(let t=1;t<=10;t++){const cap=Math.floor(rawMods(t)/8)-ECPB[t-1]*NB[t-1];if(bytes.length+(t>=10?3:2)<=cap){v=t;break}}
 if(!v)throw new Error('zu lang für QR');
 const total=Math.floor(rawMods(v)/8),nb=NB[v-1],ec=ECPB[v-1],dcw=total-ec*nb;
 const bits=[];const put=(val,n)=>{for(let i=n-1;i>=0;i--)bits.push((val>>>i)&1)};
 put(4,4);put(bytes.length,v>=10?16:8);bytes.forEach(b=>put(b,8));
 put(0,Math.min(4,dcw*8-bits.length));while(bits.length%8)bits.push(0);
 const data=[];for(let i=0;i<bits.length;i+=8){let b=0;for(let j=0;j<8;j++)b=b<<1|bits[i+j];data.push(b)}
 for(let p=0xec;data.length<dcw;p^=0xec^0x11)data.push(p);
 const nShort=nb-total%nb,sl=Math.floor(total/nb),blocks=[];
 for(let i=0,k=0;i<nb;i++){const len=sl-ec+(i<nShort?0:1);const d=data.slice(k,k+len);k+=len;blocks.push({d:d,e:rsRem(d,ec)})}
 const out=[];for(let i=0;i<blocks[blocks.length-1].d.length;i++)blocks.forEach((b,j)=>{if(i<b.d.length)out.push(b.d[i])});
 for(let i=0;i<ec;i++)blocks.forEach(b=>out.push(b.e[i]));
 return build(v,out)}
function build(v,cw){
 const n=v*4+17;let best=null,bestPen=1e9;
 for(let mask=0;mask<8;mask++){const m=makeMatrix(v,n,cw,mask),p=penalty(m,n);if(p<bestPen){bestPen=p;best=m}}
 return best}
function makeMatrix(v,n,cw,mask){
 const M=Array.from({length:n},()=>new Array(n).fill(false)),F=Array.from({length:n},()=>new Array(n).fill(false));
 const set=(x,y,d)=>{if(x>=0&&x<n&&y>=0&&y<n){M[y][x]=d;F[y][x]=true}};
 for(let i=0;i<n;i++){set(6,i,i%2===0);set(i,6,i%2===0)}
 const finder=(cx,cy)=>{for(let dy=-4;dy<=4;dy++)for(let dx=-4;dx<=4;dx++){const d=Math.max(Math.abs(dx),Math.abs(dy));set(cx+dx,cy+dy,d!==2&&d!==4)}};
 finder(3,3);finder(n-4,3);finder(3,n-4);
 const ap=alignPos(v);ap.forEach((cy,i)=>ap.forEach((cx,j)=>{if((i===0&&j===0)||(i===0&&j===ap.length-1)||(i===ap.length-1&&j===0))return;for(let dy=-2;dy<=2;dy++)for(let dx=-2;dx<=2;dx++)set(cx+dx,cy+dy,Math.max(Math.abs(dx),Math.abs(dy))!==1)}));
 // Format-Bits (ECC M = 00)
 const fmtData=(0<<3)|mask;let rem=fmtData;for(let i=0;i<10;i++)rem=(rem<<1)^((rem>>>9)*0x537);
 const fmt=((fmtData<<10)|rem)^0x5412,bit=i=>((fmt>>>i)&1)!==0;
 for(let i=0;i<=5;i++)set(8,i,bit(i));set(8,7,bit(6));set(8,8,bit(7));set(7,8,bit(8));for(let i=9;i<15;i++)set(14-i,8,bit(i));
 for(let i=0;i<8;i++)set(n-1-i,8,bit(i));for(let i=8;i<15;i++)set(8,n-15+i,bit(i));set(8,n-8,true);
 if(v>=7){let r=v;for(let i=0;i<12;i++)r=(r<<1)^((r>>>11)*0x1f25);const vb=(v<<12)|r;for(let i=0;i<18;i++){const b=((vb>>>i)&1)!==0,a=n-11+i%3,c=Math.floor(i/3);set(a,c,b);set(c,a,b)}}
 // Daten
 let k=0;const tb=cw.length*8;
 for(let right=n-1;right>=1;right-=2){if(right===6)right=5;for(let vert=0;vert<n;vert++)for(let j=0;j<2;j++){const x=right-j,up=((right+1)&2)===0,y=up?n-1-vert:vert;if(!F[y][x]&&k<tb){M[y][x]=((cw[k>>>3]>>>(7-(k&7)))&1)!==0;k++}}}
 for(let y=0;y<n;y++)for(let x=0;x<n;x++)if(!F[y][x]){let inv;switch(mask){case 0:inv=(x+y)%2===0;break;case 1:inv=y%2===0;break;case 2:inv=x%3===0;break;case 3:inv=(x+y)%3===0;break;case 4:inv=(Math.floor(x/3)+Math.floor(y/2))%2===0;break;case 5:inv=x*y%2+x*y%3===0;break;case 6:inv=(x*y%2+x*y%3)%2===0;break;default:inv=((x+y)%2+x*y%3)%2===0}if(inv)M[y][x]=!M[y][x]}
 return M}
function penalty(M,n){let p=0;
 for(let pass=0;pass<2;pass++){for(let a=0;a<n;a++){let run=1;for(let b=1;b<n;b++){const c=pass?M[b][a]:M[a][b],pc=pass?M[b-1][a]:M[a][b-1];if(c===pc){run++;if(run===5)p+=3;else if(run>5)p++}else run=1}}}
 for(let y=0;y<n-1;y++)for(let x=0;x<n-1;x++){const c=M[y][x];if(c===M[y][x+1]&&c===M[y+1][x]&&c===M[y+1][x+1])p+=3}
 let dark=0;for(const r of M)for(const c of r)if(c)dark++;p+=Math.floor(Math.abs(dark*20-n*n*10)/(n*n))*10;return p}
function svg(text,px,fg,bg){const M=encode(text),n=M.length,q=4,s=n+q*2;let d='';for(let y=0;y<n;y++)for(let x=0;x<n;x++)if(M[y][x])d+='M'+(x+q)+' '+(y+q)+'h1v1h-1z';
 return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+s+' '+s+'" width="'+px+'" height="'+px+'" shape-rendering="crispEdges"><rect width="'+s+'" height="'+s+'" fill="'+(bg||'#fff')+'"/><path d="'+d+'" fill="'+(fg||'#000')+'"/></svg>'}
return{svg:svg,matrix:encode}})();

/* Anzeige: QR-Code unter einer Adresse, antippen vergrößert. Einstellung "qr": off | recv | all */
function qrBox(text,px){const w=document.createElement('div');w.className='qrbox';let big=false;
 const draw=()=>{try{w.innerHTML=QR.svg(text,big?300:px||150,'#000','#fff')}catch(e){w.textContent=''}};
 draw();w.title=T0('Antippen zum Vergrößern');w.style.cssText='display:inline-block;margin-top:8px;padding:6px;background:#fff;border-radius:10px;cursor:zoom-in;line-height:0';
 w.onclick=()=>{big=!big;draw()};return w}
function qrPut(host,text){if(!host)return;host.textContent='';if(!text)return;host.appendChild(qrBox(text))}
function recvPaint(a){const b=$('wrecvbox');if(b)b.textContent=a||'–';qrPut($('wrecvqr'),a);const k=$('wrecvcp');if(k)k.onclick=async()=>{try{await navigator.clipboard.writeText(a);$('wrecvmsg').textContent=T0('Kopiert')}catch(e){$('wrecvmsg').textContent=T0('Nicht kopiert, bitte von Hand markieren')}}}
$('wunlock').onclick=async()=>{const m=$('whmsg');m.textContent='prüfe …';
 try{const j=await wpost('unlock',$('wpw').value);$('wpw').value='';if(!j.ok){m.textContent=j.error||'Fehler';return}m.textContent='';wstate()}catch(e){m.textContent='nicht erreichbar'}};
$('wrmgo').onclick=async()=>{const m=$('wrmmsg'),pw=$('wrmpw').value;
 if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 if(!['ENTFERNEN','REMOVE'].includes($('wrmok').value.trim())){m.textContent='Zur Bestätigung ENTFERNEN eintippen';return}
 $('wrmgo').disabled=true;m.textContent='entferne …';
 try{const j=await wpost('remove',pw);$('wrmpw').value='';if(!j.ok){m.textContent=j.error||'Fehler';return}
  try{localStorage.setItem('lo','0')}catch(e){}walClear(0);
  m.textContent='Wallet entfernt. Neu einrichten geht mit den 12 Wörtern.';setTimeout(()=>location.reload(),1800)
 }catch(e){m.textContent='nicht erreichbar'}finally{$('wrmgo').disabled=false}};
$('wlock').onclick=async()=>{await wpost('lock');$('wrevbox').style.display='none';$('wrevbox').textContent='';$('wreveal').textContent='Wörter anzeigen';wstate()};
$('wreveal').onclick=async()=>{const m=$('wrmsg');const box=$('wrevbox');
 if(box.style.display!=='none'){box.style.display='none';box.textContent='';$('wreveal').textContent='Wörter anzeigen';return}
 const pw=$('wrpw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='prüfe …';
 try{const j=await wpost('reveal',pw);$('wrpw').value='';if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='Nach dem Aufschreiben wieder verbergen.';showWords(j.phrase,box);box.style.cssText='display:grid;grid-template-columns:repeat(2,1fr);gap:6px;font-family:ui-monospace,monospace;margin-top:8px';$('wreveal').textContent='Wörter verbergen';
 }catch(e){m.textContent='nicht erreichbar'}};



async function loadSpv(){
 try{const j=await (await fetch('/api/spv')).json();const b=$('spvline');if(!b)return;
  if(!j.enabled){b.textContent='Eigene Prüfung der Blockkette ist aus.';return}
  let s;
  if(j.syncing)s='Blockkette wird geprüft: Block '+(j.height>=0?j.height.toLocaleString():0)+(j.hub_tip?' von '+j.hub_tip.toLocaleString():'')+' (beim ersten Mal dauert das einige Minuten)';
  else if(j.error)s='Prüfung der Blockkette: '+j.error;
  else if(j.height>=0){const age=j.tip_age;s='Blockkette selbst geprüft bis Block '+j.height.toLocaleString()+(age>=0?' (letzter Block vor '+(age<3600?Math.round(age/60)+' Min.':Math.round(age/3600)+' Std.')+')':'')+'. Bis Block '+j.checkpointed_until.toLocaleString()+' über Checkpoints, danach Block für Block mit Arbeitsnachweis.'}
  else s='Blockkette noch nicht geladen …';
  b.textContent=s}catch(e){}
}
// ---- Verlauf
let wXpub='',HI={items:[],total:0},hRun=0,hStill=false;
/*Der Node gibt immer 100 Zahlungen auf einmal her. Kommt zwischendurch eine neue dazu, steht keine doppelt da*/
async function histPage(from){const j=await (await fetch('/api/wallet/history?xpub='+encodeURIComponent(wXpub)+'&from='+from)).json();if(!j.ok)throw new Error(j.error||'Fehler');return j}
/*Ohne Angabe von vorn, mit `true` ältere dazu, mit 'still' nur Neues oben dazu: Was schon geladen ist, bleibt stehen*/
async function loadHist(art){
 const still=art==='still';if(!wXpub)return;if(still&&$('hrefresh').disabled){hStill=true;return}hStill=false;
 const me=++hRun,m=$('hmsg'),b=$('hlist'),alt=art===true?HI.items:[];if(!still)m.textContent='lade … (kann etwas dauern)';$('hrefresh').disabled=$('hmore').disabled=true;
 /*Wird inzwischen neu geladen, gilt nur die jüngste Antwort*/
 try{const j=await histPage(alt.length);if(me!==hRun)return;const da=new Set(alt.map(x=>x.txid)),neu=j.items.filter(x=>!da.has(x.txid));
  if(still){const d=new Set(j.items.map(x=>x.txid)),rest=HI.items.filter(x=>!d.has(x.txid));if(rest.length<HI.items.length)neu.push(...rest)}
  HI={items:alt.concat(neu),total:j.total};m.textContent='';if(!alt.length)b.textContent='';if(neu.length||!alt.length)histRows(neu,b);
  const rest=HI.total-HI.items.length;$('hmore').hidden=rest<=0;$('hmore').textContent=T0('Ältere laden')+' ('+HI.items.length+' '+T0('von')+' '+HI.total+')';$('hcsv').hidden=!HI.total
 }catch(e){if(me===hRun)m.textContent=e instanceof TypeError?'nicht erreichbar':e.message}finally{if(me===hRun){$('hrefresh').disabled=$('hmore').disabled=false;if(hStill)loadHist('still')}}
}
$('hmore').onclick=()=>loadHist(true);
/*Alle Zahlungen als Tabelle, die älteste zuerst, mit dem freien Guthaben danach*/
$('hcsv').onclick=async()=>{const m=$('hmsg'),b=$('hcsv');b.disabled=true;
 try{let l=[],total=1;while(l.length<total){m.textContent=T0('hole alle Zahlungen')+' … '+(l.length?l.length+' '+T0('von')+' '+total:'');const j=await histPage(l.length);total=j.total;if(!j.items.length)break;l=l.concat(j.items)}
  /*Im selben Block zuerst, was hereinkommt, sonst sähe das Guthaben dazwischen negativ aus*/
  const da=new Set(),h=x=>x.height>0?x.height:1e12;l=l.filter(x=>!da.has(x.txid)&&da.add(x.txid)).sort((a,b)=>h(a)-h(b)||b.net-a.net);
  /*Trennzeichen und Komma so, wie Excel und LibreOffice sie in der Sprache erwarten*/
  const de=LANG==='de',z=n=>{const s=n<0?'-':'';n=Math.abs(n);return s+Math.floor(n/1e8)+(de?',':'.')+String(n%1e8).padStart(8,'0')},p=n=>String(n).padStart(2,'0'),/*Namen kommen von anderen: Was wie eine Formel aussieht, soll Text bleiben*/q=v=>'"'+String(v).replace(/^(?=[=+-]|@.*[(|!])/,"'").replace(/"/g,'""')+'"';let g=0;
  const r=[(de?['Datum','Uhrzeit','Art','Betrag (LBC)','Gebühr (LBC)','Gebundenes Trinkgeld (LBC)','Freies Guthaben danach (LBC)','Eintrag','Claim-ID','Block','Transaktion']:['Date','Time','Type','Amount (LBC)','Fee (LBC)','Tied tip (LBC)','Free balance afterwards (LBC)','Entry','Claim ID','Block','Transaction']).map(q)];
  l.forEach(x=>{g+=x.net;const d=x.time?new Date(x.time*1000):null;r.push([d?d.getFullYear()+'-'+p(d.getMonth()+1)+'-'+p(d.getDate()):'',d?p(d.getHours())+':'+p(d.getMinutes())+':'+p(d.getSeconds()):'',q(payKind(x.kind)),z(x.net),x.fee!==null&&x.net<0?z(x.fee):'',x.tip?z(x.tip):'',z(g),q(x.name||''),x.claim||'',x.height>0?x.height:'',x.txid])});
  const a=el('a');a.href=URL.createObjectURL(new Blob(['\ufeff'+r.map(x=>x.join(de?';':',')).join('\r\n')+'\r\n'],{type:'text/csv'}));a.download=(de?'lbc-zahlungen-':'lbc-payments-')+new Date().toISOString().slice(0,10)+'.csv';document.body.appendChild(a);a.click();setTimeout(()=>{URL.revokeObjectURL(a.href);a.remove()},1000);
  m.textContent=l.length+' '+T0('Zahlungen gespeichert')
 }catch(e){m.textContent=e instanceof TypeError?'nicht erreichbar':e.message}finally{b.disabled=false}};
$('hrefresh').onclick=()=>{loadHist();if(wNext<Infinity){wNext=0;walTick()}};

// ---- Senden
let sQuote=null;
function sReset(){sQuote=null;$('sbox').style.display='none';$('spw').value='';$('ssum').textContent=''}
async function wjson(path,obj){const r=await fetch('/api/wallet/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
$('smax').onchange=()=>{$('samt').disabled=$('smax').checked;sReset()};
$('sto').oninput=sReset;$('samt').oninput=sReset;
$('sprev').onclick=async()=>{
 const m=$('smsg');sReset();$('sdone').textContent='';
 const to=$('sto').value.trim(),amount=$('smax').checked?'max':$('samt').value.trim();
 if(!to||!amount){m.textContent='Adresse und Betrag angeben';return}
 m.textContent='prüfe Münzen beim Server … (kann etwas dauern)';$('sprev').disabled=true;
 try{const j=await wjson('preview',{to:to,amount:amount});
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';sQuote={to:to,amount:amount,expect_amount:j.amount,expect_fee:j.fee};
  const s=$('ssum');s.textContent='';
  [['An',j.to],['Betrag',lbc(j.amount)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Gesamt',lbc(j.amount+j.fee)],['Wechselgeld',j.change?lbc(j.change)+' an '+j.change_address:'keines'],['Münzen',String(j.inputs)]].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(el('b',null,r[1]));s.appendChild(d)});
  $('sbox').style.display='';
 }catch(e){m.textContent='nicht erreichbar'}finally{$('sprev').disabled=false}
};
$('scancel').onclick=()=>{sReset();$('smsg').textContent=''};
$('ssend').onclick=async()=>{
 if(!sQuote)return;const m=$('smsg');const pw=$('spw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('ssend').disabled=true;
 try{const j=await wjson('send',Object.assign({pw:pw},sQuote));$('spw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';sReset();const sd=$('sdone');sd.textContent='Gesendet. Transaktion ';sd.appendChild(txLink(j.txid));wShownXpub='';wstate();loadSent();
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst Verlauf und Guthaben, bevor du es nochmal versuchst.'}finally{$('ssend').disabled=false}
};
async function loadSent(){try{const j=await (await fetch('/api/wallet/sent')).json();const b=$('shist');b.textContent='';if(!j.sent||!j.sent.length)return;b.appendChild(el('div','mut','Zuletzt gesendet'));
 j.sent.slice(0,10).forEach(x=>{const d=el('div',null,new Date(x.time*1000).toLocaleString()+' · '+lbc(x.amount)+' · Gebühr '+lbc(x.fee));const q=el('div','mut',x.to+' · ');q.style.wordBreak='break-all';q.appendChild(txLink(x.txid,true));d.appendChild(q);b.appendChild(d)})}catch(e){}}
loadSent();

let tipCtx=null,tipQuote=null;
function tipReset(){tipQuote=null;$('tdbox').style.display='none';$('tdpw').value='';$('tdsum').textContent=''}
function tipOpen(name,id,title,mode){tipCtx={name:name||'',id:id};$('tdamt').value=lsGet('tipdef','')||'0.01';$('tdmodes').style.display='';{const r=document.querySelector('input[name=tdmode][value='+(mode==='support'?'support':'tip')+']');if(r)r.checked=true}$('tdtitle').textContent=mode==='support'?'Unterstützen':'Tip senden';$('tdprev').textContent='Prüfen';tipReset();$('tdmsg').textContent='';$('tddone').textContent='';$('tdwho').textContent=title||name||id;$('tipdlg').style.display='flex'}
function tipMode(){const r=document.querySelector('input[name=tdmode]:checked');return r?r.value:'tip'}
document.querySelectorAll('#tdq button').forEach(b=>{b.onclick=()=>{$('tdamt').value=b.dataset.a;tipReset?.()}});
$('ptip').onclick=()=>{if(playClaim)tipOpen('',playClaim,$('playtitle').textContent)};
$('pmore').onclick=async()=>{if(!playClaim)return;let x=null;try{const j=await (await fetch('/api/claims?ids='+encodeURIComponent(playClaim))).json();x=j&&j.ok&&j.items&&j.items[0]}catch(e){}
 if(!x)x={claim_id:playClaim,name:(playInfo&&playInfo.name)||'',title:$('playtitle').textContent,sd_hash:(playInfo&&playInfo.sd)||'',size:(playInfo&&playInfo.size)||0};
 if(!x.name){claimMsg('Dieses Video lässt sich nicht zu Listen hinzufügen (Name unbekannt)');return}lsMenu(x)};
$('tdclose').onclick=()=>{$('tipdlg').style.display='none';tipReset();tipCtx=null};
$('tipdlg').onclick=e=>{if(e.target===$('tipdlg'))$('tdclose').onclick()};
$('tdamt').oninput=tipReset;document.querySelectorAll('input[name=tdmode]').forEach(r=>r.onchange=tipReset);
function supOpen(s){tipCtx={un:{txid:s.txid,vout:s.vout}};$('tdmodes').style.display='none';$('tdtitle').textContent='Support zurückholen';$('tdwho').textContent=s.name+' · '+lbc(s.value);$('tdprev').textContent='Prüfen';tipReset();$('tdmsg').textContent='';$('tddone').textContent='';$('tipdlg').style.display='flex'}
async function supLoad(){const m=$('supmsg'),b=$('suplist');m.textContent='lade …';
 try{const j=await (await fetch('/api/supports')).json();if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent=j.supports.length?'':'keine gefunden';b.textContent='';
  j.supports.forEach(s=>{const d=el('div','stream');const l=el('div',null,s.name+' · '+lbc(s.value));l.style.wordBreak='break-all';d.appendChild(l);d.appendChild(el('div','mut sm','Claim '+s.claim_id.slice(0,10)+'… · Block '+s.height));const bt=el('button','alt','Zurückholen');bt.onclick=()=>supOpen(s);d.appendChild(bt);b.appendChild(d)})
 }catch(e){m.textContent='nicht erreichbar'}}
$('supload').onclick=supLoad;
async function unPost(path,obj){const r=await fetch('/api/unsupport/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
async function tipPost(path,obj){const r=await fetch('/api/tip/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
$('tdprev').onclick=async()=>{
 const m=$('tdmsg');tipReset();$('tddone').textContent='';if(!tipCtx)return;
 const un=tipCtx.un;const amount=$('tdamt').value.trim().replace(',','.');if(!un&&!amount){m.textContent='Betrag angeben';return}
 const mode=un?'unsupport':tipMode();m.textContent='prüfe Claim und Münzen … (kann etwas dauern)';$('tdprev').disabled=true;
 try{const j=un?await unPost('preview',un):await tipPost('preview',{name:tipCtx.name,claim_id:tipCtx.id,amount:amount,mode:mode});
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  if(un){m.textContent='';tipQuote={un:un,expect_amount:j.amount,expect_fee:j.fee};const s=$('tdsum');s.textContent='';
   [['Art','Support zurückholen'],['Von',j.name],['Zurück an',j.to],['Du bekommst',lbc(j.amount)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')']].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(el('b',null,r[1]));s.appendChild(d)});$('tdbox').style.display='';return}
  m.textContent='';tipQuote={name:j.name,claim_id:j.claim_id,amount:amount,mode:mode,expect_amount:j.amount,expect_fee:j.fee};
  const s=$('tdsum');s.textContent='';
  [['Art',mode==='tip'?'Tip':'Unterstützen'],['Video',(j.title||j.name)],['Empfänger',mode==='tip'?j.to:'du selbst (gebunden)'],['Betrag',lbc(j.amount)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Gesamt',lbc(j.amount+j.fee)]].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(el('b',null,r[1]));s.appendChild(d)});
  $('tdbox').style.display='';
 }catch(e){m.textContent='nicht erreichbar'}finally{$('tdprev').disabled=false}
};
$('tdsend').onclick=async()=>{
 if(!tipQuote)return;const m=$('tdmsg');const pw=$('tdpw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('tdsend').disabled=true;
 try{const j=tipQuote.un?await unPost('send',{pw:pw,txid:tipQuote.un.txid,vout:tipQuote.un.vout,expect_amount:tipQuote.expect_amount,expect_fee:tipQuote.expect_fee}):await tipPost('send',Object.assign({pw:pw},tipQuote));$('tdpw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';tipReset();const d=$('tddone');d.textContent='Gesendet. Transaktion ';d.appendChild(txLink(j.txid));wShownXpub='';wstate();loadSent();
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst Verlauf und Guthaben, bevor du es nochmal versuchst.'}finally{$('tdsend').disabled=false}
};

let loadFail=0,bRev=-1;
/*Hat der Node etwas Neues gemeldet, etwa eine Zahlung, gleich nach dem Guthaben sehen, auch wenn gerade eine andere Seite offen ist*/
function walNews(s){if(!s)return;if(bRev>=0&&s[1]!==bRev){wNews=true;if(wNext<Infinity)wNext=0}bRev=s[1]}
async function load(){try{const j=await (await fetch('/api/status')).json();loadFail=0;show(j);if(window.bellStat)bellStat(j.bell);walStat(j.wal);walNews(j.bell)}catch(e){
 /* ein einzelner Aussetzer (Tunnel, Mobilfunk) ist kein Ausfall: erst nach zwei Fehlern in Folge rot, vorher kurz nochmal versuchen */
 if(++loadFail<2){setTimeout(load,2500);return}
 light(1,'bad','Node nicht erreichbar','keine Antwort, Verbindung oder Node prüfen (läuft der Tunnel noch?)')}}
let srvMeta=null,metaSent={},metaRun=0;/*Abgleich der ganzen Liste läuft schon*/
async function metaPull(){try{const j=await (await fetch('/api/meta')).json();if(!j.ok)return;srvMeta=j.meta||{};let ch=false;for(const sd in srvMeta){const m=srvMeta[sd];if(m.ch)m.ch=cleanName(m.ch)}/*überall ohne @, wie auf den Karten*/
 /* Eigene Kopie: Sonst änderte ein nachgetragenes Datum auch srvMeta, und der Node erführe nie davon */
 for(const sd in srvMeta){if(!metaMap[sd]){metaMap[sd]=Object.assign({},srvMeta[sd]);ch=true}else{const o=metaMap[sd],n=srvMeta[sd];for(const k in n){if(!o[k]&&n[k]){o[k]=n[k];ch=true}}}}
 if(ch){metaSave();libSig='';showStreams()}}catch(e){}}
/* Verglichen und geschickt werden nur die Felder, die der Server speichert (der Browser hat zusätzlich z. B. "am"; sonst gälte jeder Eintrag bei jedem Laden als geändert) */
const META_KEYS=['t','th','ch','cid','rt','id'];
const metaSig=m=>META_KEYS.map(k=>m[k]==null?'':String(m[k])).join('\u0001');
async function metaPush(list){
 if(GUEST)return;
 const out=[];for(const sd of list){const m=metaMap[sd];if(!m||!(m.t||m.th||m.ch||m.id))continue;const s=metaSig(m);if(metaSent[sd]===s)continue;
  const sm=srvMeta&&srvMeta[sd];if(sm&&metaSig(sm)===s){metaSent[sd]=s;continue}out.push([sd,s,m])}
 for(let i=0;i<out.length;i+=12){const part=out.slice(i,i+12);const o={};part.forEach(p=>{const e={};META_KEYS.forEach(k=>{if(p[2][k]!=null)e[k]=p[2][k]});o[p[0]]=e});
  try{const j=await (await fetch('/api/meta',{method:'POST',body:JSON.stringify(o)})).json();if(j.ok)part.forEach(p=>metaSent[p[0]]=p[1])}catch(e){break}}}
/* Einsatz und Datum aus der Chain nachtragen. Der Einsatz steht nur auf den Karten, deshalb fragt die Seite ihn nur für die ab, die zu sehen sind (seen).
   Das Datum braucht die Sortierung für alle, danach kennt es der Node. Wer keines hat, wird erst nach 30 Tagen wieder gefragt. */
let clTried=new Set(),clNone={};try{clNone=JSON.parse(localStorage.getItem('smeta0')||'{}')||{}}catch(e){}
async function fillClaims(list,seen){if(GUEST)return;const need=[],by={},day=Math.floor(Date.now()/864e5);
 for(const x of list){const m=metaMap[x.sd];if(!m||!m.id||clTried.has(m.id))continue;
  if((m.rt||day-(clNone[m.id]||0)<30)&&(!seen||m.am!==undefined))continue;
  if(!by[m.id])need.push(m.id);(by[m.id]=by[m.id]||[]).push(x.sd)}
 for(let i=0;i<need.length;i+=30){const part=need.slice(i,i+30).filter(id=>!clTried.has(id));if(!part.length)continue;part.forEach(id=>clTried.add(id));
  try{const j=await (await fetch('/api/claims?ids='+part.join(','))).json();if(!j.ok)continue;const of=id=>(by[id]||[]).map(sd=>metaMap[sd]).filter(Boolean);
   (j.items||[]).forEach(it=>of(it.claim_id).forEach(m=>{m.am=it.amount||0;m.ea=it.effective_amount||0;if(!m.rt&&it.release_time)m.rt=it.release_time;if(!m.nm)m.nm=it.name||''}));
   part.forEach(id=>of(id).forEach(m=>{if(m.am===undefined)m.am=0;if(!m.rt)clNone[id]=day}));
   try{localStorage.setItem('smeta0',JSON.stringify(clNone))}catch(e){}metaSave();libSig='';showStreams()}catch(e){}}}
function libFill(){if($('streams').offsetParent)fillClaims(libNow,1)}
async function loadStreams(){try{const l=await (await fetch('/api/streams')).json();if(!Array.isArray(l))return;showStreams(l);fillClaims(l);libFill();
 if(srvMeta===null)await metaPull();if(!metaRun){metaRun=1;metaPush(l.map(x=>x.sd)).finally(()=>{metaRun=0})}}catch(e){}}
$('set_vis').onchange=async()=>{const r=await fetch('/api/visible/'+(cur.visible?0:1),{method:'POST'});show(await r.json());$('msg').textContent='Gespeichert, gilt sofort.'};



/* ---- Kanal ---- */
let chQuote=null;
function chReset(){chQuote=null;$('chbox').style.display='none';$('chpw').value='';$('chsum').textContent=''}
async function cjson(path,obj){const r=await fetch('/api/channel/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
function chBody(){return {name:$('chname').value.trim(),bid:$('chbid').value.trim(),title:$('chtitle').value.trim()}}
['chname','chbid','chtitle'].forEach(i=>$(i).oninput=chReset);
$('chprev').onclick=async()=>{
 const m=$('chmsg');chReset();$('chdone').textContent='';
 const b=chBody();if(!b.name){m.textContent='Name eingeben';return}
 m.textContent='prüfe Namen und Münzen beim Server … (kann etwas dauern)';$('chprev').disabled=true;
 try{const j=await cjson('preview',b);
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  if(j.taken){m.textContent=j.name+' ist schon vergeben (Einsatz des Besitzers '+lbc(j.owner_amount)+', ID '+j.claim_id.slice(0,10)+'…). Nimm einen anderen Namen, z. B. mit Zusatz.';return}
  m.textContent=j.name+' ist frei.';chQuote=Object.assign({},b,{expect_bid:j.bid,expect_fee:j.fee});
  const s=$('chsum');s.textContent='';
  [['Name',j.name],['Einsatz',lbc(j.bid)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Gesamt',lbc(j.bid+j.fee)],['Wechselgeld',j.change?lbc(j.change):'keines'],['Münzen',String(j.inputs)]].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(el('b',null,r[1]));s.appendChild(d)});
  $('chbox').style.display='';
 }catch(e){m.textContent='nicht erreichbar'}finally{$('chprev').disabled=false}
};
$('chcancel').onclick=()=>{chReset();$('chmsg').textContent=''};
$('chgo').onclick=async()=>{
 if(!chQuote)return;const m=$('chmsg');const pw=$('chpw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('chgo').disabled=true;
 try{const j=await cjson('create',Object.assign({pw:pw},chQuote));$('chpw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';chReset();const d=$('chdone');d.textContent='Kanal '+j.name+' gesendet. Transaktion ';d.appendChild(txLink(j.txid));wShownXpub='';loadChannels();
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.'}finally{$('chgo').disabled=false}
};
let chans=[];
function loOn(){return !GUEST&&document.documentElement.classList.contains('lo')}
async function loOut(){try{await wpost('lock')}catch(e){}try{localStorage.setItem('lo','1')}catch(e){}location.reload()}
function loOpenWallet(){try{localStorage.setItem('lo','0')}catch(e){}document.documentElement.classList.remove('lo');const b=$('lgbox');if(b)b.remove();if(window.showTab)showTab('wallet');window.scrollTo(0,0)}
function loLogin(){if($('lgbox'))return;const o=el('div','lgov');o.id='lgbox';const c=el('div','lgcard');
 const alt=el('button','alt','Abbrechen');alt.onclick=()=>o.remove();
 const mk=(t,fn)=>{const b=el('button',null,t);b.style.width='100%';b.style.marginTop='8px';b.onclick=fn;return b};
 o.onclick=e=>{if(e.target===o)o.remove()};
 fetch('/api/wallet/state').then(r=>r.json()).then(w=>{if(w&&w.exists)return;
  c.textContent='';c.appendChild(el('h2',null,'Noch kein Konto'));c.appendChild(el('div','sm mut','Zum Ansehen brauchst du kein Konto. Für Veröffentlichen, Trinkgeld und Kanäle erstellst du eines oder holst dein altes zurück.'));
  c.appendChild(mk('Neues Konto erstellen',loOpenWallet));c.appendChild(mk('Ich habe schon ein Wallet (12 Wörter)',loOpenWallet));alt.style.marginTop='8px';alt.style.width='100%';c.appendChild(alt)}).catch(()=>{});
 c.appendChild(el('h2',null,'Anmelden'));c.appendChild(el('div','sm mut','Gib das Passwort deines Wallets ein.'));
 /*Liegen mehrere Wallets auf dem Node, wählt man zuerst eins*/const ws=el('select','pf');ws.id='lgsel';ws.hidden=true;ws.setAttribute('aria-label','Wallet');fetch('/api/wallet/list').then(r=>r.json()).then(j=>{if(!j.ok||j.wallets.length<2)return;j.wallets.forEach(x=>{const o=el('option',null,x.name.replace(/^@/,''));o.value=x.nr;o.translate=false;ws.appendChild(o)});ws.value=j.active;ws.hidden=false}).catch(()=>{});
 const pw=document.createElement('input');pw.type='password';pw.id='lgpw';pw.autocomplete='current-password';pw.placeholder='Wallet-Passwort';
 const m=el('div','sm');m.id='lgmsg';m.style.minHeight='18px';const row=el('div','inl'),ok=el('button',null,'Anmelden'),no=el('button','alt','Abbrechen');
 no.onclick=()=>o.remove();
 const go=async()=>{if(!pw.value){m.textContent='Bitte das Passwort eingeben';return}ok.disabled=true;m.textContent='prüfe …';
  try{const j=await walPost('unlock',ws.hidden?{pw:pw.value}:{pw:pw.value,nr:+ws.value});pw.value='';if(!j.ok){m.textContent=j.error||'Fehler';ok.disabled=false;return}
   if(j.nr&&j.nr!==WAL)walClear(j.nr);try{localStorage.setItem('lo','0')}catch(e){}location.reload()}catch(e){m.textContent='nicht erreichbar';ok.disabled=false}};
 ok.onclick=go;pw.onkeydown=e=>{if(e.key==='Enter')go()};o.onclick=e=>{if(e.target===o)o.remove()};
 c.appendChild(ws);c.appendChild(pw);c.appendChild(m);row.appendChild(ok);row.appendChild(no);c.appendChild(row);const fg=el('button','alt','Passwort vergessen? Mit den 12 Wörtern wiederherstellen');fg.style.width='100%';fg.style.marginTop='8px';fg.onclick=()=>loReset(c,o);c.appendChild(fg);o.appendChild(c);document.body.appendChild(o);pw.focus()}
/*Passwort vergessen: mit den 12 Wörtern ein neues setzen. Der Node prüft, ob die Wörter zu diesem Wallet gehören.*/
function loReset(c,o){c.textContent='';c.appendChild(el('h2',null,'Neues Passwort setzen'));c.appendChild(el('div','sm mut','Gib deine 12 Wörter ein und wähle ein neues Passwort. Gehören die Wörter nicht zu diesem Wallet, ändert sich nichts.'));
 const w=document.createElement('textarea');w.id='lgw';w.rows=3;w.placeholder='12 Wörter, durch Leerzeichen getrennt';w.autocomplete='off';w.spellcheck=false;w.setAttribute('autocapitalize','none');w.style.cssText='width:100%;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--soft);color:var(--fg)';
 const mk=(id,t)=>{const i=document.createElement('input');i.type='password';i.id=id;i.autocomplete='new-password';i.placeholder=t;return i},a=mk('lgn1','Neues Passwort (mindestens 12 Zeichen)'),b=mk('lgn2','Neues Passwort wiederholen');
 const m=el('div','sm');m.id='lgmsg';m.style.minHeight='18px';const row=el('div','inl'),ok=el('button',null,'Passwort setzen'),no=el('button','alt','Abbrechen');ok.id='lgset';no.onclick=()=>o.remove();
 const go=async()=>{if(!w.value.trim()){m.textContent='Bitte die 12 Wörter eingeben';return}if([...a.value].length<12){m.textContent='Passwort: mindestens 12 Zeichen';return}if(a.value!==b.value){m.textContent='Die Passwörter sind nicht gleich';return}
  ok.disabled=true;m.textContent='prüfe …';
  try{const j=await (await fetch('/api/wallet/reset',{method:'POST',body:JSON.stringify({pw:a.value,src:w.value})})).json();if(!j.ok){m.textContent=j.error||'Fehler';ok.disabled=false;return}
   const p=a.value;w.value=a.value=b.value='';await wpost('unlock',p);try{localStorage.setItem('lo','0')}catch(e){}location.reload()}catch(e){m.textContent='nicht erreichbar';ok.disabled=false}};
 ok.onclick=go;b.onkeydown=e=>{if(e.key==='Enter')go()};row.append(ok,no);c.append(w,a,b,m,row);w.focus()}
function activeCh(){if(loOn())return undefined;let id='';try{id=localStorage.getItem('activech')||''}catch(e){}return chans.find(c=>c.claim_id===id)||chans[0]}
function greetTxt(){const h=new Date().getHours();return h>=5&&h<11?'guten morgen':h>=11&&h<17?'guten tag':h>=17&&h<22?'guten abend':'noch wach'}
function setHello(t){const e=$('hello');if(!e)return;const d=new Date(),_k=String(d.getHours())+':'+d.getMinutes()+'|'+(t||greetTxt());if(e._k===_k)return;e._k=_k;const b=document.createElement('b');b.textContent='['+String(d.getHours()).padStart(2,'0')+':'+String(d.getMinutes()).padStart(2,'0')+']';e.textContent='';e.appendChild(b);e.appendChild(document.createTextNode(' '+(t||greetTxt())))}
function paintWho(){if(GUEST)return;const w=$('whoami'),c=activeCh();setHello();
 w.textContent=c?String(c.name).replace(/^@/,''):APPN;
 /*Ein Wallet ohne Kanal zeigt seinen eigenen Namen, wenn es mehrere gibt*/if(!c&&WALN>1&&!loOn())fetch('/api/wallet/list').then(r=>r.json()).then(j=>{const x=(j.wallets||[]).find(y=>y.active);if(x&&!activeCh())w.textContent=x.name.replace(/^@/,'')}).catch(()=>{});
 $('swc').hidden=false;$('who').classList.add('sw');if(window.statPaint)statPaint()}
function chDefault(sel){const c=activeCh();if(c&&sel)for(const o of sel.options)if(o.value===c.name){sel.value=c.name;break}}
/*Kanalsuche als eigenes Fenster, erreichbar über das Menü am Kanalnamen*/
function chFindOpen(){const d=el('div','fdlg');d.id='chfdlg';const b=el('div','fbox');b.setAttribute('role','dialog');const h=el('div','fh');h.appendChild(el('b',null,'Meine Kanäle suchen'));const x=el('button','ghost','Schließen');x.type='button';x.onclick=()=>d.remove();h.appendChild(x);b.appendChild(h);
 const m=el('div','sm');m.id='chfout';m.style.cssText='margin-top:14px;line-height:1.6;word-break:break-word';b.appendChild(m);const n=el('div','sm mut','Durchsucht die Blockchain nach Kanälen, die zu deiner Wallet gehören. Das kostet nichts und ändert nichts auf der Blockchain.');n.style.cssText='margin-top:14px;line-height:1.5';b.appendChild(n);
 d.onclick=e=>{if(e.target===d)d.remove()};d.appendChild(b);document.body.appendChild(d);chFind(m)}
/*Mehrere Wallets auf einem Node: Immer eins ist aktiv. Nach dem Umschalten gehören Guthaben, Kanäle und eigene Inhalte zu einem anderen Konto*/
let WAL=0,WALN=0;
function walClear(nr){['ci:last','sw_projects','kmn','kmat','kmseen','activech','mych'].forEach(k=>{try{localStorage.removeItem(k)}catch(e){}});lsSet('wal',String(nr))}
async function walPost(path,o){try{return await (await fetch('/api/wallet/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)})).json()}catch(e){return{ok:false,error:'nicht erreichbar'}}}
async function walSwitch(nr){const j=await walPost('switch',{nr});if(!j.ok){rToast(T0(j.error||'Fehler'));return}try{localStorage.setItem('lo','0')}catch(e){}walClear(nr);location.reload()}
/*Aus dem Status: Hat ein anderes Gerät umgeschaltet, lädt die Seite neu, sobald niemand dabei gestört wird*/
function walStat(w){if(!w||GUEST)return;if(WALN!==w[1]){WALN=w[1];paintWho()}const nr=w[0],was=WAL||+lsGet('wal','0')||0;WAL=nr;if(!was){lsSet('wal',String(nr));return}if(was===nr)return;walClear(nr);
 const go=()=>{const a=document.activeElement,busy=[...document.querySelectorAll('video,audio')].some(v=>!v.paused&&!v.muted)||a&&/^(INPUT|TEXTAREA)$/.test(a.tagName)&&a.value;if(busy){setTimeout(go,5000);return}location.reload()};rToast(T0('Auf diesem Node ist jetzt ein anderes Wallet aktiv.'));setTimeout(go,1500)}
function chMenu(){const old=$('chmenu');if(old){old.remove();return}
 if(GUEST)return;const m=el('div','chmenu');m.id='chmenu';const cur=activeCh();if(chans.length>1)m.appendChild(el('div','hd','Kanal wechseln'));
 (chans.length>1?chans:[]).forEach(c=>{const d=el('div','it');d.appendChild(avatar(c.name,'av',c.claim_id));d.appendChild(el('span',null,String(c.name).replace(/^@/,'')));if(cur&&c.claim_id===cur.claim_id)d.appendChild(el('span','ck','✓'));
  d.onclick=e=>{e.stopPropagation();try{localStorage.setItem('activech',c.claim_id)}catch(x){}m.remove();paintWho();chDefault($('pubch'));chDefault($('cmch'))};m.appendChild(d)});
 const wl=el('div');m.appendChild(wl);if(!loOn())fetch('/api/wallet/list').then(r=>r.json()).then(j=>{if(!$('chmenu')||!j.ok||j.wallets.length<2)return;wl.appendChild(el('div','hd','Wallet wechseln'));
  j.wallets.forEach(w=>{const d=el('div','it'),t=el('span');t.translate=false;t.textContent=w.name.replace(/^@/,'');const s=w.channels.map(c=>c.name.replace(/^@/,'')).filter(n=>n!==t.textContent);if(s.length)t.appendChild(el('small',null,s.slice(0,3).join(', ')+(s.length>3?' …':'')));d.appendChild(t);if(w.active)d.appendChild(el('span','ck','✓'));
   d.onclick=e=>{e.stopPropagation();m.remove();if(!w.active)walSwitch(w.nr)};wl.appendChild(d)})}).catch(()=>{});
 m.appendChild(el('div','hd','Konto'));const acc=el('div');m.appendChild(acc);
 const item=(t,fn)=>{const d=el('div','it');d.appendChild(el('span',null,t));d.onclick=e=>{e.stopPropagation();fn(d)};acc.appendChild(d)};
 /*Ohne Wallet ist niemand angemeldet: Dann steht hier „Anmelden“ (neues Konto oder 12 Wörter), nicht „Abmelden“*/
 const login=()=>item('Anmelden',()=>{m.remove();loLogin()});
 if(loOn())login();
 else{fetch('/api/wallet/state').then(r=>r.json()).then(w=>{if(!$('chmenu')||!w)return;if(!w.exists)return login();item('Abmelden',()=>loOut());item('Wallet verwalten',()=>{m.remove();showTab('wallet');window.scrollTo(0,0)});item('Weiteres Wallet',()=>{m.remove();walMore(true)});item('Meine Kanäle suchen',()=>{m.remove();chFindOpen()})}).catch(()=>{})}
 /*Im klassischen Aussehen ist die gewohnte Kopfzeile weg*/(document.documentElement.classList.contains('kl')?document.body:document.querySelector('.top')).appendChild(m)}
$('who').onclick=e=>{e.stopPropagation();chMenu()};$('who').onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();chMenu()}};
document.addEventListener('click',()=>{const m=$('chmenu');if(m)m.remove()});
async function loadChannels(){if(GUEST){try{const j=await (await fetch('/api/profile')).json();chans=j.channels||[];mychSoft()}catch(e){}return}
try{const j=await (await fetch('/api/channel/list')).json();const L=$('chlist');L.textContent='';
 wiz.c=!!(j.channels&&j.channels.length);renderWiz();
 chans=j.channels||[];paintWho();
 if(!j.channels||!j.channels.length){L.textContent='Noch kein Kanal.';mychSoft();return}
 j.channels.forEach(c=>{const d=el('div',null,c.name+' · Einsatz '+lbc(c.bid)+' · '+new Date(c.time*1000).toLocaleDateString()+' · ');d.appendChild(txLink(c.txid,true));L.appendChild(d)});mychSoft()}catch(e){}}

/* ---- Mein Kanal: Kopf + Abschnitte (Variante B) ---- */
let mySel='';try{mySel=localStorage.getItem('mych')||''}catch(e){}
let myTok=0,myEdit=false;

/* ---- Kanalprofil: lesen (Banner, Beschreibung, Website) und ändern ---- */
const CPF={};
function chanProfile(id,name){const c=CPF[id];if(c&&Date.now()-c.t<180000)return c.p;
 const p=(async()=>{try{const r=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://@'+cleanName(name)+'#'+id))).json();return (r.items||[]).find(x=>x.kind==='channel'&&x.claim_id===id)||null}catch(e){return null}})();
 CPF[id]={t:Date.now(),p:p};return p}
function paintBanner(b,url){const s=thumbSrc(url);if(!s)return;const i=new Image();i.onload=()=>{b.style.backgroundImage='url("'+s+'")';b.classList.add('has')};i.src=s}
function profInfo(box,p){if(!p)return;
 if(p.description){const d=el('div','mdesc');mdLines(p.description,d);box.appendChild(d)}
 if(/^https?:\/\//i.test(p.website||'')){const a=el('a','mweb',p.website.replace(/^https?:\/\//i,'').replace(/\/$/,''));a.href=p.website;a.target='_blank';a.rel='noopener noreferrer nofollow';box.appendChild(a)}}
/* Bild mittig auf Seitenverhältnis zuschneiden, verkleinern, als JPEG zum Node hochladen. Ergibt die öffentliche Adresse. */
async function imgUpload(file,tw,th){
 let bm;try{bm=await createImageBitmap(file)}catch(e){throw new Error(T0('Das Bild lässt sich nicht lesen'))}
 const ar=tw/th,sar=bm.width/bm.height;let sw=bm.width,sh=bm.height,sx=0,sy=0;
 if(sar>ar){sw=Math.round(bm.height*ar);sx=Math.round((bm.width-sw)/2)}else{sh=Math.round(bm.width/ar);sy=Math.round((bm.height-sh)/2)}
 const k=Math.min(1,sw/tw),w=Math.round(tw*Math.max(k,.25)),h=Math.round(th*Math.max(k,.25));
 const cv=document.createElement('canvas');cv.width=w;cv.height=h;const cx=cv.getContext('2d');cx.fillStyle='#fff';cx.fillRect(0,0,w,h);cx.drawImage(bm,sx,sy,sw,sh,0,0,w,h);
 let blob=null;for(const q of [.88,.75,.6,.45]){blob=await new Promise(r=>cv.toBlob(r,'image/jpeg',q));if(blob&&blob.size<=1400000)break}
 if(!blob||blob.size>1400000)throw new Error(T0('Bild zu groß'));
 const j=await (await fetch('/api/thumbpub',{method:'POST',headers:{'Content-Type':'image/jpeg'},body:blob})).json();if(!j.ok)throw new Error(j.error||'Fehler');
 const b=await pubBase();if(!b.base)throw new Error(T0('Die öffentliche Adresse des Servers ist unbekannt. Trage die Bild-Adresse von Hand ein.'));
 return {url:b.base+j.path,preview:URL.createObjectURL(blob),https:b.https}}
function profilePanel(c){
 const w=el('div','pprof');const P={thumb:'',cover:'',quote:null};
 const msg=el('div','sm mut');msg.style.marginTop='8px';
 const mk=(t,ph,ml)=>{const i=el('input','pp-in');i.type='text';i.placeholder=T0(ph);i.maxLength=ml;i.autocomplete='off';i.setAttribute('aria-label',T0(t));return i};
 const ti=mk('Titel','Anzeigename des Kanals',200),web=mk('Website','Website (https://…)',300),mail=mk('E-Mail','E-Mail (optional, öffentlich sichtbar)',100),tags=mk('Tags','Tags, durch Komma getrennt (höchstens 5)',300);
 const de=el('textarea','pp-in');de.rows=4;de.maxLength=1500;de.placeholder=T0('Beschreibung');
 const mkImg=(label,cls,tw,th,key)=>{const row=el('div');const hd=el('div','sm');hd.style.marginTop='12px';hd.appendChild(el('b',null,T0(label)));row.appendChild(hd);
  const box=el('div',cls);const img=el('img');img.alt='';img.hidden=true;box.appendChild(img);
  const act=el('div');act.style.cssText='display:flex;gap:8px;flex-wrap:wrap;margin-top:8px';
  const pick=el('button','alt',T0('Bild wählen …'));pick.type='button';const del=el('button','alt',T0('Entfernen'));del.type='button';del.hidden=true;
  const fi=document.createElement('input');fi.type='file';fi.accept='image/jpeg,image/png,image/webp';fi.hidden=true;
  const show=u=>{if(u){const s=u.startsWith('blob:')?u:thumbSrc(u);if(s){img.src=s;img.hidden=false}else img.hidden=true;del.hidden=false}else{img.removeAttribute('src');img.hidden=true;del.hidden=true}};
  const dirty=()=>{P.quote=null;sum.style.display='none';pw.style.display='none';go.textContent=T0('Kosten prüfen')};
  pick.onclick=()=>fi.click();
  fi.onchange=async()=>{const f=fi.files&&fi.files[0];fi.value='';if(!f)return;msg.textContent=T0('lade hoch …');
   try{const r=await imgUpload(f,tw,th);P[key]=r.url;show(r.preview);dirty();msg.textContent=T0('Hochgeladen')+(r.https?'':' – '+T0('ohne HTTPS zeigen Odysee und andere Seiten das Bild eventuell nicht'))}catch(e){msg.textContent=(e&&e.message)||T0('Fehler')}};
  del.onclick=()=>{P[key]='';show('');dirty()};
  act.appendChild(pick);act.appendChild(del);row.appendChild(box);row.appendChild(act);row.appendChild(fi);return {row,show}};
 const A=mkImg('Profilbild','pp-av',400,400,'thumb'),B=mkImg('Banner','pp-ban',1600,500,'cover');
 const sum=el('div','sm');sum.style.cssText='line-height:1.6;margin-top:8px;display:none';
 const pw=el('input','pp-in');pw.type='password';pw.placeholder=T0('Passwort zur Bestätigung');pw.autocomplete='current-password';pw.style.display='none';
 const go=el('button',null,T0('Kosten prüfen'));go.type='button';
 const body=()=>({claim_id:c.claim_id,title:ti.value,description:de.value,thumb:P.thumb,cover:P.cover,website:web.value.trim(),email:mail.value.trim(),tags:tags.value});
 const post=async(path,o)=>(await fetch('/api/channel/edit/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)})).json();
 [ti,de,web,mail,tags].forEach(i=>i.addEventListener('input',()=>{P.quote=null;sum.style.display='none';pw.style.display='none';go.textContent=T0('Kosten prüfen')}));
 go.onclick=async()=>{go.disabled=true;
  try{
   if(!P.quote){msg.textContent=T0('prüfe …');const j=await post('preview',body());if(!j.ok){msg.textContent=j.error||'Fehler';return}
    P.quote={fee:j.fee};sum.textContent='';
    [[T0('Kanal'),j.name],[T0('Gebühr'),lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],[T0('Einsatz'),T0('bleibt unverändert')+' ('+lbcS(j.bid)+')']].forEach(x=>{const d=el('div');d.appendChild(el('span','mut',x[0]+': '));d.appendChild(document.createTextNode(x[1]));sum.appendChild(d)});
    sum.appendChild(el('div','mut',T0('Die Änderung ist nach der Bestätigung (ca. 5 Minuten) im Netz sichtbar.')));
    sum.style.display='';pw.style.display='';go.textContent=T0('Änderung senden');msg.textContent='';return}
   if(!pw.value){msg.textContent=T0('Bitte das Passwort eingeben');return}
   msg.textContent=T0('signiere und sende …');
   const j=await post('send',Object.assign(body(),{pw:pw.value,expect_fee:P.quote.fee}));pw.value='';
   if(!j.ok){msg.textContent=j.error||'Fehler';return}
   if(P.thumb){chCache[c.claim_id]=P.thumb;chSave()}delete CPF[c.claim_id];
   P.quote=null;sum.style.display='none';pw.style.display='none';go.textContent=T0('Kosten prüfen');
   msg.textContent=T0('Gesendet. Transaktion ')+j.txid.slice(0,12)+'… '+T0('Die Änderung erscheint nach der Bestätigung.')
  }catch(e){msg.textContent=T0('Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.')}finally{go.disabled=false}};
 const info=el('div','sm mut');info.style.marginTop='8px';info.textContent=T0('Bilder werden auf deinem Node gespeichert und über deine öffentliche Adresse angezeigt. Ändern kostet nur die kleine Netzwerkgebühr, der Einsatz bleibt.');
 const ld=el('div','sm mut');ld.textContent=T0('lade …');
 w.appendChild(ld);
 [A.row,B.row,ti,de,web,mail,tags,sum,pw].forEach(x=>w.appendChild(x));
 const bar=el('div','inl');bar.style.marginTop='8px';bar.appendChild(go);w.appendChild(bar);w.appendChild(msg);w.appendChild(info);
 chanProfile(c.claim_id,c.name).then(p=>{ld.remove();if(!p)return;meText0(ti,p.title,ti.maxLength);meText0(de,p.description,1500);web.value=p.website||'';mail.value=p.email||'';tags.value=(p.tags||[]).join(', ');
  P.thumb=p.thumbnail||'';P.cover=p.cover||'';A.show(P.thumb);B.show(P.cover)});
 return w}
function followPanel(c){
 const w=el('div');const sel=el('select');sel.setAttribute('aria-label','Follower anzeigen');sel.style.cssText='padding:9px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);max-width:100%';
 [['0','Aus (niemand sieht Follower)'],['1','Nur die Anzahl zeigen'],['2','Anzahl und Namen zeigen']].forEach(o=>{const op=el('option',null,o[1]);op.value=o[0];sel.appendChild(op)});
 const msg=el('div','sm mut');msg.style.marginTop='8px';const list=el('div','sm');list.style.marginTop='8px';
 const info=el('div','sm mut');info.style.marginTop='8px';info.textContent=T0('Follower werden nur von Nodes gemeldet, die das freiwillig tun. Odysee und die LBRY-Desktop-App melden nichts. Der Austausch zwischen den Nodes kommt in einem der nächsten Updates.');
 const paint=j=>{if(!j||!j.ok){msg.textContent=(j&&j.error)||T0('Fehler');return}
  sel.value=String(j.vis);list.textContent='';
  msg.textContent=j.vis===0?T0('Aus: die Anzeige ist abgeschaltet.'):(j.count+' '+T0('Follower'));
  (j.items||[]).forEach(f=>list.appendChild(el('div',null,f.name||f.id.slice(0,8))))};
 sel.onchange=async()=>{msg.textContent='…';try{paint(await (await fetch('/api/followers/vis',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({ch:c.claim_id,vis:parseInt(sel.value,10)})})).json())}catch(e){msg.textContent=T0('Fehler')}};
 (async()=>{try{paint(await (await fetch('/api/followers?ch='+encodeURIComponent(c.claim_id))).json())}catch(e){}})();
 w.appendChild(sel);w.appendChild(msg);w.appendChild(list);w.appendChild(info);return w}
/* Kanal verwalten (neuen Kanal anlegen): sitzt als Abschnitt in der Bearbeiten-Ansicht, ohne Kanal als eigene Karte */
const CHM=$('chmgr');
/* Gesamtgröße des eigenen Kanals: gleiche Quelle wie bei fremden Kanälen (der Node zählt im Hintergrund und merkt sich den Stand). */
async function ownSize(id,st,info,alive){
 const hdr=el('span'),row=el('div','sm mut');row.style.margin='4px 0 8px';st.appendChild(hdr);info.insertBefore(row,info.firstChild);
 const nf=v=>v.toLocaleString(LANG==='en'?'en':'de');
 for(let k=0;k<40&&alive();k++){
  let sv=null;try{const j=await (await fetch('/api/chansize?ids='+id+'&want=1')).json();sv=j&&j.ok&&j.sizes&&j.sizes[id]}catch(e){}
  if(sv&&(sv.upd||(sv.part&&sv.part.cnt))){const by=sv.upd?sv.bytes:sv.part.bytes,pre=sv.upd?(sv.approx?'≈ ':''):'≥ ';
   hdr.textContent=' · '+pre+chSzFmt(by);
   row.textContent=pre+chSzFmt(by)+' '+T0('aller Inhalte')+(sv.cnt?' · '+nf(sv.cnt)+' '+T0(chLabel(id)):'')+(sv.local?' · '+chSzFmt(sv.local)+' '+T0('auf deinem Node'):'')+(sv.counting?' · '+T0('aktualisiere …'):'');
   if(sv.upd&&!sv.counting)return}
  await new Promise(r=>setTimeout(r,k<3?2500:6000))}}
/*Nur neu zeichnen, wenn sich etwas geändert hat oder der Stand älter als drei Minuten ist. Sonst baute sich die Seite bei jedem Öffnen zweimal auf*/
let mySig='',myAt=0;
function mychSoft(){const s=JSON.stringify([(chans||[]).map(c=>[c.claim_id,c.name,c.bid]),mySel,LANG]);
 if(!GUEST&&tabNow!=='kanal'&&!$('mych').childElementCount){clearTimeout(mychSoft.t);mychSoft.t=setTimeout(()=>{if(!$('mych').childElementCount)mychSoft.now()},4000);return}
 if(s===mySig&&$('mych').childElementCount&&Date.now()-myAt<180000)return;mychSoft.now()}
mychSoft.now=()=>{mySig=JSON.stringify([(chans||[]).map(c=>[c.claim_id,c.name,c.bid]),mySel,LANG]);myAt=Date.now();mychPaint()};
async function mychPaint(){
 const box=$('mych');if(!box)return;const tok=++myTok;/*Das Formular zum Löschen gehört zu „Meine Inhalte“ und muss die Seite überleben*/['mcbox','mcdone'].forEach(i=>{const e=$(i);if(e&&box.contains(e))$('mycontent').appendChild(e)});box.textContent='';
 if(CHM&&!GUEST&&(!chans||!chans.length)){CHM.classList.add('card');const h=CHM.querySelector('h2');if(h)h.hidden=false;CHM.hidden=false;box.appendChild(CHM)}
 if(!chans||!chans.length)return;
 const c=chans.find(x=>x.claim_id===mySel)||chans[0];
 let msec=null;
 const card=el('div','card mc');const ban=el('div','mban');card.appendChild(ban);
 const hd=el('div','mhd');hd.appendChild(avatar(c.name,'av',c.claim_id));
 hd.appendChild(el('div','mnm',cleanName(c.name)||c.name));hd.appendChild(el('div','sub','lbry://'+c.name));
 const st=el('div','mst');const sb=el('span',null,c.bid?'Einsatz '+lbcS(c.bid):'');if(c.bid)st.appendChild(sb);const sv=el('span');st.appendChild(sv);
 if(!GUEST){const pb=el('button','alt mpen',myEdit?'← Zur Ansicht':'✎ Bearbeiten');pb.type='button';pb.setAttribute('aria-label',T0('Kanal bearbeiten'));pb.onclick=()=>{myEdit=!myEdit;card.classList.toggle('edit',myEdit);card.querySelectorAll('.cfg.open').forEach(x=>x.classList.remove('open'));pb.textContent=myEdit?T0('← Zur Ansicht'):T0('✎ Bearbeiten');window.scrollTo(0,0)};hd.appendChild(pb)}
 card.classList.toggle('edit',myEdit&&!GUEST);
 card.appendChild(hd);
 chanProfile(c.claim_id,c.name).then(p=>{if(tok!==myTok||!p)return;paintBanner(ban,p.cover);profInfo(isec,p)});
 if(chans.length>1){const w=el('div','msw');chans.forEach(x=>{const b=el('button','fc'+(x.claim_id===c.claim_id?' on':''),x.name);b.type='button';b.onclick=()=>{mySel=x.claim_id;try{localStorage.setItem('mych',mySel)}catch(e){}mychPaint()};w.appendChild(b)});card.appendChild(w)}
 if(!GUEST){const mm=el('div','mmenu ed');card.appendChild(mm);
  const IC={up:'<path d="M12 16V4"/><path d="M7 9l5-5 5 5"/><path d="M4 16v3a1 1 0 001 1h14a1 1 0 001-1v-3"/>',pen:'<path d="M4 20h4L19 9l-4-4L4 16z"/><path d="M13.5 6.5l4 4"/>',yt:'<rect x="3" y="6" width="18" height="12" rx="4"/><path d="M10 9.5v5l4.5-2.5z"/>',list:'<path d="M4 6h16M4 12h16M4 18h10"/>',pl:'<rect x="3" y="5" width="14" height="10" rx="2"/><path d="M7 19h14"/>',gear:'<circle cx="12" cy="12" r="3"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"/>',msg:'<path d="M4 5h16v11H9l-5 4z"/>',coin:'<circle cx="12" cy="12" r="8"/><path d="M12 8v8M9.5 10.5c0-1 1-1.5 2.5-1.5s2.5.6 2.5 1.6-1 1.4-2.5 1.4-2.5.5-2.5 1.5 1 1.6 2.5 1.6 2.5-.6 2.5-1.6"/>',del:'<path d="M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13"/>',star:'<path d="M12 4l2.5 5 5.5.8-4 3.9.9 5.5-4.9-2.6-4.9 2.6.9-5.5-4-3.9 5.5-.8z"/>'};
  const grp=t=>mm.appendChild(el('div','mgh',t));
  const row=(ic,t,sub,fn)=>{const r=el('div','mm'+(fn?'':' soon'));r.innerHTML='<span class="ic"><svg viewBox="0 0 24 24">'+IC[ic]+'</svg></span>';
   const b=el('div');b.style.cssText='flex:1;min-width:0';b.appendChild(el('div','mt',t));if(sub)b.appendChild(el('small',null,sub));r.appendChild(b);
   r.appendChild(el('span','chev',fn?'›':'bald'));if(fn){r.tabIndex=0;r.setAttribute('role','button');r.onclick=fn;r.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();fn()}}}mm.appendChild(r)};
  const jump=e=>()=>{const t=e();if(t)t.scrollIntoView({behavior:'smooth',block:'start'})};
  const cfg=e=>()=>{const t=e();if(!t)return;const was=t.classList.contains('open');card.querySelectorAll('.cfg.open').forEach(x=>x.classList.remove('open'));if(!was){t.classList.add('open');t.scrollIntoView({behavior:'smooth',block:'start'})}};
  grp('Erstellen');
  row('up','Video hochladen','Datei wählen, Kosten vorher sehen',()=>{crUp();window.scrollTo(0,0)});
  row('pen','Beitrag schreiben','Text mit Titel veröffentlichen',()=>{if(openPost)openPost()});
  row('yt','YouTube-Videos holen','Aus deinem Google-Export übernehmen',()=>{crSet('yt');showTab('upload');window.scrollTo(0,0)});
  grp('Verwalten');
  row('list','Meine Inhalte','Ändern und löschen',()=>{crSet('pub');showTab('upload');window.scrollTo(0,0)});
  row('pl','Listen','Später ansehen und Playlists',()=>lsOpen());
  row('gear','Kanal bearbeiten','Bild, Banner, Links, Einsatz',cfg(()=>pfs));
  row('up','Kanal verwalten','Kanäle suchen, importieren oder neu anlegen',cfg(()=>msec));
  row('del','Kanal löschen','Einsatz zurückholen, der Kanal verschwindet',cfg(()=>{if(!dsec.classList.contains('open'))delAsk();return dsec}));
  grp('Community & Auswertung');
  row('msg','Kommentare','Neueste Kommentare ansehen',cfg(()=>cs));
  row('star','Reposts','Empfehlungen auf deinem Kanal',jump(()=>rs));
  row('msg','Follower','Anzeige ein- oder ausschalten',cfg(()=>fs));
  row('coin','Einnahmen & Statistik','Tips, Abrufe, Seeder',null)}
 const sec=(title,more)=>{const w=el('div','msec');const h=el('div','mh');h.appendChild(el('span',null,title));if(more){const b=el('button',null,'Alle ansehen');b.type='button';b.onclick=more;h.appendChild(b)}w.appendChild(h);card.appendChild(w);return w};
 const open=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(c.claim_id,0,c.name)};
 let mtab=lsGet('mtab','v');
 const tabsEl=el('div','fchips pv');tabsEl.style.cssText='padding:6px 14px 4px';card.appendChild(tabsEl);
 const vs=sec('Videos',open);vs.classList.add('pv','mnoh');vs.dataset.mt='v';const vbox=el('div','vgrid');vbox.style.marginTop='0';vs.appendChild(vbox);skel(vbox,2);
 const ps=sec('Beiträge');ps.dataset.mt='p';ps.classList.add('mnoh');const pbox=el('div');ps.appendChild(pbox);const openPost=postComposer(ps,c);if(openPost&&ps.lastElementChild!==pbox)ps.lastElementChild.classList.add('ed');
 const rs=sec('Reposts');rs.dataset.mt='r';rs.classList.add('mnoh');const rbox=el('div');rbox.id='mypicks';rs.appendChild(rbox);picksPaint();
 const fsec=sec('Feed');fsec.dataset.mt='f';fsec.classList.add('mnoh');const fbox=el('div');fsec.appendChild(fbox);let fdone=false;
 const isec=sec('Info');isec.dataset.mt='i';isec.classList.add('pv','mnoh');isec.appendChild(st);
 const noPosts={v:false},hasRep=()=>(picks||[]).some(x=>x.kind!=='comment');
 const mtPaint=()=>{tabsEl.textContent='';
  const L=[['v','Videos'],['p','Beiträge'],['r','Reposts'],['f','Feed'],['i','Info']].filter(o=>!(o[0]==='p'&&noPosts.v)&&!(o[0]==='r'&&!hasRep()));
  if(!L.some(o=>o[0]===mtab))mtab='v';
  const ct=CHT[c.claim_id],nf=v=>chNum(c.claim_id,v),cnt={v:ct&&ct.video?ct.video:0,p:ct&&ct.doc?ct.doc:0,r:(picks||[]).filter(x=>x.kind!=='comment').length};
  L.forEach(o=>{const b=el('button','fc'+(o[0]===mtab?' on':''),T0(o[1])+(cnt[o[0]]?' '+nf(cnt[o[0]]):''));b.type='button';b.onclick=()=>{mtab=o[0];try{localStorage.setItem('mtab',mtab)}catch(e){}mtPaint()};tabsEl.appendChild(b)});
  card.querySelectorAll('[data-mt]').forEach(x=>x.classList.toggle('mhid',x.dataset.mt!==mtab));if(mtab==='f'&&!fdone&&window.fdChanFeed){fdone=true;window.fdChanFeed(c.claim_id,fbox)}};
 mtPaint();chTypes(c.claim_id).then(()=>{if(tok===myTok)mtPaint()});
 const cs=sec('Community');cs.classList.add('ed','cfg');const cbox=el('div');cbox.textContent='lade …';cbox.className='sm mut';cs.appendChild(cbox);
 const fs=sec('Follower');fs.classList.add('ed','cfg');
 if(CHM&&!GUEST){msec=sec('Kanal verwalten');const ms=msec;ms.classList.add('ed','cfg');CHM.classList.remove('card');const h=CHM.querySelector('h2');if(h)h.hidden=true;CHM.hidden=false;CHM.style.padding='0';ms.appendChild(CHM)}
 /*Das Formular dafür ist dasselbe wie bei „Meine Inhalte“*/const dsec=sec('Kanal löschen');dsec.classList.add('ed','cfg');const delAsk=async()=>{const m=$('mcdone');if(!GUEST){dsec.append($('mcbox'),m);const w=el('div','sm mut','prüfe …');dsec.appendChild(w);try{await mcPreview({channel:c.claim_id},w)}finally{w.remove()}}};
 const pfs=sec('Kanal bearbeiten');pfs.classList.add('ed','cfg');pfs.appendChild(profilePanel(c));fs.appendChild(followPanel(c));
 box.appendChild(card);picksPaint();
 chanInfo(c.claim_id,cleanName(c.name),i=>{if(tok!==myTok)return;const am=chanAmt(i);if(am){sv.textContent='';sv.appendChild(document.createTextNode(am.join('')))}});
 let items=[];
 try{const j=await (await fetch('/api/channel?id='+encodeURIComponent(c.claim_id)+'&offset=0&order=release_time')).json();
  if(tok!==myTok)return;vbox.textContent='';
  if(!j.ok)throw 0;items=j.items||[];
  if(j.total){sv.parentNode.insertBefore(el('span',null,chNum(c.claim_id,chAll(c.claim_id,j.total))+' Einträge'),sv);ownSize(c.claim_id,sv.parentNode,isec,()=>tok===myTok)}
  const isPost=x=>/^text\//.test(x.media_type||'');
  const vids0=items.filter(x=>!isPost(x)),posts=items.filter(isPost);
  if(!vids0.length)vs.appendChild(el('div','sm mut','Noch keine Videos auf diesem Kanal.'));
  vids0.slice(0,4).forEach(x=>vbox.appendChild(vTile(x)));fillClaims(vids0.slice(0,4),1);
  if(!posts.length){pbox.appendChild(el('div','sm mut','Noch keine Beiträge.'));noPosts.v=true;mtPaint()}
  posts.slice(0,3).forEach(x=>pbox.appendChild(postCard(x)))}
 catch(e){if(tok!==myTok)return;vbox.textContent='';vs.appendChild(el('div','sm mut','Videos gerade nicht abrufbar.'))}
 // Community: neueste Kommentare unter den neuesten Videos
 const vids=items.filter(x=>x.claim_id).slice(0,6);const all=[];
 await Promise.all(vids.map(async x=>{try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(x.claim_id)+'&page=1')).json();
  if(j.ok)(j.items||[]).filter(k=>!k.parent_id).forEach(k=>all.push({k:k,v:x.title||x.name}))}catch(e){}}));
 if(tok!==myTok)return;
 cbox.textContent='';cbox.className='';
 if(!all.length){cbox.className='sm mut';cbox.textContent=vids.length?'Noch keine Kommentare unter den neuesten Videos.':'Sobald Videos da sind, erscheinen hier die Kommentare.';return}
 all.sort((a,b)=>b.k.time-a.k.time);
 const who=new Set(all.map(a=>a.k.channel_id||a.k.channel_name));
 all.slice(0,5).forEach(a=>{const r=el('div','mcm');r.appendChild(authorLink(avatar(a.k.channel_name,'av',a.k.channel_id),a.k.channel_id,a.k.channel_name));
  const b=el('div');b.style.minWidth='0';const t=el('div','t');const nb=authorLink(el('b',null,a.k.channel_name),a.k.channel_id,a.k.channel_name);t.appendChild(nb);t.appendChild(document.createTextNode(' · bei „'+a.v+'“ · '+relDate(a.k.time)));b.appendChild(t);b.appendChild(el('div','x',a.k.text.length>200?a.k.text.slice(0,200)+' …':a.k.text));{const rb=cmRemoveBtn(a.k.id,c.name,()=>r.remove());rb.style.marginTop='6px';b.appendChild(rb)}r.appendChild(b);cbox.appendChild(r)});
 cbox.appendChild(el('div','sm mut',who.size+' Kommentierende unter den neuesten '+vids.length+' Videos'));cbox.lastChild.style.marginTop='6px';
}

/* ---- Empfehlungen (lokal, kostenlos, nur im Reiter Mein Kanal) ---- */
/* Kanalmenü: „Alle Videos laden“ läuft als Hintergrundauftrag auf dem Node (ein Video nach dem anderen). */
var gaTimer=0;
async function gaPoll(id){clearTimeout(gaTimer);let j=null;try{j=await (await fetch('/api/getall')).json()}catch(e){}
 const el_=window._gaEl;if(!j||!j.ok||!el_||!chanCtx||chanCtx.id!==id)return;const en=LANG==='en';
 if(j.id===id&&(j.running||j.seen>0)){el_.hidden=false;
  const t=(en?'Loading all videos: ':'Lade alle Videos: ')+j.done+(en?' loaded':' geladen')+(j.skipped?(en?', '+j.skipped+' skipped':', '+j.skipped+' übersprungen'):'')+(j.failed?(en?', '+j.failed+' failed':', '+j.failed+' fehlgeschlagen'):'')+(en?' · checked ':' · geprüft ')+j.seen+(j.running&&j.current?(en?' · now: ':' · jetzt: ')+j.current:'')+(j.note?' · '+j.note:'');
  el_.textContent=j.running?t:(en?'Finished. ':'Beendet. ')+t;
  if(j.running)gaTimer=setTimeout(()=>gaPoll(id),6000)}else el_.hidden=true}
async function chanMenu(id,name){
 lsClose();let g=null;try{g=(await Promise.all([(await fetch('/api/getall')).json(),GUEST?0:pnChanLoad()]))[0]}catch(e){}
 const m=el('div','lmenu');m.id='lmenu';const bg=el('div','lmbg');bg.onclick=lsClose;const box=el('div','lmbox');m.appendChild(bg);m.appendChild(box);document.body.appendChild(m);
 const mine=g&&g.ok&&g.running&&g.id===id,other=g&&g.ok&&g.running&&g.id!==id,en=LANG==='en';
 function item(svg,txt,fn,sub){const b=el('button','lmi');b.type='button';b.innerHTML=svg;if(sub){const t=el('span','pntx');t.append(el('span','tt',txt),el('small','pnsub',sub));b.appendChild(t)}else b.appendChild(el('span',null,txt));b.onclick=fn;return b}
 const DL='<svg viewBox="0 0 24 24"><path d="M12 4v11"/><path d="M7 11l5 5 5-5"/><path d="M5 20h14"/></svg>',ST='<svg viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="2"/></svg>';
 function main(){box.textContent='';box.appendChild(el('div','lmt',cleanName(name)||name));
  if(mine)box.appendChild(item(ST,'Laden anhalten',async()=>{try{await fetch('/api/getall/stop',{method:'POST'})}catch(e){}lsClose();gaPoll(id)}));
  else if(other)box.appendChild(el('div','sm mut','Es läuft schon ein Auftrag für einen anderen Kanal.'));
  /*Wird der Kanal gesichert, lädt der Node ohnehin alles daraus*/
  else if(!pnChans.has(id))box.appendChild(item(DL,T0('Alle Videos laden …'),confirm_,T0('Einmal, als normale Videos')));
  const pi=pnInfo[id];if(!GUEST)box.appendChild(pnChans.has(id)?item(PNS,T0('Kanal nicht mehr sichern'),()=>{lsClose();pnChanDel(id)},pi&&pi.count?T0('Wird gesichert')+': '+nf(pi.have)+' '+T0('von')+' '+nf(pi.count):''):item(PNS,T0('Ganzen Kanal sichern')+' …',()=>pnChan(id,name),T0('Dauerhaft, mit Artikeln und allem Neuen')));
  box.appendChild(item('<svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6"/></svg>','Schließen',lsClose))}
 async function confirm_(){let c=null,sz=0;try{[c,sz]=await Promise.all([chTypes(id).then(()=>CHT[id]),fetch('/api/chansize?ids='+id).then(r=>r.json()).then(j=>(j.sizes[id]||{}).bytes||0)])}catch(e){}if(!box.isConnected)return;box.textContent='';
  const cnt=c&&c.video?chNum(id,c.video):'';sz=sz?chSzFmt(sz):'';
  box.appendChild(el('div','lmt','Alle Videos laden?'));
  const t=el('div','sm');t.style.cssText='padding:4px 8px 10px;line-height:1.5';
  t.textContent=(en?'The node downloads every video of this channel one after another in the background'+(cnt?' ('+cnt+' videos'+(sz?', up to '+sz:'')+')':'')+'. You can stop it at any time. It keeps running when you close the app. They count as normal videos. If you want to keep them for good, choose “Preserve a whole channel”.':'Der Node lädt alle Videos dieses Kanals nacheinander im Hintergrund'+(cnt?' ('+cnt+' Videos'+(sz?', bis zu '+sz:'')+')':'')+'. Du kannst es jederzeit anhalten. Es läuft weiter, wenn du die App schließt. Sie gelten als normale Videos. Sollen sie für immer bleiben, nimm „Ganzen Kanal sichern“.');
  box.appendChild(t);
  box.appendChild(item(DL,'Jetzt starten',async()=>{let j=null;try{j=await (await fetch('/api/getall/start?'+lsQ({id:id,name:cleanName(name)||name}),{method:'POST'})).json()}catch(e){}lsClose();if(j&&j.ok===false)claimMsg(j.error||'Fehler');gaPoll(id)}));
  box.appendChild(item('<svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6"/></svg>','Abbrechen',main))}
 main()}
/* Listen: „Später ansehen“ und eigene Playlists liegen auf dem Node (lists.tsv). Reposts sind die bisherigen Empfehlungen (picks). */
var LS={lists:[],ok:false};
const LSI={more:'<svg viewBox="0 0 24 24" fill="currentColor"><circle cx="5" cy="12" r="1.8"/><circle cx="12" cy="12" r="1.8"/><circle cx="19" cy="12" r="1.8"/></svg>',
 rp:'<svg viewBox="0 0 24 24"><path d="M17 2l4 4-4 4"/><path d="M3 11V9a3 3 0 013-3h15"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v2a3 3 0 01-3 3H3"/></svg>',later:'<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></svg>',add:'<svg viewBox="0 0 24 24"><path d="M4 6h11M4 11h7M4 16h7"/><path d="M17 12v8M13 16h8"/></svg>',sh:'<svg viewBox="0 0 24 24"><path d="M12 3v12"/><path d="M7 8l5-5 5 5"/><path d="M5 13v7h14v-7"/></svg>',ls:'<svg viewBox="0 0 24 24"><path d="M4 6h16M4 12h16M4 18h10"/></svg>'};
async function lsLoad(){if(GUEST)return;try{const j=await (await fetch('/api/lists')).json();if(j&&j.ok){LS.lists=j.lists||[];LS.ok=true}}catch(e){}}
async function lsCall(path){try{const j=await (await fetch(path,{method:'POST'})).json();if(j&&j.ok){LS.lists=j.lists||[];LS.ok=true}return j}catch(e){return{ok:false,error:'nicht erreichbar'}}}
function lsQ(o){return Object.keys(o).map(k=>k+'='+encodeURIComponent(o[k]==null?'':o[k])).join('&')}
function lsList(id){return LS.lists.find(x=>x.id===id)}
function lsHas(id,claim){const l=lsList(id);return !!(l&&l.items.some(i=>i.claim_id===claim))}
function lsItem(x){return{claim:x.claim_id,name:x.name||'',title:x.title||x.name||'',author:chanOfUrl(x.url)||cleanName(x._chan)||'',thumb:(typeof x.thumbnail==='string'&&/^https?:\/\//.test(x.thumbnail))?x.thumbnail:''}}
function lsToggle(id,x){const it=lsItem(x);return lsCall('/api/lists/'+(lsHas(id,it.claim)?'del':'add')+'?'+lsQ(Object.assign({id:id},it)))}
function lsClose(){const m=$('lmenu');if(m)m.remove()}
function lsOpenItem(i){if($('lsdlg'))$('lsdlg').hidden=true;lsClose();showTab('suchen');window.scrollTo(0,0);doSearch('lbry://'+i.name+'#'+i.claim_id,'resolve')}
/* CHDEL-V1: einzelnen Eintrag deines Kanals aus dem Netz löschen (ruft dieselbe Abgabe wie „Meine Inhalte“ auf, Wallet unverändert) */
function cdOwn(x){try{return !GUEST&&!loOn()&&!!x.claim_id&&(chans||[]).some(c=>c.claim_id===(x.channel_id||x._chanId))}catch(e){return false}}
async function cdOpen(x,box,back){
 const title=x.title||x.name||'';
 const btn=(t,fn,bad)=>{const b=el('button',bad?'':'alt',t);b.type='button';if(bad)b.style.cssText='background:var(--bad);color:#fff';b.onclick=fn;return b};
 const wrap=()=>{box.textContent='';box.appendChild(el('div','lmt',title));const i=el('div','sm');i.style.cssText='padding:4px 16px 10px;line-height:1.6;word-break:break-word';box.appendChild(i);return i};
 const backRow=(i)=>{const r=el('div','inl');r.style.cssText='padding:0 16px 12px;gap:8px';r.appendChild(btn('Zurück',back,false));box.appendChild(r)};
 let info=wrap();info.className='sm mut';info.style.cssText='padding:4px 16px 10px;line-height:1.6';info.textContent='prüfe deine Wallet … (das kann etwas dauern)';
 let c=null,pv=null,err='';
 try{const j=await (await fetch('/api/claims/mine')).json();
  if(!j.ok)err=j.error||'Fehler';else{c=(j.claims||[]).find(k=>k.claim_id===x.claim_id);if(!c)err='Dieser Eintrag gehört nicht zu deiner Wallet oder ist noch unbestätigt.'}
  if(c){pv=await mcPost('preview',{txid:c.txid,vout:c.vout});if(!pv.ok){err=pv.error||'Fehler';pv=null}}
 }catch(e){err='nicht erreichbar'}
 info=wrap();
 if(err||!pv){info.textContent=err||'Fehler';backRow(info);return}
 info.textContent='Aus dem Netz löschen?';info.style.fontWeight='700';
 const sum=el('div','sm');sum.style.cssText='padding:0 16px 8px;line-height:1.6;word-break:break-word';
 [['Adresse',pv.name],['Einsatz zurück',lbc(pv.amount)],['Gebühr',lbc(pv.fee)+' ('+pv.rate+' Dewies/Byte, '+pv.fee_source+')']].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(document.createTextNode(r[1]));sum.appendChild(d)});
 const w=el('div','mut');w.style.marginTop='6px';w.textContent='Der Eintrag verschwindet nach der Bestätigung (ca. 5 Minuten) aus dem Netz. Wer ihn schon geladen hat, behält seine Kopie.';sum.appendChild(w);{const w2=el('div','mut');w2.textContent='Das lässt sich nicht rückgängig machen.';sum.appendChild(w2)}box.appendChild(sum);
 const pw=document.createElement('input');pw.type='password';pw.placeholder='Passwort zur Bestätigung';pw.autocomplete='current-password';pw.style.cssText='margin:6px 16px 0;width:calc(100% - 32px);padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';box.appendChild(pw);
 const msg=el('div','sm mut');msg.style.cssText='padding:6px 16px 0;word-break:break-all';box.appendChild(msg);
 const row=el('div','inl');row.style.cssText='padding:10px 16px 14px;gap:8px';
 const go=btn('Endgültig löschen',async()=>{
  if(!pw.value){msg.textContent='Bitte das Passwort eingeben';return}
  go.disabled=true;msg.textContent='signiere und sende …';
  try{const j=await mcPost('send',{pw:pw.value,txid:c.txid,vout:c.vout,expect_amount:pv.amount,expect_fee:pv.fee});pw.value='';
   if(!j.ok){msg.textContent=j.error||'Fehler';go.disabled=false;return}
   msg.textContent='';msg.appendChild(document.createTextNode('Gesendet. Transaktion '));msg.appendChild(txLink(j.txid));msg.appendChild(document.createTextNode('. Der Eintrag verschwindet nach der Bestätigung.'));wShownXpub='';
   pw.remove();go.remove();cb.textContent='Schließen';cb.onclick=lsClose;
  }catch(e){msg.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.';go.disabled=false}
 },true);
 const cb=btn('Abbrechen',back,false);row.appendChild(go);row.appendChild(cb);box.appendChild(row);
}
async function lsMenu(x){
 lsClose();if(!LS.ok)await lsLoad();
 const m=el('div','lmenu');m.id='lmenu';const bg=el('div','lmbg');bg.onclick=lsClose;const box=el('div','lmbox');m.appendChild(bg);m.appendChild(box);document.body.appendChild(m);
 function item(svg,txt,fn,on){const b=el('button','lmi'+(on?' on':''));b.type='button';b.innerHTML=svg;b.appendChild(el('span',null,txt));if(on)b.appendChild(el('span','ck','✓'));b.onclick=fn;return b}
 function main(){box.textContent='';box.appendChild(el('div','lmt',x.title||x.name||''));
  if(ldIs(x.sd_hash,'run')||ldIs(x.sd_hash,'hold')){const r=ldIs(x.sd_hash,'run');box.appendChild(item(r?'<svg viewBox="0 0 24 24"><path d="M9 5v14M15 5v14"/></svg>':LDI.neu,r?ldAn():ldAuf(),()=>{lsClose();r?ldHold(x.sd_hash):start(x.sd_hash)}))}
  const on=pickIds.has(x.claim_id);
  box.appendChild(item(LSI.rp,on?'Auf meiner Seite empfohlen':'Auf meiner Seite empfehlen',async()=>{await pickToggle({kind:'stream',id:x.claim_id,claim_id:x.claim_id,name:x.name||'',author:chanOfUrl(x.url)||cleanName(x._chan)||'',title:x.title||x.name||''});main()},on));
  if(!GUEST&&x.sd_hash&&/^[0-9a-f]{40}$/i.test(x.claim_id||''))box.appendChild(item(LSI.rp,'Reposten (LBRY-Netz) …',()=>{lsClose();window.repostOpen(x)}));
  box.appendChild(item(LSI.later,'Später ansehen',async()=>{await lsToggle('later',x);main()},lsHas('later',x.claim_id)));
  box.appendChild(item(LSI.add,'Zu Liste hinzufügen …',()=>pick()));
  if(!GUEST&&x.sd_hash&&!x.fee){const p=(allStreams||[]).some(s=>s.sd===x.sd_hash&&s.pin);box.appendChild(item(PNS,T0(p?'Langfristig gesichert':'Langfristig sichern'),async()=>{lsClose();if(p){pnDel(x.sd_hash);return}metaPut(x);if(await pnAdd([x.sd_hash],x.size))rToast('<span class="x">✓</span> '+T0('Wird gesichert. Du findest es in der Bibliothek unter „Gesichert“.'))},p))}
  if(x.sd_hash)box.appendChild(item(LSI.sh,'Teilen',()=>{lsClose();shareOpen({sd:x.sd_hash,title:x.title||x.name,claim_id:x.claim_id,size:x.size,name:x.name,thumb:x.thumbnail||''})}));
  if(cdOwn(x))box.appendChild(item('<svg viewBox="0 0 24 24"><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"/></svg>','Aus dem Netz löschen …',()=>cdOpen(x,box,main)));
  if(x.claim_id&&window.fdVideo&&!(typeof GUEST!=='undefined'&&GUEST))box.appendChild(item('<svg viewBox="0 0 24 24"><path d="M4 5h16v11H9l-5 4z"/></svg>','Diskussion im Feed',()=>{lsClose();window.fdVideo({vid:x.claim_id,title:x.title||x.name||'',chan:chanOfUrl(x.url)||cleanName(x._chan)||'',thumb:x.thumbnail||''})}));
  if(x.sd_hash&&/^[0-9a-f]{40}$/i.test(x.channel_id||'')&&!(typeof GUEST!=='undefined'&&GUEST))box.appendChild(item('<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="6"/><path d="M16 16l5 5"/></svg>','Wer hat das noch?',()=>{lsClose();whoHas(x)}));
  box.appendChild(item(LSI.ls,'Meine Listen öffnen',()=>{lsClose();lsOpen()}))}
 function pick(){box.textContent='';box.appendChild(el('div','lmt','Zu Liste hinzufügen'));
  LS.lists.filter(l=>l.id!=='later').forEach(l=>box.appendChild(item(LSI.ls,l.title+' ('+l.items.length+')',async()=>{await lsToggle(l.id,x);pick()},lsHas(l.id,x.claim_id))));
  const nw=el('div','lmnew');const inp=document.createElement('input');inp.type='text';inp.placeholder='Neue Liste …';inp.maxLength=80;const ok=el('button',null,'Anlegen');ok.type='button';
  ok.onclick=async()=>{const t=inp.value.trim();if(!t)return;ok.disabled=true;const id='p'+Date.now().toString(36);const j=await lsCall('/api/lists/new?'+lsQ({id:id,title:t}));if(j&&j.ok)await lsToggle(id,x);else if(j&&j.error)claimMsg(j.error);pick()};
  inp.onkeydown=e=>{if(e.key==='Enter')ok.click()};nw.appendChild(inp);nw.appendChild(ok);box.appendChild(nw);
  box.appendChild(item('<svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6"/></svg>','Zurück',main))}
 main()}
let lsCur=null;
async function lsOpen(){const d=$('lsdlg');d.hidden=false;lsCur=null;await lsLoad();lsPaint()}
function lsPaint(){
 const b=$('lsbody'),t=$('lstitle');b.textContent='';t.translate=!lsCur||lsCur==='repost';
 if(lsCur==='repost'){t.textContent='Reposts';const back=el('button','alt','← Alle Listen');back.onclick=()=>{lsCur=null;lsPaint()};b.appendChild(back);const box=el('div');box.style.marginTop='8px';b.appendChild(box);picksRows(box,true);return}
 if(lsCur){const l=lsList(lsCur);if(!l){lsCur=null;return lsPaint()}t.textContent=l.id==='later'?T0(l.title):l.title;
  const bar=el('div','inl');bar.style.cssText='gap:6px;flex-wrap:wrap;margin-bottom:6px';const back=el('button','alt','← Alle Listen');back.onclick=()=>{lsCur=null;lsPaint()};bar.appendChild(back);
  if(l.id!=='later'){const rn=el('button','alt','Umbenennen');rn.onclick=async()=>{const n=prompt('Neuer Name',l.title);if(n&&n.trim()){await lsCall('/api/lists/rename?'+lsQ({id:l.id,title:n.trim()}));lsPaint()}};bar.appendChild(rn);
   const dl=el('button','alt','Liste löschen');dl.onclick=async()=>{if(confirm('Liste „'+l.title+'“ löschen? Die Videos selbst bleiben erhalten.')){await lsCall('/api/lists/drop?'+lsQ({id:l.id}));lsCur=null;lsPaint()}};bar.appendChild(dl)}
  b.appendChild(bar);
  if(!l.items.length)b.appendChild(el('div','sm mut','Noch leer. Tippe bei einem Video auf ⋯ und wähle „'+(l.id==='later'?'Später ansehen':'Zu Liste hinzufügen')+'“.'));
  l.items.slice().sort((a,c)=>c.t-a.t).forEach(i=>{const r=el('div','lrow');const u=i.thumb&&thumbSrc(i.thumb);if(u&&thumbs){const im=new Image();im.alt='';im.loading='lazy';im.src=u;r.appendChild(im)}
   const tx=el('div','lt');tx.appendChild(el('b',null,i.title||i.name));tx.appendChild(el('small',null,i.author||''));tx.translate=false;tx.onclick=()=>lsOpenItem(i);r.appendChild(tx);
   const x=el('button','alt','✕');x.title='Entfernen';x.onclick=async()=>{await lsCall('/api/lists/del?'+lsQ({id:l.id,claim:i.claim_id}));lsPaint()};r.appendChild(x);b.appendChild(r)});return}
 t.textContent='Listen';
 const mkrow=(title,n,fn)=>{const r=el('div','lrow');const tx=el('div','lt');tx.appendChild(el('b',null,title));tx.firstChild.translate=false;tx.appendChild(el('small',null,n+(n===1?' Eintrag':' Einträge')));tx.onclick=fn;r.appendChild(tx);b.appendChild(r)};
 mkrow('Reposts',(picks||[]).filter(p=>p.kind!=='comment').length,()=>{lsCur='repost';lsPaint()});
 LS.lists.forEach(l=>mkrow(l.id==='later'?T0(l.title):l.title,l.items.length,()=>{lsCur=l.id;lsPaint()}));
 const nw=el('div','lmnew');const inp=document.createElement('input');inp.type='text';inp.placeholder='Neue Liste …';inp.maxLength=80;const ok=el('button',null,'Anlegen');ok.type='button';
 ok.onclick=async()=>{const v=inp.value.trim();if(!v)return;const j=await lsCall('/api/lists/new?'+lsQ({id:'p'+Date.now().toString(36),title:v}));if(j&&j.ok)lsPaint();else claimMsg((j&&j.error)||'Fehler')};
 inp.onkeydown=e=>{if(e.key==='Enter')ok.click()};nw.appendChild(inp);nw.appendChild(ok);b.appendChild(nw)}
$('lsclose').onclick=()=>{$('lsdlg').hidden=true};
let picks=[],pickIds=new Set();
function picksSet(j){if(j&&j.ok){picks=j.picks||[];pickIds=new Set(picks.map(p=>p.id));picksPaint()}}
async function picksLoad(){try{picksSet(await (await fetch('/api/picks')).json())}catch(e){}}
async function pickToggle(o){
 const on=pickIds.has(o.id);
 const u=on?'/api/picks/del?id='+encodeURIComponent(o.id):'/api/picks/add?kind='+o.kind+'&id='+encodeURIComponent(o.id)+'&claim_id='+encodeURIComponent(o.claim_id||'')+'&name='+encodeURIComponent(o.name||'')+'&author='+encodeURIComponent(o.author||'')+'&title='+encodeURIComponent(o.title||'')+'&text='+encodeURIComponent((o.text||'').slice(0,300));
 try{const j=await (await fetch(u,{method:'POST'})).json();if(!j.ok){claimMsg(j.error||'Fehler');return}picksSet(j)}catch(e){claimMsg('nicht erreichbar')}}
function pkLabel(b,on){b.textContent='';if(typeof SHI!=='undefined'){const i=document.createElement('span');i.className='pkic';i.innerHTML=SHI.heart;b.appendChild(i)}b.appendChild(document.createTextNode(on?'Repost ✓':'Repost'))}
function pickBtn(o){const b=el('button','alt');pkLabel(b,pickIds.has(o.id));b.type='button';b.dataset.pk=o.id;
 b.onclick=async()=>{b.disabled=true;await pickToggle(o);b.disabled=false};return b}
function picksRows(box,own){
 box.textContent='';
 if(!picks.length){if(own)box.appendChild(el('div','sm mut','Noch nichts gepostet. Tippe bei Videos, Beiträgen oder Kommentaren auf „Reposten".'));return}
 picks.forEach(p=>{const r=el('div','mcm');const b=el('div');b.style.cssText='min-width:0;flex:1';
  if(p.kind==='comment'){const t=el('div','t');t.appendChild(el('b',null,p.author||'Kommentar'));t.appendChild(document.createTextNode(' · Kommentar'));b.appendChild(t);b.appendChild(el('div','x','„'+p.text+'“'))}
  else{const t=el('div','x',p.title||p.name);t.style.fontWeight='700';if(p.name){t.style.cursor='pointer';t.onclick=()=>{showTab('suchen');window.scrollTo(0,0);doSearch('lbry://'+p.name+'#'+p.claim_id,'resolve')}}b.appendChild(t);
   b.appendChild(el('div','t',(p.author?p.author+' · ':'')+relDate(p.time)))}
  r.appendChild(b);
  if(own){const x=el('button','alt','Entfernen');x.type='button';x.onclick=()=>pickToggle({id:p.id});r.appendChild(x)}
  box.appendChild(r)})}
function picksPaint(){
 const m=$('mypicks');if(m){picksRows(m,!GUEST);if(m.parentNode)m.parentNode.hidden=GUEST&&!picks.length}
 document.querySelectorAll('button[data-pk]').forEach(b=>{pkLabel(b,pickIds.has(b.dataset.pk));b.classList.toggle('on',pickIds.has(b.dataset.pk))})}
picksLoad();

/* ---- Meine Inhalte: auflisten und löschen ---- */
let mcQuote=null;
function mcReset(){meReset();mcQuote=null;$('mcbox').style.display='none';$('mcname').value='';$('mcpw').value='';$('mcmsg').textContent=''}
/*Die Liste selbst steht in 24r (Creator-Bereich)*/
function contentsOpen(quiet){if(GUEST)return;if(quiet!==true)$('mycontent').scrollIntoView({behavior:'smooth',block:'start'});teil('creator').then(()=>window.ciLoad&&window.ciLoad()).catch(()=>{})}
async function mcPost(path,obj){const r=await fetch('/api/abandon/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
/*c: Eintrag mit txid und vout, oder {channel: Claim-ID}*/
async function mcPreview(c,btn){
 mcReset();$('mcdone').textContent='';btn.disabled=true;
 try{const j=await mcPost('preview',c.channel?{channel:c.channel}:{txid:c.txid,vout:c.vout});
  if(!j.ok){$('mcdone').textContent=j.error||'Fehler';return}
  const ch=j.kind==='channel',n=$('mcname');mcQuote={txid:j.txid,vout:j.vout,expect_amount:j.amount,expect_fee:j.fee};mcQuote.name=ch?j.name:'';
  $('mct').translate=false;$('mct').textContent=ch?(LANG==='de'?'Kanal '+j.name+' löschen?':'Delete channel '+j.name+'?'):LANG==='de'?'„'+(j.title||j.name)+'“ löschen?':'Delete “'+(j.title||j.name)+'”?';
  const s=$('mcsum');s.textContent='';
  [['Adresse',j.name,1],['Einsatz zurück',lbc(j.amount)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')']].forEach(x=>{const d=el('div');d.appendChild(el('span','mut',x[0]+': '));d.appendChild(x[2]?rawEl(x[1]):document.createTextNode(x[1]));s.appendChild(d)});
  const say=t=>{s.appendChild(el('div',ch?'':'mut',t)).style.marginTop='6px'};
  if(ch){say('Der Kanal verschwindet nach der Bestätigung (ca. 5 Minuten) für alle und kommt nicht wieder. Wer ihm folgt, verliert ihn. Kommentare gehen in seinem Namen nicht mehr.');
   if(j.entries)say(LANG==='de'?(j.entries===1?'Ein Eintrag von dir gehört':j.entries+' Einträge von dir gehören')+' zu diesem Kanal. Sie bleiben im Netz, stehen dann aber ohne Kanal da und lassen sich nur noch löschen, nicht mehr ändern. Willst du sie nicht behalten, lösche zuerst sie.':(j.entries===1?'One of your entries belongs':j.entries+' of your entries belong')+' to this channel. They stay on the network, but without a channel, and can only be deleted, no longer changed. If you do not want to keep them, delete them first.');
   n.placeholder=(LANG==='de'?'Zur Bestätigung den Namen eintippen: ':'Type the name to confirm: ')+j.name}
  else say(j.kind==='collection'?'Die Playlist verschwindet nach der Bestätigung (ca. 5 Minuten) aus dem Netz. Die Videos darin bleiben.':'Der Eintrag verschwindet nach der Bestätigung (ca. 5 Minuten) aus dem Netz. Wer ihn schon geladen hat, behält seine Kopie.');
  n.value='';n.hidden=!ch;$('mcbox').style.display='';$('mcbox').scrollIntoView({behavior:'smooth',block:'center'});
 }catch(e){$('mcdone').textContent='nicht erreichbar'}finally{btn.disabled=false}}
$('mccancel').onclick=mcReset;
$('mcgo').onclick=async()=>{
 if(!mcQuote)return;const pw=$('mcpw').value,m=$('mcmsg');if(mcQuote.name&&$('mcname').value.trim().replace(/^@/,'').toLowerCase()!==mcQuote.name.replace(/^@/,'').toLowerCase()){m.textContent='Der Name stimmt nicht';return}if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('mcgo').disabled=true;
 try{const ch=mcQuote.name,j=await mcPost('send',Object.assign({pw:pw},mcQuote));$('mcpw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  mcReset();const d=$('mcdone');d.textContent='Gesendet. Transaktion ';d.appendChild(txLink(j.txid));d.appendChild(document.createTextNode(ch?'. Der Kanal verschwindet nach der Bestätigung.':'. Der Eintrag verschwindet nach der Bestätigung.'));wShownXpub='';if(ch){rToast(T0('Kanal gelöscht. Er verschwindet nach der Bestätigung (ca. 5 Minuten) für alle.'));myEdit=false;loadChannels()}else if(window.pnLoad)window.pnLoad(true)
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.'}finally{$('mcgo').disabled=false}};

/* ---- Meine Inhalte: Titel, Beschreibung, Tags, Preis, Lizenz, Vorschaubild und Datei ändern ---- */
let meCur=null,meQuote=null,meNew=null,meText=null,meSeq=0;
/*Nach jeder Änderung am Formular gelten die geprüften Kosten nicht mehr*/
function meDirty(){if(!meQuote)return;meQuote=null;$('mesum').style.display='none';$('mepw').style.display='none';$('mego').textContent='Kosten prüfen'}
function meReset(){const b=$('mebox');if(!b)return;/*Eine schon geladene neue Datei bleibt auf dem Node*/if(meNew&&meNew.up&&window.rToast)rToast(T0('Die neue Datei liegt unter „Vorbereitet“.'));
 meSeq++;meCur=null;meNew=null;meText=null;meQuote=null;b.style.display='none';$('mesum').style.display='none';$('mepw').style.display='none';$('mepw').value='';['memsg','methmsg','mefmsg'].forEach(i=>{$(i).textContent=''});$('metx').hidden=true;$('metx').value='';$('mefv').removeAttribute('src');$('mego').textContent='Kosten prüfen'}
function meThumb(src){const i=$('methimg');if(src){i.src=src;i.hidden=false;$('methph').hidden=true;$('methdel').hidden=false}else{i.removeAttribute('src');i.hidden=true;$('methph').hidden=false;$('methdel').hidden=true}}
const meIsText=c=>/^text\/(markdown|plain)/.test(c.media_type||'')&&(c.size||0)<300000;
function meFile(){const c=meCur,n=meNew;$('mefn').textContent=n?n.name+' · '+fmt(n.size):(c.file?c.file+' · ':'')+fmt(c.size||0);$('mefno').hidden=!n;$('metxt').hidden=!!n||!meIsText(c)||!c.sd||!$('metx').hidden;$('mefsel').hidden=!!n||!$('mefsel').options.length||$('mefsel').options.length<2}
/*Anderswo dürfen Texte länger sein: So lang wie bisher dürfen sie bleiben*/
function meText0(i,v,n){i.maxLength=Math.max(n,(v||'').length);i.value=v||''}
/*c: Eintrag aus „Meine Inhalte“, i: was der Node sonst noch über ihn weiß (Datei, SD-Hash)*/
function meOpen(c,i){mcReset();$('mcdone').textContent='';meCur=Object.assign({},c,{file:(i&&i.file_name)||c.file_name||'',sd:(i&&i.sd_hash)||c.sd_hash||''});$('met').translate=false;$('met').textContent=LANG==='de'?'„'+(c.title||c.name)+'“ ändern':'Edit “'+(c.title||c.name)+'”';
 meText0($('meti'),c.title,200);meText0($('mede'),c.description,1500);$('meta').value=c.tags||'';window.feeSet('me',c.fee);
 const l=$('melic');l.textContent='';[...$('public').options].forEach(o=>l.appendChild(o.cloneNode(true)));if(c.license&&!c.lic){const o=el('option',null,T0('Bisherige Lizenz')+': '+c.license);o.value='alt';l.insertBefore(o,l.firstChild);l.value='alt'}else l.value=c.lic||'';
 $('methumb').value=c.thumbnail||'';$('methad').open=false;meThumb(c.thumbnail?thumbSrc(c.thumbnail):'');
 $('mefsel').textContent='';$('metx').hidden=true;meFile();const me=meSeq;
 fetch('/api/upload').then(r=>r.json()).then(j=>{if(me!==meSeq)return;const s=$('mefsel'),a=(j.mine||[]).filter(x=>x.publishable&&!x.pub&&!x.queued);s.textContent='';s.appendChild(el('option',null,'Oder eine vorbereitete Datei nehmen'));s.firstChild.value='';a.forEach(x=>{const o=el('option',null,x.name+' · '+fmt(x.size));o.value=x.sd_hash;o.translate=false;o._x=x;s.appendChild(o)});meFile()}).catch(()=>{});
 $('mebox').style.display='';$('mebox').scrollIntoView({behavior:'smooth',block:'center'})}
/*Maße und Länge eines Videos liest der Browser aus der vorbereiteten Datei*/
function meProbe(n){return new Promise(ok=>{const v=$('mefv');let t=0;const end=()=>{clearTimeout(t);v.onloadedmetadata=v.onerror=null;ok()};v.onloadedmetadata=()=>{Object.assign(n,{w:v.videoWidth|0,h:v.videoHeight|0,dur:Math.round(v.duration||0)});end()};v.onerror=end;t=setTimeout(end,8000);v.src='/file/'+n.sd_hash+'?live=1&size='+Math.round(n.size)})}
async function meTake(n){const me=meSeq;meNew=n;meDirty();meFile();if(/\.(mp4|m4v|mov|webm|mkv|avi|ogv|mpe?g|ts)$/i.test(n.name))await meProbe(n);if(me===meSeq&&meNew===n)$('mefmsg').textContent=T0('Die alte Datei bleibt auf deinem Node, bis du sie in der Bibliothek löschst. Wer sie schon geladen hat, behält seine Kopie.')}
function meBody(){const c=meCur,b={txid:c.txid,vout:c.vout,title:$('meti').value,description:$('mede').value,tags:$('meta').value,...window.feeEdit('me',c.fee)},l=$('melic').value,t=$('methumb').value.trim();
 if(l!=='alt'&&l!==(c.lic||''))b.license=l;if(t!==(c.thumbnail||''))b.thumb=t;if(meNew)Object.assign(b,{sd_hash:meNew.sd_hash,w:meNew.w||0,h:meNew.h||0,dur:meNew.dur||0});return b}
async function mePost(path,obj){const r=await fetch('/api/update/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
['meti','mede','meta','mecur','meamt','melic','methumb','metx'].forEach(i=>$(i).addEventListener('input',meDirty));
$('methumb').addEventListener('change',()=>meThumb($('methumb').value.trim()?thumbSrc($('methumb').value.trim()):''));
$('methfile').onclick=()=>$('methin').click();$('methdel').onclick=()=>{$('methumb').value='';meThumb('');$('methmsg').textContent='';meDirty()};
$('methin').onchange=async()=>{const f=$('methin').files&&$('methin').files[0],m=$('methmsg'),me=meSeq;$('methin').value='';if(!f)return;m.textContent=T0('lade hoch …');
 try{const r=await thumbUp(...await picRead(f));if(me!==meSeq)return;$('methumb').value=r.url;meThumb(URL.createObjectURL(r.blob));meDirty();m.textContent=T0('Hochgeladen')+(r.https?'':' – '+T0('ohne HTTPS zeigen Odysee und andere Seiten das Bild eventuell nicht'))}catch(e){if(me===meSeq)m.textContent=T0(e.message)}};
$('mefpick').onclick=()=>$('mefin').click();
$('mefin').onchange=async()=>{const f=$('mefin').files&&$('mefin').files[0],m=$('mefmsg'),me=meSeq,b=$('mefpick');$('mefin').value='';if(!f)return;b.disabled=$('mego').disabled=true;
 try{const r=await fileReady(f,f.name,x=>{if(me===meSeq)m.textContent=x});if(me!==meSeq)return;r.up=true;$('metx').hidden=true;meText=null;await meTake(r)}catch(e){if(me===meSeq)m.textContent=T0(e.message)}finally{b.disabled=$('mego').disabled=false}};
$('mefsel').onchange=()=>{const o=$('mefsel').selectedOptions[0];if(o&&o._x)meTake({sd_hash:o._x.sd_hash,name:o._x.name,size:o._x.size})};
$('mefno').onclick=()=>{meNew=null;$('mefsel').value='';$('mefmsg').textContent='';$('mefv').removeAttribute('src');meDirty();meFile()};
/*Beitrag: Der Text ist die Datei. Er wird erst beim Prüfen der Kosten neu gespeichert*/
$('metxt').onclick=async()=>{const m=$('mefmsg'),me=meSeq,c=meCur;$('metxt').disabled=true;m.textContent=T0('lade …');try{const t=await relText({sd_hash:c.sd,size:c.size,name:c.name,file_name:c.file,title:c.title});if(me!==meSeq)return;meText=t;const x=$('metx');x.value=t;x.hidden=false;m.textContent='';meFile();x.focus()}catch(e){if(me===meSeq)m.textContent=T0('Der Text konnte nicht geladen werden. Vielleicht fehlen gerade Peers, versuche es gleich noch einmal.')}finally{$('metxt').disabled=false}};
async function meTextUp(){const t=$('metx').value;if(meText===null||t===meText)return;if(!t.trim())throw new Error('Bitte einen Text schreiben');
 /*Kurze Beiträge tragen ihren Text auch als Beschreibung, sie wird mitgenommen*/if($('mede').value.trim()===meText.trim().slice(0,1500).trim())$('mede').value=t.slice(0,1500);
 const n=(meCur.file||meCur.name+'.md').replace(/\.[^.]+$/,'')+'-'+Date.now().toString(36).slice(-4)+'.md',r=await fileReady(new Blob([t],{type:'text/markdown'}),n,x=>{$('memsg').textContent=x});meNew=r;meText=t}
$('mecancel').onclick=meReset;
$('mego').onclick=async()=>{
 if(!meCur)return;const m=$('memsg');
 if(!$('meti').value.trim()){m.textContent='Bitte einen Titel angeben';return}
 $('mego').disabled=true;
 try{
  if(!meQuote){m.textContent='prüfe …';try{await meTextUp()}catch(e){m.textContent=T0(e.message);return}m.textContent='prüfe …';const b=meBody(),j=await mePost('preview',b);
   if(!j.ok){m.textContent=j.error||'Fehler';return}
   meQuote={fee:j.fee};const s=$('mesum');s.textContent='';const lic=$('melic').selectedOptions[0];
   /*Drittes Feld: Name von einem Menschen, wird nicht übersetzt*/[['Adresse',j.name,1],...('fee_cur' in b?[['Neuer Preis',b.fee_cur?b.fee_amt+' LBC':T0('Kostenlos')]]:[]),...('license' in b?[['Neue Lizenz',b.license?lic.textContent:T0('Keine Angabe')]]:[]),...('thumb' in b?[['Vorschaubild',T0(b.thumb?'wird ausgetauscht':'wird entfernt')]]:[]),...(meNew?[['Neue Datei',meNew.name+' · '+fmt(meNew.size),1]]:[]),
    ['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Einsatz','bleibt unverändert ('+lbcS(j.bid)+')']].forEach(x=>{const d=el('div');d.appendChild(el('span','mut',T0(x[0])+': '));d.appendChild(x[2]?rawEl(x[1]):document.createTextNode(x[1]));s.appendChild(d)});
   s.appendChild(el('div','mut','Die Änderung ist nach der Bestätigung (ca. 5 Minuten) im Netz sichtbar.')).style.marginTop='4px';
   s.style.display='';$('mepw').style.display='';$('mego').textContent='Änderung senden';m.textContent='';return}
  const pw=$('mepw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
  m.textContent='signiere und sende …';
  const j=await mePost('send',Object.assign(meBody(),{pw:pw,expect_fee:meQuote.fee}));$('mepw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  meNew=null;meReset();const d=$('mcdone');d.textContent='Gesendet. Transaktion ';d.appendChild(txLink(j.txid));d.appendChild(document.createTextNode('. Die Änderung erscheint nach der Bestätigung.'));loadPublished()
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.'}finally{$('mego').disabled=false}};

/* ---- Netz-Ring: bekannte Kontakte auf dem ID-Kreis, Suchpfade als Lichtstrahl, Auslieferungen als Welle ---- */
/* Farben für Ring, Globus und Blob-Flug: a = Hauptfarbe, h = heller Ton (Kontakte), d = dunkler Ton, g0/g1 = Grund. Gesetzt von colApply() */
const RCOL={a:'111,184,168',b:'111,184,168',h:'170,250,240',d:'60,130,140',g0:'14,40,52',g1:'5,14,22',bl:'111,184,168',k:''};
const RG={self:0,nodes:[],net:null,traces:[],seen:{},anims:[],waves:[],blobs:[],tr:[],tseen:new Set(),tin:0,tout:0,lastBlobs:null,open:false,ok:false,geo:false,gstate:0,me:null,g:[]};
function ringAng(p){return (p-RG.self)*Math.PI*2-Math.PI/2}
function ringPt(p,R,cx,cy){const a=ringAng(p);return [cx+Math.cos(a)*R,cy+Math.sin(a)*R]}
async function ringPoll(){if(GUEST||document.hidden)return;
 try{const j=await (await fetch('/api/ring')).json();if(!j.ok)return;RG.ok=true;RG.self=j.self;RG.nodes=j.nodes||[];RG.net=j.netsize;RG.geo=!!j.geo;RG.gstate=j.geo_state||0;RG.me=j.me||null;RG.g=j.gnodes||[];
  {const nowp=performance.now();let ti=0,to=0;(j.traffic||[]).forEach(q=>{const id=Math.round((Date.now()-q[3])/25)+':'+q[0]+':'+q[1]+':'+q[2];if(q[2])ti++;else to++;if(RG.tseen.has(id)||q[3]>1600)return;RG.tseen.add(id);RG.tr.push({t0:nowp-q[3],ll:[q[0],q[1]],dir:q[2]});RV.log([q[0],q[1]],q[2]?'in':'out');if(RG.tr.length>140)RG.tr.shift()});RG.tin=ti;RG.tout=to;if(RG.tseen.size>1500)RG.tseen=new Set()}
  (j.traces||[]).slice().reverse().forEach(t=>{const id=Math.round((Date.now()-t.ago_ms)/50);if(RG.seen[id])return;RG.seen[id]=1;
   if(Date.now()-(Date.now()-t.ago_ms)>20000&&RG.anims.length===0&&Object.keys(RG.seen).length>1)return;RG.anims.push({t0:performance.now(),g:t.ghops||[],hops:t.hops,key:t.key,value:t.value,ago:t.ago_ms})});
  RG.traces=j.traces||[];
  if(Object.keys(RG.seen).length>200)RG.seen={};
  if(RG.open)ringInfo()}catch(e){}}
function ringWave(){RG.waves.push({t0:performance.now()})}
function ringReg(){const el=$('ringreg');if(!el)return;const cnt=(arr,f)=>{const m={};arr.forEach(q=>{const k=regOf(f(q)[0],f(q)[1]);m[k]=(m[k]||0)+1});return Object.entries(m).sort((a,b)=>b[1]-a[1]).map(x=>x[0]+' '+x[1]).join(' · ')};
 let t='';if(RG.g&&RG.g.length)t+='Deine Kontakte nach Region: '+cnt(RG.g,q=>q);const bl=(RG.blobs||[]).filter(b=>b.ll);if(bl.length)t+=(t?'\n':'')+'Blobs der letzten Videos kamen aus: '+cnt(bl,b=>b.ll);if(RG.tin||RG.tout)t+=(t?'\n':'')+'Live (20 s): '+RG.tin+' Anfragen an dich (blau), '+RG.tout+' von dir (orange)';el.style.whiteSpace='pre-line';el.textContent=t}
function ringInfo(){ringReg();RV.chips();if(RV.sel)RV.upd();else if(!RG.sel&&$('ringsel'))$('ringsel').textContent=RV.hint[RV.view()]||'';const t=RG.traces[0];$('rings').textContent=(RG.net?'ca. '+nf(RG.net)+' aktive Nodes im Netz (geschätzt), ':'')+RG.nodes.length+' davon kennt dein Node direkt.'+(RG.geo&&RV.view()!=='ring'?' Orte auf ca. 25 km gerundet, keine IPs. IP-Ortung: DB-IP.com (CC BY 4.0).':(RG.gstate===1?' Ortsdaten werden geladen …':''))+(t?' Letzte Suche: '+t.hops.length+' Schritte, vor '+Math.max(1,Math.round(t.ago_ms/1000))+' s.':'')}
/* ---- Globus: grobe Umrisse der Landmassen als Punktraster (lon,lat), keine externe Karte nötig ---- */
const GL={lam:0,phi:.38,drag:false,t:0,dots:null};
function globeLand(){
 const P={
 na:[[-168,66],[-162,70],[-156,71],[-141,70],[-128,70],[-115,68],[-95,72],[-85,70],[-82,66],[-94,62],[-93,58],[-85,55],[-80,52],[-78,58],[-77,62],[-70,60],[-64,60],[-60,55],[-56,52],[-60,47],[-66,45],[-70,43],[-70,41],[-74,40],[-76,35],[-81,31],[-80,26],[-82,25],[-83,29],[-89,30],[-94,29],[-97,27],[-97,22],[-95,19],[-91,19],[-90,21],[-87,21],[-88,16],[-84,15],[-83,10],[-79,9],[-77,8],[-80,7],[-85,10],[-87,13],[-92,15],[-96,16],[-105,20],[-106,23],[-110,27],[-113,31],[-115,30],[-110,23],[-112,25],[-115,29],[-117,33],[-121,35],[-124,40],[-124,46],[-125,49],[-130,54],[-135,58],[-141,60],[-148,60],[-152,58],[-158,57],[-164,55],[-158,59],[-162,61],[-166,62],[-165,64]],
 gr:[[-73,78],[-60,82],[-30,83],[-20,80],[-20,72],[-24,70],[-40,65],[-44,60],[-50,62],[-54,68],[-58,75]],
 sa:[[-77,8],[-72,12],[-62,11],[-52,5],[-50,0],[-44,-2],[-35,-5],[-35,-9],[-39,-15],[-41,-22],[-48,-26],[-53,-34],[-58,-38],[-62,-39],[-65,-42],[-67,-46],[-69,-51],[-68,-55],[-72,-54],[-75,-48],[-73,-40],[-71,-30],[-70,-18],[-76,-14],[-81,-6],[-80,-2],[-78,2]],
 eu:[[-9,37],[-9,39],[-9,43],[-2,43.5],[-1.5,46],[-4.5,48],[-1.5,48.7],[2,51],[4,52],[7,53.5],[8.7,54],[8.5,57],[10.5,57.7],[10.2,55],[12,54.3],[14,54],[18,54.7],[21,55.5],[21,57],[24,57.3],[24,59],[28,59.7],[30,60],[25,60],[22,60],[21.5,61],[21.5,63],[25,65],[24,66],[21,65],[17.5,62],[17,60.5],[19,59.5],[16.5,57],[14,55.5],[12.5,56],[11,59],[8,58],[6,58.5],[5,60],[5,62],[8,63.5],[12,66],[15,68],[19,70],[26,71],[31,70],[33,69.3],[41,67],[36,66],[34,65.5],[36,64],[40,64.5],[44,66],[44,68],[46,68],[53,68.5],[60,69],[66,69],[68,71],[73,72.5],[78,72.5],[81,73.5],[87,75],[95,76],[104,77.5],[113,74],[125,73],[129,71],[140,72.5],[150,71],[160,69.5],[170,70],[180,69],[180,65],[176,65],[178,64],[172,61],[164,60],[162,57.5],[160,54],[156.5,51],[156,56],[160,61],[155,59.5],[150,59.5],[143,59.3],[139,57],[137,54],[141,53],[141,48],[137,45],[132,43],[129,41],[129.5,37],[126.5,34.5],[126.5,37.5],[125,39.5],[121.5,39],[121.5,41],[118,39],[119,37],[122.5,37],[120,34],[121.5,31],[122,29],[119,25],[116,22.5],[111,21],[109.5,21.5],[108,21.5],[106.5,18.5],[109,15],[109,12],[106,9.5],[104.5,8.5],[105,10.5],[103,10.8],[100.5,13.5],[99.5,10],[100.5,7],[103.5,4],[103.3,1.5],[101.5,2.7],[100.2,5.5],[98.3,8],[98.5,13],[97.5,16.5],[94.5,16],[94,19.5],[92,21],[90.5,22.5],[87,21.5],[84,19],[80.5,15.5],[80,11],[79.5,10],[77.5,8],[76,10],[74,15],[72.8,20],[72.5,21.5],[70,21],[68.5,23.5],[66.5,25],[62,25],[57,25.5],[56.5,27],[54,26.5],[50,30],[48.5,30],[48,29],[50,26],[51.5,24.5],[54,24],[56,26],[56.5,24.5],[59.5,22.5],[58,20],[55,17],[52,16],[48,14],[44,12.7],[42.5,16],[39,21],[36,26.5],[34.5,28],[34.8,29.5],[34.2,31.3],[35,33],[36,36],[35.5,36.7],[32,36.2],[29,36.5],[27,37],[26.5,38.5],[26,40],[29,41],[31,41.2],[35,42],[38,41],[41.5,41.5],[41.5,43],[38,44.5],[37.5,45.5],[35.5,45],[33.5,44.5],[32,46.5],[30.5,46.5],[29,45],[28.5,43.5],[28,42],[26,41],[24,40.5],[23.5,38.5],[22,37],[21,38.5],[19.5,40.5],[19.5,42],[16,43.5],[13.5,45.5],[12.3,45.3],[12.5,44],[14,42],[16,41.5],[18.5,40.2],[16.5,39],[16,38],[15.7,40],[13,41.3],[10.5,43],[9,44.3],[7,43.7],[3,43],[3.2,42],[0.5,40.5],[-0.5,38.5],[-2,36.8],[-5.5,36],[-7,37]],
 af:[[-5.5,35.8],[-2,35.2],[3,36.8],[10,37.2],[11,35],[10,33.5],[15,32.3],[20,32.2],[20,30.5],[25,31.8],[31,31.5],[32.3,31.2],[32.5,29.8],[34,27.5],[35.5,24],[37,21],[38.5,18],[40,15],[43,12.5],[44,10.5],[51,11.8],[51,10],[48,5],[42,-1],[40,-3],[39,-6],[40,-10.5],[40.5,-15],[35,-20],[35.5,-24],[32.5,-26],[32.8,-28.5],[30,-31.5],[27,-33.5],[22,-34.2],[18.5,-34.2],[18,-31],[15,-27],[14.5,-22.5],[11.7,-17.2],[13.5,-12],[12.5,-6],[9,-1],[9.5,3.5],[8,4.5],[5,6],[2,6.3],[-2,5],[-4.5,5.2],[-7.5,4.4],[-11,6.8],[-13.2,8.5],[-15.5,11],[-17,14.5],[-16.5,19],[-16,21],[-13,27.5],[-10,29.5],[-9.8,31],[-8,33.5],[-6,35.8]],
 au:[[114,-22],[114,-26],[115,-34],[118,-35],[123,-34],[129,-31.5],[135,-34.8],[138,-35],[140,-38],[145,-38.5],[150,-37.5],[153,-31],[153.5,-26],[151.5,-23],[146,-18.5],[145,-15],[143.5,-14],[142.5,-10.8],[141.5,-13],[141,-17],[136.5,-15.8],[135.5,-12],[131,-11.2],[129,-14.8],[126,-14],[122.5,-17],[121,-19.5],[117,-20.7]],
 uk:[[-5.5,50],[1.5,51],[1.7,52.8],[-.2,54.3],[-2,56],[-2,57.6],[-3.5,58.6],[-5,58.6],[-6,57],[-5.5,55.5],[-3,54.8],[-3,53.4],[-4.7,52.5],[-5.2,51.7],[-3.5,51.4]],
 ie:[[-10,51.8],[-6,52],[-6,54.7],[-8,55.2],[-10,54]],
 is:[[-24,65.5],[-21.5,63.5],[-16,63.8],[-13.5,65],[-16,66.5],[-22,66.4]],
 jp:[[130.5,31],[132,33.5],[135,33.5],[137,34.5],[140,35],[141,38],[142,40],[140.5,41.5],[139.5,39.5],[137,37],[135.5,35.7],[132,35.5],[130.5,34]],
 hk:[[140,42],[141.5,45.4],[145.5,43.3],[143,42]],
 mg:[[43.5,-23.5],[44,-20],[44.5,-16],[48,-13.5],[50.2,-15.5],[49.5,-18],[47.5,-24.5],[45,-25.5]],
 su:[[95.3,5.5],[98,4],[104,-1],[106,-3.5],[105.8,-5.8],[102,-4],[98.5,.5]],
 bo:[[109,1.5],[111,2],[115,5],[117.5,7],[119,5],[118,1],[116.5,-3.5],[114,-4],[110.5,-3],[109,-.5]],
 jv:[[105.2,-6.8],[108,-6.3],[112.5,-6.8],[114.5,-7.8],[114.4,-8.6],[110,-8.2],[106,-7.3]],
 ng:[[131,-1],[134,-.8],[138,-1.6],[141,-2.6],[145,-4.5],[147.5,-6],[147.5,-8.5],[150.5,-10.5],[147,-10],[143.5,-9],[141,-9.2],[138,-8.3],[137.5,-6.5],[134,-4],[132,-2.8]],
 lz:[[120,18.5],[122,18.5],[122,14],[124,13],[121,13],[120,14.5]],
 md:[[122,7],[126,9.5],[126.5,7],[125,5.8],[123,7]],
 nz1:[[172.7,-34.5],[175.5,-37],[178.5,-37.7],[176,-39.5],[175,-41.5],[173,-39.2],[174.5,-37]],
 nz2:[[172.5,-40.7],[174,-41.5],[171,-44.5],[169,-46.6],[166.5,-46],[168,-44]],
 lk:[[79.7,9.5],[81.8,7.5],[81,6],[80,6],[79.8,8]],
 cu:[[-85,22],[-82,23],[-78,22.5],[-74.2,20.3],[-77.5,19.9],[-81,21.8]],
 hi:[[-74.4,18.5],[-72,19.9],[-68.5,18.6],[-71,17.8]],
 bf:[[-80,73.5],[-72,71],[-67,69],[-62,66.5],[-65,63],[-71,63],[-76,65],[-78,69],[-90,73]],
 vi:[[-118,71],[-105,73],[-100,70],[-110,68.5]],
 el:[[-90,76.5],[-76,78.5],[-62,82],[-80,83],[-92,81]],
 nv:[[52,71],[56,74.5],[68,76.5],[60,74],[55,71]],
 nf:[[-59,47.6],[-56,51.5],[-53,47],[-55,46.8]],
 tw:[[120.1,23],[121.5,25.2],[122,24],[120.8,22]],
 sk:[[142,46],[143.5,49],[143,54],[142,53]],
 an:[[-180,-72],[-150,-75],[-100,-73],[-60,-65],[-30,-72],[0,-70],[40,-68],[90,-66],[140,-67],[180,-72],[180,-90],[-180,-90]]};
 const SEA={ks:[[47,45],[50,46.5],[53,46],[53,42],[54,37],[51,36.7],[49,38],[49,40],[47.5,42]]};
 const inP=(pt,lon,lat)=>{let c=false;for(let i=0,j=pt.length-1;i<pt.length;j=i++){const a=pt[i],b=pt[j];if((a[1]>lat)!==(b[1]>lat)&&lon<(b[0]-a[0])*(lat-a[1])/(b[1]-a[1])+a[0])c=!c}return c};
 const out=[],ST=2.4;
 for(let lat=-88;lat<=88;lat+=ST){const ls=Math.max(ST,ST/Math.cos(lat*Math.PI/180));
  for(let lon=-180;lon<180;lon+=ls){let on=false;for(const k in P){if(inP(P[k],lon,lat)){on=true;break}}
   if(on)for(const k in SEA){if(inP(SEA[k],lon,lat)){on=false;break}}
   if(on)out.push(lat*Math.PI/180,lon*Math.PI/180)}}
 globeLand.P=P;globeLand.SEA=SEA;
 return Float32Array.from(out)}
/* Globus-Oberflächen (Skins): Erde, Nacht, Hologramm. Je Skin einmal eine Textur bauen, dann je Bild pixelweise auf die Kugel abbilden. Ohne Wolken. */
const ER={tex:{},mask:null,W:1024,H:512,cache:{},asin:null};
const SKINS=[['erde','Erde'],['nacht','Nacht'],['holo','Hologramm']];
function skinNow(){let s='erde';try{s=localStorage.getItem('gskin')||'erde'}catch(e){}return SKINS.some(k=>k[0]===s)?s:'erde'}
function earthBuild(skin){if(ER.tex[skin])return;if(!GL.dots)GL.dots=globeLand();const P=globeLand.P,SEA=globeLand.SEA,W=ER.W,H=ER.H,X=lo=>(lo+180)/360*W,Y=la=>(90-la)/180*H;
 const mk=()=>{const c=document.createElement('canvas');c.width=W;c.height=H;return c},path=(x,pt)=>{x.beginPath();pt.forEach((q,i)=>i?x.lineTo(X(q[0]),Y(q[1])):x.moveTo(X(q[0]),Y(q[1])));x.closePath()};
 let sd=7;const rnd=()=>(sd=(sd*16807)%2147483647)/2147483647;
 const M=mk(),m=M.getContext('2d');m.fillStyle='#000';for(const k in P){path(m,P[k]);m.fill()}
 // Land-Maske (ohne Binnenmeere) einmal für alle Skins
 const Ms=mk(),ms=Ms.getContext('2d');ms.drawImage(M,0,0);ms.globalCompositeOperation='destination-out';for(const k in SEA){path(ms,SEA[k]);ms.fill()}
 if(!ER.mask){const md=ms.getImageData(0,0,W,H).data;ER.mask=new Uint8Array(W*H);for(let i=0;i<W*H;i++)ER.mask[i]=md[i*4+3]>127?1:0;ER.asin=new Float32Array(2049);for(let i=0;i<=2048;i++)ER.asin[i]=Math.asin(i/1024-1)}
 const T=mk(),t=T.getContext('2d');
 if(skin==='erde'){
  const og=t.createLinearGradient(0,0,0,H);og.addColorStop(0,'#0a3568');og.addColorStop(.3,'#0e4f94');og.addColorStop(.5,'#115ba3');og.addColorStop(.7,'#0e4f94');og.addColorStop(1,'#0a3568');t.fillStyle=og;t.fillRect(0,0,W,H);
  t.lineJoin='round';t.strokeStyle='rgba(80,185,215,.42)';t.lineWidth=7;for(const k in P){if(k!=='an')path(t,P[k]),t.stroke()}t.strokeStyle='rgba(80,185,215,.3)';t.lineWidth=13;for(const k in P){if(k!=='an')path(t,P[k]),t.stroke()}
  const Lc=mk(),l=Lc.getContext('2d');const lg=l.createLinearGradient(0,0,0,H);[[90,'#f4f8fa'],[75,'#e3ebec'],[67,'#b9c4b4'],[60,'#5f7f4a'],[47,'#4a7c38'],[33,'#6d8b44'],[18,'#3c7a35'],[6,'#27692f'],[-6,'#27692f'],[-18,'#3f7a36'],[-33,'#778a47'],[-46,'#4e7e3b'],[-58,'#7d8a6c'],[-65,'#e8eff1'],[-90,'#f6fafb']].forEach(s=>lg.addColorStop((90-s[0])/180,s[1]));l.fillStyle=lg;l.fillRect(0,0,W,H);
  const dz=(lo,la,rx,ry,col)=>{const g=l.createRadialGradient(0,0,0,0,0,1);g.addColorStop(0,col);g.addColorStop(.7,col);g.addColorStop(1,'rgba(0,0,0,0)');l.save();l.translate(X(lo),Y(la));l.scale(rx/360*W,ry/180*H);l.fillStyle=g;l.beginPath();l.arc(0,0,1,0,7);l.fill();l.restore()};
  dz(10,24,28,8,'rgba(205,172,104,.95)');dz(46,24,13,7,'rgba(200,160,96,.95)');dz(103,41,13,5,'rgba(190,165,115,.8)');dz(132,-25,13,7,'rgba(194,134,82,.95)');dz(22,-23,7,5,'rgba(190,160,100,.8)');dz(-108,34,8,5,'rgba(190,160,110,.75)');dz(-68,-30,3,10,'rgba(170,150,105,.55)');dz(70,32,9,5,'rgba(185,160,110,.7)');dz(-5,0,12,5,'rgba(24,95,40,.55)');dz(-62,-5,12,6,'rgba(20,90,40,.6)');dz(112,-1,9,4,'rgba(22,95,40,.5)');
  for(let i=0;i<2600;i++){l.fillStyle=rnd()<.5?'rgba(20,55,20,.09)':'rgba(230,220,170,.07)';const r=1+rnd()*3.5;l.beginPath();l.arc(rnd()*W,rnd()*H,r,0,7);l.fill()}
  l.globalCompositeOperation='destination-in';l.drawImage(Ms,0,0);t.drawImage(Lc,0,0);
 }else if(skin==='nacht'){
  const og=t.createLinearGradient(0,0,0,H);og.addColorStop(0,'#030a16');og.addColorStop(.5,'#06162c');og.addColorStop(1,'#030a16');t.fillStyle=og;t.fillRect(0,0,W,H);
  const Lc=mk(),l=Lc.getContext('2d');l.fillStyle='#0c1a2e';l.fillRect(0,0,W,H);for(let i=0;i<2200;i++){l.fillStyle=rnd()<.5?'rgba(40,70,110,.10)':'rgba(0,0,0,.14)';l.beginPath();l.arc(rnd()*W,rnd()*H,1+rnd()*3,0,7);l.fill()}
  l.globalCompositeOperation='destination-in';l.drawImage(Ms,0,0);t.drawImage(Lc,0,0);

 }else{
  const og=t.createLinearGradient(0,0,0,H);og.addColorStop(0,'#03101c');og.addColorStop(.5,'#051a2b');og.addColorStop(1,'#03101c');t.fillStyle=og;t.fillRect(0,0,W,H);
  t.strokeStyle='rgba('+RCOL.a+',.20)';t.lineWidth=1;for(let la=-75;la<=75;la+=15){t.beginPath();t.moveTo(0,Y(la));t.lineTo(W,Y(la));t.stroke()}for(let lo=-180;lo<=180;lo+=15){t.beginPath();t.moveTo(X(lo),0);t.lineTo(X(lo),H);t.stroke()}
  const Lc=mk(),l=Lc.getContext('2d');const lg=l.createLinearGradient(0,0,0,H);lg.addColorStop(0,'rgba('+RCOL.a+',.85)');lg.addColorStop(.5,'rgba('+RCOL.a+',.62)');lg.addColorStop(1,'rgba('+RCOL.a+',.85)');l.fillStyle=lg;l.fillRect(0,0,W,H);
  l.strokeStyle='rgba(0,50,60,.28)';l.lineWidth=1;for(let y=0;y<H;y+=4){l.beginPath();l.moveTo(0,y);l.lineTo(W,y);l.stroke()}
  l.globalCompositeOperation='destination-in';l.drawImage(Ms,0,0);t.drawImage(Lc,0,0);
  t.lineJoin='round';t.strokeStyle='rgba('+RCOL.h+',.95)';t.lineWidth=1.6;for(const k in P){if(k!=='an')path(t,P[k]),t.stroke()}
 }
 ER.tex[skin]=t.getImageData(0,0,W,H).data}
/* Kugel zeichnen (Mitte cx,cy; Radius R) */
function earthDraw(c,cx,cy,R,now,dpr){const skin=skinNow();earthBuild(skin);const N=Math.max(48,Math.min(R>60?(R>170?440:300):150,Math.round(R*2*dpr))),key=N;let o=ER.cache[key];if(!o){const cv=document.createElement('canvas');cv.width=cv.height=N;o=ER.cache[key]={cv,x:cv.getContext('2d'),im:null};o.im=o.x.createImageData(N,N)}
 const d=o.im.data,tex=ER.tex[skin],mk=ER.mask,W=ER.W,H=ER.H,c0=Math.cos(GL.phi),s0=Math.sin(GL.phi),lam=GL.lam,Lx=-.55,Ly=.4,Lz=.73,hz=N/2,as=ER.asin,E=skin==='erde',Nt=skin==='nacht',HR=RCOL.a.split(',').map(Number);
 for(let py=0;py<N;py++){const ny=(hz-py-.5)/hz;for(let px=0;px<N;px++){const nx=(px+.5-hz)/hz,r2=nx*nx+ny*ny,i4=(py*N+px)*4;if(r2>=1){d[i4+3]=0;continue}
  const nz=Math.sqrt(1-r2),sp=c0*ny+s0*nz,la=as[Math.round((sp+1)*1024)],lo=Math.atan2(nx,c0*nz-s0*ny)+lam;let u=(lo/6.283185307+.5)%1;if(u<0)u+=1;const tx=(u*W)|0,ty=Math.min(H-1,((.5-la/3.14159265)*H)|0),ti=(ty*W+tx)*4;
  let rr=tex[ti],gg=tex[ti+1],bb=tex[ti+2];
  const lit=nx*Lx+ny*Ly+nz*Lz,df=Math.max(0,lit);
  if(E){const land=mk[ty*W+tx],sh=.3+.78*df;if(!land){const spc=Math.pow(Math.max(0,lit-.15),22)*.9;rr=rr*sh+255*spc;gg=gg*sh+255*spc;bb=bb*sh+245*spc}else{rr*=sh;gg*=sh;bb*=sh}
   const fr=Math.pow(1-nz,3);rr+=(110-rr)*fr*.7;gg+=(175-gg)*fr*.7;bb+=(255-bb)*fr*.8}
  else if(Nt){const sh=.75+.25*df;rr*=sh;gg*=sh;bb*=sh;const fr=Math.pow(1-nz,3);rr+=(70-rr)*fr*.6;gg+=(110-gg)*fr*.6;bb+=(220-bb)*fr*.7}
  else{const sh=.78+.22*nz;rr*=sh;gg*=sh;bb*=sh;const fr=Math.pow(1-nz,2.2);rr+=(HR[0]-rr)*fr*.7;gg+=(HR[1]-gg)*fr*.7;bb+=(HR[2]-bb)*fr*.7}
  d[i4]=rr;d[i4+1]=gg;d[i4+2]=bb;d[i4+3]=255}}
 o.x.putImageData(o.im,0,0);c.save();c.imageSmoothingEnabled=true;c.imageSmoothingQuality='high';c.drawImage(o.cv,cx-R,cy-R,R*2,R*2);c.restore()}
function gProj(lat,lon,R,cx,cy,rise){const p=lat*Math.PI/180,l=lon*Math.PI/180-GL.lam,cp=Math.cos(p),sp=Math.sin(p),cl=Math.cos(l),sl=Math.sin(l),c0=Math.cos(GL.phi),s0=Math.sin(GL.phi),k=1+(rise||0);
 const x=cp*sl*k,y=(c0*sp-s0*cp*cl)*k,z=(s0*sp+c0*cp*cl)*k;return [cx+R*x,cy-R*y,z,(s0*sp+c0*cp*cl)]}
function gVec(lat,lon){const p=lat*Math.PI/180,l=lon*Math.PI/180;return [Math.cos(p)*Math.cos(l),Math.cos(p)*Math.sin(l),Math.sin(p)]}
function gLL(v){const n=Math.hypot(v[0],v[1],v[2])||1;return [Math.asin(v[2]/n)*180/Math.PI,Math.atan2(v[1],v[0])*180/Math.PI]}
function gArc(c,a,b,R,cx,cy,col,w,prog){const va=gVec(a[0],a[1]),vb=gVec(b[0],b[1]);const dot=Math.max(-1,Math.min(1,va[0]*vb[0]+va[1]*vb[1]+va[2]*vb[2])),om=Math.acos(dot);if(om<.001)return null;
 const N=Math.max(8,Math.round(om*18));let last=null;c.strokeStyle=col;c.lineWidth=w;c.beginPath();let pen=false,end=null;
 const lim=Math.max(1,Math.round(N*Math.min(1,prog==null?1:prog)));
 for(let i=0;i<=lim;i++){const t=i/N,s1=Math.sin((1-t)*om)/Math.sin(om),s2=Math.sin(t*om)/Math.sin(om);
  const v=[va[0]*s1+vb[0]*s2,va[1]*s1+vb[1]*s2,va[2]*s1+vb[2]*s2],ll=gLL(v),rise=.22*Math.sin(Math.PI*t)*(om/Math.PI),q=gProj(ll[0],ll[1],R,cx,cy,rise);
  if(q[2]>.02){if(!pen){c.moveTo(q[0],q[1]);pen=true}else c.lineTo(q[0],q[1]);end=q}else pen=false}
 c.stroke();return end}
function globeDraw(cv,big,now){
 const dpr=Math.min(2,window.devicePixelRatio||1),w=cv.clientWidth,h=cv.clientHeight;if(!w)return;
 if(cv.width!==Math.round(w*dpr)){cv.width=Math.round(w*dpr);cv.height=Math.round(h*dpr)}
 if(!GL.dots)GL.dots=globeLand();
 const dt=GL.t?Math.min(80,now-GL.t):0;GL.t=now;if(!GL.drag&&dt&&cv===(RG.open?$('ringbig'):$('ringw')))GL.lam+=dt*(big?0.00009:0.00011)*({voll:1,dezent:.4,aus:0})[animNow()];
 const c=cv.getContext('2d');c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,w,h);
 const cx=w/2,cy=h/2,R=(w/2-(big?36:9))*(big?(GL.z||1):1);if(big)cv.style.borderRadius=(GL.z||1)>1.02?'22px':'';
 // Kugel mit Schein
 const bg=c.createRadialGradient(cx-R*.3,cy-R*.35,R*.1,cx,cy,R*1.02);bg.addColorStop(0,'#0f2c3e');bg.addColorStop(1,'#050e16');
 const sk=skinNow(),ac=RCOL.t||sk==='holo'?[RCOL.h,RCOL.a]:sk==='nacht'?['70,100,220','50,70,200']:['90,170,255','60,130,255'],at=c.createRadialGradient(cx,cy,R*.96,cx,cy,R*1.22);at.addColorStop(0,'rgba('+ac[0]+','+(sk==='nacht'?.35:.5)+')');at.addColorStop(.5,'rgba('+ac[1]+',.16)');at.addColorStop(1,'rgba('+ac[1]+',0)');c.fillStyle=at;c.beginPath();c.arc(cx,cy,R*1.22,0,7);c.fill();
 earthDraw(c,cx,cy,R,now,dpr);
 // Kontakte
 RG.g.forEach((q,i)=>{const p=gProj(q[0],q[1],R,cx,cy,.012);if(p[2]<=.02)return;const tw=.6+.4*Math.sin(now/900+i*1.7);
  c.fillStyle='rgba('+RCOL.h+','+(.45+.45*tw)*Math.min(1,p[2]*2.5)+')';c.beginPath();c.arc(p[0],p[1],(big?2.6:1.5)*(.85+.3*tw),0,7);c.fill()});
 if(big&&RG.sel){const sp=gProj(RG.sel[0],RG.sel[1],R,cx,cy,.012);if(sp[2]>.02){const k=.5+.5*Math.sin(now/260);c.strokeStyle='rgba(255,255,255,'+(.55+.4*k).toFixed(2)+')';c.lineWidth=1.6;c.beginPath();c.arc(sp[0],sp[1],7+3*k,0,7);c.stroke();if(RG.selTxt){c.font='600 12px system-ui,sans-serif';c.textAlign='left';const tw=c.measureText(RG.selTxt).width+16,bx=Math.max(4,Math.min(cx*2-tw-4,sp[0]-tw/2)),by=sp[1]-34;c.fillStyle='rgba(8,18,28,.92)';c.strokeStyle='rgba(120,215,255,.7)';c.lineWidth=1;c.beginPath();if(c.roundRect)c.roundRect(bx,by,tw,22,8);else c.rect(bx,by,tw,22);c.fill();c.stroke();c.fillStyle='#e8f6ff';c.textBaseline='middle';c.textAlign='left';c.fillText(RG.selTxt,bx+8,by+11)}}}
 // Live-Verkehr: blau = Anfrage an dich, orange = deine Anfrage
 if(RG.me&&RG.tr.length){RG.tr=RG.tr.filter(q=>now-q.t0<1300);RG.tr.forEach(q=>{const u=(now-q.t0)/1100;if(u<0||u>1)return;const al=(1-u)*(big?.85:.7),inn=q.dir===1,col=inn?'rgba(120,215,255,'+al.toFixed(2)+')':'rgba(255,185,90,'+al.toFixed(2)+')';
  gArc(c,inn?q.ll:RG.me,inn?RG.me:q.ll,R,cx,cy,col,big?1.4:1,Math.min(1,u*1.7));
  const rp=gProj(q.ll[0],q.ll[1],R,cx,cy,.012);if(rp[2]>.02){c.strokeStyle=col;c.lineWidth=1.2;c.beginPath();c.arc(rp[0],rp[1],2+u*(big?11:6),0,7);c.stroke()}})}
 // Suchpfade als Bögen
 RG.anims=RG.anims.filter(a=>now-a.t0<(a.g.length+1)*260+1800);
 RG.anims.forEach(a=>{const el=now-a.t0,fade=Math.max(0,Math.min(1,1-(el-a.g.length*260)/1800));let prev=RG.me||(a.g[0]?[a.g[0][0],a.g[0][1]]:null);
  for(let i=0;i<a.g.length;i++){const st=i*260;if(el<st)break;const prog=Math.min(1,(el-st)/230),q=a.g[i],ok=q[2];
   const e=prev?gArc(c,prev,q,R,cx,cy,(ok?'rgba(80,160,255,':'rgba(255,120,90,')+(.85*fade)+')',big?1.8:1.1,prog):null;
   if(prog>=1){const p=gProj(q[0],q[1],R,cx,cy,.012);if(p[2]>.02){const fl=Math.max(0,1-(el-st-230)/500);c.fillStyle=ok?'rgba(200,245,255,'+(fade*(.55+.45*fl))+')':'rgba(255,150,120,'+(fade*.7)+')';c.beginPath();c.arc(p[0],p[1],(big?3.4:2.2)+fl*(big?4:2.4),0,7);c.fill()}}
   prev=[q[0],q[1]]}});
 // Wellen bei Auslieferung (Kreise auf der Kugeloberfläche um den eigenen Ort)
 RG.waves=RG.waves.filter(v=>now-v.t0<2400);
 if(RG.me)RG.waves.forEach(v=>{const k=(now-v.t0)/2400,ang=k*Math.PI*.42,la=RG.me[0]*Math.PI/180,lo=RG.me[1]*Math.PI/180;
  c.strokeStyle='rgba('+RCOL.a+','+(.8*(1-k))+')';c.lineWidth=(big?2.4:1.5)*(1-k)+.4;c.beginPath();let pen=false;
  for(let t=0;t<=48;t++){const b=t/48*Math.PI*2,sa=Math.sin(la)*Math.cos(ang)+Math.cos(la)*Math.sin(ang)*Math.cos(b),pl=Math.asin(Math.max(-1,Math.min(1,sa))),ll=lo+Math.atan2(Math.sin(b)*Math.sin(ang)*Math.cos(la),Math.cos(ang)-Math.sin(la)*sa),q=gProj(pl*180/Math.PI,ll*180/Math.PI,R,cx,cy,.004);
   if(q[2]>.02){if(!pen){c.moveTo(q[0],q[1]);pen=true}else c.lineTo(q[0],q[1])}else pen=false}c.stroke()});
 // Blobs, die gerade ankommen: Bogen vom liefernden Peer zum eigenen Knoten, Blob für Blob
 RG.blobs=RG.blobs.filter(b=>now-b.t0<2600);
 if(RG.me)RG.blobs.forEach(b=>{const el=now-b.t0,pr=Math.min(1,el/1500),fd=Math.max(0,1-(el-1500)/1100);
  gArc(c,b.ll,RG.me,R,cx,cy,'rgba('+bCol(b.num)+','+(.8*fd).toFixed(2)+')',big?2.2:1.2,pr);
  const s0=gProj(b.ll[0],b.ll[1],R,cx,cy,.012);if(s0[2]>.02){const k=Math.max(0,1-el/700);c.fillStyle='rgba('+bCol(b.num)+','+(.9*k).toFixed(2)+')';c.beginPath();c.arc(s0[0],s0[1],(big?4:2.4)+k*(big?9:4),0,7);c.fill()}
  if(pr<1&&b.arc){}
  if(el>1500){const m=gProj(RG.me[0],RG.me[1],R,cx,cy,.015),k=(el-1500)/1100;if(m[2]>.02){c.strokeStyle='rgba('+bCol(b.num)+','+(.8*(1-k)).toFixed(2)+')';c.lineWidth=2;c.beginPath();c.arc(m[0],m[1],(big?8:5)+k*(big?26:12),0,7);c.stroke()}}});
 if(big&&RG.blobs.length&&!GL.drag){const b=RG.blobs[RG.blobs.length-1],tl=b.ll[1]*Math.PI/180,tp=Math.max(-1.1,Math.min(1.1,b.ll[0]*Math.PI/180*.8));let dl=tl-GL.lam;dl=Math.atan2(Math.sin(dl),Math.cos(dl));GL.lam+=dl*.05;GL.phi+=(tp-GL.phi)*.05}
 if(big&&RG.blobTot){c.fillStyle='rgba('+bCol(-1)+',.95)';c.font='600 12px system-ui,sans-serif';c.textAlign='left';c.fillText(T0('Blobs empfangen: ')+RG.blobTot,14,h-14)}
 // eigener Knoten
 if(RG.me){const p=gProj(RG.me[0],RG.me[1],R,cx,cy,.015);if(p[2]>.02){const pr=(big?6:3.6)*(1+.12*Math.sin(now/500));
  const rg=c.createRadialGradient(p[0],p[1],0,p[0],p[1],pr*3.4);rg.addColorStop(0,'rgba('+RCOL.a+',.9)');rg.addColorStop(.4,'rgba('+RCOL.b+',.35)');rg.addColorStop(1,'rgba('+RCOL.b+',0)');c.fillStyle=rg;c.beginPath();c.arc(p[0],p[1],pr*3.4,0,7);c.fill();
  c.fillStyle='#e9fffb';c.beginPath();c.arc(p[0],p[1],pr,0,7);c.fill();
  if(big){c.fillStyle='rgba(210,225,235,.85)';c.font='600 12px system-ui,sans-serif';c.textAlign='center';c.fillText(T0('dein Node'),p[0],p[1]+pr+16)}}}}

function ringDraw(cv,big,now){
 let sty=lsGet('ringstyle','globe');const v=RV.view();if(big)RV.fit(cv,v);
 if(v==='map'||v==='radar'||v==='stars'||v==='flow'){if(big)return RV[v](cv,now);
  /* kleine Anzeige: dieselbe gewählte Ansicht, ohne die Zeiger- und Zoomdaten der großen zu verändern */
  return RV.mini(cv,now,v)}
 sty=v;
 if(RG.geo&&RG.me&&sty!=='ring')return globeDraw(cv,big,now);
 const dpr=Math.min(2,window.devicePixelRatio||1),w=cv.clientWidth,h=cv.clientHeight;if(!w)return;
 if(cv.width!==Math.round(w*dpr)){cv.width=Math.round(w*dpr);cv.height=Math.round(h*dpr)}
 const c=cv.getContext('2d');c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,w,h);
 const cx=w/2,cy=h/2,R=w/2-(big?16:6),m=big?1:.62;
 // Kreis
 c.lineWidth=big?1.2:1;c.strokeStyle='rgba('+RCOL.a+',.22)';c.beginPath();c.arc(cx,cy,R,0,7);c.stroke();
 if(big){c.strokeStyle='rgba('+RCOL.b+',.10)';c.beginPath();c.arc(cx,cy,R*.62,0,7);c.stroke()}
 // langsames Kreisen eines Lichtbogens
 const sw=(now/6000)%1*Math.PI*2;const g=c.createConicGradient?c.createConicGradient(sw,cx,cy):null;
 if(g){g.addColorStop(0,'rgba('+RCOL.a+',0)');g.addColorStop(.12,'rgba('+RCOL.a+',.30)');g.addColorStop(.13,'rgba('+RCOL.a+',0)');g.addColorStop(1,'rgba('+RCOL.a+',0)');c.strokeStyle=g;c.lineWidth=big?3:2;c.beginPath();c.arc(cx,cy,R,0,7);c.stroke()}
 // Kontakte
 if(big)RV.hit=[];
 RG.nodes.forEach((p,i)=>{const [x,y]=ringPt(p,R,cx,cy);const tw=.55+.45*Math.sin(now/900+i*1.7);c.fillStyle='rgba('+RCOL.h+','+(.35+.45*tw)+')';c.beginPath();c.arc(x,y,(big?2.6:1.6)*(.85+.3*tw),0,7);c.fill();if(big)RV.hit.push({k:'r:'+p,t:'r',p,x,y})});
 // Suchpfade
 RG.anims=RG.anims.filter(a=>now-a.t0<a.hops.length*140+1800);
 RG.anims.forEach(a=>{const el=now-a.t0,n=Math.min(a.hops.length,Math.floor(el/140)+1),fade=Math.max(0,Math.min(1,1-(el-a.hops.length*140)/1800));
  let prev=[cx,cy-R];c.lineWidth=big?1.8:1.2;
  for(let i=0;i<n;i++){const [x,y]=ringPt(a.hops[i][0],R,cx,cy),ok=a.hops[i][1];
   c.strokeStyle=(ok?'rgba('+RCOL.h+',':'rgba(255,120,90,')+(.75*fade)+')';c.beginPath();c.moveTo(prev[0],prev[1]);c.quadraticCurveTo(cx+(prev[0]+x-2*cx)*.12,cy+(prev[1]+y-2*cy)*.12,x,y);c.stroke();
   const fl=Math.max(0,1-(el-i*140)/500);c.fillStyle=ok?'rgba(190,240,255,'+(fade*(.5+.5*fl))+')':'rgba(255,150,120,'+(fade*.7)+')';c.beginPath();c.arc(x,y,(big?3.6:2.4)+fl*(big?4:2.5),0,7);c.fill();prev=[x,y]}
  if(n>=a.hops.length){const [kx,ky]=ringPt(a.key,R,cx,cy);c.strokeStyle='rgba(255,210,90,'+(.9*fade)+')';c.lineWidth=big?2:1.4;const d=big?6:3.5;c.beginPath();c.moveTo(kx,ky-d);c.lineTo(kx+d,ky);c.lineTo(kx,ky+d);c.lineTo(kx-d,ky);c.closePath();c.stroke()}});
 // Wellen bei Auslieferung
 RG.waves=RG.waves.filter(v=>now-v.t0<2200);
 RG.waves.forEach(v=>{const k=(now-v.t0)/2200;c.strokeStyle='rgba('+RCOL.a+','+(.7*(1-k))+')';c.lineWidth=(big?2.2:1.5)*(1-k)+.4;c.beginPath();c.arc(cx,cy-R,(big?14:8)+k*R*1.25,0,7);c.stroke()});
 // eigener Knoten (oben)
 const sx=cx,sy=cy-R,pr=(big?6:3.6)*(1+.12*Math.sin(now/500));
 const rg=c.createRadialGradient(sx,sy,0,sx,sy,pr*3.4);rg.addColorStop(0,'rgba('+RCOL.a+',.9)');rg.addColorStop(.4,'rgba('+RCOL.b+',.35)');rg.addColorStop(1,'rgba('+RCOL.b+',0)');c.fillStyle=rg;c.beginPath();c.arc(sx,sy,pr*3.4,0,7);c.fill();
 c.fillStyle='#e9fffb';c.beginPath();c.arc(sx,sy,pr,0,7);c.fill();
 if(big){c.fillStyle='rgba(200,215,225,.8)';c.font='600 12px system-ui,sans-serif';c.textAlign='center';c.fillText(T0('dein Node'),sx,sy+pr+16);RV.hit.push({k:'me',t:'me',x:sx,y:sy});RV.fx(c,w,h,now,ll=>ringPt(RV.hp(ll),R,cx,cy),[sx,sy],{waves:false,anims:false,bl:.3});RV.mark(c,w,h,now)}}
(function(){if(GUEST)return;const sm=$('ringw'),bg=$('ringbig');let raf=0;
 let lt=0;const loop=t=>{raf=0;if(document.hidden)return;const am=animNow();if(RG.open||am!=='voll'||t-lt>=50){lt=t;ringDraw(sm,false,t);if(RG.open)ringDraw(bg,true,t)}if(am==='voll'){raf=requestAnimationFrame(loop)}else{raf=1;setTimeout(()=>{raf=requestAnimationFrame(loop)},am==='dezent'?250:1000)}};
 const start=()=>{if(!raf)raf=requestAnimationFrame(loop)};
 document.addEventListener('visibilitychange',()=>{if(!document.hidden){ringPoll();start()}});
 const open=()=>{RG.open=true;$('ringdlg').style.display='flex';ringInfo();ringPoll()},close=()=>{RG.open=false;GL.z=1;RV.sel=null;$('ringdlg').style.display='none'};
 sm.onclick=open;sm.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();open()}};
 $('ringx').onclick=close;$('ringdlg').addEventListener('click',e=>{if(e.target===$('ringdlg'))close()});
 {const cv=bg;let lx=0,ly=0;cv.style.touchAction='none';const ptr=new Map();let pd=0;const zset=z=>{GL.z=Math.max(1,Math.min(10,z))};cv.addEventListener('wheel',e=>{if(!RG.geo||RV.view()!=='globe')return;e.preventDefault();zset((GL.z||1)*(e.deltaY<0?1.12:.89))},{passive:false});cv.addEventListener('dblclick',()=>{if(RV.view()==='globe')zset(1)});
  cv.addEventListener('pointerdown',e=>{if(!RG.geo||RV.view()!=='globe')return;ptr.set(e.pointerId,[e.clientX,e.clientY]);if(ptr.size===2){const a=[...ptr.values()];pd=Math.hypot(a[0][0]-a[1][0],a[0][1]-a[1][1]);GL.drag=false}else{GL.drag=true;lx=e.clientX;ly=e.clientY}cv.setPointerCapture(e.pointerId)});
  cv.addEventListener('pointermove',e=>{if(ptr.has(e.pointerId))ptr.set(e.pointerId,[e.clientX,e.clientY]);if(ptr.size===2){const a=[...ptr.values()],d=Math.hypot(a[0][0]-a[1][0],a[0][1]-a[1][1]);if(pd>0&&d>0)zset((GL.z||1)*d/pd);pd=d;return}if(!GL.drag)return;const zs=1/(GL.z||1);GL.lam-=(e.clientX-lx)*.008*zs;GL.phi=Math.max(-1.2,Math.min(1.2,GL.phi+(e.clientY-ly)*.006*zs));lx=e.clientX;ly=e.clientY});
  const up=e=>{ptr.delete(e.pointerId);pd=0;GL.drag=false;if(ptr.size===1){const a=[...ptr.values()][0];lx=a[0];ly=a[1];GL.drag=true}};cv.addEventListener('pointerup',up);cv.addEventListener('pointercancel',up)}
 ringPoll();setInterval(qi(ringPoll),4000);setInterval(()=>{if(RG.open&&!document.hidden)ringPoll()},1000);start()})();
(function(){if(GUEST)return;const cv=$('ringbig');if(!cv)return;let d=null;
 cv.addEventListener('pointerdown',e=>{d={x:e.clientX,y:e.clientY,t:Date.now()}});
 cv.addEventListener('pointerup',e=>{if(!d)return;const m=Math.hypot(e.clientX-d.x,e.clientY-d.y),dt=Date.now()-d.t;d=null;if(m>6||dt>450||!RG.open||!RG.geo||RV.view()!=='globe')return;
  const r=cv.getBoundingClientRect(),w=cv.clientWidth,h=cv.clientHeight,cx=w/2,cy=h/2,R=(w/2-36)*(GL.z||1),px=e.clientX-r.left,py=e.clientY-r.top;
  let best=null,bd=34;const cand=(RG.g||[]).map(q=>[q[0],q[1],0]);if(RG.me)cand.push([RG.me[0],RG.me[1],1]);
  cand.forEach(q=>{const p=gProj(q[0],q[1],R,cx,cy,.012);if(p[2]<=.02)return;const dd=Math.hypot(p[0]-px,p[1]-py);if(dd<bd){bd=dd;best=q}});
  const el=$('ringsel');if(!best){RG.sel=null;RG.selTxt='';el.textContent='Hier ist kein Punkt. Tippe direkt auf einen Punkt (zoome für mehr Platz).';return}
  RG.sel=best;try{if(navigator.vibrate)navigator.vibrate(8)}catch(e){}const near=(RG.g||[]).filter(q=>{const a=gVec(best[0],best[1]),b=gVec(q[0],q[1]);return a[0]*b[0]+a[1]*b[1]+a[2]*b[2]>Math.cos(250/6371)}).length;
  const la=best[0],lo=best[1];el.textContent=(best[2]?'Dein Node':'Node')+' · '+regOf(la,lo)+' · ca. '+Math.abs(la).toFixed(1)+(la>=0?'° N, ':'° S, ')+Math.abs(lo).toFixed(1)+(lo>=0?'° O':'° W')+' · '+near+' Kontakt'+(near===1?'':'e')+' im Umkreis von 250 km';RG.selTxt=T0((best[2]?'Dein Node':regOf(la,lo))+' · '+near+(near===1?' Kontakt':' Kontakte'))});
 cv.addEventListener('dblclick',()=>{RG.sel=null;RG.selTxt='';$('ringsel').textContent=''})})();

/* ---- Netz-Ansichten im Dialog: Globus, Ring, Karte, Radar, Sternbild, Fluss (mit Blob-Beschuss und antippbaren Details) ---- */
const RV={sel:null,hit:[],ev:[],m:{z:1,lo:10,la:12},cache:{},csig:'',
 list:[['globe','Globus'],['ring','Ring'],['map','Karte'],['radar','Radar'],['stars','Sternbild'],['flow','Fluss']],
 hint:{ring:'Tippe auf einen Punkt für Details.',map:'Tippe auf einen Punkt für Details. Zoomen mit zwei Fingern oder Mausrad, Ziehen verschiebt, Doppeltippen setzt zurück.',radar:'Mitte = dein Node. Abstand = Entfernung, Richtung = Himmelsrichtung. Tippe auf einen Punkt für Details.',stars:'Jeder Stern ist ein Kontakt, Linien verbinden Nachbarn. Tippe auf einen Stern für Details.',flow:'Die Breite zeigt die Anzahl der Kontakte je Region. Tippe auf eine Region für Details.',globe:'Tippe auf einen Punkt für Details. Zoomen mit zwei Fingern oder Mausrad, Doppeltippen setzt zurück.'},
 geo(){return !!(RG.geo&&RG.me)},req(){return lsGet('ringreq','0')==='1'},
 view(){let v=lsGet('ringview',lsGet('ringstyle','globe'));if(!this.list.some(x=>x[0]===v))v='globe';if(!this.geo()&&(v==='globe'||v==='map'||v==='flow'))v='ring';return v},
 log(ll,t){this.ev.push({ll,t});if(this.ev.length>900)this.ev.splice(0,300)},
 km(a,b){const r=Math.PI/180,dp=(b[0]-a[0])*r,dl=(b[1]-a[1])*r,x=Math.sin(dp/2)**2+Math.cos(a[0]*r)*Math.cos(b[0]*r)*Math.sin(dl/2)**2;return 12742*Math.asin(Math.min(1,Math.sqrt(x)))},
 brg(a,b){const r=Math.PI/180,l=(b[1]-a[1])*r,p1=a[0]*r,p2=b[0]*r;return Math.atan2(Math.sin(l)*Math.cos(p2),Math.cos(p1)*Math.sin(p2)-Math.sin(p1)*Math.cos(p2)*Math.cos(l))},
 hp(ll){const x=Math.sin(ll[0]*12.9898+ll[1]*78.233)*43758.5453;return x-Math.floor(x)},
 near(ll,rad){let n=0;(RG.g||[]).forEach(q=>{if(this.km(ll,q)<=rad)n++});return n},
 evc(ll,rad){const o={in:0,out:0,bl:0};this.ev.forEach(e=>{if(!ll||this.km(ll,e.ll)<=rad)o[e.t]++});return o},
 evr(reg){const o={in:0,out:0,bl:0};this.ev.forEach(e=>{if(regOf(e.ll[0],e.ll[1])===reg)o[e.t]++});return o},
 fit(cv,v){const w=cv.clientWidth,k={map:.8,flow:.98}[v]||1;if(!w)return;if(k===1){if(cv.style.height)cv.style.height=''}else{const hh=Math.round(w*k)+'px';if(cv.style.height!==hh)cv.style.height=hh}},
 prep(cv){const w=cv.clientWidth,h=cv.clientHeight,dpr=Math.min(2,window.devicePixelRatio||1);if(!w||!h)return null;if(cv.width!==Math.round(w*dpr)||cv.height!==Math.round(h*dpr)){cv.width=Math.round(w*dpr);cv.height=Math.round(h*dpr)}cv.style.borderRadius='';const c=cv.getContext('2d');c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,w,h);this.hit=[];return{c,w,h}},
 ctl(a,b,bl){const dx=b[0]-a[0],dy=b[1]-a[1],s=dx<0?-1:1;return[(a[0]+b[0])/2+dy*bl*s,(a[1]+b[1])/2-dx*bl*s]},
 bz(a,b,t,bl){const m=this.ctl(a,b,bl),u=1-t;return[u*u*a[0]+2*u*t*m[0]+t*t*b[0],u*u*a[1]+2*u*t*m[1]+t*t*b[1]]},
 /* Flugbahn mit Schweif: u = Fortschritt 0..1 */
 fly(c,a,b,u,rgb,rad,al,bl){const n=14;c.lineWidth=1;c.strokeStyle='rgba('+rgb+','+(.22*al).toFixed(2)+')';c.beginPath();for(let i=0;i<=n;i++){const p=this.bz(a,b,u*i/n,bl);if(i)c.lineTo(p[0],p[1]);else c.moveTo(p[0],p[1])}c.stroke();
  for(let i=0;i<7;i++){const p=this.bz(a,b,Math.max(0,u-i*.022),bl),k=1-i/7;c.fillStyle='rgba('+rgb+','+(al*k*.9).toFixed(2)+')';c.beginPath();c.arc(p[0],p[1],rad*(.35+.65*k),0,7);c.fill()}
  const h=this.bz(a,b,u,bl),g=c.createRadialGradient(h[0],h[1],0,h[0],h[1],rad*3);g.addColorStop(0,'rgba('+rgb+','+(al*.55).toFixed(2)+')');g.addColorStop(1,'rgba('+rgb+',0)');c.fillStyle=g;c.beginPath();c.arc(h[0],h[1],rad*3,0,7);c.fill()},
 /* Beschuss: Blobs, Anfragen, Suchpfade und Wellen. P(ll)->[x,y] oder null; me=[x,y] */
 fx(c,w,h,now,P,me,o){o=o||{};const sz=Math.min(w,h);
  if(o.waves!==false){RG.waves=RG.waves.filter(v=>now-v.t0<2400);RG.waves.forEach(v=>{const k=(now-v.t0)/2400;c.strokeStyle='rgba('+RCOL.a+','+(.7*(1-k)).toFixed(2)+')';c.lineWidth=2*(1-k)+.4;c.beginPath();c.arc(me[0],me[1],10+k*sz*.4,0,7);c.stroke()})}
  RG.tr=RG.tr.filter(q=>now-q.t0<1300);if(this.req())RG.tr.forEach(q=>{const u=(now-q.t0)/1100;if(u<0||u>1)return;const p=P(q.ll);if(!p)return;const inn=q.dir===1;this.fly(c,inn?p:me,inn?me:p,u,inn?'120,215,255':'255,185,90',2,(1-u*.6),o.bl||.16)});
  if(o.anims!==false){RG.anims=RG.anims.filter(a=>now-a.t0<(a.g.length+1)*260+1800);RG.anims.forEach(a=>{if(!a.g.length)return;const el=now-a.t0,fade=Math.max(0,Math.min(1,1-(el-a.g.length*260)/1800));let prev=me;
   for(let i=0;i<a.g.length;i++){const st=i*260;if(el<st)break;const prog=Math.min(1,(el-st)/230),q=P(a.g[i]);if(!q)continue;const ok=a.g[i][2];c.strokeStyle=(ok?'rgba(80,160,255,':'rgba(255,120,90,')+(.8*fade).toFixed(2)+')';c.lineWidth=1.5;c.beginPath();for(let s=0;s<=10;s++){const p=this.bz(prev,q,prog*s/10,.1);if(s)c.lineTo(p[0],p[1]);else c.moveTo(p[0],p[1])}c.stroke();
    if(prog>=1){const fl=Math.max(0,1-(el-st-230)/500);c.fillStyle=ok?'rgba(200,245,255,'+(fade*(.55+.45*fl)).toFixed(2)+')':'rgba(255,150,120,'+(fade*.7).toFixed(2)+')';c.beginPath();c.arc(q[0],q[1],3+fl*4,0,7);c.fill()}prev=q}})}
  RG.blobs=RG.blobs.filter(b=>now-b.t0<3300);
  RG.blobs.forEach(b=>{const p=P(b.ll);if(!p)return;const num=+b.num||0,el=now-b.t0-(num%9)*90;if(el<0)return;const T=1300,u=Math.min(1,el/T),e=1-Math.pow(1-u,2),bl=(o.bl||.16)+(num%3)*.05;
   if(u<1){if(el<500){const k=el/500;c.strokeStyle='rgba('+bCol(num)+','+(.8*(1-k)).toFixed(2)+')';c.lineWidth=1.6;c.beginPath();c.arc(p[0],p[1],3+k*13,0,7);c.stroke()}this.fly(c,p,me,e,bCol(num),3.2,1,bl)}
   else{const k=(el-T)/900;if(k<1){c.strokeStyle='rgba('+bCol(num)+','+(.85*(1-k)).toFixed(2)+')';c.lineWidth=2;c.beginPath();c.arc(me[0],me[1],6+k*30,0,7);c.stroke();for(let i=0;i<7;i++){const an=i/7*6.283+num,r=4+k*26;c.fillStyle='rgba('+bCol(num)+','+(.9*(1-k)).toFixed(2)+')';c.beginPath();c.arc(me[0]+Math.cos(an)*r,me[1]+Math.sin(an)*r,1.8*(1-k)+.4,0,7);c.fill()}}}});
  if(RG.blobTot){c.fillStyle='rgba('+bCol(-1)+',.95)';c.font='600 12px system-ui,sans-serif';c.textAlign='left';c.textBaseline='alphabetic';c.fillText(T0('Blobs empfangen: ')+RG.blobTot,12,h-12)}},
 meDot(c,p,now,lab){const pr=6*(1+.12*Math.sin(now/500)),rg=c.createRadialGradient(p[0],p[1],0,p[0],p[1],pr*3.4);rg.addColorStop(0,'rgba('+RCOL.a+',.9)');rg.addColorStop(.4,'rgba('+RCOL.b+',.35)');rg.addColorStop(1,'rgba('+RCOL.b+',0)');c.fillStyle=rg;c.beginPath();c.arc(p[0],p[1],pr*3.4,0,7);c.fill();c.fillStyle='#e9fffb';c.beginPath();c.arc(p[0],p[1],pr,0,7);c.fill();
  if(lab!==false){c.fillStyle='rgba(210,225,235,.9)';c.font='600 12px system-ui,sans-serif';c.textAlign='center';c.textBaseline='alphabetic';c.fillText(T0('dein Node'),p[0],p[1]+pr+16)}},
 /* Auswahl-Markierung mit Sprechblase */
 mark(c,w,h,now){const s=this.sel;if(!s)return;const it=this.hit.find(x=>x.k===s.k);if(!it)return;const k=.5+.5*Math.sin(now/260);c.strokeStyle='rgba(255,255,255,'+(.55+.4*k).toFixed(2)+')';c.lineWidth=1.6;let bx,by;
  if(it.rect){const r=it.rect;c.strokeRect(r[0]-2,r[1]-2,r[2]+4,r[3]+4);bx=r[0]+r[2]/2;by=r[1]}else{c.beginPath();c.arc(it.x,it.y,7+3*k,0,7);c.stroke();bx=it.x;by=it.y-14}
  if(s.bub){c.font='600 12px system-ui,sans-serif';c.textAlign='left';const tw=c.measureText(s.bub).width+16,x=Math.max(4,Math.min(w-tw-4,bx-tw/2)),y=Math.max(4,by-26);c.fillStyle='rgba(8,18,28,.92)';c.strokeStyle='rgba(120,215,255,.7)';c.lineWidth=1;c.beginPath();if(c.roundRect)c.roundRect(x,y,tw,22,8);else c.rect(x,y,tw,22);c.fill();c.stroke();c.fillStyle='#e8f6ff';c.textBaseline='middle';c.fillText(s.bub,x+8,y+11);c.textBaseline='alphabetic'}},
 /* Details zum angetippten Punkt */
 det(it){const me=RG.me,fm=(la,lo)=>Math.abs(la).toFixed(1)+(la>=0?'° N, ':'° S, ')+Math.abs(lo).toFixed(1)+(lo>=0?'° O':'° W');
  if(it.t==='me'){const ec=this.evc(null,1e9);return{tx:'Dein Node'+(me?' · '+regOf(me[0],me[1])+' · ca. '+fm(me[0],me[1]):'')+' · '+((RG.g&&RG.g.length)||RG.nodes.length)+' Kontakte bekannt · seit App-Start: '+ec.in+' Anfragen an dich, '+ec.out+' von dir, '+ec.bl+' Blobs empfangen',bub:T0('Dein Node')}}
  if(it.t==='g'){const ll=it.ll,n=this.near(ll,250),ec=this.evc(ll,250),d=me?Math.round(this.km(me,ll)):null;return{tx:'Node · '+regOf(ll[0],ll[1])+' · ca. '+fm(ll[0],ll[1])+' · '+n+' Kontakt'+(n===1?'':'e')+' im Umkreis von 250 km'+(d!=null?' · ca. '+nf(d)+' km von dir':'')+' · seit App-Start (Umkreis 250 km): '+ec.in+' Anfragen an dich, '+ec.out+' von dir, '+ec.bl+' Blobs von dort',bub:T0(regOf(ll[0],ll[1])+' · '+n+(n===1?' Kontakt':' Kontakte'))}}
  if(it.t==='r'){let d=Math.abs(it.p-RG.self);d=Math.min(d,1-d)*2;const nb=RG.nodes.filter(q=>{let x=Math.abs(q-it.p);x=Math.min(x,1-x);return x<=.03}).length-1;return{tx:'Kontakt auf dem ID-Ring · Abstand zu dir ca. '+Math.round(d*100)+' % des Rings · '+nb+' weitere Kontakte nahe bei ihm. Der Ring zeigt nur die ID-Position, Orte siehst du in Globus, Karte, Radar oder Sternbild.',bub:T0('Abstand ca. ')+Math.round(d*100)+' %'}}
  if(it.t==='reg'){const ec=this.evr(it.n),pc=Math.round(it.v/Math.max(1,it.tot)*100);return{tx:it.n+' · '+it.v+' Kontakt'+(it.v===1?'':'e')+' ('+pc+' %) · seit App-Start: '+ec.in+' Anfragen an dich, '+ec.out+' von dir, '+ec.bl+' Blobs von dort',bub:T0(it.n)+' · '+it.v}}
  return null},
 pick(it){const el=$('ringsel');if(!it){this.sel=null;el.textContent='Hier ist kein Punkt. Tippe direkt auf einen Punkt.';return}const d=this.det(it);if(!d)return;this.sel={k:it.k,it,bub:d.bub};try{if(navigator.vibrate)navigator.vibrate(8)}catch(e){}el.textContent=d.tx},
 upd(){if(!this.sel)return;const d=this.det(this.sel.it);if(d){this.sel.bub=d.bub;$('ringsel').textContent=d.tx}},
 chips(){const el=$('ringv');if(!el)return;const cur=this.view(),geo=this.geo(),sig=cur+(geo?1:0)+document.documentElement.lang;if(sig===this.csig)return;this.csig=sig;el.textContent='';
  this.list.forEach(([k,n])=>{if(!geo&&(k==='globe'||k==='map'||k==='flow'))return;const b=document.createElement('button');b.type='button';b.textContent=T0(n);b.dataset.on=k===cur?'1':'0';b.onclick=()=>{lsSet('ringview',k);RV.sel=null;RG.sel=null;RG.selTxt='';$('ringsel').textContent='';RV.csig='';RV.chips();ringInfo()};el.appendChild(b)})},
 /* ---- Karte ---- */
 /* kleine Anzeige oben rechts: ohne Text, nur das Wesentliche der gewählten Ansicht */
 mini(cv,now,v){const w=cv.clientWidth,h=cv.clientHeight,dpr=Math.min(2,window.devicePixelRatio||1);if(!w||!h)return;
  if(cv.width!==Math.round(w*dpr)||cv.height!==Math.round(h*dpr)){cv.width=Math.round(w*dpr);cv.height=Math.round(h*dpr)}
  const c=cv.getContext('2d');c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,w,h);
  const cx=w/2,cy=h/2,R=Math.min(w,h)/2-1,g=RG.g||[],me=RG.me,geo=!!(this.geo()&&me);
  c.save();c.beginPath();c.arc(cx,cy,R,0,7);c.clip();
  const bg=c.createRadialGradient(cx,cy,0,cx,cy,R);bg.addColorStop(0,'rgba('+RCOL.g0+',.96)');bg.addColorStop(1,'rgba('+RCOL.g1+',.96)');c.fillStyle=bg;c.fillRect(0,0,w,h);
  const dot=(x,y,r,a)=>{c.fillStyle='rgba('+RCOL.h+','+a+')';c.beginPath();c.arc(x,y,r,0,7);c.fill()};
  const pulse=1+.18*Math.sin(now/500);
  if(v==='map'){if(!GL.dots)GL.dots=globeLand();const P=globeLand.P,X=lo=>(lo+180)/360*w,Y=la=>h*.5-(la-12)/150*h*1.1;
   /* Land nur einmal auf eine Hilfsfläche zeichnen (ändert sich nicht), dann je Bild nur kopieren */
   {const kk=w+'x'+h+'@'+dpr+RCOL.d;if(!this._mm||this._mm.k!==kk){const o=document.createElement('canvas');o.width=Math.round(w*dpr);o.height=Math.round(h*dpr);const oc=o.getContext('2d');oc.setTransform(dpr,0,0,dpr,0,0);oc.fillStyle='rgba('+RCOL.d+',.75)';
     for(const k in P){const pl=P[k];if(!pl||!pl.length||pl.every(p=>p[1]<-62))continue;oc.beginPath();pl.forEach((p,i)=>{const x=X(p[0]),y=Y(p[1]);if(i)oc.lineTo(x,y);else oc.moveTo(x,y)});oc.closePath();oc.fill()}
     this._mm={k:kk,o:o}}
    c.drawImage(this._mm.o,0,0,w,h)}
   g.forEach(p=>dot(X(p[1]),Y(p[0]),.9,.85));if(me){const x=X(me[1]),y=Y(me[0]);dot(x,y,3.2*pulse,.35);c.fillStyle='#fff';c.beginPath();c.arc(x,y,1.8,0,7);c.fill()}}
  else if(v==='radar'){c.strokeStyle='rgba('+RCOL.a+',.35)';c.lineWidth=1;[.33,.66,.97].forEach(k=>{c.beginPath();c.arc(cx,cy,R*k,0,7);c.stroke()});
   if(c.createConicGradient){const sw=(now/2600)%1*Math.PI*2,gr=c.createConicGradient(sw,cx,cy);gr.addColorStop(0,'rgba('+RCOL.a+',0)');gr.addColorStop(.86,'rgba('+RCOL.a+',0)');gr.addColorStop(1,'rgba('+RCOL.a+',.55)');c.fillStyle=gr;c.beginPath();c.arc(cx,cy,R,0,7);c.fill()}
   if(geo)g.forEach(p=>{const dx=(p[1]-me[1])*Math.cos(me[0]*Math.PI/180),dy=me[0]-p[0],d=Math.hypot(dx,dy),r=R*.95*Math.sqrt(Math.min(1,d/120)),a=Math.atan2(dy,dx);dot(cx+r*Math.cos(a),cy+r*Math.sin(a),.9,.85)});
   else RG.nodes.forEach(p=>{const [x,y]=ringPt(p,R*.9,cx,cy);dot(x,y,.9,.8)});
   c.fillStyle='#fff';c.beginPath();c.arc(cx,cy,1.8,0,7);c.fill()}
  else if(v==='stars'){const C=this.stl();(this.bgs||[]).forEach(s=>dot(s[0]*w,s[1]*h,Math.min(.8,s[2]),.3));
   c.lineWidth=.8;c.strokeStyle='rgba('+RCOL.a+',.35)';c.beginPath();C.ed.forEach(([i,j])=>{const a=C.pts[i].u,b=C.pts[j].u;c.moveTo(a[0]*w,a[1]*h);c.lineTo(b[0]*w,b[1]*h)});c.stroke();
   C.pts.forEach(p=>{const tw=.6+.4*Math.sin(now/800+p.s*1.9);dot(p.u[0]*w,p.u[1]*h,1.1+(p.s%3)*.4,(.6+.4*tw).toFixed(2))})}
  else if(v==='flow'){const n=Math.min(14,g.length);for(let i=0;i<n;i++){const p=g[Math.floor(i*g.length/n)],a=((i*2.399)%6.283),r0=R*(.55+.4*((i*7)%5)/5),sx=cx+r0*Math.cos(a),sy=cy+r0*Math.sin(a),u=(now/1800+i*.137)%1;
    c.strokeStyle='rgba(60,170,180,.18)';c.lineWidth=.7;c.beginPath();c.moveTo(sx,sy);c.lineTo(cx,cy);c.stroke();dot(sx+(cx-sx)*u,sy+(cy-sy)*u,1,(.9-.6*u).toFixed(2))}
   c.fillStyle='#fff';c.beginPath();c.arc(cx,cy,2.2*pulse,0,7);c.fill()}
  c.restore()},
 map(cv,now){const q=this.prep(cv);if(!q)return;const{c,w,h}=q,M=this.m;if(!GL.dots)GL.dots=globeLand();M.z=Math.max(1,Math.min(14,M.z));const s=(w-8)/360*M.z;M.lo=Math.max(-180,Math.min(180,M.lo));M.la=Math.max(-70,Math.min(80,M.la));
  const X=lo=>w/2+(lo-M.lo)*s,Y=la=>h/2-(la-M.la)*s;
  c.save();c.beginPath();if(c.roundRect)c.roundRect(0,0,w,h,14);else c.rect(0,0,w,h);c.clip();c.fillStyle='rgba(8,20,30,.8)';c.fillRect(0,0,w,h);
  c.strokeStyle='rgba(120,190,210,.08)';c.lineWidth=1;c.beginPath();for(let lo=-180;lo<=180;lo+=30){c.moveTo(X(lo),0);c.lineTo(X(lo),h)}for(let la=-60;la<=60;la+=30){c.moveTo(0,Y(la));c.lineTo(w,Y(la))}c.stroke();
  const P=globeLand.P;c.fillStyle='rgba(44,100,112,.55)';c.strokeStyle='rgba(130,210,220,.5)';c.lineWidth=1;for(const k in P){const pl=P[k];if(!pl||!pl.length||pl.every(p=>p[1]<-62))continue;c.beginPath();pl.forEach((p,i)=>{const x=X(p[0]),y=Y(p[1]);if(i)c.lineTo(x,y);else c.moveTo(x,y)});c.closePath();c.fill();c.stroke()}
  const me=RG.me,mp=[X(me[1]),Y(me[0])];
  (RG.g||[]).forEach((g,i)=>{const x=X(g[1]),y=Y(g[0]);if(x<-8||x>w+8||y<-8||y>h+8)return;const tw=.6+.4*Math.sin(now/900+i*1.7);c.fillStyle='rgba(150,255,240,'+(.5+.45*tw).toFixed(2)+')';c.beginPath();c.arc(x,y,2.2+Math.min(2,M.z*.15),0,7);c.fill();this.hit.push({k:'g:'+g[0]+','+g[1],t:'g',ll:[g[0],g[1]],x,y})});
  this.fx(c,w,h,now,ll=>[X(ll[1]),Y(ll[0])],mp,{bl:.22});this.meDot(c,mp,now);this.hit.push({k:'me',t:'me',x:mp[0],y:mp[1]});
  c.fillStyle='rgba(180,200,210,.7)';c.font='11px system-ui,sans-serif';c.textAlign='right';c.textBaseline='alphabetic';c.fillText('×'+M.z.toFixed(1),w-10,h-10);
  this.mark(c,w,h,now);c.restore()},
 /* ---- Radar ---- */
 radarPos(it,cx,cy,R){let d,th;if(this.geo()){d=Math.min(1,this.km(RG.me,it.ll)/20015);th=this.brg(RG.me,it.ll);const r=R*Math.sqrt(d);return[cx+Math.sin(th)*r,cy-Math.cos(th)*r]}let x=Math.abs(it.p-RG.self);x=Math.min(x,1-x)*2;th=this.hp([it.p*100,7])*6.283;const r=R*Math.pow(x,.7);return[cx+Math.sin(th)*r,cy-Math.cos(th)*r]},
 radar(cv,now){const q=this.prep(cv);if(!q)return;const{c,w,h}=q,cx=w/2,cy=h/2,R=w/2-20,geo=this.geo();
  const bg=c.createRadialGradient(cx,cy,0,cx,cy,R);bg.addColorStop(0,'rgba(12,40,50,.55)');bg.addColorStop(1,'rgba(6,16,24,.7)');c.fillStyle=bg;c.beginPath();c.arc(cx,cy,R,0,7);c.fill();
  const rings=geo?[[500,'500 km'],[2000,'2.000 km'],[6000,'6.000 km'],[12000,'12.000 km']]:[[.25,''],[.5,''],[.75,''],[1,'']];
  c.lineWidth=1;c.font='10px system-ui,sans-serif';c.textAlign='left';c.fillStyle='rgba(120,160,175,.8)';rings.forEach(([v,l],i)=>{const r=geo?R*Math.sqrt(v/20015):R*Math.pow(v,.7);c.strokeStyle='rgba(60,150,160,.28)';c.beginPath();c.arc(cx,cy,r,0,7);c.stroke();if(l)c.fillText(l,cx+3,cy-r+11)});
  if(!geo){c.fillText(T0('nah'),cx+3,cy-R*.18);c.fillText(T0('fern'),cx+3,cy-R+11)}
  c.strokeStyle='rgba(60,150,160,.18)';c.beginPath();c.moveTo(cx-R,cy);c.lineTo(cx+R,cy);c.moveTo(cx,cy-R);c.lineTo(cx,cy+R);c.stroke();
  if(geo){c.fillStyle='rgba(150,190,200,.75)';c.font='600 11px system-ui,sans-serif';c.textAlign='center';c.fillText('N',cx,cy-R-5);c.fillText('S',cx,cy+R+13);c.textAlign='left';c.fillText('O',cx+R+5,cy+4);c.textAlign='right';c.fillText('W',cx-R-5,cy+4)}
  const sw=(now/5000)%1*Math.PI*2-Math.PI/2;for(let i=0;i<26;i++){const a0=sw-i*.045,a1=a0+.05;c.fillStyle='rgba('+RCOL.a+','+(.2*(1-i/26)).toFixed(3)+')';c.beginPath();c.moveTo(cx,cy);c.arc(cx,cy,R,a0,a1);c.closePath();c.fill()}
  c.strokeStyle='rgba('+RCOL.a+',.6)';c.lineWidth=1.2;c.beginPath();c.moveTo(cx,cy);c.lineTo(cx+Math.cos(sw)*R,cy+Math.sin(sw)*R);c.stroke();
  const src=geo?(RG.g||[]).map(g=>({k:'g:'+g[0]+','+g[1],t:'g',ll:[g[0],g[1]]})):RG.nodes.map(p=>({k:'r:'+p,t:'r',p}));
  src.forEach((it,i)=>{const p=this.radarPos(it,cx,cy,R),an=Math.atan2(p[1]-cy,p[0]-cx);let df=((sw-an)%(Math.PI*2)+Math.PI*2)%(Math.PI*2);const lit=df<1.4?1-df/1.4:0,tw=.55+.45*Math.sin(now/900+i*1.7);
   c.fillStyle='rgba(120,240,225,'+(.4+.3*tw+.55*lit).toFixed(2)+')';c.beginPath();c.arc(p[0],p[1],2.3+lit*2.2,0,7);c.fill();it.x=p[0];it.y=p[1];this.hit.push(it)});
  const mp=[cx,cy];if(geo)this.fx(c,w,h,now,ll=>this.radarPos({ll},cx,cy,R),mp,{bl:.12});else this.fx(c,w,h,now,()=>null,mp,{bl:.12,anims:false});
  this.meDot(c,mp,now,false);this.hit.push({k:'me',t:'me',x:cx,y:cy});this.mark(c,w,h,now)},
 /* ---- Sternbild ---- */
 stl(){const geo=this.geo(),src=geo?(RG.g||[]):RG.nodes,sig=(geo?1:0)+':'+src.length+':'+JSON.stringify(src[0]||0)+JSON.stringify(src[src.length-1]||0)+(geo?JSON.stringify(RG.me):RG.self);let C=this.cache.st;if(C&&C.sig===sig)return C;let f,pts;
  if(geo){const all=src.concat([RG.me]),lo=all.map(g=>g[1]).sort((a,b)=>a-b),la=all.map(g=>g[0]).sort((a,b)=>a-b),pc=(a,p)=>a[Math.min(a.length-1,Math.max(0,Math.round((a.length-1)*p)))];let x0=pc(lo,.03),x1=pc(lo,.97),y0=pc(la,.03),y1=pc(la,.97);if(x1-x0<24){const m=(x0+x1)/2;x0=m-12;x1=m+12}if(y1-y0<14){const m=(y0+y1)/2;y0=m-7;y1=m+7}
   f=g=>[Math.max(.03,Math.min(.97,(g[1]-x0)/(x1-x0)*.88+.06)),Math.max(.03,Math.min(.97,1-((g[0]-y0)/(y1-y0)*.88+.06)))];pts=src.slice(0,700).map((g,i)=>({k:'g:'+g[0]+','+g[1],t:'g',ll:[g[0],g[1]],u:f(g),s:i}))}
  else{f=()=>[.5,.5];pts=src.slice(0,700).map((p,i)=>({k:'r:'+p,t:'r',p,u:[.06+.88*(((p-RG.self+1.5)%1)),.1+.8*this.hp([p*100,3])],s:i}))}
  const ed=[],seen=new Set();pts.forEach((a,i)=>{const d=[];pts.forEach((b,j)=>{if(j!==i)d.push([j,(a.u[0]-b.u[0])**2+(a.u[1]-b.u[1])**2])});d.sort((x,y)=>x[1]-y[1]);d.slice(0,2).forEach(([j])=>{const k=Math.min(i,j)*1000+Math.max(i,j);if(!seen.has(k)){seen.add(k);ed.push([i,j])}})});
  if(!this.bgs){let r=11;this.bgs=[];for(let i=0;i<90;i++){r=(r*16807)%2147483647;const a=r/2147483647;r=(r*16807)%2147483647;const b=r/2147483647;this.bgs.push([a,b,.4+a*b*.9,i])}}
  return this.cache.st={sig,pts,ed,f,geo}},
 stars(cv,now){const q=this.prep(cv);if(!q)return;const{c,w,h}=q,C=this.stl();
  this.bgs.forEach(s=>{c.fillStyle='rgba(150,180,200,'+(.25+.25*Math.sin(now/1400+s[3])).toFixed(2)+')';c.beginPath();c.arc(s[0]*w,s[1]*h,s[2],0,7);c.fill()});
  c.lineWidth=1;c.strokeStyle='rgba(95,214,196,.2)';c.beginPath();C.ed.forEach(([i,j])=>{const a=C.pts[i].u,b=C.pts[j].u;c.moveTo(a[0]*w,a[1]*h);c.lineTo(b[0]*w,b[1]*h)});c.stroke();
  C.pts.forEach(p=>{const x=p.u[0]*w,y=p.u[1]*h,tw=.6+.4*Math.sin(now/800+p.s*1.9),r=1.8+(p.s%5)*.5;const g=c.createRadialGradient(x,y,0,x,y,r*4);g.addColorStop(0,'rgba(190,255,245,'+(.5*tw).toFixed(2)+')');g.addColorStop(1,'rgba(190,255,245,0)');c.fillStyle=g;c.beginPath();c.arc(x,y,r*4,0,7);c.fill();c.fillStyle='rgba(215,255,250,'+(.65+.35*tw).toFixed(2)+')';c.beginPath();c.arc(x,y,r,0,7);c.fill();p.x=x;p.y=y;this.hit.push(p)});
  const mp=C.geo?[C.f(RG.me)[0]*w,C.f(RG.me)[1]*h]:[w*.5,h*.5];
  if(C.geo)this.fx(c,w,h,now,ll=>{const u=C.f(ll);return[u[0]*w,u[1]*h]},mp,{bl:.18});else this.fx(c,w,h,now,()=>null,mp,{anims:false});
  this.meDot(c,mp,now);this.hit.push({k:'me',t:'me',x:mp[0],y:mp[1]});this.mark(c,w,h,now)},
 /* ---- Fluss ---- */
 flow(cv,now){const q=this.prep(cv);if(!q)return;const{c,w,h}=q,cnt={};(RG.g||[]).forEach(g=>{const k=regOf(g[0],g[1]);cnt[k]=(cnt[k]||0)+1});
  const rows=REG.map(r=>r[0]).concat(['Andere']).filter(n=>cnt[n]).map(n=>({n,v:cnt[n]})).sort((a,b)=>b.v-a.v),tot=rows.reduce((s,r)=>s+r.v,0)||1;
  const top=34,bot=h-34,gap=10,avail=Math.max(60,bot-top-gap*Math.max(0,rows.length-1)),lx=Math.round(w*.31),rx=w-44,bw=10;
  let sh=0;rows.forEach(r=>{r.h=Math.max(20,r.v/tot*avail);sh+=r.h});const sc=sh>avail?avail/sh:1;sh=0;rows.forEach(r=>{r.h*=sc;sh+=r.h});
  const mh=Math.min(h-120,Math.max(sh,120)),my0=(h-mh)/2;let y=top+(avail-sh)/2,ty=my0;const rg={};
  rows.forEach(r=>{r.y0=y;r.t0=ty;r.th=r.h/sh*mh;y+=r.h+gap;ty+=r.th;rg[r.n]=r});
  const mid=(lx+bw+rx)/2,cub=(r,t,off)=>{const a=r.y0+r.h/2,b=r.t0+r.th/2,u=1-t,x=u*u*u*(lx+bw)+3*u*u*t*mid+3*u*t*t*mid+t*t*t*rx,yy=u*u*u*a+3*u*u*t*a+3*u*t*t*b+t*t*t*b;return[x,yy]};
  rows.forEach(r=>{const sel=this.sel&&this.sel.k==='f:'+r.n,g=c.createLinearGradient(lx,0,rx,0);g.addColorStop(0,'rgba(95,214,196,'+(sel?.6:.34)+')');g.addColorStop(1,'rgba(59,130,246,'+(sel?.6:.34)+')');c.fillStyle=g;c.beginPath();c.moveTo(lx+bw,r.y0);c.bezierCurveTo(mid,r.y0,mid,r.t0,rx,r.t0);c.lineTo(rx,r.t0+r.th);c.bezierCurveTo(mid,r.t0+r.th,mid,r.y0+r.h,lx+bw,r.y0+r.h);c.closePath();c.fill()});
  rows.forEach(r=>{c.fillStyle='#5fd6c4';c.fillRect(lx,r.y0,bw,r.h);c.fillStyle='rgba(220,235,242,.92)';c.textAlign='right';c.font='600 12px system-ui,sans-serif';c.textBaseline='alphabetic';const my=r.y0+r.h/2;c.fillText(T0(r.n),lx-8,my-(r.h>26?0:-4));if(r.h>=26){c.fillStyle='rgba(150,170,182,.9)';c.font='11px system-ui,sans-serif';c.fillText(r.v+' · '+Math.round(r.v/tot*100)+' %',lx-8,my+14)}
   this.hit.push({k:'f:'+r.n,t:'reg',n:r.n,v:r.v,tot,rect:[4,r.y0,lx+bw-4,r.h],x:lx,y:r.y0+r.h/2})});
  c.fillStyle='#3b82f6';c.fillRect(rx,my0,bw,mh);c.fillStyle='rgba(220,235,242,.95)';c.font='600 12px system-ui,sans-serif';c.textAlign='right';c.fillText(T0('dein Node'),rx+bw,my0-8);this.hit.push({k:'me',t:'me',rect:[rx-6,my0,bw+12,mh],x:rx,y:my0+mh/2});
  // Teilchen: Blobs und Anfragen laufen auf den Bändern
  const mer=[rx+bw/2,my0+mh/2];RG.tr=RG.tr.filter(p=>now-p.t0<1300);if(this.req())RG.tr.forEach(p=>{const u=(now-p.t0)/1100,r=rg[regOf(p.ll[0],p.ll[1])];if(!r||u<0||u>1)return;const inn=p.dir===1,pos=cub(r,inn?u:1-u),al=1-u*.6;c.fillStyle=(inn?'rgba(120,215,255,':'rgba(255,185,90,')+al.toFixed(2)+')';c.beginPath();c.arc(pos[0],pos[1],2.2,0,7);c.fill()});
  RG.blobs=RG.blobs.filter(b=>now-b.t0<3300);RG.blobs.forEach(b=>{const r=rg[regOf(b.ll[0],b.ll[1])];if(!r)return;const num=+b.num||0,el=now-b.t0-(num%9)*90;if(el<0)return;const T=1300,u=Math.min(1,el/T);
   if(u<1){for(let i=0;i<6;i++){const p=cub(r,Math.max(0,u-i*.025));c.fillStyle='rgba('+bCol(num)+','+(.9*(1-i/6)).toFixed(2)+')';c.beginPath();c.arc(p[0],p[1],3.2*(1-i/8),0,7);c.fill()}const hd=cub(r,u),gg=c.createRadialGradient(hd[0],hd[1],0,hd[0],hd[1],10);gg.addColorStop(0,'rgba('+bCol(num)+',.5)');gg.addColorStop(1,'rgba('+bCol(num)+',0)');c.fillStyle=gg;c.beginPath();c.arc(hd[0],hd[1],10,0,7);c.fill()}
   else{const k=(el-T)/900;if(k<1){c.strokeStyle='rgba('+bCol(num)+','+(.85*(1-k)).toFixed(2)+')';c.lineWidth=2;c.beginPath();c.arc(mer[0],mer[1],6+k*24,0,7);c.stroke()}}});
  if(RG.waves.length){RG.waves=RG.waves.filter(v=>now-v.t0<2400);RG.waves.forEach(v=>{const k=(now-v.t0)/2400;c.strokeStyle='rgba('+RCOL.a+','+(.7*(1-k)).toFixed(2)+')';c.lineWidth=2*(1-k)+.4;c.beginPath();c.arc(mer[0],mer[1],10+k*60,0,7);c.stroke()})}
  c.fillStyle='rgba(150,170,182,.85)';c.font='11px system-ui,sans-serif';c.textAlign='left';c.fillText(T0('Breite = Anzahl Kontakte'),12,18);
  if(RG.blobTot){c.fillStyle='rgba('+bCol(-1)+',.95)';c.font='600 12px system-ui,sans-serif';c.fillText(T0('Blobs empfangen: ')+RG.blobTot,12,h-12)}
  this.mark(c,w,h,now)}};
(function(){if(GUEST)return;const cv=$('ringbig');if(!cv)return;let d=null;
 cv.addEventListener('pointerdown',e=>{d={x:e.clientX,y:e.clientY,t:Date.now()}});
 cv.addEventListener('pointerup',e=>{if(!d)return;const m=Math.hypot(e.clientX-d.x,e.clientY-d.y),dt=Date.now()-d.t;d=null;if(m>6||dt>450||!RG.open||RV.view()==='globe')return;
  const r=cv.getBoundingClientRect(),px=e.clientX-r.left,py=e.clientY-r.top;let best=null,bd=26;
  RV.hit.forEach(it=>{let dd;if(it.rect){const q=it.rect;dd=(px>=q[0]&&px<=q[0]+q[2]&&py>=q[1]&&py<=q[1]+q[3])?0:1e9}else dd=Math.hypot(it.x-px,it.y-py)-(it.t==='me'?6:0);if(dd<bd||(dd===bd&&it.t==='me')){bd=dd;best=it}});
  RV.pick(best)});
 cv.addEventListener('dblclick',()=>{RV.sel=null;if(RV.view()==='map'){RV.m.z=1;RV.m.lo=10;RV.m.la=12}});
 // Karte: Zoomen und Verschieben
 const ptr=new Map();let pd=0,lx=0,ly=0,pan=false;const mapv=()=>RV.view()==='map';
 cv.addEventListener('wheel',e=>{if(!mapv())return;e.preventDefault();RV.m.z*=e.deltaY<0?1.15:.87},{passive:false});
 cv.addEventListener('pointerdown',e=>{if(!mapv())return;ptr.set(e.pointerId,[e.clientX,e.clientY]);if(ptr.size===2){const a=[...ptr.values()];pd=Math.hypot(a[0][0]-a[1][0],a[0][1]-a[1][1]);pan=false}else{pan=true;lx=e.clientX;ly=e.clientY}try{cv.setPointerCapture(e.pointerId)}catch(x){}});
 cv.addEventListener('pointermove',e=>{if(!mapv()||!ptr.has(e.pointerId))return;ptr.set(e.pointerId,[e.clientX,e.clientY]);if(ptr.size===2){const a=[...ptr.values()],dd=Math.hypot(a[0][0]-a[1][0],a[0][1]-a[1][1]);if(pd>0&&dd>0)RV.m.z*=dd/pd;pd=dd;return}if(!pan)return;const s=(cv.clientWidth-8)/360*RV.m.z;RV.m.lo-=(e.clientX-lx)/s;RV.m.la+=(e.clientY-ly)/s;lx=e.clientX;ly=e.clientY});
 const up=e=>{ptr.delete(e.pointerId);pd=0;pan=false;if(ptr.size===1){const a=[...ptr.values()][0];lx=a[0];ly=a[1];pan=true}};cv.addEventListener('pointerup',up);cv.addEventListener('pointercancel',up)})();

/* ---- Block-Karte am Player: das Video wächst aus dem Netz zusammen, Farbe = liefernder Peer ---- */
(function(){const cv=$('pmap'),tx=$('pmapt'),v=$('player');let map='',peers={},hold=0,last=0,prevMap='',prevSd='';
 const hue=p=>{let h=0;for(let i=0;i<p.length;i++)h=(h*31+p.charCodeAt(i))%360;return h};
 let fsrc=null,curSd='';async function pull(){if(pbarNow()==='aus'){cv.hidden=tx.hidden=true;return}const sd=playInfo&&playInfo.sd;if(!sd||$('playbox').style.display==='none'||document.hidden){cv.hidden=tx.hidden=true;return}
  if(sd!==curSd){curSd=sd;map='';peers={};hold=0;fsrc=null;cv.hidden=tx.hidden=true}
  try{const L=window.LIVE,le=L&&Date.now()-L.t<2500&&L.s.find(z=>z.sd===sd);
   fetch('/api/blobs').then(r=>r.json()).then(b=>{const p={};(b.events||b.recent||[]).forEach(e=>{if(e.sd===sd&&e.ok&&e.num>=0)p[e.num]=e.peer});peers=p}).catch(()=>{});
   const m=le?{ok:true,map:le.map,src:le.src}:await (await fetch('/api/blobmap?sd='+sd)).json();if(!m.ok||typeof m.map!=='string'){cv.hidden=tx.hidden=true;return}map=m.map;fsrc=m.src}catch(e){return}
  let nw=[];if(prevSd===sd&&prevMap.length===map.length){for(let i=0;i<map.length;i++)if(map[i]==='1'&&prevMap[i]!=='1')nw.push(i)}
  else if(prevSd!==sd){/* erster Blick: kam alles so schnell, dass es schon fertig ist, zeigen wir die gerade geholten Blöcke trotzdem als Schüsse */try{const b=await (await fetch('/api/blobs')).json();nw=(b.events||b.recent||[]).filter(e=>e.sd===sd&&e.ok&&e.num>=0&&map[e.num]==='1').map(e=>e.num)}catch(e){}}
  prevMap=map;prevSd=sd;
  const done=map.length>0&&!/[0pf]/.test(map);
  if(done){if(!hold)hold=Date.now();if(Date.now()-hold>3500){cv.hidden=tx.hidden=true;return}}else hold=0;
  cv.hidden=false;tx.hidden=false;const have=[...map].filter(c=>c==='1').length;
  const np=new Set(Object.values(peers)).size;
  flowArrive(have,map.length,sd,fsrc,nw);const tail=map.length>2&&map[map.length-1]!=='1',head=map[0]!=='1';tx.textContent=done?'Vollständig aus dem Netz zusammengesetzt':have+' von '+map.length+' Blöcken da'+(np?' · '+np+' Quellen':'')+(have>=map.length*.4&&tail?' · wartet auf das Ende (Video-Index)':'')+(head?' · wartet auf den Anfang':'')}
 function draw(t){const am=animNow();if(am==='voll')requestAnimationFrame(draw);else setTimeout(()=>requestAnimationFrame(draw),am==='dezent'?250:1000);if(cv.hidden||!map)return;if(am==='voll'&&t-last<50)return;last=t;
  const dpr=Math.min(2,devicePixelRatio||1),w=cv.clientWidth,h=cv.clientHeight;if(!w)return;if(cv.width!==Math.round(w*dpr)||cv.height!==Math.round(h*dpr)){cv.width=Math.round(w*dpr);cv.height=Math.round(h*dpr)}
  const c=cv.getContext('2d');c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,w,h);const n=map.length,cw=w/n,A=pmapB(n,w);
  const sty=pbarNow();cv.dataset.s=sty;const pc=getComputedStyle(cv).color,tr=()=>{c.globalAlpha=.12;c.fillStyle=pc;};const d=v.duration,ph=d>0&&isFinite(d)?v.currentTime/d*w:-1,my=h/2;
  if(sty==='linie'){const th=3;tr();c.fillRect(0,my-th/2,w,th);c.globalAlpha=1;
   for(let i=0;i<n;i++){const ch=map[i],x=A[i],bw=A[i+1]-A[i];if(ch==='1'){c.fillStyle='rgba(79,158,134,.62)'}else if(ch==='p'){c.fillStyle='rgba(120,170,255,'+(.25+.3*(.5+.5*(animNow()==='aus'?0:Math.sin(t/260+i))))+')'}else if(ch==='f'){c.fillStyle='rgba(201,120,111,.6)'}else continue;c.fillRect(x,my-th/2,Math.max(1,bw-(bw>4?1:0)),th)}
   if(ph>=0){c.fillStyle=pc;c.beginPath();c.arc(ph,my,3.2,0,7);c.fill()}}
  else if(sty==='punkte'){const r=Math.max(1.2,Math.min(2.6,cw/2.6)),step=r*2.6;let i=0;
   while(i<n){let j=i+1;const x0=A[i];while(j<n&&A[j+1]-x0<step)j++;
    let st='1';for(let k=i;k<j;k++){const ch=map[k];if(ch==='f'){st='f';break}if(ch==='p')st='p';else if(ch!=='1'&&st==='1')st='0'}
    c.fillStyle=st==='1'?'rgba(79,158,134,.75)':st==='p'?'rgba(120,170,255,'+(.3+.4*(.5+.5*(animNow()==='aus'?0:Math.sin(t/260+i))))+')':st==='f'?'rgba(201,120,111,.8)':'rgba(128,128,128,.28)';
    c.beginPath();c.arc((A[i]+A[j])/2,my,r,0,7);c.fill();i=j}
   if(ph>=0){c.strokeStyle=pc;c.lineWidth=1.4;c.beginPath();c.arc(ph,my,4,0,7);c.stroke()}}
  else if(sty==='verlauf'){const th=2;tr();c.fillRect(0,my-th/2,w,th);c.globalAlpha=1;let i=0;while(i<n){if(map[i]==='1'){let j=i;while(j<n&&map[j]==='1')j++;const g=c.createLinearGradient(0,0,w,0);g.addColorStop(0,'rgba(79,158,134,.15)');g.addColorStop(1,'rgba(79,158,134,.75)');c.fillStyle='rgba(79,158,134,.55)';c.fillRect(A[i],my-th/2,A[j]-A[i],th);i=j}else i++}
   for(let k=0;k<n;k++){if(map[k]==='p'){c.fillStyle='rgba(120,170,255,'+(.3+.4*(.5+.5*(animNow()==='aus'?0:Math.sin(t/260+k))))+')';c.fillRect(A[k],my-th,Math.max(1.5,A[k+1]-A[k]),th*2)}else if(map[k]==='f'){c.fillStyle='rgba(201,120,111,.7)';c.fillRect(A[k],my-th,Math.max(1.5,A[k+1]-A[k]),th*2)}}
   if(ph>=0){c.fillStyle=pc;c.beginPath();c.arc(ph,my,3,0,7);c.fill();c.globalAlpha=.25;c.beginPath();c.arc(ph,my,7,0,7);c.fill();c.globalAlpha=1}}
  else{for(let i=0;i<n;i++){const ch=map[i],x=A[i],bw=A[i+1]-A[i];
   if(ch==='1'){const pr=peers[i];c.fillStyle=pr?'hsl('+hue(pr)+' 62% 55%)':'#4f9e86'}
   else if(ch==='p'){c.fillStyle='rgba(47,125,246,'+(.55+.45*Math.sin(t/180+i))+')'}
   else if(ch==='f')c.fillStyle='#c9786f';else c.fillStyle='rgba(255,255,255,.08)';
   c.fillRect(x+.5,2,Math.max(1,bw-1),h-4)}
  if(ph>=0){c.fillStyle='#fff';c.fillRect(ph-1,0,2,h)}}}
 setInterval(qi(pull),800);window.pmapPull=pull;try{if(window.EventSource&&!GUEST){const es=new EventSource('/api/live');let lp=0;es.onmessage=ev=>{try{window.LIVE={t:Date.now(),s:JSON.parse(ev.data).s||[]}}catch(e){return}const n=Date.now();if(n-lp>350){lp=n;pull()}}}}catch(e){}requestAnimationFrame(draw)})();

/* ---- Quellen-Box am Player: woher die Blöcke kommen (lokal, feste Server, DHT-Peers) und wie schnell je Peer ---- */
(function(){const pb=$('playbox'),box=$('psrc');if(!pb||!box)return;let open=lsGet('srcopen','0')==='1',curSd='',data=null;
 const fm=b=>b>=1e6?(b/1e6).toFixed(1)+' MB/s':b>=1e3?Math.round(b/1e3)+' kB/s':'0 kB/s',fs=b=>b>=1e6?(b/1e6).toFixed(1)+' MB':Math.round(b/1e3)+' kB';
 function paint(){box.textContent='';const d=data;if(!d||!d.ok||!d.total){box.hidden=true;return}
  const fx=d.peers.filter(p=>p.kind==='fixed'),dh=d.peers.filter(p=>p.kind==='dht'),di=d.peers.filter(p=>p.kind==='direct'),cdi=0,sum=a=>a.reduce((x,p)=>x+p.ok,0),T=d.total,cl=d.local,cd=sum(dh),cf=sum(fx);cdi=sum(di);
  if(!cl&&!cd&&!cf&&!cdi){box.hidden=true;return}box.hidden=false;
  const live=d.peers.filter(p=>p.age<=6&&p.last>0).reduce((x,p)=>x+p.last,0),bits=[];
  if(cl)bits.push(T0('lokal')+' '+Math.round(cl/T*100)+' %');if(di.length)bits.push(T0('direkt')+' '+di.length);if(dh.length)bits.push('DHT '+dh.length+' '+T0(dh.length===1?'Peer':'Peers'));if(fx.length)bits.push(T0('Feste Server')+' '+fx.length);if(live>0)bits.push(fm(live));
  const hd=el('button','srch',T0('Quelle')+': '+bits.join(' · ')+'  '+(open?'▾':'▸'));hd.type='button';hd.setAttribute('aria-expanded',open?'true':'false');
  hd.onclick=()=>{open=!open;lsSet('srcopen',open?'1':'0');paint()};box.appendChild(hd);
  if(!open)return;
  const bar=el('div','srcbar'),seg=(n,c)=>{if(n>0){const i=el('i');i.style.width=(n/T*100)+'%';i.style.background=c;bar.appendChild(i)}};seg(cl,'#8aa0b8');seg(cdi,'#c06ae0');seg(cd,'#1e9e8c');seg(cf,'#e0a040');box.appendChild(bar);
  const lg=el('div','sm');lg.style.cssText='display:flex;gap:12px;flex-wrap:wrap;margin-bottom:4px';
  [[cl,'#8aa0b8',T0('lokal')],[cdi,'#c06ae0',T0('direkt')],[cd,'#1e9e8c','DHT'],[cf,'#e0a040',T0('Feste Server')]].forEach(z=>{if(z[0]>0){const x=el('span');const dt=el('i','srcdot');dt.style.cssText='display:inline-block;width:9px;height:9px;border-radius:50%;margin-right:4px;background:'+z[1];x.appendChild(dt);x.appendChild(document.createTextNode(z[2]+' '+z[0]));lg.appendChild(x)}});box.appendChild(lg);
  d.peers.forEach(p=>{const r=el('div','srcrow'),dt=el('span','srcdot');dt.style.background='hsl('+p.hue+' 62% 55%)';r.appendChild(dt);
   const nm=el('span',null,p.peer+' · '+(p.kind==='fixed'?T0('fester Server'):p.kind==='direct'?T0('direkt (iroh)'):'DHT'));r.appendChild(nm);
   const live=p.age<=6&&p.last>0;
   const rt=el('span','r',p.ok+' '+T0('Blöcke')+' · '+fs(p.bytes)+' · Ø '+fm(p.avg)+(live?' · '+T0('jetzt')+' '+fm(p.last):'')+(p.fail?' · '+p.fail+' '+T0('Fehler'):''));r.appendChild(rt);box.appendChild(r)});
  const nt=el('div','sm mut',T0('Seit dem Start des Nodes. Peer-Adressen sind gekürzt. Der Hub liefert nur den Katalog, keine Video-Daten.'));nt.style.cssText='font-size:11.5px;opacity:.75;margin-top:6px';box.appendChild(nt)}
 async function tick(){if(document.hidden||pb.style.display==='none')return;const sd=playInfo&&playInfo.sd;if(!sd){box.hidden=true;return}
  if(sd!==curSd){curSd=sd;data=null;box.hidden=true}
  try{data=await (await fetch('/api/source?sd='+encodeURIComponent(sd))).json();if(curSd===sd)paint()}catch(e){}}
 setInterval(qi(tick),2000)})();

/* ---- Mini-Player: Zeit, Play/Pause, ±10 s, Nächstes, Fortschritt, Ladestand ---- */
(function(){const pb=$('playbox'),v=$('player');if(!pb||!v)return;const tm=$('pmtm'),ic=$('pmppi'),pg=$('pmprogi'),st=$('pmst'),rem=$('pmrem'),nx=$('pmnx'),T=x=>window.tr?window.tr(x):x;
 const f=x=>{if(!(x>=0)||!isFinite(x))return'0:00';x=Math.floor(x);const h=Math.floor(x/3600),m=Math.floor(x%3600/60),s=x%60;return(h?h+':'+String(m).padStart(2,'0'):m)+':'+String(s).padStart(2,'0')};
 const PL='M9 6l9 6-9 6z',PA='M7 6h3.5v12H7zM13.5 6H17v12h-3.5z';let lh=0,lt=0,sp=0;
 const upd=()=>{if(!pb.classList.contains('mini'))return;const d=v.duration,c=v.currentTime||0,ok=d>0&&isFinite(d);
  tm.innerHTML='<b>'+f(c)+'</b>'+(ok?' / '+f(d):'');pg.style.width=ok?Math.min(100,c/d*100)+'%':'0';rem.textContent=ok?T('noch')+' '+f(Math.max(0,d-c)):'';
  ic.setAttribute('d',v.paused?PL:PA);nx.hidden=!(typeof NEXTQ!=='undefined'&&NEXTQ&&NEXTQ.items&&NEXTQ.items.some(z=>z&&z.sd_hash&&z.claim_id!==NEXTQ.me));
  const sd=playInfo&&playInfo.sd,L=window.LIVE,le=sd&&L&&Date.now()-L.t<2500&&L.s.find(z=>z.sd===sd);
  if(le&&typeof le.map==='string'&&le.map.length){const n=le.map.length,h=[...le.map].filter(x=>x==='1').length,now=Date.now();
   if(h>=n){st.textContent=T('komplett geladen');sp=0;lh=h;lt=now}
   else{if(lt&&h>lh&&now>lt){const r=(h-lh)*2.0/((now-lt)/1000);sp=sp?sp*.6+r*.4:r;lh=h;lt=now}else if(!lt){lh=h;lt=now}
    st.textContent=h+' / '+n+' '+T('Blöcke')+(sp>0.05?' · '+sp.toFixed(1)+' MB/s':'')}}
  else{st.textContent='';lh=0;lt=0;sp=0}};
 ['timeupdate','play','pause','durationchange','loadedmetadata','emptied'].forEach(e=>v.addEventListener(e,upd));setInterval(upd,500);
 new MutationObserver(()=>{const m=pb.classList.contains('mini');v.controls=!m;upd()}).observe(pb,{attributes:true,attributeFilter:['class']});
 const sk=d=>{if(v.duration>0&&isFinite(v.duration))v.currentTime=Math.max(0,Math.min(v.duration-.2,v.currentTime+d))};
 $('pmb10').onclick=()=>sk(-10);$('pmf10').onclick=()=>sk(10);$('pmpp').onclick=()=>{v.paused?v.play().catch(()=>{}):v.pause()};
 nx.onclick=()=>{try{const it=NEXTQ.items.find(z=>z&&z.sd_hash&&z.claim_id!==NEXTQ.me);if(it)watch(it)}catch(e){}};
 const pr=$('pmprog'),seekAt=e=>{const r=pr.getBoundingClientRect();if(v.duration>0&&isFinite(v.duration))v.currentTime=Math.max(0,Math.min(1,(e.clientX-r.left)/r.width))*v.duration};
 pr.addEventListener('pointerdown',e=>{seekAt(e);try{pr.setPointerCapture(e.pointerId)}catch(x){}pr.onpointermove=ev=>seekAt(ev)});pr.addEventListener('pointerup',()=>{pr.onpointermove=null});pr.addEventListener('pointercancel',()=>{pr.onpointermove=null})})();

/* ---- Mini-Player: Größe des kleinen Videos ---- */
const mpScale=()=>({klein:.8,gross:1.35}[lsGet('mp_size','mittel')]||1);
(function(){const x=$('mp_size');x.value=lsGet('mp_size','mittel');x.onchange=()=>{lsSet('mp_size',x.value);if(window.mpFit)mpFit()}})();
/* ---- Herzschlag: welche lokalen Videos werden gerade von anderen geladen ---- */
let PULSE={};
function pulsePaint(root){(root||document).querySelectorAll('.vc[data-sd]').forEach(d=>{const p=PULSE[d.dataset.sd],th=d.querySelector('.th');if(!th)return;
 const old=th.querySelector('.bdg');
 if(!p){d.classList.remove('beat');if(old)old.remove();return}
 const dur=Math.max(.7,2.6-Math.min(p.n,40)*.05).toFixed(2)+'s';d.style.setProperty('--bt',dur);d.classList.add('beat');
 const txt=p.ago<90?'wird geladen':'von '+Math.max(1,Math.round(p.n))+' Blöcken geliefert';
 let b=old;if(!b){b=el('div','bdg');b.appendChild(el('i'));b.appendChild(el('span'));th.appendChild(b)}
 b.lastChild.textContent=txt;b.title=p.n+' Blöcke dieses Videos in der letzten Stunde an andere geliefert'})}
async function pulsePoll(){if(GUEST||document.hidden)return;try{const j=await (await fetch('/api/pulse')).json();if(j&&j.ok){PULSE=j.items||{};pulsePaint()}}catch(e){}}
if(!GUEST){setInterval(qi(pulsePoll),15000);setTimeout(pulsePoll,1500);
 new MutationObserver(ms=>{if(Object.keys(PULSE).length)ms.forEach(m=>m.addedNodes.forEach(n=>{if(n.nodeType===1)pulsePaint(n.matches&&n.matches('.vc')?n.parentNode:n)}))}).observe(document.body,{childList:true,subtree:true})}

/* ---- Beiträge (Text-Posts als Markdown-Claim) ---- */
function postCard(x){
 const d=el('div','mpost');const t=el('div','pt',x.title||x.name);d.appendChild(t);
 const full=x.description||'',lim=280,short=full.length>lim?full.slice(0,lim)+' …':full;
 const b=el('div','px',short);d.appendChild(b);
 const a=el('div','acts');a.style.marginTop='6px';
 if(x.sd_hash){const rb=el('button','alt','Lesen');rb.type='button';rb.onclick=()=>readOpen(x);a.appendChild(rb)}
 if(full.length>lim){const m=el('button','alt','Mehr');m.type='button';let open=false;m.onclick=()=>{open=!open;b.textContent=open?full:short;m.textContent=open?'Weniger':'Mehr'};a.appendChild(m)}
 const meta=el('div','sub');meta.textContent=[relDate(x.release_time)].filter(Boolean).join(' · ');
 if(x.amount){meta.appendChild(document.createTextNode(' · '));const w=el('span','amt');w.appendChild(document.createTextNode(lbcS(x.amount)));meta.appendChild(w)}
 d.appendChild(meta);
 if(!GUEST&&x.claim_id&&x.name){const tb=el('button','alt','Tip');tb.type='button';tb.onclick=()=>tipOpen(x.name,x.claim_id,x.title||x.name);a.appendChild(tb)}
 if(!GUEST&&x.claim_id&&x.name)a.appendChild(pickBtn({kind:'stream',id:x.claim_id,name:x.name,author:'',title:x.title||x.name}));
 if(x.claim_id){const cb=el('button','alt',T0('Kommentare'));cb.type='button';const box=el('div');box.style.display='none';let loaded=false;
  cb.onclick=()=>{const on=box.style.display==='none';box.style.display=on?'':'none';if(on&&!loaded){loaded=true;postComments(box,x)}};a.appendChild(cb);d.appendChild(a);d.appendChild(box);return d}
 if(a.children.length)d.appendChild(a)
 return d}
/* Kommentare unter einem Beitrag: lesen, und als Ersteller einzeln für alle entfernen */
async function postComments(box,x){
 box.textContent='';const msg=el('div','sm mut',T0('lade …'));box.appendChild(msg);
 const mc=GUEST?null:(chans||[]).find(c=>c.claim_id===(x.channel_id||x._chanId));
 try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(x.claim_id)+'&page=1')).json();
  if(!j.ok){msg.textContent=j.error||'Fehler';return}
  let items=(j.items||[]);
  const paint=()=>{box.textContent='';if(!items.length){box.appendChild(el('div','sm mut',T0('Noch keine Kommentare.')));return}
   items.forEach(c=>{const r=el('div','mcm');r.appendChild(authorLink(avatar(c.channel_name||'?','av',c.channel_id),c.channel_id,c.channel_name));const b=el('div');b.style.cssText='min-width:0;flex:1';
    const t=el('div','t');t.appendChild(authorLink(el('b',null,c.channel_name||T0('anonym')),c.channel_id,c.channel_name));t.appendChild(document.createTextNode(' · '+relDate(c.time)));b.appendChild(t);
    const tx=el('div','x',c.text);tx.style.cssText='white-space:pre-wrap;word-break:break-word';b.appendChild(tx);
    if(mc){const rb=cmRemoveBtn(c.id,mc.name,()=>{items=items.filter(k=>k.id!==c.id&&k.parent_id!==c.id);paint()});rb.style.marginTop='6px';b.appendChild(rb)}
    r.appendChild(b);box.appendChild(r)});
   if(j.total_pages>1)box.appendChild(el('div','sm mut',T0('Es werden die ersten Kommentare gezeigt.')))};
  paint()}catch(e){msg.textContent=T0('Kommentar-Server nicht erreichbar')}}
function postComposer(sec,c){
 if(GUEST)return null;
 const w=el('div');const tog=el('button','alt','Neuer Beitrag');tog.type='button';w.appendChild(tog);
 const f=el('div');f.style.cssText='display:none;margin-top:8px';
 const ti=el('input');ti.type='text';ti.placeholder='Titel';ti.maxLength=120;ti.autocomplete='off';
 const tx=el('textarea');tx.placeholder='Was gibt’s Neues?';tx.rows=5;tx.maxLength=1500;
 [ti,tx].forEach(i=>{i.style.cssText='width:100%;margin-top:6px;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);font:inherit'});
 const row=el('div','inl');const go=el('button',null,'Weiter zur Veröffentlichung');go.type='button';const msg=el('span','mut sm');msg.style.alignSelf='center';
 row.appendChild(go);row.appendChild(msg);f.appendChild(ti);f.appendChild(tx);f.appendChild(row);
 f.appendChild(el('div','sm mut','Bis 1.500 Zeichen. Ein Beitrag wird wie ein Video im Netz veröffentlicht (Einsatz + kleine Gebühr). Auf der nächsten Seite siehst du die Kosten, bevor etwas gesendet wird.')).style.marginTop='6px';
 tog.onclick=()=>{f.style.display=f.style.display==='none'?'':'none'};
 go.onclick=async()=>{const title=ti.value.trim(),text=tx.value.trim();
  if(!title){msg.textContent='Bitte einen Titel angeben';return}if(!text){msg.textContent='Bitte einen Text schreiben';return}
  go.disabled=true;try{await postPrepare(c,title,text,msg)}catch(e){msg.textContent=String(e&&e.message||e)}finally{go.disabled=false}};
 w.appendChild(f);sec.appendChild(w);return()=>{f.style.display='';ti.scrollIntoView({block:'center',behavior:'smooth'});ti.focus()}}
async function postPrepare(c,title,text,msg){
 const suf=Date.now().toString(36).slice(-4),base=(slugify(title)||'beitrag').slice(0,60),file=base+'-'+suf+'.md';
 const r=await fileReady(new Blob([text],{type:'text/markdown'}),file,x=>{msg.textContent=x}),sd=r.sd_hash,name=r.name;
 msg.textContent='';
 crUp();window.scrollTo(0,0);
 await pubOpen({sd_hash:sd,name:name,size:new Blob([text]).size});
 $('pubtitle').value=title;$('pubname').value=base+'-'+suf;pubNameTouched=true;$('pubdesc').value=text;
 const sel=$('pubch');for(const o of sel.options)if(o.value===c.name){sel.value=c.name;break}
 $('pubwho').textContent='Beitrag: '+title+' (Text)';
}

/* ---- Veröffentlichen ---- */
let pubSd='',pubQuote=null,pubNameTouched=false;
let pubVid=null,pubThObj='';
function pubTagList(){const c=$('pubcat').value,u=$('pubtags').value.split(',').map(x=>x.trim().toLowerCase()).filter(Boolean);
 const all=[];if($('pubmature').checked)all.push('mature');if(c&&c!=='datei')all.push(c);u.forEach(t=>{if(!all.includes(t))all.push(t)});return all}
function pubTagPaint(){const a=pubTagList();$('pubtagn').textContent=a.length?(T0('Tags')+': '+a.slice(0,5).join(' · ')+' ('+Math.min(a.length,5)+'/5)'+(a.length>5?' – '+T0('nur die ersten 5 werden verwendet'):'')):T0('Bis zu 5 Tags, mit Komma getrennt.')}
const T0=x=>window.tr?window.tr(x):x;
function pubReset(){pubQuote=null;$('pubbox').style.display='none';$('pubpw').value='';$('pubsum').textContent=''}
async function pjson(path,obj){const r=await fetch('/api/publish/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
function pubBody(){return {sd_hash:pubSd,channel:$('pubch').value,name:$('pubname').value.trim(),title:$('pubtitle').value.trim(),desc:$('pubdesc').value,thumb:$('pubthumb').value.trim(),tags:pubTagList().slice(0,5).join(', '),bid:$('pubbid').value.trim(),lang:$('publang').value,license:$('public').value,author:$('pubauth').value.trim(),w:pubVid?pubVid.w:0,h:pubVid?pubVid.h:0,dur:pubVid?pubVid.dur:0,fee_cur:$('pubcur').value,fee_amt:$('pubcur').value?$('pubamt').value.trim().replace(',','.'):''}}
function slugify(s){return s.trim().toLowerCase().replace(/[^\p{L}\p{N}]+/gu,'-').replace(/^-+|-+$/g,'').slice(0,80)}
async function pubOpen(x){
 pubSd=x.sd_hash;pubReset();$('pubdone').textContent='';$('pubmsg').textContent='';
 $('pubwho').textContent='Datei: '+x.name+' ('+fmt(x.size)+')';
 $('pubtitle').value=x.name.replace(/\.[^.]+$/,'');pubNameTouched=false;$('pubname').value=slugify($('pubtitle').value);
 const sel=$('pubch');sel.textContent='';
 try{const j=await (await fetch('/api/channel/list')).json();(j.channels||[]).forEach(c=>{const o=el('option',null,c.name);o.value=c.name;sel.appendChild(o)});chDefault(sel)}catch(e){}
 if(!sel.options.length)$('pubmsg').textContent='Du brauchst zuerst einen Kanal (oben anlegen).';
 $('pubcard').style.display='';$('pubcard').scrollIntoView({behavior:'smooth'});
 pubFresh(x);
 if(x.hint){$('pubdesc').value=x.hint;if(x.ptitle){$('pubtitle').value=x.ptitle;$('pubname').value=slugify(x.ptitle)}}
}
$('pubtitle').oninput=()=>{if(!pubNameTouched)$('pubname').value=slugify($('pubtitle').value);pubReset()};
$('pubname').oninput=()=>{pubNameTouched=true;pubReset()};
['pubdesc','pubtags','pubthumb','pubbid','pubch','pubcat','pubauth'].forEach(i=>$(i).oninput=()=>{pubReset();pubTagPaint();if(i==='pubthumb')pubThShow($('pubthumb').value.trim())});
['publang','public','pubmature','pubcat'].forEach(i=>$(i).onchange=()=>{pubReset();pubTagPaint()});

/* ---- Veröffentlichen: Vorschaubild, Sprache, Lizenz, Video-Maße ---- */
function pubThShow(src){const i=$('pubthimg');if(src){i.src=src;i.hidden=false;$('pubthph').hidden=true;$('pubthdel').hidden=false}else{i.removeAttribute('src');i.hidden=true;$('pubthph').hidden=false;$('pubthdel').hidden=true}}
function pubFresh(x){
 pubVid=null;$('pubvinfo').textContent='';$('pubfrm').hidden=true;$('pubthmsg').textContent='';$('pubthumb').value='';if(pubThObj){try{URL.revokeObjectURL(pubThObj)}catch(e){}pubThObj=''}pubThShow('');
 $('pubtags').value='';$('pubmature').checked=false;if($('pubwhen')){$('pubwhen').value='now';$('pubprem').value='';$('pubprem').hidden=true;$('pubpremnote').hidden=true}$('pubcat').value='';$('pubauth').value='';$('public').value='';
 const l=(window.LANG||'en'),ls=$('publang');ls.value=[...ls.options].some(o=>o.value===l)?l:'';
 pubTagPaint();
 const fv=$('pubfv');fv.removeAttribute('src');
 if(x&&x.sd_hash&&!/\.(md|markdown|txt)$/i.test(x.name||'')){
  fv.onloadedmetadata=()=>{const w=fv.videoWidth|0,h=fv.videoHeight|0,d=Math.round(fv.duration||0);if(!(d>0||w>0))return;pubVid={w:w,h:h,dur:d};
   $('pubfs').max=fv.duration||100;
   const m=Math.floor(d/60),s=String(d%60).padStart(2,'0');$('pubvinfo').textContent=T0('Erkannt')+': '+(w&&h?w+'×'+h+' · ':'')+m+':'+s+' '+T0('Minuten')+' ('+T0('wird im Eintrag gespeichert')+')'};
  fv.src='/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):'')}}
/* Bild verkleinern (höchstens 1280 Pixel breit), als JPEG auf den Node legen, ergibt die öffentliche Adresse */
async function thumbUp(source,w0,h0){
 const sc=Math.min(1,1280/Math.max(1,w0)),w=Math.max(1,Math.round(w0*sc)),h=Math.max(1,Math.round(h0*sc));
 const cv=document.createElement('canvas');cv.width=w;cv.height=h;const cx=cv.getContext('2d');cx.fillStyle='#fff';cx.fillRect(0,0,w,h);cx.drawImage(source,0,0,w,h);
 let blob=null;for(const q of [.85,.7,.55,.4]){blob=await new Promise(r=>cv.toBlob(r,'image/jpeg',q));if(blob&&blob.size<=1400000)break}
 if(!blob||blob.size>1400000)throw new Error(T0('Bild zu groß'));
 const r=await fetch('/api/thumbpub',{method:'POST',headers:{'Content-Type':'image/jpeg'},body:blob});const j=await r.json();
 if(!j.ok)throw new Error(j.error||'Fehler');
 const b=await pubBase();
 if(!b.base)throw new Error(T0('Die öffentliche Adresse des Servers ist unbekannt. Trage die Bild-Adresse von Hand ein.'));
 return{url:b.base+j.path,blob,https:b.https}}
/*Eine Bilddatei einlesen, manche Browser können nur einen der beiden Wege*/
async function picRead(f){try{const b=await createImageBitmap(f);return[b,b.width,b.height]}catch(e){}
 const u=URL.createObjectURL(f),im=new Image();try{im.src=u;await im.decode();return[im,im.naturalWidth,im.naturalHeight]}catch(e){throw new Error(T0('Das Bild lässt sich nicht lesen'))}finally{setTimeout(()=>URL.revokeObjectURL(u),5000)}}
async function pubThSend(source,w0,h0){
 const msg=$('pubthmsg');msg.textContent=T0('lade hoch …');
 try{const r=await thumbUp(source,w0,h0);$('pubthumb').value=r.url;
  if(pubThObj){try{URL.revokeObjectURL(pubThObj)}catch(e){}}pubThObj=URL.createObjectURL(r.blob);pubThShow(pubThObj);pubReset();
  msg.textContent=T0('Hochgeladen')+': '+r.url+(r.https?'':' – '+T0('ohne HTTPS zeigen Odysee und andere Seiten das Bild eventuell nicht'))}
 catch(e){msg.textContent=(e&&e.message)||T0('Fehler')}}
async function pubBase(){let g=gInfo||await gLoad();if(!g||!g.ip)return{base:'',https:false};
 if(g.https===undefined){const u='https://'+g.ip.replace(/\./g,'-')+'.sslip.io';try{const c=new AbortController();const t=setTimeout(()=>c.abort(),4000);await fetch(u+'/',{mode:'no-cors',signal:c.signal,cache:'no-store'});clearTimeout(t);g.https=u}catch(e){g.https=''}}
 return g.https?{base:g.https,https:true}:{base:'http://'+g.ip+':'+g.port,https:false}}
$('pubthfile').onclick=()=>$('pubthin').click();
$('pubthin').onchange=async()=>{const f=$('pubthin').files&&$('pubthin').files[0];$('pubthin').value='';if(!f)return;
 try{await pubThSend(...await picRead(f))}catch(e){$('pubthmsg').textContent=e.message}};
$('pubthvid').onclick=()=>{const f=$('pubfrm');f.hidden=!f.hidden;if(!f.hidden){const v=$('pubfv');if(!(v.videoWidth>0))$('pubthmsg').textContent=T0('Das Video wird geladen …');f.scrollIntoView({block:'nearest'})}};
$('pubfs').oninput=()=>{const v=$('pubfv');try{v.currentTime=parseFloat($('pubfs').value)||0}catch(e){}};
$('pubfok').onclick=()=>{const v=$('pubfv');if(!(v.videoWidth>0)){$('pubthmsg').textContent=T0('Dieses Video lässt sich hier nicht als Bild lesen');return}$('pubfrm').hidden=true;pubThSend(v,v.videoWidth,v.videoHeight)};
$('pubfno').onclick=()=>{$('pubfrm').hidden=true};
$('pubthdel').onclick=()=>{$('pubthumb').value='';pubThShow('');$('pubthmsg').textContent='';pubReset()};
pubTagPaint();
$('pubch').onchange=pubReset;
$('pubclose').onclick=()=>{pubReset();$('pubcard').style.display='none'};
$('pubcancel').onclick=()=>{pubReset();$('pubmsg').textContent=''};
$('pubprev').onclick=async()=>{
 const m=$('pubmsg');pubReset();$('pubdone').textContent='';const b=pubBody();
 if(!b.channel){m.textContent='Kein Kanal vorhanden';return}
 if(!b.title||!b.name){m.textContent='Titel und Name angeben';return}
 m.textContent='prüfe Kanal, Namen und Münzen beim Server … (kann etwas dauern)';$('pubprev').disabled=true;
 try{const j=await pjson('preview',b);
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';pubQuote=Object.assign({},b,{expect_bid:j.bid,expect_fee:j.fee});
  const s=$('pubsum');s.textContent='';
  [['Adresse',j.url],['Datei',fmt(j.size)+' · '+j.media_type],...(b.fee_cur?[['Preis für Zuschauer',b.fee_amt+' LBC']]:[]),['Einsatz',lbc(j.bid)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Gesamt',lbc(j.bid+j.fee)],['Wechselgeld',j.change?lbc(j.change):'keines']].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(el('b',null,r[1]));s.appendChild(d)});
  $('pubbox').style.display='';
 }catch(e){m.textContent='nicht erreichbar'}finally{$('pubprev').disabled=false}
};
$('pubgo').onclick=async()=>{
 if(!pubQuote)return;const m=$('pubmsg');const pw=$('pubpw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('pubgo').disabled=true;
 try{const q=pubQuote,wantFeed=$('pubfeed')&&$('pubfeed').checked;const j=await pjson('create',Object.assign({pw:pw},pubQuote));$('pubpw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';pubReset();const d=$('pubdone');d.textContent='Gesendet: '+j.url+' · Transaktion ';d.appendChild(txLink(j.txid));wShownXpub='';loadPublished();upLoad();
  if(wantFeed&&j.claim_id&&window.fdAnnounce){const T=x=>window.tr?window.tr(x):x;const fr=document.createElement('span');fr.textContent=' · …';d.appendChild(fr);window.fdAnnounce({channel:q.channel,claim_id:j.claim_id,url:j.url,title:q.title,release:q.release}).then(r=>{fr.textContent=' · '+(r&&r.ok?T('Im Feed angekündigt.'):T('Nicht im Feed angekündigt')+(r&&r.error?' ('+r.error+')':''))}).catch(()=>{fr.textContent=' · '+T('Nicht im Feed angekündigt')})}
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.'}finally{$('pubgo').disabled=false}
};
let pubSet=new Set();
async function loadPublished(){try{const j=await (await fetch('/api/publish/list')).json();const L=$('publist');L.textContent='';
 const ns=new Set((j.published||[]).map(c=>c.sd_hash));const changed=ns.size!==pubSet.size;pubSet=ns;if(changed)upLoad();
 wiz.p=!!(j.published&&j.published.length);renderWiz();
 if(!j.published||!j.published.length){L.textContent='Noch nichts veröffentlicht.';return}
 j.published.forEach(c=>{const d=el('div',null,c.channel+'/'+c.name+' · '+new Date(c.time*1000).toLocaleDateString()+' · ');d.style.margin='4px 0';d.appendChild(txLink(c.txid,true));L.appendChild(d)})}catch(e){}}


/* ---- Kommentare ---- */
let cmClaim='',cmPage=1,cmItems=[],cmReplyTo='',cmMine={},cmOpenKids={};
function cmClose(){cmClaim='';$('cmbox').style.display='none'}
function cmSetReply(c){cmReplyTo=c?c.id:'';const r=$('cmreply');if(c){r.textContent='Antwort an '+c.channel_name+' (zum Abbrechen hier tippen)';r.style.display='';r.style.cursor='pointer';r.onclick=()=>cmSetReply(null)}else r.style.display='none'}
async function cmOpen(claimId,rd){
 if(rdAt&&!rd){rdPrev=claimId||'';return}/* Der Kasten steht gerade unter einem Artikel */
 cmClaim=claimId;cmPage=1;cmItems=[];cmNewList=[];cmTools();cmMine={};cmOpenKids={};cmSetReply(null);$('cmlist').textContent='';$('cmmsg').textContent='';$('cmcount').textContent='';{const pc=$('ptc');if(pc)pc.textContent=''}$('cmmore').style.display='none';
 if(!claimId){$('cmbox').style.display='none';return}
 $('cmbox').style.display='';
 const sel=$('cmch');sel.textContent='';
 try{const j=await (await fetch('/api/channel/list')).json();(j.channels||[]).forEach(c=>{const o=el('option',null,c.name);o.value=c.name;sel.appendChild(o)});chDefault(sel)}catch(e){}
 $('cmform').style.display=sel.options.length?'':'none';
 cmLoad();
}
async function cmLoad(){
 const id=cmClaim;if(!id)return;$('cmcount').textContent=' lade …';
 try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(id)+'&page='+cmPage)).json();
  if(id!==cmClaim)return;
  if(!j.ok){$('cmcount').textContent='';$('cmlist').textContent=j.error||'Fehler';return}
  cmItems=cmItems.concat(j.items);$('cmcount').textContent=' ('+j.total_items+')';{const pc=$('ptc');if(pc)pc.textContent=j.total_items>0?String(j.total_items):''}
  cmRender();$('cmmore').style.display=cmPage<j.total_pages?'':'none';
 }catch(e){$('cmcount').textContent='';$('cmlist').textContent='Kommentar-Server nicht erreichbar'}
}
/* Kommentar als Ersteller entfernen: wird auf dem Kommentar-Server gelöscht und ist dann für alle weg. Zweistufig, ohne Browser-Dialog. */
function cmRemoveBtn(commentId,chName,done){
 const b=el('button','alt',T0('Entfernen'));b.type='button';let armed=0,tm=0;
 b.onclick=async()=>{if(!armed){armed=1;b.textContent=T0('Wirklich für alle entfernen?');b.style.color='var(--bad)';tm=setTimeout(()=>{armed=0;b.textContent=T0('Entfernen');b.style.color=''},4000);return}
  clearTimeout(tm);b.disabled=true;b.textContent='…';
  try{const j=await (await fetch('/api/comments/remove',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({channel:chName,comment_id:commentId})})).json();
   if(!j.ok){b.disabled=false;armed=0;b.style.color='';b.textContent=T0('Entfernen');rToast('<span class="x">'+T0('Nicht entfernt')+':</span> '+esc(j.error||'Fehler'));return}
   done()}catch(e){b.disabled=false;armed=0;b.style.color='';b.textContent=T0('Entfernen');rToast('<span class="x">'+T0('Nicht entfernt')+':</span> '+T0('nicht erreichbar'))}};
 return b}
/* Gehört der Beitrag, unter dem gerade Kommentare stehen, einem meiner Kanäle? Dann dürfen Kommentare entfernt werden. */
function cmCreator(){if(GUEST||!cmClaim)return null;const m=Object.values(metaMap).find(x=>x&&x.id===cmClaim);if(!m||!m.cid)return null;return (chans||[]).find(c=>c.claim_id===m.cid)||null}
function goAuthor(id,name){if(!/^[0-9a-f]{40}$/i.test(id||''))return;try{const o=document.getElementById('livedlg');if(o)o.remove();const bp=document.getElementById('bellp');if(bp)bp.remove();if(!$('rddlg').hidden)rdClose()}catch(e){}try{playMini(true)}catch(e){}showTab('suchen');window.scrollTo(0,0);loadChannel(id,0,cleanName(name||''))}
function authorLink(n,id,name){if(!n||!/^[0-9a-f]{40}$/i.test(id||''))return n;n.style.cursor='pointer';n.title='Kanal öffnen';n.setAttribute('role','link');n.tabIndex=0;n.onclick=e=>{e.stopPropagation();goAuthor(id,name)};n.onkeydown=e=>{if(e.key==='Enter'){e.preventDefault();goAuthor(id,name)}};return n}
function cmAgo(t){if(!t)return '';const d=Math.max(0,Date.now()/1000-t);if(d<90)return T0('gerade eben');if(d<5400)return 'vor '+Math.round(d/60)+' Min.';if(d<172800)return 'vor '+Math.round(d/3600)+' Std.';if(d<86400*30)return 'vor '+Math.round(d/86400)+' Tagen';return new Date(t*1000).toLocaleDateString()}
function cmInit(n){const w=String(n||'?').replace(/^@/,'').replace(/[:#].*$/,'').trim();return (w.slice(0,2)||'?').toUpperCase()}
function cmAuthorId(){const m=Object.values(metaMap).find(x=>x&&x.id===cmClaim);return m&&m.cid||''}
const CMI={
 heart:'<svg viewBox="0 0 24 24"><path d="M12 20s-7-4.6-9-9.2C1.8 7.5 3.6 4.5 6.8 4.5c2 0 3.6 1.1 5.2 3 1.6-1.9 3.2-3 5.2-3 3.2 0 5 3 3.8 6.3C19 15.4 12 20 12 20z"/></svg>',
 down:'<svg viewBox="0 0 24 24"><path d="M7 10V3M7 10l4.5 7.5a2 2 0 0 0 3.7-1.3L14.5 13H19a2 2 0 0 0 2-2.3l-1.4-8A2 2 0 0 0 17.6 1H7"/></svg>',
 msg:'<svg viewBox="0 0 24 24"><path d="M21 12a8 8 0 0 1-11.6 7.1L3 21l1.9-5.4A8 8 0 1 1 21 12z"/></svg>',
 dots:'<svg viewBox="0 0 24 24"><circle cx="5" cy="12" r="1.2"/><circle cx="12" cy="12" r="1.2"/><circle cx="19" cy="12" r="1.2"/></svg>'};
let cmSort='new',cmNewList=[];
function cmPill(icon,txt,title){const b=el('button','cmp');b.type='button';if(title)b.title=title;const i=el('span','cmpi');i.innerHTML=CMI[icon];b.appendChild(i);b.appendChild(el('span','cmpn',txt===''||txt===undefined?'':String(txt)));return b}
function cmPaint(lk,dk,c){
 const m=cmMine[c.id]||'';
 lk.classList.toggle('on',m==='like');dk.classList.toggle('on',m==='dislike');
 lk.lastChild.textContent=c.likes>0?String(c.likes):'';dk.lastChild.textContent=c.dislikes>0?String(c.dislikes):'';
}
function cmHue(n){let h=0;const w=String(n||'?');for(let i=0;i<w.length;i++)h=(h*31+w.charCodeAt(i))%360;return h}
function cmNote(host,msg,withPw,retry){
 const n=host.closest('.cmbody').querySelector('.cmnote');n.textContent='';if(!msg){n.hidden=true;return}
 n.hidden=false;n.appendChild(el('span',null,msg));
 if(withPw){const pw=el('input');pw.type='password';pw.placeholder=T0('Wallet-Passwort');pw.autocomplete='current-password';const go=el('button','alt',T0('Entsperren'));go.type='button';
  go.onclick=async()=>{if(!pw.value)return;go.disabled=true;
   try{const u=await (await fetch('/api/wallet/unlock',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({pw:pw.value})})).json();pw.value='';
    if(!u.ok){cmNote(host,u.error||T0('Passwort falsch'),true,retry);return}
    cmNote(host,'');retry()}catch(e){go.disabled=false;cmNote(host,T0('nicht erreichbar'))}};
  n.appendChild(pw);n.appendChild(go)}
}
function cmRow(c,reply,nk){
 const d=el('div','cmrow'+(reply?' cmrep':''));
 const av=el('div','cmav',cmInit(c.channel_name));{const h=cmHue(c.channel_name);av.style.background='hsl('+h+',38%,34%)';av.style.color='#fff'}d.appendChild(av);
 const body=el('div','cmbody');d.appendChild(body);
 const h=el('div','sm mut cmhead');
 if(/^[0-9a-f]{40}$/i.test(c.channel_id||'')&&c.channel_name){const kb=el('button','cmname');kb.type='button';kb.title='Kanal öffnen';kb.appendChild(document.createTextNode(c.channel_name+' '));kb.appendChild(el('span','chv','›'));
  kb.onclick=()=>{if(rdAt)rdClose();try{playMini(true)}catch(e){}showTab('suchen');window.scrollTo(0,0);loadChannel(c.channel_id,0,cleanName(c.channel_name))};h.appendChild(kb)}
 else h.appendChild(document.createTextNode(c.channel_name||'anonym'));
 if(c.channel_id&&c.channel_id===cmAuthorId())h.appendChild(el('span','cmauth',T0('Autor')));
 const tm=el('span',null,'· '+cmAgo(c.time));if(c.time)tm.title=new Date(c.time*1000).toLocaleString();h.appendChild(tm);body.appendChild(h);
 const t=el('div','cmtext',c.text);body.appendChild(t);
 if((c.text||'').length>380||(c.text||'').split('\n').length>7){t.classList.add('cmclamp');const mb=el('button','cmmore3',T0('Mehr'));mb.type='button';mb.onclick=()=>{const o=t.classList.toggle('cmclamp');mb.textContent=o?T0('Mehr'):T0('Weniger')};body.appendChild(mb)}
 const b=el('div','cmacts');
 const lk=cmPill('heart','',T0('Gefällt mir')),dk=cmPill('down','',T0('Gefällt mir nicht'));
 lk.onclick=()=>cmReact(c,'like',lk,dk);dk.onclick=()=>cmReact(c,'dislike',lk,dk);
 cmPaint(lk,dk,c);b.appendChild(lk);b.appendChild(dk);
 if(!reply){const rb=cmPill('msg',nk>0?nk:'',T0('Antworten'));rb.onclick=()=>{cmSetReply(c);$('cmtext').focus()};b.appendChild(rb)}
 if(!GUEST&&/^[0-9a-f]{40}$/i.test(c.channel_id||'')&&!(chans||[]).some(x=>x.claim_id===c.channel_id)){const tb=el('button','cmp cmtip');tb.appendChild(el('span','lbci'));tb.appendChild(el('span','cmpn','Tip'));tb.type='button';tb.onclick=()=>tipOpen('',c.channel_id,c.channel_name||'');b.appendChild(tb)}
 const xs=el('div','cmx');xs.hidden=true;
 if(!GUEST)xs.appendChild(pickBtn({kind:'comment',id:c.id,claim_id:cmClaim,name:'',author:c.channel_name,title:'',text:c.text}));
 {const mc=cmCreator();if(mc)xs.appendChild(cmRemoveBtn(c.id,mc.name,()=>{cmItems=cmItems.filter(x=>x.id!==c.id&&x.parent_id!==c.id);cmRender()}))}
 if(xs.childNodes.length){const mo=cmPill('dots','',T0('Mehr'));mo.classList.add('cmmo');mo.onclick=()=>{xs.hidden=!xs.hidden};b.appendChild(mo)}
 body.appendChild(b);const nt=el('div','cmnote sm');nt.hidden=true;body.appendChild(nt);body.appendChild(xs);return d;
}
function cmTools(){
 const T=$('cmtools');if(!T)return;T.textContent='';
 [['new','Neueste'],['top','Beliebt']].forEach(([k,l])=>{const b=el('button','cmchip'+(cmSort===k?' on':''),T0(l));b.type='button';b.onclick=()=>{cmSort=k;cmTools();cmRender()};T.appendChild(b)});
 if(cmNewList.length){const n=el('button','cmnew','↑ '+cmNewList.length+' '+T0(cmNewList.length===1?'neuer Kommentar':'neue Kommentare'));n.type='button';
  n.onclick=()=>{cmItems=cmNewList.concat(cmItems);cmNewList=[];cmTools();cmRender()};T.appendChild(n)}
}
function cmRender(){
 const L=$('cmlist');L.textContent='';
 const top=cmItems.filter(c=>!c.parent_id),kids={};
 cmItems.filter(c=>c.parent_id).forEach(c=>{(kids[c.parent_id]=kids[c.parent_id]||[]).push(c)});
 if(!cmItems.length){L.textContent='Noch keine Kommentare.';return}
 if(cmSort==='top')top.sort((x,y)=>((y.likes||0)-(x.likes||0))||((y.time||0)-(x.time||0)));
 top.forEach(c=>{L.appendChild(cmRow(c,false,(kids[c.id]||[]).length));
  const ks=(kids[c.id]||[]).slice().sort((x,y)=>(x.time||0)-(y.time||0));
  const open=cmOpenKids[c.id];
  ks.forEach((k,i)=>{const row=cmRow(k,true,0);if(!open&&i>=2)row.hidden=true;row.dataset.k=c.id;L.appendChild(row)});
  if(!open&&ks.length>2){const mb=el('button','cmmore2',T0('weitere Antworten anzeigen')+' ('+(ks.length-2)+')');mb.type='button';mb.onclick=()=>{cmOpenKids[c.id]=1;cmRender()};L.appendChild(mb)}});
 // Antworten, deren Elternkommentar auf einer anderen Seite liegt
 cmItems.filter(c=>c.parent_id&&!cmItems.some(p=>p.id===c.parent_id)).forEach(c=>L.appendChild(cmRow(c,true,0)));
}
/* Neue Kommentare erkennen, solange die Liste offen und sichtbar ist (alle 45 s, nur Seite 1). */
setInterval(async()=>{
 const id=cmClaim;if(!id||document.hidden||!cmItems.length)return;const bx=$('cmbox');if(!bx||bx.offsetParent===null)return;
 try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(id)+'&page=1')).json();if(id!==cmClaim||!j.ok)return;
  const known=new Set(cmItems.concat(cmNewList).map(c=>c.id));const nw=(j.items||[]).filter(c=>!known.has(c.id));
  if(nw.length){cmNewList=nw.concat(cmNewList);cmTools()}}catch(e){}
},45000);
async function cmPost(path,obj){const r=await fetch('/api/comments/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
async function cmReact(c,kind,lk,dk){
 const ch=$('cmch').value;if(!ch){cmNote(lk,T0('Zum Reagieren brauchst du einen Kanal'));return}
 const cur=cmMine[c.id]||'';let action=kind;
 if(cur===kind)action=kind==='like'?'unlike':'undislike';
 const prev={l:c.likes,d:c.dislikes,m:cur};
 const undo=()=>{c.likes=prev.l;c.dislikes=prev.d;if(prev.m)cmMine[c.id]=prev.m;else delete cmMine[c.id];cmPaint(lk,dk,c)};
 if(cur==='like')c.likes=Math.max(0,c.likes-1);if(cur==='dislike')c.dislikes=Math.max(0,c.dislikes-1);
 if(action==='like'){c.likes++;cmMine[c.id]='like'}else if(action==='dislike'){c.dislikes++;cmMine[c.id]='dislike'}else delete cmMine[c.id];
 cmPaint(lk,dk,c);cmNote(lk,'');
 try{const j=await cmPost('react',{channel:ch,comment_id:c.id,action:action});
  if(!j.ok){undo();const e=j.error||T0('Fehler');
   if(/gesperrt/i.test(e))cmNote(lk,T0('Wallet ist gesperrt: Passwort eingeben'),true,()=>cmReact(c,kind,lk,dk));else cmNote(lk,e);return}
 }catch(e){undo();cmNote(lk,T0('nicht erreichbar'))}
}
$('cmmore').onclick=()=>{cmPage++;cmLoad()};
$('cmsend').onclick=async()=>{
 const ch=$('cmch').value,text=$('cmtext').value.trim(),m=$('cmmsg');
 if(!ch){m.textContent='Kein Kanal vorhanden';return}if(!text){m.textContent='Bitte einen Text schreiben';return}
 m.textContent='sende …';$('cmsend').disabled=true;
 try{const pwb=$('cmpw');
  if(!pwb.hidden&&pwb.value){const u=await (await fetch('/api/wallet/unlock',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({pw:pwb.value})})).json();pwb.value='';
   if(!u.ok){m.textContent=u.error||'Passwort falsch';return}pwb.hidden=true}
  const j=await cmPost('create',{channel:ch,claim_id:cmClaim,text:text,parent_id:cmReplyTo});
  if(!j.ok){if(/gesperrt/.test(j.error||'')){pwb.hidden=false;pwb.focus();m.textContent='Wallet ist gesperrt: Passwort eingeben und erneut senden'}else m.textContent=j.error||'Fehler';return}
  $('cmtext').value='';m.textContent='Gesendet.';cmSetReply(null);cmPage=1;cmItems=[];cmLoad();
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Lade die Kommentare neu.'}finally{$('cmsend').disabled=false}
};


/* ---- Ressourcen ---- */
let rsTimer=null;
const fmtUp=s=>s>=86400?Math.floor(s/86400)+' T '+Math.floor(s%86400/3600)+' h':s>=3600?Math.floor(s/3600)+' h '+Math.floor(s%3600/60)+' min':Math.floor(s/60)+' min';
function uiMem(){const e=$('ui_ram');if(!e||!e.offsetParent)return;const m=performance&&performance.memory;
 if(m&&m.usedJSHeapSize){e.textContent=fmt(m.usedJSHeapSize);$('ui_note').textContent='(JS-Speicher)'}else{e.textContent='nicht messbar';$('ui_note').textContent=''}
 $('ui_dom').textContent=document.getElementsByTagName('*').length.toLocaleString(LOC)+' Elemente'}
setInterval(qi(uiMem),3000);setTimeout(uiMem,800);
/* ---- Für Nerds: Last und Ressourcen ---- */
const pfDur=n=>{n=Math.round(n);return n<60?n+' s':n<3600?Math.round(n/60)+' Min':Math.floor(n/3600)+' Std '+Math.round(n%3600/60)+' Min'};
const PF_ACT=[['idle','Leerlauf'],['serve','Liefert an Peers'],['load','Lädt herunter'],['mixed','Lädt und liefert'],['play','Spielt Video aus']];
const PF_PAR=[['0','Keine Sitzung'],['1-4','1 bis 4 Sitzungen'],['5-16','5 bis 16 Sitzungen'],['17+','Über 16 Sitzungen']];
function pfSpark(title,vals,fm,color){const box=el('div','pfc');const mx=Math.max(...vals,0),mn=0;const h=el('div','pfh');h.appendChild(el('span',null,title));h.appendChild(el('span',null,'max '+fm(mx)));box.appendChild(h);
 const W=300,H=54,n=vals.length;const ns='http://www.w3.org/2000/svg';const svg=document.createElementNS(ns,'svg');svg.setAttribute('viewBox','0 0 '+W+' '+H);svg.setAttribute('preserveAspectRatio','none');
 if(n>1&&mx>0){const pts=vals.map((v,i)=>[i*W/(n-1),H-3-(v-mn)/(mx-mn)*(H-8)]);const d='M'+pts.map(p=>p[0].toFixed(1)+','+p[1].toFixed(1)).join(' L');
  const ar=document.createElementNS(ns,'path');ar.setAttribute('d',d+' L'+W+','+H+' L0,'+H+' Z');ar.setAttribute('fill',color);ar.setAttribute('opacity','.18');svg.appendChild(ar);
  const ln=document.createElementNS(ns,'path');ln.setAttribute('d',d);ln.setAttribute('fill','none');ln.setAttribute('stroke',color);ln.setAttribute('stroke-width','1.5');ln.setAttribute('vector-effect','non-scaling-stroke');svg.appendChild(ln)}
 box.appendChild(svg);return box}
function pfTable(t,rows,all,defs){t.textContent='';let any=false;
 defs.forEach(d=>{const r=rows[d[0]];if(!r||!r.n)return;any=true;const row=el('div','pfr');const h=el('div','pfrh');h.appendChild(el('b',null,d[1]));h.appendChild(el('span',null,Math.round(1000*r.n/Math.max(1,all.n))/10+' % der Zeit ('+pfDur(r.n*5)+')'));row.appendChild(h);
  const g=el('div','pfrg');[['CPU',r.cpu_avg.toFixed(1)+' / '+r.cpu_max.toFixed(1)+' %'],['RAM',fmt(r.rss_avg)+' / '+fmt(r.rss_max)],['Senden',fmt(r.tx_avg)+'/s'],['Sitzungen max',String(r.sess_max)]].forEach(x=>{const c=el('div');c.appendChild(el('small',null,x[0]));c.appendChild(el('span',null,x[1]));g.appendChild(c)});row.appendChild(g);t.appendChild(row)});
 if(!any)t.appendChild(el('div','sm mut','noch keine Messung'))}
async function pfLoad(){if(GUEST||!$('pf_ch'))return;
 try{const j=await (await fetch('/api/perf')).json();if(!j.ok)return;const n=j.now,p=j.peaks,ago=t=>t?' (vor '+pfDur(Math.max(1,n.t-t))+')':'';
  $('pf_rss').textContent=fmt(p.rss[0])+ago(p.rss[1]);$('pf_cpu').textContent=p.cpu[0].toFixed(1)+' %'+ago(p.cpu[1]);
  $('pf_sess').textContent=n.sessions+' / '+p.sessions[0]+ago(p.sessions[1]);$('pf_thr').textContent=n.threads+' / '+p.threads[0];
  $('pf_tx').textContent=fmt(n.tx)+'/s';$('pf_act').textContent=n.jobs+' Downloads · '+n.plays+' Videos';
  $('pf_mem').textContent=j.mem_total?fmt(j.mem_avail)+' von '+fmt(j.mem_total):'–';
  const ix={};j.cols.forEach((c,i)=>ix[c]=i);const col=c=>j.series.map(r=>r[ix[c]]);const ch=$('pf_ch');ch.textContent='';
  ch.appendChild(pfSpark('Arbeitsspeicher',col('rss'),v=>fmt(v),'#4f9e86'));ch.appendChild(pfSpark('CPU',col('cpu'),v=>v.toFixed(1)+' %','#2f7df6'));ch.appendChild(pfSpark('Peer-Sitzungen',col('sessions'),v=>String(v),'#c9a14f'));ch.appendChild(pfSpark('Senderate',col('tx'),v=>fmt(v)+'/s','#8a6fd1'));
  pfTable($('pf_t1'),j.act||{},j.all||{n:1},PF_ACT);pfTable($('pf_t2'),j.par||{},j.all||{n:1},PF_PAR)
 }catch(e){}}
(function(){const d=document.querySelector('details.nerd');if(!d)return;d.addEventListener('toggle',()=>{if(d.open)pfLoad()});setInterval(qi(()=>{if(d.open&&tabNow==='node')pfLoad()}),5000)})();
let lastRes=null;
/*Nummer des Updates und wann es gepackt wurde*/
const verText=j=>(j&&j.ver||'?')+(j&&j.built?' · '+new Date(j.built*1000).toLocaleString(LOC,{dateStyle:'medium',timeStyle:'short'}):'');
async function loadRes(){
 try{const j=await (await fetch('/api/resources')).json();if(!j.ok)return;lastRes=j;$('rs_ver').textContent=verText(j);
  $('rs_ram').textContent=fmt(j.rss);uiMem();if(j.cpu>=0)$('rs_cpu').textContent=j.cpu.toFixed(1).replace('.',DEC)+' %';
  $('rs_up').textContent=fmtUp(j.uptime);$('rs_conn').textContent=String(j.conns);
  $('rs_sram').textContent=fmt(j.mem_total-j.mem_avail)+' von '+fmt(j.mem_total);$('rs_thr').textContent=String(j.threads);$('rs_load').textContent=j.load1;
  $('rs_bar').style.width=(j.disk_total?Math.min(100,100*j.disk_used/j.disk_total):0)+'%';
  $('rs_bar').style.background=j.disk_warning?'var(--bad)':'var(--ac)';
  $('rs_blobs').textContent=(j.blob_files||0).toLocaleString(LOC);$('rs_refl').textContent=j.reflector_gb?j.reflector_gb+' GB':'aus';
  if(!limDirty&&document.activeElement!==$('lim_in'))$('lim_in').value=j.limit_gb;
  {const G=1073741824,other=Math.max(0,j.disk_used-j.blobs),res=j.reserve||0,usable=Math.max(0,Math.floor((j.disk_total-other-res)/G));
   const S=$('lim_sug');const sig=usable+'|'+j.limit_gb;if(S._sig!==sig){S._sig=sig;S.textContent='';
    if(usable>=1)[[25,'25 %'],[50,'50 %'],[75,'75 %'],[100,'Maximum']].forEach(p=>{const v=Math.max(1,Math.floor(usable*p[0]/100));
     const b=el('button','fc'+(v===j.limit_gb?' on':''),p[1]+' · '+v+' GB');b.type='button';b.onclick=()=>{$('lim_in').value=v;limDirty=true;$('lim_msg').textContent='Noch nicht gespeichert – „Limit setzen“ drücken'};S.appendChild(b)})}
   $('lim_meas').textContent='Gemessen: Platte '+fmt(j.disk_total)+', davon '+fmt(other)+' von System und anderen Dateien belegt. '+fmt(res)+' bleiben immer frei. Du kannst bis zu '+usable+' GB für LBRY freigeben.'}
  $('rs_hdr').textContent=fmt(j.headers);$('rs_upl').textContent=fmt(j.uploads);
  const w=$('rs_warn');
  if(j.disk_warning){w.style.display='';w.textContent='Achtung: Das Speicher-Limit ('+j.limit_gb+' GB) passt nicht auf die Platte. Wenn die Blobs bis zum Limit wachsen, wird sie voll. Setze das Limit niedriger, so dass mindestens etwa 5 % der Platte frei bleiben.'}
  else if(j.reflector_gb>j.limit_gb){w.style.display='';w.textContent='Die Reflector-Quota ('+j.reflector_gb+' GB) ist größer als das Speicher-Limit ('+j.limit_gb+' GB).'}
  else w.style.display='none';
  if(window.nodePaint)nodePaint();
  /*Die Spitzen einmal laden: Sie sollen auch in der Diagnose stehen, wenn der Bereich zu ist*/
  if(Date.now()-pfAt>60000&&tabNow==='node'){pfAt=Date.now();pfLoad()}
 }catch(e){}
}
let limDirty=false,pfAt=0;

/* ---- Hochladen ---- */
let upTimer=null;
function upRender(j){
 if(!j.ok){$('upmsg').textContent=j.error||'Fehler';return}
 const L=$('uplist');L.textContent='';
 if(!j.files.length)L.textContent='Keine Dateien.';
 j.files.forEach(f=>{const r=el('div','row');r.style.cssText='display:block;padding:10px 0;border-top:1px solid var(--bd)';const nm=el('div');nm.style.cssText='color:var(--fg);word-break:break-word';nm.appendChild(window.rawEl?window.rawEl(f.name):document.createTextNode(f.name));nm.appendChild(el('span','mut sm',' · '+fmt(f.size)));r.appendChild(nm);
  const hint=el('div','sm');r.appendChild(hint);const bs=el('div');bs.style.cssText='display:flex;gap:8px;flex-wrap:wrap;margin-top:6px';
  const vid=/\.(mp4|m4v|mov|webm|mkv|avi|wmv|flv|mpe?g|ts)$/i.test(f.name);
  if(vid&&window.studioOpen){const e=el('button','','Bearbeiten');e.onclick=()=>window.studioOpen(f.name);bs.appendChild(e)}
  const b=el('button',vid?'alt':'','Fertig, vorbereiten');b.onclick=async()=>{b.disabled=true;upRender(await upPost('/api/upload/prepare?name='+encodeURIComponent(f.name)+'&del='+($('updel').checked?1:0)))};
  const d=el('button','alt','Löschen');d.onclick=async()=>{if(confirm('Datei löschen?'))upRender(await upPost('/api/upload/del?name='+encodeURIComponent(f.name)))};
  bs.appendChild(b);bs.appendChild(d);r.appendChild(bs);L.appendChild(r);if(vid&&window.studioOpen)upHint(f,hint)});
 const J=$('upjobs');J.textContent='';
 if(!j.jobs.length)J.textContent='Keine Aufträge.';
 let busy=false;
 j.jobs.forEach(x=>{if(x.state==='läuft')busy=true;
  const pc=x.total?Math.floor(100*x.done/x.total):0;
  J.appendChild(el('div','',x.name+' – '+(x.state==='läuft'?pc+' %':x.state==='fertig'?'fertig, '+x.blobs+' Blobs, SD '+x.sd_hash.slice(0,12)+'…':'Fehler: '+x.error)));if(x.state==='fertig'&&(x.parts||1)>1){const q=el('div','mut sm');const nn=el('span','',String(x.parts));nn.style.marginRight='4px';q.appendChild(nn);q.appendChild(el('span','',window.__gfPjob||'Teile'));J.appendChild(q)}});
 const M=$('upmine');M.textContent='';
 if(!j.mine.length)M.textContent='Noch keine.';
 const mrow=(x,done)=>{const r=el('div','');r.style.cssText='display:flex;align-items:center;gap:10px;justify-content:space-between;padding:10px 0;border-top:1px solid var(--bd)';
  const t=el('div','');t.style.cssText='min-width:0;flex:1';const n=el('div','',x.name);n.style.cssText='overflow:hidden;text-overflow:ellipsis;white-space:nowrap';t.appendChild(n);t.appendChild(el('div','mut sm',fmt(x.size)+' · '+x.sd_hash.slice(0,10)+'…'));r.appendChild(t);
  if(done)r.appendChild(el('span','mut sm','✓ veröffentlicht'));
  else if(x.queued)r.appendChild(el('span','mut sm',T0('in der Warteschlange')));
  else if(x.publishable){const b=el('button','','Veröffentlichen');b.style.flex='none';b.onclick=()=>pubOpen(x);r.appendChild(b);
   const q=el('button','alt','Verwerfen');q.style.flex='none';q.onclick=async()=>{if(confirm('Diesen vorbereiteten Stream endgültig löschen? Er ist noch nicht veröffentlicht. Hast du die Originaldatei nicht mehr, ist das Video danach weg.'))upRender(await upPost('/api/upload/discard?sd='+x.sd_hash))};r.appendChild(q)}
  else{const q=el('button','alt',T0('Entfernen'));q.type='button';q.style.flex='none';q.onclick=async()=>{if(!confirm(T0('Diesen alten Eintrag und seine Daten vom Node entfernen?')))return;const j=await upPost('/api/upload/discard?sd='+x.sd_hash);if(j.ok)upRender(j);else alert(T0(j.error||'Fehler'))};r.appendChild(q);t.appendChild(el('div','mut sm',T0('Aus einer älteren Version, lässt sich so nicht mehr veröffentlichen. Lade die Datei bei Bedarf neu hoch.')))}
  return r};
 const isP=x=>x.pub||pubSet.has(x.sd_hash),open=j.mine.filter(x=>!isP(x)),done=j.mine.filter(isP);
 if(!open.length&&done.length)M.textContent='Nichts mehr zu veröffentlichen.';
 open.forEach(x=>M.appendChild(mrow(x,false)));
 if(done.length){const dt=el('details','');dt.style.marginTop='10px';const sm=el('summary','mut sm','Bereits veröffentlicht');sm.appendChild(el('span','',' ('+done.length+')'));dt.appendChild(sm);done.forEach(x=>dt.appendChild(mrow(x,true)));M.appendChild(dt)}
 clearTimeout(upTimer);if(busy)upTimer=setTimeout(upLoad,1500);
}
/*Hinweis je Datei, bevor sie in Blobs zerlegt wird: hier lässt sie sich noch ändern*/
const upInfo={};
async function upHint(f,box){const k=f.name+'|'+f.size;try{const j=upInfo[k]=upInfo[k]||await (await fetch('/api/studio/info?name='+encodeURIComponent(f.name))).json();if(!j.ok)return;
 const a=[],ex=j.mbit>10||j.v==='hevc'||!/^(h264|vp8|vp9|av1)$/.test(j.v);if(j.late)a.push('Startet langsam (Inhaltsverzeichnis am Ende).');if(j.mbit>10)a.push('Braucht viel Bandbreite und kann stocken.');if(!/^(h264|vp8|vp9|av1)$/.test(j.v))a.push('Viele Browser spielen dieses Format nicht ab.');
 if(!a.length){const g=el('span','mut','✓ Gut abspielbar');box.appendChild(g);return}
 a.forEach(t=>{const d=el('div','',t);d.style.color='#c9a14f';box.appendChild(d)});const b=el('button','alt','Im Studio beheben');b.style.marginTop='4px';b.onclick=()=>window.studioOpen(f.name,ex);box.appendChild(b)}catch(e){delete upInfo[k]}}
async function upPost(u){try{return await (await fetch(u,{method:'POST'})).json()}catch(e){return {ok:false,error:String(e)}}}
/*Genau eine Datei auf den Node laden und in Blobs zerlegen. Ergibt SD-Hash, Name und Größe, sonst einen Fehler*/
async function fileReady(file,name,say){
 const lim=await (await fetch('/api/upload')).json();if(lim.max_bytes&&file.size>lim.max_bytes)throw new Error('Die Datei ist größer als erlaubt. Die Grenze stellst du unter „Hochladen“ bei „Große Dateien“ ein.');
 const put=await new Promise((ok,no)=>{const x=new XMLHttpRequest();x.open('POST','/api/upload/put?name='+encodeURIComponent(name));x.upload.onprogress=e=>{if(e.total)say(T0('lade hoch …')+' '+Math.floor(100*e.loaded/e.total)+' %')};x.onerror=()=>no(new Error('Verbindung abgebrochen'));
  x.onload=()=>{let j={};try{j=JSON.parse(x.responseText)}catch(e){}j.ok?ok(j):no(new Error(j.error||'Fehler'))};x.send(file)});
 const n=put.name||name,p=await upPost('/api/upload/prepare?name='+encodeURIComponent(n)+'&del=1');if(!p.ok)throw new Error(p.error||'Fehler');
 for(let miss=0;;){await new Promise(r=>setTimeout(r,600));let j;try{j=await (await fetch('/api/upload')).json()}catch(e){if(++miss>20)throw new Error('nicht erreichbar');continue}
  const x=(j.jobs||[]).find(y=>y.name===n);if(!x)throw new Error('Vorbereitung fehlgeschlagen');if(x.state==='läuft'){say(T0('bereite vor …')+(x.total?' '+Math.floor(100*x.done/x.total)+' %':''));continue}
  if(x.state!=='fertig')throw new Error(x.error||'Vorbereitung fehlgeschlagen');if((x.parts||1)>1)throw new Error('Diese Datei ist so groß, dass sie in Teile zerlegt wurde. Ein Eintrag kann nur eine Datei haben. Veröffentliche die Teile unter „Vorbereitet“.');
  return{sd_hash:x.sd_hash,name:n,size:file.size}}}
async function upLoad(){try{upRender(await (await fetch('/api/upload')).json())}catch(e){}}

function showTab(n){if(loOn()&&['kanal','upload','wallet','subs'].indexOf(n)>=0)n='abos';if(tabNow==='shorts'&&n!=='shorts'){try{shStop();shCloseSheet()}catch(e){}}const war=tabNow,pb=$('playbox');tabNow=n;document.body.dataset.tab=n;if(pb.style.display!=='none'){if(plBig&&plBig===n&&war!==n){playMini(false);setTimeout(()=>window.scrollTo(0,0),0)}else{const big=!pb.classList.contains('mini');playMini(true);if(big&&war!==n)plBig=war}}
 if(n==='abos'&&!GUEST&&modeInit&&feedMode==='abos')loadFeed();
 document.querySelectorAll('section[data-tab]').forEach(s=>{s.hidden=s.dataset.tab!==n});
 document.querySelectorAll('#tabs button').forEach(b=>b.classList.toggle('on',b.dataset.t===(n==='pc'?'medien':n)));
 {const gn=(n==='speicher'||n==='blobs'||n==='traffic')?'node':n;document.querySelectorAll('#side [data-go]').forEach(b=>b.classList.toggle('on',b.dataset.go===gn))}
 try{shBadge()}catch(e){}
 try{localStorage.setItem('tab',n)}catch(e){}
 if(n==='upload'){upLoad();loadChannels();loadPublished();if(window.crCur&&window.crCur()==='pub')contentsOpen(true)}
 if(n==='kanal'){loadChannels();loadPublished()}
 if(n==='blobs'){blStart();if(window.biLoad)biLoad()}
 if(n==='speicher'||n==='node'||n==='netz')loadRes();if(n==='speicher'){smLoad();volLoad(true);if(window.scLoad)scLoad();if(window.kpLoad)kpLoad(true)}if(n==='netz'){plLoad();if(window.brLoad)brLoad();if(window.__scene)__scene.poll()}if(n==='netz'||n==='blobs')rnLoad();if(n==='netz')nlLoad();if(n==='traffic'&&window.trafficLoad)window.trafficLoad();
 if(n==='subs'&&subsLast)showSubs(subsLast);if(n==='subs'||n==='abos')loadSubs();
 if(n==='shorts')shOpen();
 if(n==='feed'&&window.fdOpen)window.fdOpen();
 if(n==='pc')pcTab();
 if(n==='medien')mdTab();
 if(n==='settings'&&!GUEST)gsLoad()}
/* ---- Shorts (Hochkant-Feed) ---- */
var SH={mode:'disc',items:[],seen:new Set(),off:0,busy:false,end:false,cur:-1,els:[],io:null,muted:true,warm:new Set()};
try{SH.mode=localStorage.getItem('shmode')||'disc'}catch(e){}
const SHI={heart:'<svg viewBox="0 0 24 24"><path d="M17 2l4 4-4 4"/><path d="M3 11V9a3 3 0 013-3h15"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v2a3 3 0 01-3 3H3"/></svg>',cm:'<svg viewBox="0 0 24 24"><path d="M4 5h16v11H9l-5 4z"/></svg>',sh:'<svg viewBox="0 0 24 24"><path d="M12 3v12"/><path d="M7 8l5-5 5 5"/><path d="M5 13v7h14v-7"/></svg>',tip:'<span class="lbci" style="width:26px;height:26px;margin:0;vertical-align:0"></span>',snd:'<svg viewBox="0 0 24 24"><path d="M4 9v6h4l5 4V5L8 9z"/><path d="M16.5 9a4 4 0 010 6"/></svg>',mute:'<svg viewBox="0 0 24 24"><path d="M4 9v6h4l5 4V5L8 9z"/><path d="M17 9l5 6M22 9l-5 6"/></svg>'};
function shIsShort(x){if(!x||x.kind==='channel'||!x.sd_hash||!x.claim_id)return false;if(isHidden(x))return false;const d=x.duration|0;const tg=(x.tags||[]).map(t=>String(t).toLowerCase());if(tg.indexOf('short')>=0||tg.indexOf('shorts')>=0)return true;return d>0&&d<=90}
function shTopPaint(){document.querySelectorAll('#shtop button').forEach(b=>b.classList.toggle('on',b.dataset.m===SH.mode))}
function shMsg(t){$('shmsg').textContent=t||''}
async function shMore(){
 if(SH.busy||SH.end)return;SH.busy=true;let add=0;
 try{
  if(SH.mode==='abos'){
   if(!subList.length){shMsg('Noch keine Abos. Wechsle zu „Entdecken“ oder abonniere einen Kanal.');SH.end=true}
   else{if(!feedItems.length){shMsg('lade Abos …');await loadFeed();shMsg('')}
    feedItems.slice().sort((a,b)=>(b.release_time||0)-(a.release_time||0)).forEach(x=>{if(!x.fee&&shIsShort(x)&&!SH.seen.has(x.claim_id)){SH.seen.add(x.claim_id);SH.items.push(x);add++}});
    SH.end=true;if(!SH.items.length)shMsg('Keine Shorts in deinen Abos. Probiere „Entdecken“.')}}
  else{
   /* Stufe 0: Hub filtert nach Länge (kind=short, höchstens 90 s); Stufe 1/2: Tags "shorts"/"short" als Ersatz */
   const tq=Math.min(SH.tq|0,2),tg=tq===0?'':(tq===1?'shorts':'short');
   const j=await (await fetch('/api/discover?'+(tq===0?'kind=short&':'')+'order=trend&days=30&lang='+(disc.lang||disc.lp!==''?discLangCode():'')+'&tags='+encodeURIComponent(tg)+'&offset='+SH.off)).json();
   SH.off+=12;
   if(j.ok)(j.items||[]).forEach(x=>{if(!x.fee&&shIsShort(x)&&!SH.seen.has(x.claim_id)){SH.seen.add(x.claim_id);SH.items.push(x);add++}});
   if(add)SH.emp=0;else SH.emp=(SH.emp|0)+1;
   /* keine Treffer: nach 4 leeren Seiten (oder leerer Antwort) nächste Stufe, nach der letzten Schluss */
   if(!j.ok||!(j.items||[]).length||SH.emp>=4){SH.emp=0;if((SH.tq|0)<2){SH.tq=(SH.tq|0)+1;SH.off=0}else SH.end=true}
   if(!add&&!SH.end){SH.busy=false;return shMore()}
   if(!SH.items.length&&SH.end)shMsg('Keine Shorts gefunden.')}
 }catch(e){shMsg('nicht erreichbar')}
 SH.busy=false;if(add)shBuild()}
function shBuild(){
 const f=$('shfeed');
 for(let i=SH.els.length;i<SH.items.length;i++){const e=shItem(SH.items[i],i);SH.els.push(e);f.appendChild(e);if(SH.io)SH.io.observe(e)}
 if(SH.cur<0&&SH.els.length&&tabNow==='shorts')shActivate(0)}
function shItem(x,i){
 const d=el('div','shv');d.dataset.i=i;
 const th=el('div','shth');if(x.thumbnail)th.style.backgroundImage='url("'+String(x.thumbnail).replace(/"/g,'%22')+'")';d.appendChild(th);
 d.appendChild(el('div','shshade'));
 const cn=chanOfUrl(x.url)||cleanName(x._chan)||'';const cid=x.channel_id||x._chanId;
 const inf=el('div','shinfo');const ch=el('div','shch');ch.appendChild(avatar(cn||'?','av',cid,x.channel_thumb));ch.appendChild(el('span',null,cn||'Kanal'));
 ch.onclick=e=>{e.stopPropagation();if(cid){showTab('suchen');window.scrollTo(0,0);loadChannel(cid,0,cn)}};inf.appendChild(ch);
 inf.appendChild(el('div','shtt',x.title||x.name||''));
 const du=[];if(x.duration)du.push(fmtDur(x.duration));if(x.release_time)du.push(relDate(x.release_time));inf.appendChild(el('div','shdu',du.join(' · ')));d.appendChild(inf);
 const rl=el('div','shrail');
 const mk=(cls,svg,tt,fn)=>{const b=el('button',cls);b.type='button';b.title=tt;b.setAttribute('aria-label',tt);b.innerHTML=svg;b.onclick=e=>{e.stopPropagation();fn(b)};return b};
 const hb=mk('noguest',SHI.heart,'Reposten',b=>shHeart(x,b));if(typeof pickIds!=='undefined'&&pickIds.has(x.claim_id))hb.classList.add('on');hb.dataset.shpk=x.claim_id;rl.appendChild(hb);
 {const hh=mk('soon','<svg viewBox="0 0 24 24"><path d="M12 20.5s-8-4.8-8-10.6A4.4 4.4 0 0112 7.2a4.4 4.4 0 018 2.7c0 5.8-8 10.6-8 10.6z"/></svg><i>bald</i>','Health-Status (bald)',()=>{const o=d.querySelector('.shsoontip');if(o)o.remove();const t=el('div','shsoontip','Bald: Health-Status. Zeigt, wie gesund dieses Video im Netzwerk ist, also wie viele Peers es über das DHT anbieten.');d.appendChild(t);setTimeout(()=>t.remove(),3200)});rl.appendChild(hh)}
 rl.appendChild(mk('',SHI.cm,'Kommentare',()=>shComments(x)));
 if(!GUEST&&x.claim_id&&x.name)rl.appendChild(mk('noguest',LSI.more,'Mehr',()=>lsMenu(x)));
 rl.appendChild(mk('',SHI.sh,'Teilen',()=>shareOpen({sd:x.sd_hash,title:x.title||x.name||'',thumb:x.thumbnail||'',claim:x.claim_id,size:x.size||0})));
 if(!GUEST)rl.appendChild(mk('noguest',SHI.tip,'Tip',()=>tipOpen(x.name||'',x.claim_id,x.title||x.name||'')));
 rl.appendChild(mk('',SH.muted?SHI.mute:SHI.snd,'Ton',b=>{SH.muted=!SH.muted;document.querySelectorAll('.shv video').forEach(v=>v.muted=SH.muted);document.querySelectorAll('.shv .shrail button[title=Ton],.shv .shrail button[title=Sound]').forEach(k=>k.innerHTML=SH.muted?SHI.mute:SHI.snd)}));
 d.appendChild(rl);
 const pz=el('div','shpause');pz.innerHTML='<svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z"/></svg>';d.appendChild(pz);
 const bar=el('div','shbar');bar.appendChild(el('i'));d.appendChild(bar);
 let lt=0,tm=0;
 d.onclick=e=>{const now=Date.now();if(now-lt<320){clearTimeout(tm);lt=0;return}lt=now;tm=setTimeout(()=>{const v=d.querySelector('video');if(!v)return;if(v.paused){v.play().catch(()=>{});d.classList.remove('paused')}else{v.pause();d.classList.add('paused')}},320)};
 return d}
async function shHeart(x,b){const was=typeof pickIds!=='undefined'&&pickIds.has(x.claim_id);if(was&&!b)return;
 await pickToggle({kind:'stream',id:x.claim_id,claim_id:x.claim_id,name:x.name||'',author:chanOfUrl(x.url)||x._chan||'',title:x.title||x.name||''});
 document.querySelectorAll('#shfeed .shrail button[data-shpk="'+x.claim_id+'"]').forEach(k=>k.classList.toggle('on',pickIds.has(x.claim_id)))}
function shBurst(d,e,x){const r=d.getBoundingClientRect();const h=el('div','shheart');h.style.left=(e.clientX-r.left)+'px';h.style.top=(e.clientY-r.top)+'px';h.innerHTML='<svg viewBox="0 0 24 24" fill="none" stroke="#19c9b8" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 2l4 4-4 4"/><path d="M3 11V9a3 3 0 013-3h15"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v2a3 3 0 01-3 3H3"/></svg>';d.appendChild(h);setTimeout(()=>h.remove(),850);
 if(!GUEST&&!pickIds.has(x.claim_id))shHeart(x,null)}
/* Download im Node anstoßen (wie beim normalen Abspielen): ohne diesen Auftrag holt niemand die Blobs, /file/ wartet dann ins Leere */
var SHG=new Set();
function shGet(x){if(!x||!x.sd_hash||x.local||SHG.has(x.sd_hash))return;SHG.add(x.sd_hash);try{fetch('/api/get/'+x.sd_hash+'?watch=pre',{method:'POST'}).catch(()=>{})}catch(e){}}
/*Jetzt wird es wirklich angesehen*/
function shNow(x){if(GUEST||!x||!x.sd_hash||x.local)return;SHG.add(x.sd_hash);fetch('/api/get/'+x.sd_hash+'?watch=1',{method:'POST'}).catch(()=>{})}
function shUrl(x){return '/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):'')}
var SW={q:[],run:0,rdy:new Set()};
/*Im Mobilnetz (außer Stufe Performance) lädt nur das Short, das man gerade ansieht*/
function shWarm(x,front){if(GUEST||!x||SH.warm.has(x.sd_hash)||mobHold())return;SH.warm.add(x.sd_hash);if(front)SW.q.unshift(x);else SW.q.push(x);shPump()}
function shPump(){if(mobHold()){SW.q.forEach(x=>SH.warm.delete(x.sd_hash));SW.q=[];return}while(SW.run<2&&SW.q.length){const x=SW.q.shift();SW.run++;let fin=false;if(!GUEST)shGet(x);const done=ok=>{if(fin)return;fin=true;SW.run--;if(ok)SW.rdy.add(x.sd_hash);shBadge();shPump()};
 try{const ac=new AbortController();setTimeout(()=>{ac.abort();done(false)},25000);
  fetch(shUrl(x),{headers:{Range:'bytes=0-262143'},signal:ac.signal}).then(r=>{const rd=r.body&&r.body.getReader?r.body.getReader():null;if(!rd||!r.ok&&r.status!==206){ac.abort();done(false);return}rd.read().then(()=>{ac.abort();done(true)}).catch(()=>done(false))}).catch(()=>done(false))}catch(e){done(false)}}}
function shBadge(){let n=0;SH.items.forEach((x,i)=>{if(i>SH.cur&&i<=SH.cur+20&&SW.rdy.has(x.sd_hash))n++});
 const on=n>0&&tabNow!=='shorts';document.querySelectorAll('#tabs button[data-t=shorts],#side [data-go=shorts]').forEach(b=>b.classList.toggle('rdy',on))}
function shPreMode(){try{return localStorage.getItem('shpre')||'hour'}catch(e){return 'hour'}}
async function shFill(){if(GUEST||shPreMode()==='aus'||mobHold())return;
 let g=0;while(SH.items.length<20&&!SH.end&&g++<8){if(SH.busy){await new Promise(r=>setTimeout(r,800));continue}await shMore()}
 SH.items.slice(SH.cur<0?0:SH.cur+1,(SH.cur<0?0:SH.cur+1)+20).forEach(x=>shWarm(x));shBadge()}
var shBgT=null;
function shBgStart(){clearInterval(shBgT);const m=shPreMode();if(GUEST||m==='aus')return;
 shBgT=setInterval(()=>{if(tabNow==='shorts')return;SH.warm=new Set();SW.rdy=new Set();SW.q=[];shReset(SH.mode,true)},m==='live'?600000:3600000)}
setTimeout(()=>{shTopPaint();shFill();shBgStart()},5000);
function shVid(d,x,pre){let v=d.querySelector('video');if(v)return v;
 v=document.createElement('video');v.loop=true;v.muted=SH.muted;v.playsInline=true;v.setAttribute('playsinline','');v.preload=pre||'auto';shGet(x);v.src=shUrl(x);d.classList.add('wait');d.insertBefore(v,d.querySelector('.shshade'));
 v.addEventListener('loadedmetadata',()=>{d.classList.toggle('vert',v.videoHeight>v.videoWidth)});
 /* nur das aktuelle Video darf laufen: ein spaet startendes Nachbar-Video (z. B. nach einem Neuversuch) wird sofort angehalten */
 v.addEventListener('play',()=>{if(SH.els[SH.cur]!==d){v.pause();v.muted=true}});
 v.addEventListener('playing',()=>d.classList.remove('wait'));v.addEventListener('canplay',()=>{if(!v.paused)d.classList.remove('wait')});
 v.addEventListener('waiting',()=>{if(!v.paused)d.classList.add('wait')});
 v.addEventListener('timeupdate',()=>{const b=d.querySelector('.shbar i');if(b&&v.duration)b.style.width=(v.currentTime/v.duration*100)+'%'});
 v.addEventListener('error',()=>{
  /* abgebautes Video (shDrop) oder Fehler eines Nachbarn ohne Anzeige: ignorieren */
  if(!v.isConnected||!v.getAttribute('src'))return;
  /* Server voll / Blob noch unterwegs: bis zu 3 Mal automatisch neu versuchen, bevor die Meldung kommt */
  d._er=(d._er|0)+1;
  if(d._er<=3){d.classList.add('wait');setTimeout(()=>{if(!v.isConnected||!v.getAttribute('src'))return;v.src=shUrl(x)+'&r='+d._er;try{v.load()}catch(e){}if(d===SH.els[SH.cur])v.play().catch(()=>{})},1200*d._er);return}
  d.classList.remove('wait');d.querySelector('.shdu').textContent='lädt nicht – wische weiter'});
 v.addEventListener('playing',()=>{d._er=0});return v}
function shActivate(i){
 if(i===SH.cur||i<0||i>=SH.els.length)return;
 SH.cur=i;shMsg('');
 SH.els.forEach((d,k)=>{if(GUEST?k!==i:(k<i-1||k>i+1)){if(d.querySelector('video'))shDrop(d)}});
 shNow(SH.items[i]);const d=SH.els[i];const v=shVid(d,SH.items[i]);v.preload='auto';
 /* Nur das aktuelle Video lädt voll; Nachbarn (eins zurück, eins vor) holen nur den Anfang, damit sie nicht um die Bandbreite konkurrieren */
 for(let k=i-1;k<=i+1;k++){if(GUEST||k===i||k<0||k>=SH.els.length)continue;const nx=SH.items[k];if(mobHold()&&!nx.local&&!SHG.has(nx.sd_hash))continue;const w=shVid(SH.els[k],SH.items[k],'metadata');w.pause();if(w.preload!=='metadata')w.preload='metadata';SH.els[k].classList.remove('paused')}
 /* alle anderen Videos der Liste anhalten und stumm schalten, damit nie zwei zugleich zu hoeren sind */
 document.querySelectorAll('#shfeed video').forEach(w=>{if(w!==v){w.pause();w.muted=true}});
 d.classList.remove('paused');v.muted=SH.muted;v.play().catch(()=>{});
 if(typeof playMini==='function'&&$('playbox').style.display!=='none')try{playMini(true)}catch(e){}
 for(let k=2;k<=20;k++)shWarm(SH.items[i+k]);shBadge();
 if(i>=SH.els.length-3)shMore()}
function shDrop(d){d._er=0;const v=d.querySelector('video');if(v){v.pause();v.removeAttribute('src');v.load();v.remove()}d.classList.remove('paused','wait');const b=d.querySelector('.shbar i');if(b)b.style.width='0'}
function shStop(){document.querySelectorAll('#shfeed video').forEach(w=>w.pause())}
function shComments(x){
 const sh=$('shsheet');$('shsbody').appendChild($('cmbox'));sh.classList.add('on');cmOpen(x.claim_id);$('cmbox').style.marginTop='0'}
function shCloseSheet(){const sh=$('shsheet');if(!sh.classList.contains('on'))return;sh.classList.remove('on');const pb=$('playbox');if(pb)pb.appendChild($('cmbox'));try{cmClose()}catch(e){}}
$('shsclose').onclick=shCloseSheet;
function shOpen(){
 shTopPaint();shBadge();
 if(!SH.io){SH.io=new IntersectionObserver(es=>{es.forEach(e=>{if(e.isIntersecting&&e.intersectionRatio>=.6)shActivate(+e.target.dataset.i)})},{root:$('shfeed'),threshold:[.6]})}
 if(!SH.items.length&&!SH.busy){shMore();return}
 const d=SH.els[SH.cur];if(d){const v=d.querySelector('video');if(v)v.play().catch(()=>{})}else if(SH.els.length)shActivate(0)}
function shReset(m,bg){SH.mode=m;try{localStorage.setItem('shmode',m)}catch(e){}
 SH.els.forEach(e=>{if(SH.io)SH.io.unobserve(e);shDrop(e)});SH.items=[];SH.els=[];SH.seen=new Set();SH.off=0;SH.end=false;SH.cur=-1;SH.tq=0;SH.emp=0;$('shfeed').textContent='';shMsg('');shTopPaint();if(bg)shFill();else shMore();shBadge()}
document.querySelectorAll('#shtop button').forEach(b=>b.onclick=()=>{if(b.dataset.m!==SH.mode)shReset(b.dataset.m)});
/* ---- Seiten wischen (Würfel / Karussell / Schieben) ---- */
var TS={on:false,lock:false,used:false,x0:0,y0:0,t0:0,dir:0,t:0,st:null,fc:null,fn:null,busy:false,W:0,mode:'cube'};
function tsMode(){return lsGet('tsmode','cube')}
function tsOrder(){return [...document.querySelectorAll('#tabs button')].filter(b=>b.offsetParent!==null).map(b=>b.dataset.t)}
function tsDur(){return 300}
function tsFace(sec,sy){
 const f=document.createElement('div');f.className='tsf';
 const m=document.querySelector('main').cloneNode(true);
 m.querySelectorAll('video,audio,iframe,source').forEach(v=>{v.removeAttribute('src');v.removeAttribute('autoplay')});
 m.querySelectorAll('section[data-tab]').forEach(s=>{s.hidden=s.dataset.tab!==sec});
 const sh=m.querySelector('#shorts');if(sh)sh.style.bottom='0';['#tabs','#side','#sideov','#sedge','#playbox'].forEach(q=>{const x=m.querySelector(q);if(x)x.style.display='none'});
 const oc=document.querySelectorAll('main canvas'),cc=m.querySelectorAll('canvas');
 oc.forEach((c,i)=>{try{if(cc[i]&&c.width&&c.height){cc[i].getContext('2d').drawImage(c,0,0)}}catch(e){}});
 if(sy)m.style.marginTop=(-sy)+'px';
 m.style.pointerEvents='none';f.appendChild(m);return f}
function tsBegin(dir){
 const ord=tsOrder(),i=ord.indexOf(tabNow),n=ord.length,nb=i<0?null:(n>2?ord[(i+dir+n)%n]:ord[i+dir]);if(i<0||!nb)return false;
 const st=document.createElement('div');st.id='tsx';
 const tb=$('tabs').getBoundingClientRect();
 st.style.cssText='position:fixed;top:0;right:0;bottom:'+Math.round(window.innerHeight-tb.top)+'px;left:'+(document.documentElement.classList.contains('docked')?252:0)+'px;z-index:28;overflow:hidden;perspective:900px;background:var(--bg)';
 TS.fc=tsFace(tabNow,window.scrollY);TS.fn=tsFace(nb,0);TS.nb=nb;TS.dir=dir;TS.t=0;
 [TS.fc,TS.fn].forEach(f=>{f.style.cssText='position:absolute;inset:0;overflow:hidden;background:var(--bg);backface-visibility:hidden;will-change:transform'});
 st.appendChild(TS.fn);st.appendChild(TS.fc);document.body.appendChild(st);TS.st=st;TS.W=st.clientWidth;TS.mode=tsMode();tsPaint(0);return true}
function tsPaint(t){
 TS.t=t;const W=TS.W,p=TS.dir*t,m=TS.mode;
 const lay=(f,i)=>{const o=i-p,ao=Math.abs(o);
  if(m==='cube'){f.style.transform='translateZ(-'+W/2+'px) rotateY('+(o*90)+'deg) translateZ('+W/2+'px)';f.style.filter='brightness('+(1-Math.min(ao,1)*.4)+')';f.style.left='0';f.style.right='0';f.style.top='0';f.style.bottom='0';f.style.borderRadius='0'}
  else if(m==='carousel'){f.style.left='18%';f.style.right='18%';f.style.top='5%';f.style.bottom='5%';f.style.borderRadius='18px';f.style.transform='translateX('+(o*104)+'%) translateZ('+(-ao*130)+'px) rotateY('+(-o*40)+'deg)';f.style.opacity=ao>1.6?0:1-Math.min(ao,1)*.3;f.style.filter='brightness('+(1-Math.min(ao,1)*.4)+')'}
  else{f.style.transform='translateX('+(o*100)+'%)'}};
 lay(TS.fc,0);lay(TS.fn,TS.dir);
 if(m==='carousel'){TS.fc.style.zIndex=t<.5?2:1;TS.fn.style.zIndex=t<.5?1:2}}
function tsEnd(go){
 const from=TS.t,to=go?1:0,d=tsDur()*Math.max(.25,Math.abs(to-from)),t0=performance.now();TS.busy=true;
 const ease=x=>x<.5?2*x*x:1-Math.pow(-2*x+2,2)/2;
 const step=n=>{const k=Math.min(1,(n-t0)/d);tsPaint(from+(to-from)*ease(k));
  if(k<1){requestAnimationFrame(step);return}
  if(go){const nb=TS.nb;showTab(nb);window.scrollTo(0,0);if(navigator.vibrate)try{navigator.vibrate(8)}catch(e){}}
  if(TS.st){TS.st.remove()}TS.st=TS.fc=TS.fn=null;TS.busy=false;TS.lock=false}
 requestAnimationFrame(step)}
function tsGo(dir){if(TS.busy||tsMode()==='aus')return false;if(!tsBegin(dir))return false;TS.t=0;tsEnd(true);return true}
function tsSkip(el){
 for(let e=el;e&&e!==document.body;e=e.parentElement){
  const tg=e.tagName;if(tg==='INPUT'||tg==='TEXTAREA'||tg==='SELECT'||tg==='VIDEO'||tg==='CANVAS'||tg==='AUDIO')return true;
  if(e.id==='side'||e.id==='shsheet'||e.id==='tabs'||e.id==='playbox'||e.id==='sideov')return true;
  if(e.isContentEditable)return true;
  const cs=getComputedStyle(e);if((cs.overflowX==='auto'||cs.overflowX==='scroll')&&e.scrollWidth>e.clientWidth+2)return true}
 return false}
document.addEventListener('touchstart',e=>{TS.used=false;TS.on=false;if(TS.busy||e.touches.length!==1||tsMode()==='aus')return;
 const t=e.touches[0];if(document.querySelector('dialog[open]'))return;if($('side')&&$('side').classList.contains('on'))return;
 if(tsOrder().indexOf(tabNow)<0)return;if(tsSkip(e.target))return;
 TS.on=true;TS.lock=false;TS.x0=t.clientX;TS.y0=t.clientY;TS.t0=Date.now();TS.dx=0},{passive:true});
document.addEventListener('touchmove',e=>{if(!TS.on)return;const t=e.touches[0],dx=t.clientX-TS.x0,dy=t.clientY-TS.y0;
 if(!TS.lock){if(Math.abs(dx)<10&&Math.abs(dy)<10)return;
  if(Math.abs(dx)<Math.abs(dy)*1.5){TS.on=false;return}
  if(!tsBegin(dx<0?1:-1)){TS.on=false;return}
  TS.lock=true;TS.used=true}
 TS.dx=dx;if(e.cancelable)e.preventDefault();tsPaint(Math.max(0,Math.min(1,Math.abs(dx)/TS.W)))},{passive:false});
function tsRelease(cancel){if(!TS.on||!TS.lock){TS.on=false;return}TS.on=false;
 const v=Math.abs(TS.dx)/Math.max(1,Date.now()-TS.t0);tsEnd(!cancel&&(TS.t>.3||(v>.5&&TS.t>.08)))}
document.addEventListener('touchend',()=>tsRelease(false),{passive:true});
document.addEventListener('touchcancel',()=>tsRelease(true),{passive:true});
document.addEventListener('keydown',e=>{if(e.altKey&&(e.key==='ArrowLeft'||e.key==='ArrowRight')){e.preventDefault();tsGo(e.key==='ArrowRight'?1:-1)}});
document.querySelectorAll('#tabs button').forEach(b=>b.onclick=()=>showTab(b.dataset.t));

/* Am PC (Maus und großer Bildschirm) ist alles größer voreingestellt und das Seitenmenü bleibt offen. Wer selbst etwas gewählt hat, behält es */
const PC=(()=>{try{return matchMedia('(pointer:fine)').matches&&screen.width>820}catch(e){return false}})();document.documentElement.classList.toggle('ampc',PC);
// ---- Seitenmenü (Logo antippen), schließt nach 3 s ohne Bedienung
let sideT=null,sidePin=PC,sideAuto=false;try{const v=localStorage.getItem('sidepin');if(v)sidePin=v==='1'}catch(e){}if(GUEST)sidePin=false;/* Gäste haben kein Seitenmenü */
function sideArm(){clearTimeout(sideT);if(!sidePin&&$('side').classList.contains('on'))sideT=setTimeout(sideClose,2500)}
const sideWide=()=>window.innerWidth>=(PC?1000:760);
function sideDock(){const d=sidePin&&sideWide()&&$('side').classList.contains('on');document.documentElement.classList.toggle('docked',d);$('sideov').classList.toggle('on',$('side').classList.contains('on')&&!d)}
function sideOpen(){$('side').classList.add('on');$('sideov').classList.add('on');sideDock();$('side').setAttribute('aria-hidden','false');sideArm()}
function sideClose(){clearTimeout(sideT);$('side').classList.remove('on');$('sideov').classList.remove('on');document.documentElement.classList.remove('docked');$('side').setAttribute('aria-hidden','true')}
let lpT=null,lpDone=false,ptT=null;
function priceToast(){const t=$('ptoast');clearTimeout(ptT);t.innerHTML='LBC …';t.classList.add('on');
 fetch('/api/price').then(r=>r.json()).then(j=>{if(!j.ok)throw 0;const u=j.usd,x=u>=1?u.toFixed(2):u>=0.01?u.toFixed(4):u.toFixed(5);
  let c='';if(j.chg24!=null){const up=j.chg24>=0;c=' <span class="'+(up?'up':'dn')+'">'+(up?'▲':'▼')+' '+Math.abs(j.chg24).toFixed(1).replace('.',DEC)+' %</span>'}
  t.innerHTML='LBC <b>$'+x.replace('.',DEC)+'</b>'+c+(j.src==='uniswap'?'<br><small style="opacity:.65">Kurs aus Uniswap (wLBC)'+(j.liq&&j.liq<50000?', wenig Liquidität':'')+'</small>':'')+'<br><small id="ptfee" style="opacity:.65"></small><br><small id="pthr" style="opacity:.65"></small>';
  fetch('/api/hashrate').then(r=>r.json()).then(h=>{const e=$('pthr');if(!e||!h||!h.ok)return;let v=h.hashrate,u=['H/s','KH/s','MH/s','GH/s','TH/s','PH/s'],i=0;while(v>=1000&&i<u.length-1){v/=1000;i++}e.textContent=T0('Netz-Hashrate')+' '+v.toFixed(v>=100?0:v>=10?1:2).replace('.',DEC)+' '+u[i]+' · '+T0('Block')+' '+nf(h.height)}).catch(()=>{});
  fetch('/api/feerate').then(r=>r.json()).then(f=>{const e=$('ptfee');if(!e||!f||!f.ok||!(f.rate>0))return;const fee=f.rate*600,n=1e8/(100000+fee),r=n>=100?Math.round(n/10)*10:Math.round(n),nf0=1e8/fee;e.title=T0('Gerechnet mit dem Mindest-Einsatz von 0,001 LBC je Beitrag plus Netzgebühr (Annahme: etwa 600 Byte, {r} Dewies/Byte, {s}). Der Einsatz bleibt dein, er ist nur gebunden. Allein die Gebühren: ca. {f} Beiträge je LBC.').replace('{r}',f.rate).replace('{s}',f.source).replace('{f}',nf(Math.round(nf0/10)*10));;e.textContent=T0('1 LBC reicht für ca. {n} Veröffentlichungen').replace('{n}',nf(r))}).catch(()=>{})}).catch(()=>{t.textContent='Preis gerade nicht verfügbar'}).finally(()=>{ptT=setTimeout(()=>t.classList.remove('on'),2800)})}
$('logo').onclick=()=>{if(lpDone){lpDone=false;return}priceToast()};
$('logo').addEventListener('pointerdown',()=>{lpDone=false;clearTimeout(lpT);lpT=setTimeout(()=>{lpDone=true;$('side').classList.contains('on')?sideClose():sideOpen()},600)});
['pointerup','pointerleave','pointercancel'].forEach(ev=>$('logo').addEventListener(ev,()=>clearTimeout(lpT)));

// Zieh-Rand: antippen oder herausziehen öffnet die Sidebar, sie folgt dem Finger
(()=>{const e=$('sedge'),sd=$('side');let x0=0,w=0,dr=false;
 e.addEventListener('touchstart',ev=>{const t=ev.touches[0];x0=t.clientX;w=sd.offsetWidth+16;dr=true;sd.style.transition='none';ev.stopPropagation()},{passive:true});
 e.addEventListener('touchmove',ev=>{if(!dr)return;const dx=Math.max(0,ev.touches[0].clientX-x0);sd.style.transform='translateX('+Math.min(0,-w+dx)+'px)';ev.stopPropagation()},{passive:true});
 const end=ev=>{if(!dr)return;dr=false;const dx=(ev.changedTouches?ev.changedTouches[0].clientX:x0)-x0;sd.style.transition='';sd.style.transform='';
  if(dx>w*0.3||Math.abs(dx)<8)sideOpen();ev.stopPropagation()};
 e.addEventListener('touchend',end,{passive:true});e.addEventListener('touchcancel',ev=>{dr=false;sd.style.transition='';sd.style.transform=''},{passive:true});
 e.addEventListener('click',()=>{if(!sd.classList.contains('on'))sideOpen()})})();
// Wischen nach links schließt das Menü (Öffnen nur über Laschen-Tipp, Ziehen am Rand oder Logo)
(()=>{let x0=0,y0=0,t0=0,on=false;
 document.addEventListener('touchstart',e=>{if(e.touches.length!==1){on=false;return}const t=e.touches[0];x0=t.clientX;y0=t.clientY;t0=Date.now();on=true},{passive:true});
 document.addEventListener('touchend',e=>{if(!on)return;on=false;if(typeof TS!=='undefined'&&TS.used)return;const t=e.changedTouches[0],dx=t.clientX-x0,dy=t.clientY-y0;
  if(Math.abs(dx)<60||Math.abs(dx)<Math.abs(dy)*1.6||Date.now()-t0>800)return;
  const open=$('side').classList.contains('on');
  if(dx<0&&open)sideClose()},{passive:true});
 $('side').addEventListener('touchstart',()=>sideArm(),{passive:true});$('side').addEventListener('scroll',()=>sideArm(),{passive:true});})();
$('logo').onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();$('logo').onclick()}else if(e.key==='m'||e.key==='M'){$('side').classList.contains('on')?sideClose():sideOpen()}};
$('sideov').onclick=sideClose;$('sideclose').onclick=sideClose;
$('sidepin').classList.toggle('on',sidePin);
$('sidepin').onclick=()=>{sidePin=!sidePin;$('sidepin').classList.toggle('on',sidePin);try{localStorage.setItem('sidepin',sidePin?'1':'0')}catch(e){}if(sidePin&&sideWide()&&!$('side').classList.contains('on'))sideOpen();sideDock();sideArm()};
/* Fenster zu schmal für das offene Menü: zuklappen, und wieder auf, sobald Platz ist */
window.addEventListener('resize',()=>{if(document.documentElement.classList.contains('docked')&&!sideWide()){sideClose();sideAuto=true}else if(sideAuto&&sidePin&&sideWide()){sideAuto=false;sideOpen()}else if($('side').classList.contains('on'))sideDock()});
if(sidePin){if(sideWide())sideOpen();else sideAuto=PC}
['pointerdown','pointermove','keydown','scroll','touchstart'].forEach(ev=>$('side').addEventListener(ev,sideArm,{passive:true}));
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&!document.documentElement.classList.contains('docked'))sideClose()});
{const g=$('n_trgo');if(g)g.onclick=()=>{showTab('traffic');window.scrollTo(0,0)}}
document.querySelectorAll('#side [data-go]').forEach(b=>b.onclick=()=>{if(b.dataset.go==='lists'){lsOpen();if(!sidePin)sideClose();else sideArm();return}showTab(b.dataset.go);window.scrollTo(0,0);if(!sidePin)sideClose();else sideArm()});
// ---- Einstellungen
function lsGet(k,d){try{const v=localStorage.getItem(k);return v===null?d:v}catch(e){return d}}
function lsSet(k,v){try{localStorage.setItem(k,v)}catch(e){}}
$('set_prefetch').checked=lsGet('prefetch','1')!=='0';$('set_prefetch').onchange=e=>lsSet('prefetch',e.target.checked?'1':'0');
/*Fragen vor dem Laden: 0 nie, 1 beim Knopf, 2 auch beim Antippen*/
function askmShow(){$('set_askm').value=lsGet('askwatch','0')==='1'?'2':lsGet('askload','1')!=='0'?'1':'0'}
askmShow();$('set_askm').onchange=e=>{lsSet('askload',e.target.value==='0'?'0':'1');lsSet('askwatch',e.target.value==='2'?'1':'0')};
$('set_appname').value=APPN;$('set_appname').onchange=async e=>{const v=e.target.value.trim(),m=$('set_appmsg');if(!v){e.target.value=APPN;return}m.textContent='speichere …';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({app_name:v})})).json();if(j.ok===false||j.error){m.textContent=j.error||'Fehler';e.target.value=APPN;return}APPN=v;document.title=v;const st=$('stxt');if(st)st.textContent=v;m.textContent='gespeichert';setTimeout(()=>{m.textContent=''},2500)}catch(x){m.textContent='nicht erreichbar';e.target.value=APPN}};
function animApply(){document.body.classList.toggle('noanim',animNow()==='aus')}
const hex2rgb=h=>{const m=/^#([0-9a-f]{6})$/i.exec(h||'');return m?[parseInt(m[1].slice(0,2),16),parseInt(m[1].slice(2,4),16),parseInt(m[1].slice(4,6),16)]:[128,128,128]};
const rgb2hex=a=>'#'+a.map(v=>Math.max(0,Math.min(255,v)).toString(16).padStart(2,'0')).join('');

/* ---- Layout-Reiter ---- */
const FSIZE=PC?'115':'100';
const LAY=[['lay_mw','mw',PC?'1400':'1040',[['760','Schmal'],['1040','Normal'],['1400','Breit'],['100000','Volle Breite']]],
 ['lay_tw','tw',PC?'340':'250',[['190','Klein'],['250','Mittel'],['340','Groß']]],
 ['lay_tb','tb','on',[['on','Mit Text'],['nolbl','Nur Symbole'],['off','Aus']]]];
const LAY_AC=[['','Türkis',null],['blau','Blau',['#3b82f6','#6366f1']],['violett','Violett',['#a855f7','#6366f1']],['orange','Orange',['#f59e0b','#ef4444']],['gruen','Grün',['#22c55e','#14b8a6']],['rosa','Rosa',['#ec4899','#a855f7']]];
/* Alle Farben an einer Stelle: Akzent, Netz-Anzeige oben rechts und Blob-Flug wählen aus derselben Liste */
const FARB={};LAY_AC.forEach(v=>{FARB[v[0]||'tuerkis']=[v[1],v[2]||['#19c9b8','#3b82f6']]});FARB.gold=['Gold',['#ffc850','#f59e0b']];FARB.rot=['Rot',['#ef4444','#f59e0b']];FARB.weiss=['Weiß',['#eef3fa','#aab8c8']];
function colMix(h,to,k){return hex2rgb(h).map(v=>Math.round(v+(to-v)*k)).join(',')}
function colAcc(){const f=FARB[lsGet('lay_ac','')];return f?f[1]:document.documentElement.classList.contains('s1')?['#6fb8a8','#6fb8a8']:FARB.tuerkis[1]}
function ringColNow(){const s=lsGet('ringcol','akzent');return FARB[s]?s:'akzent'}
function colApply(){const ac=colAcc(),rc=ringColNow(),c=rc==='akzent'?ac:FARB[rc][1],R=RCOL,k=c.join();
 R.bl=colMix(ac[0],255,.16);if(R.k===k)return;R.k=k;R.a=colMix(c[0],0,0);R.b=colMix(c[1],0,0);R.h=colMix(c[0],255,.55);R.d=colMix(c[0],0,.35);R.g0=colMix(c[0],0,.78);R.g1=colMix(c[0],0,.92);
 /* Erde und Nacht behalten ihren natürlichen Schein, solange keine eigene Farbe gewählt ist */R.t=rc!=='akzent'||!!lsGet('lay_ac','');
 try{delete ER.tex.holo}catch(e){}document.documentElement.style.setProperty('--rcol',R.a)}
function layApply(){const r=document.documentElement.style,g=k=>lsGet('lay_'+k,''),[mw,tw,tb]=LAY.map(o=>g(o[1])||o[2]),ac=g('ac');
 r.setProperty('--mw',mw==='100000'?'100%':mw+'px');r.setProperty('--tw',tw+'px');r.setProperty('--tf',tw/250);document.body.classList.toggle('tboff',tb==='off');document.body.classList.toggle('tbnolbl',tb==='nolbl');
 const a=LAY_AC.find(x=>x[0]===ac);
 if(a&&a[2]){const light=document.documentElement.dataset.theme==='light';const c=hex2rgb(a[2][0]);const m=light?c.map(v=>Math.round(v*.72)):c;
  r.setProperty('--ac',rgb2hex(m));r.setProperty('--ac2',a[2][1]);r.setProperty('--grad','linear-gradient(135deg,'+a[2][0]+' 0%,'+a[2][1]+' 100%)');r.setProperty('--glow','rgba('+c.join(',')+','+(light?.12:.16)+')')}
 else{['--ac','--ac2','--grad','--glow'].forEach(k=>r.removeProperty(k))}
 colApply()}
function layUi(){const T0=x=>window.tr?window.tr(x):x,fill=(id,list,cur,pick)=>{const s=$(id);if(!s)return;s.textContent='';list.forEach(([k,n])=>{const o=el('option',null,T0(n));o.value=k;s.appendChild(o)});s.value=cur;s.onchange=()=>{pick(s.value);layApply()}};
 LAY.forEach(o=>fill(o[0],o[3],lsGet('lay_'+o[1],o[2]),v=>lsSet('lay_'+o[1],v)));
 const all=Object.keys(FARB).map(k=>[k,FARB[k][0]]),like=['akzent','Wie der Akzent'];
 fill('col_ring',[like,...all],ringColNow(),k=>lsSet('ringcol',k));fill('col_blob',[like,...all,['bunt','Bunt']],gcolNow(),k=>{lsSet('gcolor',k);setTimeout(flDemo,0)});
 const box=$('lay_ac'),cur=lsGet('lay_ac','');box.textContent='';LAY_AC.forEach(v=>{const c=v[2]||FARB.tuerkis[1],b=el('button',cur===v[0]?'on':''),d=el('i');b.type='button';b.dataset.k=v[0];b.title=T0(v[1]);b.setAttribute('aria-label',T0(v[1]));b.setAttribute('aria-pressed',String(cur===v[0]));d.style.background='linear-gradient(135deg,'+c[0]+','+c[1]+')';b.appendChild(d);b.onclick=()=>{lsSet('lay_ac',v[0]);layApply();layUi()};box.appendChild(b)})}
try{new MutationObserver(layApply).observe(document.documentElement,{attributes:true,attributeFilter:['data-theme']})}catch(e){}
layApply();layUi();


// ---- weitere Einstellungen (im Browser gemerkt) und Server-Einstellungen
function themeApply(){let v=lsGet('theme','auto');if(v==='auto')v=(window.matchMedia&&matchMedia('(prefers-color-scheme: light)').matches)?'light':'dark';document.documentElement.dataset.theme=v;if(window.whiteApply)whiteApply();const mc=document.querySelector('meta[name=color-scheme]');if(mc)mc.content=v==='light'?'only light':v}
function fontApply(){const f=parseInt(lsGet('fsize',FSIZE))||100;document.body.style.zoom=f===100?'':String(f/100)}
/*Zweiter Look (ui/js/look): kommt beim Laden der Seite, deshalb lädt sie beim Wechsel neu*/
{const l=$('set_look');if(l){l.value=lsGet('look','')==='klassisch'?'klassisch':'';l.onchange=()=>{lsSet('look',l.value);location.reload()}}}
$('set_theme').value=lsGet('theme','auto');$('set_theme').onchange=e=>{lsSet('theme',e.target.value);themeApply();thPaint()};
const SUN='<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.6 5.6l1.4 1.4M17 17l1.4 1.4M18.4 5.6L17 7M7 17l-1.4 1.4"/></svg>',MOON='<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 14.5A8 8 0 019.5 4a8 8 0 1010.5 10.5z"/></svg>';
function thPaint(){const b=$('thtog');if(!b)return;const lightNow=document.documentElement.dataset.theme==='light',T=x=>window.tr?window.tr(x):x;b.innerHTML=lightNow?MOON:SUN;b.appendChild(document.createElement('span')).textContent=T(lightNow?'Dunkel':'Hell');b.title=T(lightNow?'Zum dunklen Design wechseln':'Zum hellen Design wechseln')}
{const b=$('thtog');if(b)b.onclick=()=>{const lightNow=document.documentElement.dataset.theme==='light';lsSet('theme',lightNow?'dark':'light');$('set_theme').value=lightNow?'dark':'light';themeApply();thPaint()}}
themeApply();thPaint();
/*WHITE-V1*/
function whiteApply(){const r=document.documentElement,st=r.style,L=Math.max(0,Math.min(100,parseInt(lsGet('white','100'))));const V=['--bg','--card','--soft','--bd'];
if(r.dataset.theme!=='light'||L>=100){V.forEach(k=>st.removeProperty(k));if(r.dataset.theme==='light'&&L>=100)return;return}
const h=n=>{n=Math.round(n);const x=Math.max(0,Math.min(255,n)).toString(16);return x.length<2?'0'+x:x},g=(n,b)=>'#'+h(n)+h(n+(b||0))+h(n-(b||0)*2);
const t=(100-L)/100,bg=255-t*34;st.setProperty('--bg',g(bg,t*1.2));st.setProperty('--card',g(bg-9));st.setProperty('--soft',g(bg-16));st.setProperty('--bd',g(bg-32))}
(function(){const e=$('set_white');if(!e)return;e.value=lsGet('white','100');const lab=()=>{const v=parseInt(e.value);$('set_white_v').textContent=v>=100?'(100 %)':'('+v+' %)'};lab();e.oninput=()=>{lsSet('white',e.value);lab();whiteApply()};const sh=()=>{$('set_white_w').style.display=document.documentElement.dataset.theme==='light'?'':'none'};sh();
try{new MutationObserver(sh).observe(document.documentElement,{attributes:true,attributeFilter:['data-theme']})}catch(x){}whiteApply()})();
/* Abdunkelung nie haengen lassen */
function scrimSync(){try{if(!$('side').classList.contains('on'))$('sideov').classList.remove('on')}catch(e){}}
window.addEventListener('pageshow',scrimSync);window.addEventListener('resize',scrimSync);document.addEventListener('visibilitychange',scrimSync);setInterval(scrimSync,3000);
if(window.matchMedia)try{matchMedia('(prefers-color-scheme: light)').addEventListener('change',themeApply)}catch(e){}


// Blobs fliegen vom Globus in den Ladebalken am Video (Flugart wählbar), ohne Balken zum Logo
const FL={ps:[],bu:[],cv:null,raf:0,sd:'',have:0};
/* Farbe eines Blobs für Ring, Globus und Karte (num = Nummer, für „Bunt“) */
function bCol(num){const g=gcolNow();return g==='bunt'?(num>=0?hsl2rgb((num*37)%360):'200,230,255'):g==='akzent'?RCOL.bl:colMix(FARB[g][1][0],255,.16)}
function isLight(){return document.documentElement.dataset.theme==='light'}
function lcol(c){if(!isLight())return c;const a=String(c).split(',').map(Number);if(a.length<3||a.some(isNaN))return c;const m=Math.max(a[0],a[1],a[2])||1,k=Math.min(.6,150/m);return a.map(v=>Math.max(8,Math.round(v*k*.9))).join(',')}
function gcolNow(){let s=lsGet('gcolor','akzent');if(s==='pink')s='rosa';return s==='bunt'||FARB[s]?s:'akzent'}
function hsl2rgb(hh){const f=n=>{const k=(n+hh/30)%12;return Math.round(255*(.5-.5*Math.max(-1,Math.min(k-3,9-k,1))))};return f(0)+','+f(8)+','+f(4)}
function pbarNow(){return'linie'}
var ANIM_DEF=(()=>{try{return(matchMedia('(pointer:coarse)').matches||/;\s*wv\)/.test(navigator.userAgent)||innerWidth<=820)?'dezent':'voll'}catch(e){return'voll'}})();
function animNow(){let s='';try{s=localStorage.getItem('anim')||''}catch(e){}return['voll','dezent','aus'].includes(s)?s:ANIM_DEF}
document.documentElement.dataset.anim=animNow();
/*Stufe des Blob-Beschusses: aus, dezent, normal, kraeftig*/
function gfxNow(){const s=lsGet('gfx','normal');return['aus','dezent','normal','kraeftig'].includes(s)?s:'normal'}function fxStyle(){return gfxNow()==='dezent'?'fein':'voll'}function fxPow(){return{dezent:2,normal:3,kraeftig:5}[gfxNow()]||3}
function targetNow(){return'bar'}
function flightNow(){return'spirale'}
/* Blockgrenzen auf dem Balken: Block i deckt Byte i*(2^21-1) bis (i+1)*(2^21-1) ab, der letzte nur den Rest. Ohne bekannte Größe gleich breit. */
function pmapB(n,w){const PM=2097151,sz=playInfo&&+playInfo.size,a=new Array(n+1),ok=sz>0&&n>0&&sz>(n-1)*PM&&sz<=n*PM;for(let i=0;i<=n;i++)a[i]=ok?(i<n?Math.min(w,i*PM/sz*w):w):i*w/n;return a}
function flowArrive(have,n,sd,src,nw){if(animNow()!=='voll')return;const L=document.querySelector('.logo');if(!L||!(n>0))return;
 RG.bseen=RG.bseen||new Set();if(Array.isArray(src))src.forEach(x=>{const k=sd+':'+x[0];if(!RG.bseen.has(k)){RG.bseen.add(k);RG.blobs.push({t0:performance.now(),ll:[x[1],x[2]],num:x[0]});RV.log([x[1],x[2]],'bl');RG.blobTot=(RG.blobTot||0)+1;if(RG.blobs.length>60)RG.blobs.shift();if(RG.bseen.size>3000)RG.bseen.clear()}});
 if(FL.sd!==sd){FL.sd=sd;FL.have=have===n?have:0;FL.t0=performance.now()}
 const d=Math.max(0,have-FL.have);FL.have=have;const lst=Array.isArray(nw)?nw.slice(-12):null;
 if(LG.mode==='load'||have<n)L.style.setProperty('--lgp',String(Math.min(.92,.1+.85*have/n).toFixed(2)));
 if(gfxNow()==='aus'||!(lst?lst.length:d)||document.hidden||document.body.classList.contains('noanim')||animNow()!=='voll'||(window.matchMedia&&matchMedia('(prefers-reduced-motion: reduce)').matches))return;
 const now=performance.now(),st0=fxStyle(),PW=fxPow(),st=st0==='start'?(now-(FL.t0||0)<7000?'voll':'einschlag'):st0,kk=lst?lst.length:Math.min(d,12),cap=st==='fein'?3:st==='puls'?1:st==='linie'?4:12,k=Math.min(kk,Math.max(1,Math.round(cap*[.5,.75,1,1.2,1.5][PW-1]))),SC=[.6,.8,1,1.15,1.3][PW-1];FL.used=FL.used||new Set();const fresh=(Array.isArray(src)?src:[]).filter(x=>!FL.used.has(sd+':'+x[0]));
 for(let i=0;i<k;i++){let s0=null,num=-1;if(lst){num=lst[i];s0=(Array.isArray(src)?src:[]).find(x=>x[0]===num)||null}else{s0=fresh[i]||null;if(s0){FL.used.add(sd+':'+s0[0]);num=s0[0]}}const dur=st==='fein'?800+Math.random()*300:st==='einschlag'?1:st==='puls'?800:st==='linie'?1100:1500+Math.random()*500;FL.ps.push({t0:now+i*(st==='einschlag'?500:1100)/k,dur:dur,a0:Math.random()*6.28,r0:st==='puls'?.5:Math.random(),dir:Math.random()<.5?1:-1,tr:[],ll:s0?[s0[1],s0[2]]:null,num:st==='puls'?-1:num,n:n,st:st,sc:st==='fein'?SC*.7:SC,cnt:kk})}
 if(FL.used.size>3000)FL.used.clear();
 if(!FL.cv){const c=document.createElement('canvas');c.id='flow';c.style.cssText='position:fixed;left:0;top:0;width:100%;height:100%;pointer-events:none;z-index:70';c.setAttribute('aria-hidden','true');document.documentElement.appendChild(c);/* außerhalb von body, sonst skaliert die Schriftgröße (zoom) die Zeichenfläche und alle Schüsse landen neben dem Ziel */FL.cv=c}
 if(!FL.raf)FL.raf=requestAnimationFrame(flowDraw)}
function flowDraw(now){FL.raf=0;const cv=FL.cv;if(!cv)return;const dpr=Math.min(2,window.devicePixelRatio||1),de=document.documentElement,w=de.clientWidth||innerWidth,h=de.clientHeight||innerHeight;/* Fläche = sichtbarer Bereich ohne Scrollleiste, sonst sind alle Ziele (Balken, Logo) um bis zu 15 px verschoben */if(cv.style.width!==w+'px'){cv.style.width=w+'px'}if(cv.style.height!==h+'px'){cv.style.height=h+'px'}if(cv.width!==Math.round(w*dpr)||cv.height!==Math.round(h*dpr)){cv.width=Math.round(w*dpr);cv.height=Math.round(h*dpr)}
 const c=cv.getContext('2d');c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,w,h);
 const lr=document.querySelector('.logo').getBoundingClientRect(),pm=document.getElementById('pmap'),pr=pm&&!pm.hidden&&pm.getBoundingClientRect(),tg=FL.demo?'logo':targetNow(),vis=!!(pr&&pr.width>20&&pr.bottom>0&&pr.top<h),offB=tg==='bar'&&!!(pr&&pr.width>20)&&!vis,hasB=tg!=='logo'&&(vis||offB),E=[Math.max(12,Math.min(w-12,lr.left+lr.width/2)),Math.max(12,Math.min(h-12,lr.top+lr.height/2))],fk=flightNow(),gw=document.getElementById('ringw'),gr=gw&&gw.getBoundingClientRect(),
  S=gr&&gr.width?[gr.left+gr.width/2,gr.top+gr.height/2,gr.width/2]:[w-40,50,24];
 const bigG=RG.open&&document.getElementById('ringbig'),gb=bigG&&bigG.getBoundingClientRect(),isB=!!(gb&&gb.width&&RG.geo);if(isB){S[0]=gb.left+gb.width/2;S[1]=gb.top+gb.height/2;S[2]=(gb.width/2-36)*(GL.z||1)}cv.style.zIndex=RG.open?'90':'70';

 if(RG.open){const k=.75+.25*Math.sin(now/120),rr=Math.max(26,lr.width*.9),g=c.createRadialGradient(E[0],E[1],0,E[0],E[1],rr*1.5);g.addColorStop(0,'rgba(255,60,30,'+(.85*k).toFixed(2)+')');g.addColorStop(.35,'rgba(255,20,10,.35)');g.addColorStop(1,'rgba(255,20,10,0)');c.fillStyle=g;c.beginPath();c.arc(E[0],E[1],rr*1.5,0,7);c.fill();
}
 c.globalCompositeOperation=isLight()?'source-over':'lighter';
 FL.ps=FL.ps.filter(p=>{const u=(now-p.t0)/p.dur;if(u<0)return true;if(tg==='bar'&&!hasB)return false;
  let TX=E[0],TY=E[1];if(hasB){let f=p.r0||.5;if(p.num>=0&&p.n>0&&p.num<p.n){const AB=pmapB(p.n,1);f=(AB[p.num]+AB[p.num+1])/2}TX=pr.left+pr.width*f;TY=offB?(pr.bottom<=0?12:h-12):pr.top+pr.height/2}
  if(u>=1){FL.bu.push({t0:now,x:TX,y:TY,b:hasB,c:p.col||bCol(p.num),s:(p.sc||1)*(p.st==='einschlag'?.8:1),h:p.st==='einschlag'});return false}
  const e=u*u*(3-2*u),pf=p.st==='puls'||p.st==='linie'?'strahl':fk;let sx=S[0]+Math.cos(p.a0)*S[2]*.8*p.r0,sy=S[1]+Math.sin(p.a0)*S[2]*.8*p.r0;if(p.ll&&gr&&gr.width&&typeof gProj==='function'){const q=gProj(p.ll[0],p.ll[1],S[2]*(isB?1:.9),S[0],S[1],.02);sx=q[0];sy=q[1]}
  let x,y;
  if(pf==='bogen'){const t=u,ex=t*t*(3-2*t);let mx=(sx+TX)/2,my=(sy+TY)/2;mx=(sx+TX)/2+(p.dir||1)*(50+90*p.r0);x=(1-ex)*(1-ex)*sx+2*(1-ex)*ex*mx+ex*ex*TX;y=(1-ex)*(1-ex)*sy+2*(1-ex)*ex*my+ex*ex*TY}
  else if(pf==='strahl'){const t=Math.min(1,u*1.25),ex=t*t;x=sx+(TX-sx)*ex;y=sy+(TY-sy)*ex}
  else{const bx=sx+(TX-sx)*e,by=sy+(TY-sy)*e,ro=30*(1-e)*(.5+p.r0*.5),ph=p.a0+p.dir*e*Math.PI*2*3.2;x=bx+ro*Math.cos(ph);y=by+ro*Math.sin(ph)}
  p.tr.push([x,y]);if(p.tr.length>(pf==='strahl'?(p.st==='linie'?14:7):14))p.tr.shift();
  const gc=gcolNow(),col=gc==='bunt'?hsl2rgb(((p.num>=0?p.num*37:p.a0*57)%360+360)%360):bCol(p.num);p.col=col;const LC=isLight(),cl=lcol(col),HC=LC?'20,40,60':'220,245,255',HG=LC?'20,40,60':'235,255,240';
  if(pf==='strahl'&&p.tr.length>1){const a=p.tr[0],b=p.tr[p.tr.length-1];const lg=c.createLinearGradient(a[0],a[1],b[0],b[1]);lg.addColorStop(0,'rgba('+cl+',0)');lg.addColorStop(1,'rgba('+HC+','+(p.st==='linie'?.55:.95)+')');c.strokeStyle=lg;c.lineWidth=p.st==='linie'?1.1:p.st==='puls'?2.2+Math.log2(1+(p.cnt||1))*1.1:2.4*(p.sc||1);c.beginPath();c.moveTo(a[0],a[1]);c.lineTo(b[0],b[1]);c.stroke()}
  else for(let i=1;i<p.tr.length;i++){c.strokeStyle='rgba('+cl+','+(i/p.tr.length*(LC?.8:.55)*(1-u*.4)).toFixed(2)+')';c.lineWidth=(1+i/p.tr.length*1.6)*(p.sc||1);c.beginPath();c.moveTo(p.tr[i-1][0],p.tr[i-1][1]);c.lineTo(p.tr[i][0],p.tr[i][1]);c.stroke()}
  if(p.st!=='linie'){const R=7*(p.sc||1)*(p.st==='puls'?1.3:1),gg=c.createRadialGradient(x,y,0,x,y,R);gg.addColorStop(0,'rgba('+HG+','+(LC?.9:.95)+')');gg.addColorStop(.35,'rgba('+cl+','+(LC?.85:.7)+')');gg.addColorStop(1,'rgba('+cl+',0)');c.fillStyle=gg;c.beginPath();c.arc(x,y,R,0,7);c.fill()}return true});
 FL.bu=FL.bu.filter(b=>{const k=(now-b.t0)/520;if(k>=1)return false;const sc=b.s||1,X=b.b?b.x:E[0],Y=b.b?b.y:E[1],W=b.b?18:lr.width*.55,rr=(6+k*Math.max(b.b?14:10,W))*sc;c.strokeStyle='rgba('+lcol(b.c)+','+(Math.min(1,.8*sc)*(1-k)).toFixed(2)+')';c.lineWidth=(2.2*(1-k)+.5)*sc;c.beginPath();c.arc(X,Y,rr,0,7);c.stroke();
  const gR=(b.b?24:lr.width*.7)*sc,gl=c.createRadialGradient(X,Y,0,X,Y,gR);gl.addColorStop(0,'rgba('+lcol(b.c)+','+((b.h?.6:.35)*(1-k)).toFixed(2)+')');gl.addColorStop(1,'rgba('+lcol(b.c)+',0)');c.fillStyle=gl;c.beginPath();c.arc(X,Y,gR,0,7);c.fill();return true});
 c.globalCompositeOperation='source-over';
 if(FL.ps.length||FL.bu.length||(RG.open&&LG.mode==='load'))FL.raf=requestAnimationFrame(flowDraw);else c.clearRect(0,0,w,h)}
// Gemeinsamer Drehtakt: alle LBC-Zeichen stehen im gleichen Winkel und drehen gleich schnell
const LG={base:11,mode:'',a:0,w:null,t:0};
(function(){const rm=window.matchMedia&&matchMedia('(prefers-reduced-motion: reduce)').matches;if(rm)return;document.documentElement.classList.add('jsspin');
 const loop=t=>{if(animNow()!=='voll'&&LG.stl===1){setTimeout(()=>requestAnimationFrame(loop),800);return}requestAnimationFrame(loop);if(document.hidden){LG.t=0;return}
  const dt=LG.t?Math.min(100,t-LG.t):0;LG.t=t;if(animNow()!=='voll'){if(LG.stl!==1){LG.a=0;LG.w=0}}else LG.stl=0;
  const per=LG.base*(LG.mode==='load'?.155:LG.mode==='calm'?.45:1),tw=per>0?360/(per*1000):0;
  LG.w=LG.w==null?tw:LG.w+(tw-LG.w)*Math.min(1,dt/350);{if(LG.mode==='load'){const rr=Math.min(1,(performance.now()-(LG.t0||0))/14000),ev=(1-Math.pow(1-rr,2)).toFixed(3);if(ev!==LG.rv){LG.rv=ev;document.documentElement.style.setProperty('--lgr',ev)}}const tk=LG.mode==='load'?.3:LG.mode==='play'?1:LG.mode==='calm'?.6:.25;LG.sk=LG.sk==null?tk:LG.sk+(tk-LG.sk)*Math.min(1,dt/700)}LG.a=(LG.a+LG.w*dt)%360;
  const r='rotateY('+LG.a.toFixed(2)+'deg)';
  if(LG.draw&&Math.abs((LG.last==null?-9:LG.last)-LG.a)>.05){LG.last=LG.a;LG.draw(LG.a*Math.PI/180,t)}
  const sp=LG.spr,b=document.querySelector('#side .brand img');
  if(sp){const fi=((Math.round(LG.a/360*sp.n)%sp.n)+sp.n)%sp.n;if(fi!==LG.fi){LG.fi=fi;const c=fi%sp.cols,rw=(fi/sp.cols)|0,k=1.35;LG.bp=((k*c+(k-1)/2)/(k*sp.cols-1)*100).toFixed(2)+'% '+((k*rw+(k-1)/2)/(k*sp.rows-1)*100).toFixed(2)+'%'}if(b&&b._bp!==LG.bp){b._bp=LG.bp;b.style.transform='none';b.style.backgroundPosition=LG.bp}}
  else if(b)b.style.transform=r;
  const q=sp?'none':'perspective(40px) '+r;const nw=performance.now();if(nw-(LG.vt||0)>400){LG.vt=nw;const H=innerHeight;LG.vis=[...document.querySelectorAll('.lbci')].filter(e=>{const b=e.getBoundingClientRect();return b.bottom>0&&b.top<H&&b.width>0});LG.vis.forEach(e=>{e._on=1})}
  if(LG.vis)LG.vis.forEach(e=>{e.style.transform=q;if(sp&&e._bp!==LG.bp){e._bp=LG.bp;e.style.backgroundPosition=LG.bp}});if(animNow()!=='voll')LG.stl=1};
 requestAnimationFrame(loop)})();
function lgApply(){document.documentElement.dataset.anim=animNow();LG.stl=0;LG.base=animNow()!=='voll'?0:(parseFloat(lsGet('lgs','11'))||0);const sp=parseFloat(lsGet('lgs','11')),g=parseFloat(lsGet('lgg','100'));const r=document.documentElement;document.body.classList.toggle('lgstill',sp===0||animNow()==='aus');if(sp>0)r.style.setProperty('--lgb',sp+'s');r.style.setProperty('--lgg',String((isNaN(g)?100:g)/100));LG.g=(isNaN(g)?100:g)/100;const v=$('set_lggv');if(v)v.textContent=(isNaN(g)?100:g)+' %'}
$('set_lgs').value=lsGet('lgs','11');$('set_lgs').onchange=e=>{lsSet('lgs',e.target.value);lgApply()};
$('set_vib').checked=lsGet('vib','0')==='1';$('set_vib').onchange=e=>{lsSet('vib',e.target.checked?'1':'0');if(e.target.checked&&navigator.vibrate)try{navigator.vibrate(60)}catch(x){}};
$('set_lgg').value=lsGet('lgg','100');$('set_lgg').oninput=e=>{lsSet('lgg',e.target.value);lgApply()};lgApply();
$('set_tsmode').value=tsMode();$('set_tsmode').onchange=e=>lsSet('tsmode',e.target.value);
$('set_pcweap').value=pcWeapHide()?'1':'0';$('set_pcweap').onchange=e=>{try{localStorage.setItem('pcweap',e.target.value)}catch(x){}pcs.init&&pcLoad(false)};
$('set_shpre').value=shPreMode();$('set_shpre').onchange=e=>{try{localStorage.setItem('shpre',e.target.value)}catch(x){}shBgStart();if(e.target.value!=='aus')shFill()};
$('set_anim').value=animNow();$('set_anim').onchange=e=>{try{localStorage.setItem('anim',e.target.value)}catch(x){}animApply();lgApply();flDiag()};animApply();
/* HANDY-V2: Was die Android-App meldet. Steht schon in der Seite (meta droid): leer = kein Handy, "t" = Node in Termux, "a101" = App mit
   Akku-Ausnahme, Benachrichtigung und Mobilnetz (je 0/1). Danach fragt droidUp() den Node. */
const DROID=(()=>{const v=(document.querySelector('meta[name=droid]')||{}).content||'';return GUEST||v.indexOf('{{')===0?'':v})();
const droid={app:false,bat:false,notif:true,metered:false};
function droidSet(v){const k=JSON.stringify(droid);droid.app=v[0]==='a';if(droid.app){droid.bat=v[1]==='1';droid.notif=v[2]==='1';droid.metered=v[3]==='1'}return k!==JSON.stringify(droid)}
droidSet(DROID);
async function droidUp(){if(!droid.app||document.hidden)return;try{const j=await(await fetch('/api/android')).json();if(j&&j.v&&droidSet(j.v)&&window.mobRows)mobRows()}catch(e){}}
if(droid.app){let n=0;setInterval(()=>{if(++n%8===0||$('mbcard').offsetParent)droidUp()},4000);document.addEventListener('visibilitychange',()=>{droidUp();setTimeout(droidUp,1500)});try{navigator.connection.addEventListener('change',()=>setTimeout(droidUp,1200))}catch(e){}}
/*Im Mobilnetz lädt die App nichts von selbst, außer in der Stufe Performance*/
function mobHold(){return droid.app&&droid.metered&&enNow()!=='high'}
/* ENERGIE-V1: Stufen Schwach, Mittel, Performance */
function enNow(){let v='';try{v=localStorage.getItem('energy')||''}catch(e){}return['low','mid','high'].includes(v)?v:(ANIM_DEF==='dezent'?'mid':'high')}
function enName(){return{low:'Schwach',mid:'Mittel',high:'Performance'}[enNow()]}
(function(){const card=$('encard');
 /* Nur auf dem Handy: auf Servern, PC und Pi ändert die Karte Abgabegrenzen und gehört dort nicht hin. */
 if(!card||!DROID){if(card)card.style.display='none';return}
 const EN=LANG==='en',app=droid.app;
 const P={
  low:{n:EN?'Low':'Schwach',bat:1,anim:'aus',pre:'0',node:{max_sessions:'4',seed_mb_day:'512',peer_daily_gb:'1',mobile_data:'0'},
   d:EN?'Saves battery and data. No animations, nothing is preloaded'+(app?', new videos from subscriptions load on Wi-Fi only':'')+', at most 4 connections. If you share videos: at most 512 MB a day.':'Spart Akku und Daten. Keine Animationen, nichts wird vorgeladen'+(app?', neue Abo-Videos laden nur im WLAN':'')+', höchstens 4 Verbindungen. Falls du Videos abgibst: höchstens 512 MB pro Tag.'},
  mid:{n:EN?'Medium':'Mittel',bat:2,anim:'dezent',pre:'1',node:{max_sessions:'0',seed_mb_day:'2048',peer_daily_gb:'4',mobile_data:'0'},
   d:EN?'Balanced. Calm display, connections set automatically.'+(app?' Preloading and new videos from subscriptions on Wi-Fi only.':'')+' If you share videos: at most 2 GB a day.':'Ausgewogen. Ruhige Anzeige, Verbindungen automatisch.'+(app?' Vorladen und neue Abo-Videos nur im WLAN.':'')+' Falls du Videos abgibst: höchstens 2 GB pro Tag.'},
  high:{n:'Performance',bat:3,anim:'voll',pre:'1',node:{max_sessions:'0',seed_mb_day:'10240',peer_daily_gb:'10',mobile_data:'1'},
   d:EN?'Full effect. All animations.'+(app?' Preloading and new videos from subscriptions on mobile data too, so better with an unlimited plan.':'')+' If you share videos: at most 10 GB a day. Uses the most battery.':'Volle Wirkung. Alle Animationen.'+(app?' Vorladen und neue Abo-Videos auch im Mobilnetz, also besser mit unbegrenztem Tarif.':'')+' Falls du Videos abgibst: höchstens 10 GB pro Tag. Braucht am meisten Akku.'}};
 const bat=n=>{let r='<svg width="38" height="20" viewBox="0 0 38 20" aria-hidden="true"><rect x="1" y="1" width="31" height="18" rx="4" fill="none" stroke="currentColor" stroke-width="1.7"/><rect x="33" y="6.5" width="3.5" height="7" rx="1.2" fill="currentColor"/>';for(let i=0;i<3;i++)r+='<rect x="'+(4+9.4*i)+'" y="4.5" width="7.4" height="11" rx="1.6" fill="currentColor" opacity="'+(i<n?1:.18)+'"/>';return r+'</svg>'};
 card.translate=false;card.innerHTML='<div class="srb"><h2>'+(EN?'Energy and data':'Energie und Daten')+'</h2><div class="sm mut">'+(EN?'How much effort may the app spend? Changes battery, data and animations.':'Wie viel darf die App aufwenden? Ändert Akku, Daten und Animationen.')+'</div><div class="enrow" id="en_row"></div><div class="sm endesc" id="en_desc"></div><div class="sm mut ennow" id="en_now"></div><div class="sm mut" id="en_msg"></div><button type="button" class="srch enman" id="en_man">'+(EN?'Set sharing limits by hand ›':'Abgabe von Hand einstellen ›')+'</button></div>';
 const row=$('en_row');
 Object.keys(P).forEach(k=>{const b=document.createElement('button');b.type='button';b.className='enb';b.dataset.k=k;b.innerHTML=bat(P[k].bat)+'<b>'+P[k].n+'</b>';b.onclick=()=>pick(k);row.appendChild(b)});
 function show(){const k=enNow();row.querySelectorAll('.enb').forEach(b=>{b.classList.toggle('on',b.dataset.k===k);b.setAttribute('aria-pressed',String(b.dataset.k===k))});$('en_desc').textContent=P[k].d}
 async function pick(k){try{localStorage.setItem('energy',k);localStorage.setItem('anim',P[k].anim);localStorage.setItem('prefetch',P[k].pre)}catch(e){}
  $('set_anim').value=animNow();$('set_prefetch').checked=P[k].pre!=='0';animApply();lgApply();flDiag();show();now();
  const m=$('en_msg');m.textContent='…';
  try{const r=await fetch('/api/settings',{method:'POST',body:JSON.stringify(P[k].node)});const j=await r.json();m.textContent=(r.ok&&j.ok!==false&&!j.error)?(EN?'Saved, applies right away.':'Gespeichert, gilt sofort.'):(j.error||(EN?'Node limits not saved':'Grenzen des Nodes nicht gespeichert'))}catch(e){m.textContent=EN?'Node not reachable':'Node nicht erreichbar'}}
 async function now(){if(document.hidden||!card.offsetParent)return;try{const j=await (await fetch('/api/resources')).json();if(j&&j.ok){$('en_now').textContent=(EN?'Now: RAM ':'Jetzt: RAM ')+Math.round(j.rss/1048576)+' MB · CPU '+(j.cpu>=0?j.cpu.toFixed(0):'–')+' %'}}catch(e){}}
 /*Netz → Feintuning gibt es nur, wenn das Handy abgibt. Sonst bleibt man bei der Rollenwahl stehen.*/
 $('en_man').onclick=()=>{showTab('netz');teil('netz').then(async()=>{for(let i=0;i<8;i++){await new Promise(r=>setTimeout(r,300));const b=document.querySelector('#br_tabs [data-bp=ei]');if(b&&b.style.display!=='none'&&b.offsetParent&&!$('br_seed').hidden){b.click();$('br_mb').scrollIntoView({block:'center'});$('br_mb').focus({preventScroll:true});return}}}).catch(()=>{})};
 show();setInterval(now,4000)})();
/* Erlaubnisse von Android, nur in der App. Die Frage beim ersten Start stellt die App selbst. */
(function(){const card=$('mbcard');if(!card||!droid.app){if(card)card.style.display='none';return}
 const EN=LANG==='en',T=(d,e)=>EN?e:d;card.translate=false;
 card.innerHTML='<h2>'+T('Im Hintergrund','In the background')+'</h2><div class="sm mut">'+T('Freiwillig. Ohne diese Erlaubnisse läuft die App auch, Android beendet sie dann aber früher.','Optional. The app also runs without these permissions, but Android stops it earlier then.')+'</div><div id="mb_rows"></div><div class="sm mut" id="mb_msg"></div>';
 const ask=async w=>{$('mb_msg').textContent='';try{const j=await(await fetch('/api/android/ask',{method:'POST',body:JSON.stringify({what:w})})).json();if(!j.ok)throw 0}catch(e){$('mb_msg').textContent=T('Die App hat nicht reagiert.','The app did not respond.')}};
 const r=(t,sub,ok,btn,w)=>{const d=document.createElement('div');d.className='sr';const l=document.createElement('div');l.className='srl';l.textContent=t;const s=document.createElement('span');s.style.display='block';s.textContent=sub;l.appendChild(s);d.appendChild(l);
  if(ok){const c=document.createElement('span');c.className='mbok';c.textContent='✓ '+T('erlaubt','allowed');d.appendChild(c)}else{const b=document.createElement('button');b.type='button';b.className='alt';b.textContent=btn;b.onclick=()=>ask(w);d.appendChild(b)}return d};
 window.mobRows=()=>$('mb_rows').replaceChildren(
  r(T('Akku nicht einschränken','Do not restrict battery'),droid.bat?T('Android lässt die App im Hintergrund weiterlaufen.','Android lets the app keep running in the background.'):T('Android darf die App im Hintergrund bremsen oder beenden.','Android may slow down or stop the app in the background.'),droid.bat,T('Erlauben','Allow'),'battery'),
  r(T('Mitteilung „LBRY Oxide läuft“','Notification “LBRY Oxide is running”'),droid.notif?T('Darüber lässt sich die App auch beenden.','You can also stop the app from it.'):T('Ohne sie siehst du nicht, dass die App läuft.','Without it you cannot see that the app is running.'),droid.notif,T('Erlauben','Allow'),'notif'),
  r(T('App-Seite von Android','App page in Android'),T('Dort „App verwalten, wenn ungenutzt“ ausschalten. Samsung: Die App darf nicht unter Akku → „Schlafende Apps“ stehen.','Turn off “Manage app if unused” there. Samsung: the app must not be listed under Battery → “Sleeping apps”.'),false,T('Öffnen','Open'),'app'));
 mobRows()})();
/*Hinweis nur, wenn der Beschuss gerade nicht laufen kann*/
function flDiag(){const T0=x=>window.tr?window.tr(x):x,e=$('fl_diag');if(!e)return;const off=gfxNow()==='aus';e.textContent=off?'':window.matchMedia&&matchMedia('(prefers-reduced-motion: reduce)').matches?T0('Dein Gerät meldet „weniger Bewegung“ (Systemeinstellung, auch Energiesparmodus). Dann gibt es keinen Beschuss.'):animNow()!=='voll'?T0('Gerade ohne Wirkung, weil „Animationen“ nicht auf „Alle“ steht.'):'';e.hidden=!e.textContent}
function flDemo(){flDiag();if(animNow()!=='voll'||gfxNow()==='aus')return;FL.demo=true;const dsd='demo'+Date.now();flowArrive(20,20,dsd,null,[0,1,2,3,4,5,6,7,8,9]);clearTimeout(FL.dt);FL.dt=setTimeout(()=>{FL.demo=false},3500)}
$('set_gfx').value=gfxNow();$('set_gfx').onchange=e=>{lsSet('gfx',e.target.value);flDemo()};flDiag();
$('set_skin').value=skinNow();$('set_skin').onchange=e=>{try{localStorage.setItem('gskin',e.target.value)}catch(x){}};
$('set_ring').value=RV.view()==='ring'&&lsGet('ringview','')===''?lsGet('ringstyle','globe'):lsGet('ringview',lsGet('ringstyle','globe'));$('set_ring').onchange=e=>{const v=e.target.value;lsSet('ringview',v);lsSet('ringstyle',v==='ring'?'ring':'globe');RV.csig=''};$('set_req').checked=lsGet('ringreq','0')==='1';$('set_req').onchange=e=>lsSet('ringreq',e.target.checked?'1':'0');
$('set_lang').value=LANG;$('set_lang').onchange=e=>{try{localStorage.setItem('lang',e.target.value)}catch(x){}location.reload()};$('set_font').value=lsGet('fsize',FSIZE);$('set_font').onchange=e=>{lsSet('fsize',e.target.value);fontApply()};fontApply();
$('set_autonext').checked=lsGet('autonext','1')!=='0';$('set_autonext').onchange=e=>lsSet('autonext',e.target.checked?'1':'0'); $('set_autopip').checked=lsGet('autopip','1')!=='0';$('set_autopip').onchange=e=>lsSet('autopip',e.target.checked?'1':'0');
$('set_autoplay').checked=lsGet('autoplay','1')!=='0';$('set_autoplay').onchange=e=>lsSet('autoplay',e.target.checked?'1':'0');
$('set_askmax').value=lsGet('askmax','');$('set_askmax').onchange=e=>{const v=parseFloat(e.target.value);lsSet('askmax',v>0?String(v):'');e.target.value=v>0?v:''};
$('set_subauto').checked=lsGet('subauto','1')!=='0';$('set_subauto').onchange=e=>lsSet('subauto',e.target.checked?'1':'0');
$('set_subann').checked=lsGet('subann','1')!=='0';$('set_subann').onchange=e=>lsSet('subann',e.target.checked?'1':'0');
$('set_tip').value=lsGet('tipdef','');$('set_tip').onchange=e=>{const v=e.target.value.trim().replace(',','.');if(v===''||/^\d{1,6}(\.\d{1,8})?$/.test(v))lsSet('tipdef',v);else e.target.value=lsGet('tipdef','')};
$('set_hide').value=lsGet('hide','');$('set_hide').onchange=e=>{lsSet('hide',e.target.value.trim());hideParse()};
let hideTags=new Set(),hideChans=new Set();
function hideParse(){hideTags=new Set();hideChans=new Set();lsGet('hide','').split(',').map(s=>s.trim().toLowerCase()).filter(Boolean).forEach(s=>{if(s[0]==='@')hideChans.add(s.replace(/^@/,'').split(/[#:]/)[0]);else hideTags.add(s)})}
hideParse();
function isHidden(x){if(!hideTags.size&&!hideChans.size)return false;
 if((x.tags||[]).some(g=>hideTags.has(String(g).toLowerCase())))return true;
 const cn=String((x.url||'').split('/')[0]||'').replace(/^lbry:\/\//,'').replace(/^@/,'').split(/[#:]/)[0].toLowerCase();return !!cn&&hideChans.has(cn)}
async function srvLoad(){try{const j=await (await fetch('/api/settings')).json();if(!j.ok)return;
 const map={pay_limit_lbc:'st_pay',lock_min:'st_lock',reflector_upstream:'st_refl',hubs:'st_hubs',comment_url:'st_cmt'};
 j.settings.forEach(s=>{const e=$(map[s.key]);if(e){e.value=s.value;e.placeholder=e.type==='number'?s.default:'Standard: '+s.default}if(s.key==='evict_oldest'){$('st_evict').checked=(s.value||s.default)==='1'}})}catch(e){}}
async function srvSave(keys,msg,btn,more){msg.textContent='speichere …';btn.disabled=true;const body={};const map={pay_limit_lbc:'st_pay',lock_min:'st_lock',reflector_upstream:'st_refl',hubs:'st_hubs',comment_url:'st_cmt'};
 keys.forEach(k=>body[k]=$(map[k]).value.trim());Object.assign(body,more||{});
 try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify(body)})).json();
  if(!j.ok){msg.textContent=j.error||'Fehler';return}msg.textContent=LANG==='de'?'gespeichert':'saved';setTimeout(()=>{if(msg.textContent==='gespeichert'||msg.textContent==='saved')msg.textContent=''},3000);srvLoad();if(body.hubs!=null)hubLoad()
 }catch(e){msg.textContent='nicht erreichbar'}finally{btn.disabled=false}}
$('st_evict').onchange=async()=>{const c=$('st_evict'),m=$('st_evmsg');m.textContent=' speichere …';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({evict_oldest:c.checked?'1':'0'})})).json();m.textContent=j.ok?' gespeichert':' '+(j.error||'Fehler');if(!j.ok)c.checked=!c.checked;setTimeout(()=>{m.textContent=''},3000)}catch(e){m.textContent=' nicht erreichbar';c.checked=!c.checked}};
$('st_paysave').onclick=()=>srvSave(['pay_limit_lbc','lock_min'],$('st_paymsg'),$('st_paysave'));
$('st_srvsave').onclick=()=>srvSave(['reflector_upstream','hubs','comment_url'],$('st_srvmsg'),$('st_srvsave'));
$('st_srvreset').onclick=()=>{['st_refl','st_hubs','st_cmt'].forEach(i=>$(i).value='');srvSave(['reflector_upstream','hubs','comment_url'],$('st_srvmsg'),$('st_srvsave'),{hubs_auto:''})};
srvLoad();
/*Ersatz-Server, die der Node selbst gefunden hat. Geladen, sobald der Bereich „Server“ aufgeht*/
let hubT=0;async function hubLoad(){clearTimeout(hubT);try{const j=await (await fetch('/api/hubs')).json();if(!j.ok)return;const s=$('st_hstat'),n=a=>a.replace(/:50001$/,''),w=j.list.filter(x=>!x.own).map(x=>n(x.a)+' ('+x.ms+' ms)');
 $('st_hauto').checked=j.on;s.hidden=!j.on;s.textContent=[j.used?T0('Zuletzt benutzt')+': '+n(j.used):'',j.busy?T0('sucht gerade …'):w.length?T0('Ersatz')+': '+w.join(', '):j.at?T0('zurzeit kein Ersatz gefunden'):''].filter(Boolean).join(' · ');
 if(j.busy)hubT=setTimeout(hubLoad,4000)}catch(e){}}
$('st_hauto').onchange=async()=>{const c=$('st_hauto');try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({hubs_auto:c.checked?'1':'0'})})).json();if(!j.ok)throw 0;hubLoad()}catch(e){c.checked=!c.checked;$('st_srvmsg').textContent=T0('nicht erreichbar')}};
$('pw_go').onclick=async()=>{const m=$('pw_msg'),o=$('pw_old').value,n=$('pw_new').value,n2=$('pw_new2').value;
 if(!o||!n){m.textContent='Altes und neues Passwort eingeben';return}if(n!==n2){m.textContent='Die neuen Passwörter sind nicht gleich';return}
 m.textContent='ändere … (kann einige Sekunden dauern)';$('pw_go').disabled=true;
 try{const j=await (await fetch('/api/wallet/password',{method:'POST',body:JSON.stringify({old:o,new:n})})).json();
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  ['pw_old','pw_new','pw_new2'].forEach(i=>$(i).value='');m.textContent='Passwort geändert, Wallet ist jetzt gesperrt';wShownXpub='';wstate()
 }catch(e){m.textContent='nicht erreichbar'}finally{$('pw_go').disabled=false}};
showTab(STAB);
function pbReset(){const p=$('playbox');p.classList.remove('float');['left','top','right','bottom','width'].forEach(k=>p.style[k]='')}
/* plBig: In diesem Reiter stand der große Player, als man woanders hinging. Kommt man zurück, ist er wieder groß */
let plBig='';
function playMini(on){const p=$('playbox');if(p.classList.contains('mini')!==!!on)plBig='';p.classList.toggle('mini',on);p.classList.toggle('vonly',!!on);pbReset();if(on){try{const s=(localStorage.getItem(p.classList.contains('vonly')?'pbpos2':'pbpos')||'').split(',');if(s.length===2&&s[0]){p.style.left=s[0];p.style.top=s[1];p.style.right='auto';p.style.bottom='auto'}}catch(e){}pbFit()}}
/* Der kleine Player bleibt immer ganz im Bild: Die gemerkte Stelle kann aus dem Querformat oder einem höheren Fenster stammen */
function pbLow(){const t=$('tabs'),r=t&&t.getBoundingClientRect();return r&&r.height&&r.top>innerHeight/2?Math.min(innerHeight,r.top):innerHeight}
function pbFit(){const p=$('playbox');if(!p.style.left||p.style.display==='none')return;const r=p.getBoundingClientRect(),low=p.classList.contains('mini')?pbLow():innerHeight;
 p.style.left=Math.max(4,Math.min(innerWidth-r.width-4,r.left))+'px';p.style.top=Math.max(4,Math.min(low-r.height-4,r.top))+'px'}
(function(){const pb=$('playbox'),hd=pb.querySelector('.phead');if(!hd)return;let d=null;
 hd.addEventListener('pointerdown',e=>{if(e.target.closest('button'))return;const r=pb.getBoundingClientRect();d={x:e.clientX,y:e.clientY,l:r.left,t:r.top,w:r.width,h:r.height,mv:false};try{hd.setPointerCapture(e.pointerId)}catch(x){}});
 hd.addEventListener('pointermove',e=>{if(!d)return;const dx=e.clientX-d.x,dy=e.clientY-d.y;if(!d.mv&&Math.abs(dx)+Math.abs(dy)<6)return;if(!d.mv){d.mv=true;pb.classList.add('float');pb.style.width=d.w+'px';hd.style.cursor='grabbing'}
  pb.style.left=Math.max(4,Math.min(innerWidth-d.w-4,d.l+dx))+'px';pb.style.top=Math.max(4,Math.min(innerHeight-Math.min(d.h,innerHeight-8)-4,d.t+dy))+'px';pb.style.right='auto';pb.style.bottom='auto'});
 const up=()=>{hd.style.cursor='';if(d&&d.mv&&pb.classList.contains('mini')){try{localStorage.setItem('pbpos',pb.style.left+','+pb.style.top)}catch(e){}}d=null};
 hd.addEventListener('pointerup',up);hd.addEventListener('pointercancel',up);
 hd.addEventListener('dblclick',e=>{if(e.target.closest('button'))return;try{localStorage.removeItem('pbpos')}catch(x){}pbReset()});
 window.addEventListener('resize',()=>{if(!pb.classList.contains('float')&&!pb.style.left)return;pbFit()})})();
function plMinimize(){const b=window._plBack;playMini(true);if(b&&b.tab===(typeof tabNow!=='undefined'?tabNow:''))requestAnimationFrame(()=>window.scrollTo(0,b.y))}
$('pmin').onclick=()=>plMinimize();
/* VONLY-V1: kleines Video antippen = Pause/Weiter, ziehen = verschieben (Position wird gemerkt) */
(function(){const pb=$('playbox'),v=$('player');let d=null,jd=0;const on=()=>pb.classList.contains('mini')&&pb.classList.contains('vonly');
 const fit=()=>{if(v.videoWidth>0&&v.videoHeight>0){const r=v.videoWidth/v.videoHeight;pb.style.setProperty('--pvr',r.toFixed(4));const k=mpScale(),[a,b]=r<1?[150,40]:r>2.2?[260,66]:[240,60];pb.style.setProperty('--pvw','min('+Math.round(a*k)+'px,'+Math.min(92,Math.round(b*k))+'vw)')}pbFit()};window.mpFit=fit;v.addEventListener('loadedmetadata',fit);v.addEventListener('resize',fit);fit();
 v.addEventListener('pointerdown',e=>{if(!on())return;const r=pb.getBoundingClientRect();d={x:e.clientX,y:e.clientY,l:r.left,t:r.top,w:r.width,h:r.height,mv:false,id:e.pointerId}});
 v.addEventListener('pointermove',e=>{if(!d||e.pointerId!==d.id)return;const dx=e.clientX-d.x,dy=e.clientY-d.y;if(!d.mv&&Math.abs(dx)+Math.abs(dy)<8)return;if(!d.mv){d.mv=true;try{v.setPointerCapture(e.pointerId)}catch(x){}}
  pb.style.left=Math.max(4,Math.min(innerWidth-d.w-4,d.l+dx))+'px';pb.style.top=Math.max(4,Math.min(pbLow()-d.h-4,d.t+dy))+'px';pb.style.right='auto';pb.style.bottom='auto'});
 const up=()=>{if(!d)return;const mv=d.mv;d=null;if(mv){jd=Date.now();try{localStorage.setItem('pbpos2',pb.style.left+','+pb.style.top)}catch(e){}}};
 v.addEventListener('pointerup',up);v.addEventListener('pointercancel',up);
 v.addEventListener('click',e=>{if(!on()||Date.now()-jd<400)return;if(v.paused)v.play().catch(()=>{});else v.pause()})})();
/* SWIPEMIN-V1: Wischen nach unten auf dem Video minimiert den Player und bringt die Liste zurück (wie bei YouTube) */
(function(){const pb=$('playbox'),v=$('player');let d=null,jd=0;
 v.addEventListener('pointerdown',e=>{if(e.pointerType==='mouse'||pb.classList.contains('mini')||pb.classList.contains('float')||document.fullscreenElement)return;const r=v.getBoundingClientRect();if(e.clientY>r.bottom-64)return;d={x:e.clientX,y:e.clientY,t:Date.now(),on:false,id:e.pointerId,k:0}});
 v.addEventListener('pointermove',e=>{if(!d||e.pointerId!==d.id)return;const dx=e.clientX-d.x,dy=e.clientY-d.y;
  if(!d.on){if(Math.abs(dy)<10&&Math.abs(dx)<10)return;if(dy<0||Math.abs(dx)>Math.abs(dy)*0.7){d=null;return}d.on=true;pb.style.transition='none';try{v.setPointerCapture(e.pointerId)}catch(x){}}
  const k=Math.max(0,dy);d.k=k;pb.style.transform='translateY('+Math.round(k*0.55)+'px)';pb.style.opacity=String(Math.max(.35,1-k/360))});
 const end=()=>{if(!d)return;const on=d.on,k=d.k,dt=Math.max(1,Date.now()-d.t);d=null;if(!on)return;jd=Date.now();
  pb.style.transition='transform .18s ease,opacity .18s ease';
  if(k>90||(k>30&&k/dt>0.6)){pb.style.transform='translateY(140px)';pb.style.opacity='0';setTimeout(()=>{pb.style.transition='';pb.style.transform='';pb.style.opacity='';plMinimize()},170)}
  else{pb.style.transform='';pb.style.opacity='';setTimeout(()=>{pb.style.transition=''},200)}};
 v.addEventListener('pointerup',end);v.addEventListener('pointercancel',end);
 v.addEventListener('click',e=>{if(Date.now()-jd<400){e.preventDefault();e.stopPropagation()}},true)})();$('pexp').onclick=()=>{playMini(false);window.scrollTo(0,0)};
let playClaim='';const NXC={};
var NEXTQ=null;
async function nextLoad(x){NEXTQ=null;const box=$('pnext');if(!box)return;box.style.display='none';box.textContent='';const cid=x.channel_id||x._chanId||'',me=x.claim_id||'';
 try{let items=[];
  if(/^[0-9a-f]{40}$/i.test(cid)){let j=NXC[cid];if(!j||Date.now()-j.t>300000){const r=await (await fetch('/api/channel?id='+encodeURIComponent(cid)+'&offset=0&order=new')).json();j=NXC[cid]={t:Date.now(),items:r&&r.ok?(r.items||[]):[]}}items=j.items.slice();items.forEach(z=>{z._chanId=cid;z._chan=x._chan||''})}
  const more=(lastClaims&&lastClaims.ok?(lastClaims.items||[]):[]).filter(z=>z.kind!=='channel');
  items=items.concat(more.filter(z=>!items.some(y=>y.claim_id===z.claim_id)));
  items=items.filter(z=>z.kind!=='channel'&&z.sd_hash&&z.claim_id!==me&&!isHidden(z));
  if(playInfo&&playInfo.claim_id!==me&&playInfo.sd!==x.sd_hash)return;
  if(!items.length)return;
  // direkt anschließend: erst die Videos nach dem laufenden in der Liste (falls enthalten), dann der Rest
  const k=items.slice(0,8);NEXTQ={me:me,items:k};box.appendChild(el('div','pnh','Als Nächstes'));const g=el('div','vnext');const ts=k.map(z=>{const t=vTile(z);g.appendChild(t);return t});box.appendChild(g);
  if(ts.length>3){ts.slice(3).forEach(t=>t.style.display='none');const mb=el('button','alt','Mehr anzeigen ('+(ts.length-3)+')');mb.style.margin='6px 0 0';let open=false;mb.onclick=()=>{open=!open;ts.slice(3).forEach(t=>t.style.display=open?'':'none');mb.textContent=open?'Weniger anzeigen':'Mehr anzeigen ('+(ts.length-3)+')'};box.appendChild(mb)}
  box.style.display=''}catch(e){}}
function watch(x,forced){
 if(isTextItem(x)){readOpen(x);return}
 if(isSoftItem(x)){const h=(allStreams||[]).find(z=>z.sd===x.sd_hash);if(h&&h.complete){const a=document.createElement('a');a.href='/file/'+x.sd_hash;a.download=x.file_name||'';document.body.appendChild(a);a.click();a.remove()}else{if(!GUEST)start(x.sd_hash);rToast('<span class="x">'+T0('Software')+':</span> '+esc(x.title||x.name)+' – '+T0('wird geladen. Danach hier noch einmal antippen, dann startet der Download.'))}return}
 const title=x.title||x.name;
 playInfo={sd:x.sd_hash,title:title,claim_id:x.claim_id,size:x.size,name:x.name,thumb:x.thumbnail||'',desc:x.description,chan:{id:x.channel_id||x._chanId||'',name:chanOfUrl(x.url)||cleanName(x._chan)||''}};
  if(!GUEST&&!forced&&lsGet('askwatch','0')==='1'){const have0=(allStreams||[]).find(s=>s.sd===x.sd_hash);if(!(have0&&have0.complete)){askLoadWatch(title,x.size,()=>watch(x,true));return}}
 const have=(allStreams||[]).find(s=>s.sd===x.sd_hash);const done=!!(have&&have.complete);
 if(!done)start(x.sd_hash,1);
 play(x.sd_hash,title,x.claim_id,x.size,!done);
 nextLoad(x);
 if(!done)rToast('<span class="x">Startet gleich:</span> '+esc(title)+' wird geladen und läuft, sobald die ersten Teile da sind.');
}
$('player').addEventListener('error',()=>{if(!playLive||!$('player').getAttribute('src'))return;
 rToast('<span class="x">Läuft noch nicht:</span> Peers fehlen oder das Format braucht das ganze Video. Es wird weiter geladen und ist dann unter „Videos“ abspielbar.')});
$('player').addEventListener('playing',()=>{const t=$('rtoast');if(t)t.style.display='none'});

// Logo als kleine 3D-Szene (exakt symmetrischer Block, ein einziger Canvas)
(function(){const lg=document.querySelector('.logo'),im=lg&&lg.querySelector('img');if(!im)return;
 const V=[[0,-95.75],[87.5,-17.65],[87.5,17.65],[0,95.75],[-87.5,17.65],[-87.5,-17.65]],RG0=[[1,14],[1,-14]],n=192,cx0=93.6,cy0=95.75;
 const build=()=>{try{const sc=document.createElement('canvas');sc.width=sc.height=n;const x=sc.getContext('2d');x.drawImage(im,0,0,n,n);const st=[];
  for(let a=0;a<=360;a+=4){const dx=Math.sin(a*Math.PI/180),dy=-Math.cos(a*Math.PI/180);let col=null;
   for(let r=95;r>12;r--){const px=Math.round(cx0+dx*r),py=Math.round(cy0+dy*r);if(px<0||py<0||px>=n||py>=n)continue;const d=x.getImageData(px,py,1,1).data;
    if(d[3]>200&&Math.max(d[0],d[1],d[2])-Math.min(d[0],d[1],d[2])>70){let best=d,bs=0;for(let r2=r;r2>r-17&&r2>12;r2--){const e=x.getImageData(Math.round(cx0+dx*r2),Math.round(cy0+dy*r2),1,1).data;const q=e[3]>200?(Math.max(e[0],e[1],e[2])-Math.min(e[0],e[1],e[2]))+Math.max(e[0],e[1],e[2])*.6:0;if(q>bs){bs=q;best=e}}col=best;break}}
   if(!col&&st.length)col=st[st.length-1];if(col)st.push(Array.from(col))}
  if(st.length<20)return;
  const F=document.createElement('canvas');F.width=F.height=n;const f=F.getContext('2d');
  const path=(c,k)=>{c.beginPath();V.forEach((p,i)=>{const X=cx0+p[0]*k,Y=cy0+p[1]*k;i?c.lineTo(X,Y):c.moveTo(X,Y)});c.closePath()};
  f.save();path(f,1.012);f.clip();f.drawImage(im,0,0,n,n);f.restore();
  const g=f.createLinearGradient(0,0,n,n);g.addColorStop(0,'rgba(255,255,255,.95)');g.addColorStop(.35,'rgba(255,255,255,.5)');g.addColorStop(.6,'rgba(255,255,255,.9)');g.addColorStop(1,'rgba(255,255,255,.55)');
  f.lineJoin='round';f.lineWidth=2.2;f.strokeStyle=g;f.shadowColor='rgba(255,255,255,.7)';f.shadowBlur=3;path(f,.985);f.stroke();
  const colAt=(px,py)=>{let a=Math.atan2(px,-py)*180/Math.PI;if(a<0)a+=360;return st[Math.min(st.length-1,Math.round(a/4))]};
  const nrm=c=>{const k=255/Math.max(1,c[0],c[1],c[2]);return [0,1,2].map(i=>Math.min(255,c[i]*k*.9+25))};
  const sz=Math.max(24,lg.offsetWidth||42),pr=Math.min(3,window.devicePixelRatio||1),cv=document.createElement('canvas');const W=sz*2.2;cv.className='gem';cv.width=cv.height=Math.round(W*pr);cv.setAttribute('aria-hidden','true');
  lg.insertBefore(cv,im);im.style.display='none';lg.classList.add('gem');
  const c=cv.getContext('2d'),dpr=cv.width/W,t=0,ct=Math.cos(t),stt=Math.sin(t),K=sz/205,L=[-.35,-.55,.76],H0=[L[0]*.5,L[1]*.5,(L[2]+1)*.5],hl=Math.hypot(H0[0],H0[1],H0[2]);
  // Stücke, die nicht vom Winkel abhängen, einmal vorbereiten
  const quads=[];for(let r=0;r<RG0.length-1;r++)for(let k=0;k<6;k++){const A=V[k],B=V[(k+1)%6],s1=RG0[r][0],z1=RG0[r][1],s2=RG0[r+1][0],z2=RG0[r+1][1];
   const q=[[A[0]*s1,A[1]*s1,z1],[B[0]*s1,B[1]*s1,z1],[B[0]*s2,B[1]*s2,z2],[A[0]*s2,A[1]*s2,z2]];
   const u=[q[1][0]-q[0][0],q[1][1]-q[0][1],q[1][2]-q[0][2]],v=[q[3][0]-q[0][0],q[3][1]-q[0][1],q[3][2]-q[0][2]];
   let nx=u[1]*v[2]-u[2]*v[1],ny=u[2]*v[0]-u[0]*v[2],nz=u[0]*v[1]-u[1]*v[0];const l=Math.hypot(nx,ny,nz);nx/=l;ny/=l;nz/=l;if(nx*(A[0]+B[0])+ny*(A[1]+B[1])<0){nx=-nx;ny=-ny;nz=-nz}
   const cols=[];for(let i=0;i<=6;i++){const u2=i/6;cols.push('rgb('+nrm(colAt(A[0]+(B[0]-A[0])*u2,A[1]+(B[1]-A[1])*u2)).map(Math.round)+')')}
   quads.push({q,n:[nx,ny,nz],cols})}
  const draw=(a,tm)=>{const ca=Math.cos(a),sa=Math.sin(a),G=(LG.g==null?1:LG.g)*(LG.sk==null?.25:LG.sk);c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,W,W);
   const P=(x,y,z)=>{const X=x*ca+z*sa,z1=-x*sa+z*ca;return [W/2+X*K,W/2+(y*ct-z1*stt)*K,y*stt+z1*ct]};
   const Nn=(x,y,z)=>{const X=x*ca+z*sa,z1=-x*sa+z*ca;return [X,y*ct-z1*stt,y*stt+z1*ct]};
   const pl=[];
   for(const o of quads){const nv=Nn(o.n[0],o.n[1],o.n[2]);if(nv[2]<=0)continue;const pp=o.q.map(p=>P(p[0],p[1],p[2]));pl.push({t:0,o,nv,pp,d:(pp[0][2]+pp[1][2]+pp[2][2]+pp[3][2])/4})}
   for(const sg of [1,-1]){const z=sg*RG0[0][1];if(Nn(0,0,sg)[2]>0)pl.push({t:1,z,sg,d:P(0,0,z)[2]+.5})}
   pl.sort((p,q)=>p.d-q.d);
   // Sonne: Strahlen rund um das Zeichen, immer gleich stark, unabhängig vom Drehwinkel
   if(G>.02&&LG.mode!=='load'){const m=W/2,tt=(tm||0)/1000;c.save();c.globalCompositeOperation='lighter';
    const ev=LG.mode==='load',hc=ev?'255,30,15':'255,255,255',hg=c.createRadialGradient(m,m,sz*.2,m,m,sz*1.05);hg.addColorStop(0,'rgba('+hc+','+(.22*G).toFixed(2)+')');hg.addColorStop(.45,'rgba('+hc+','+(.07*G).toFixed(2)+')');hg.addColorStop(1,'rgba('+hc+',0)');c.fillStyle=hg;c.beginPath();c.arc(m,m,sz*1.05,0,7);c.fill();
    const NR=ev?36:24;for(let i=0;i<NR;i++){const an=i/NR*Math.PI*2+tt*(ev?.4:.05),sx=Math.sin(an),sy=-Math.cos(an),cl=ev?[255,20+(i%3)*12,10]:nrm(colAt(sx,sy)).map(Math.round),pu=ev?.7+.3*Math.sin(tt*11+i*5.1):.8+.2*Math.sin(tt*1.7+i*2.3),ln=sz*(i%2?.62:.9)*(ev?(.85+.4*Math.abs(Math.sin(tt*7+i*3.7))):(.9+.1*pu)),r0=sz*.3;
     const bg=c.createLinearGradient(m+sx*r0,m+sy*r0,m+sx*ln,m+sy*ln),al=Math.min(.9,.55*G*pu).toFixed(2);bg.addColorStop(0,'rgba('+cl+',0)');bg.addColorStop(.22,'rgba('+cl+','+al+')');bg.addColorStop(1,'rgba('+cl+',0)');
     c.strokeStyle=bg;c.lineWidth=sz*(i%2?.05:.075)*(ev?1.3:1);c.lineCap=ev?'butt':'round';c.beginPath();c.moveTo(m+sx*r0,m+sy*r0);c.lineTo(m+sx*ln,m+sy*ln);c.stroke()}
    c.restore()}
   pl.forEach((p,ix)=>{if(!p.t){const g2=c.createLinearGradient(p.pp[0][0],p.pp[0][1],p.pp[1][0],p.pp[1][1]);p.o.cols.forEach((cl,i)=>g2.addColorStop(i/6,cl));
     const nv=p.nv,lam=Math.max(0,nv[0]*L[0]+nv[1]*L[1]+nv[2]*L[2]),sp=Math.pow(Math.max(0,(nv[0]*H0[0]+nv[1]*H0[1]+nv[2]*H0[2])/hl),14);
     const I=G*(.85+.15*Math.sin((tm||0)/600+ix*1.9)),mc=p.o.cols[3].replace('rgb(','rgba(');
     const path=()=>{c.beginPath();p.pp.forEach((q,i)=>i?c.lineTo(q[0],q[1]):c.moveTo(q[0],q[1]));c.closePath()};
     // Schimmer: weicher Schein in der Farbe der Fläche
     if(I>.02){for(const k of [1,.55]){c.save();c.shadowColor=mc.replace(')',','+Math.min(1,1.1*I*k).toFixed(2)+')');c.shadowBlur=sz*(k>.9?.3:.14)*dpr;path();c.fillStyle=g2;c.fill();c.restore()}}
     path();c.fillStyle=g2;c.fill();
     c.fillStyle='rgba(0,0,0,'+(.3-.26*lam).toFixed(2)+')';c.fill();c.fillStyle='rgba(255,255,255,'+Math.min(.85,sp*1.1).toFixed(2)+')';c.fill();c.strokeStyle='rgba(255,255,255,.2)';c.lineWidth=.6;c.stroke();
}
    else{if(0){}const o=P(0,0,p.z),px=P(1,0,p.z),py=P(0,1,p.z),sg=p.sg;c.save();c.setTransform(dpr*(px[0]-o[0])*sg,dpr*(px[1]-o[1])*sg,dpr*(py[0]-o[0]),dpr*(py[1]-o[1]),dpr*o[0],dpr*o[1]);c.drawImage(F,-cx0,-cy0);c.restore()}});};
  
LG.draw=(a,tm)=>{draw(a,tm);if(LG.mode==='load'){const r=Math.min(1,+LG.rv||0),c=cv.getContext('2d');c.save();c.setTransform(1,0,0,1,0,0);c.globalCompositeOperation='source-atop';c.fillStyle='rgba(235,20,12,'+(.7*r).toFixed(3)+')';c.fillRect(0,0,cv.width,cv.height);c.fillStyle='rgba(170,6,4,'+(.35*r).toFixed(3)+')';c.fillRect(0,0,cv.width,cv.height);c.restore()}};LG.cv=cv;LG.last=null;LG.draw(LG.a*Math.PI/180,0);
  lg.style.setProperty('--logo','url('+F.toDataURL()+')')}catch(e){}};
 if(im.complete&&im.naturalWidth)build();else im.addEventListener('load',build)})();
// Gem-Logo: echtes 3D (WebGL) einmal in 72 Drehbilder gerendert, danach nur Bilder (kaum Rechenlast)
(function(){let tries=0;const wait=()=>{if(LG.cv&&LG.draw)init();else if(tries++<80)setTimeout(wait,100)};setTimeout(wait,50);
function init(){const cv=LG.cv,old=LG.draw,N=72,FS=192,COLS=9;
 const BGS={mid:['#2d1fb0','#7a1fc4','#0b66c0','#13b0a2'],dark:['#140e58','#38105f','#05366b','#07665c'],vdark:['#06041f','#170528','#021730','#032e2a']};
 const OPT={gemc:{tab:.84,hc:.4,sym:true,dp:1.25},gemb:{tab:.84,hc:.4,sym:false,dp:1.25}};
 const FR=[[94,1],[181,79],[181,114],[94,190],[7,114],[7,79]];
 const P={or:[[94,17],[118,39],[70,83],[30,118],[19,108],[19,83]],mg:[[70,83],[99,110],[59,145],[30,118]],tu:[[89.5,82.5],[127.5,47.5],[157.5,74],[118.8,108.8]],tl:[[157.5,74],[169,83],[169,109],[94.5,175],[70,153],[118.8,109]]};
 const hx=h=>[1,3,5].map(i=>parseInt(h.slice(i,i+2),16)/255);
 const COLH={or:['#FFD43B','#FD9A0E','#E8590C'],mg:['#FF4FD8','#D100F5','#8E00C2'],tu:['#8CF0C8','#2FB8B0','#0A7FB8'],tl:['#0A9AD1','#2FB5B8','#8CE6A8']};
 const COL={};for(const k in COLH)COL[k]=COLH[k].map(hx);const NEXT={or:'mg',mg:'tl',tl:'tu',tu:'or'};
 const mixc=(a,b,t)=>a.map((v,i)=>v+(b[i]-v)*t);
 const bbox=n=>P[n].reduce((a,p)=>[Math.min(a[0],p[0]),Math.min(a[1],p[1]),Math.max(a[2],p[0]),Math.max(a[3],p[1])],[1e9,1e9,-1e9,-1e9]);
 const gcol=(n,x,y)=>{const f=n==='tu'||n==='tl',bb=bbox(n);const u=f?((x-bb[0])/(bb[2]-bb[0])*.5+(1-(y-bb[1])/(bb[3]-bb[1]))*.5):((y-bb[1])/(bb[3]-bb[1]));const s=Math.max(0,Math.min(1,u)),C=COL[n];return s<.5?mixc(C[0],C[1],s*2):mixc(C[1],C[2],(s-.5)*2)};
 const dseg=(p,a,b)=>{const dx=b[0]-a[0],dy=b[1]-a[1];let t=((p[0]-a[0])*dx+(p[1]-a[1])*dy)/(dx*dx+dy*dy);t=Math.max(0,Math.min(1,t));return Math.hypot(p[0]-a[0]-t*dx,p[1]-a[1]-t*dy)};
 const dpoly=(p,pts)=>{let m=1e9;for(let i=0;i<pts.length;i++)m=Math.min(m,dseg(p,pts[i],pts[(i+1)%pts.length]));return m};
 const colorAt=(x,y,depth)=>{let best='or',bd=1e9;for(const n in P){const d=dpoly([x,y],P[n]);if(d<bd){bd=d;best=n}}return mixc(gcol(best,x,y),gcol(NEXT[best],x,y),Math.max(0,Math.min(1,depth)))};
 const S=1/96,cx=94,cy=95.5,tx=(x,y)=>[(x-cx)*S,-(y-cy)*S];
 const sub=(a,b)=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]],cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]],nrm=v=>{const l=Math.hypot(...v)||1;return v.map(x=>x/l)};
 const logoCanvas=bg4=>{const c=document.createElement('canvas');c.width=c.height=512;const g=c.getContext('2d');const k=512/192;const bg=g.createLinearGradient(0,0,512,512);[0,.35,.65,1].forEach((s,i)=>bg.addColorStop(s,bg4[i]));g.fillStyle=bg;g.fillRect(0,0,512,512);g.save();g.scale(k,k);
  for(const n in P){const bb=bbox(n),f=n==='tu'||n==='tl';const gr=f?g.createLinearGradient(bb[0],bb[3],bb[2],bb[1]):g.createLinearGradient(0,bb[1],0,bb[3]);COLH[n].forEach((h,i)=>gr.addColorStop(i/2,h));g.fillStyle=gr;g.beginPath();P[n].forEach((p,i)=>i?g.lineTo(p[0],p[1]):g.moveTo(p[0],p[1]));g.closePath();g.fill()}g.restore();return c};
 const build=o=>{const V=[];const hexs=(sc,z)=>FR.map(p=>{const x=cx+(p[0]-cx)*sc,y=cy+(p[1]-cy)*sc;return{x,y,z,p:[...tx(x,y),z]}});
  let ti=0;const tri=(a,b,c,sp,tilt)=>{let n=nrm(cross(sub(b.p,a.p),sub(c.p,a.p)));if(tilt){const e=nrm(sub(b.p,a.p));const k=(ti++%2?1:-1)*tilt;n=nrm([n[0]+e[0]*k,n[1]+e[1]*k,n[2]+e[2]*k])}[a,b,c].forEach(q=>V.push(...q.p,...n,...q.c,sp))};
  const paint=(q,dep)=>{q.c=colorAt(q.x,q.y,dep);return q};
  const mid=(a,b,dep)=>paint({x:(a.x+b.x)/2,y:(a.y+b.y)/2,z:(a.z+b.z)/2,p:[(a.p[0]+b.p[0])/2,(a.p[1]+b.p[1])/2,(a.p[2]+b.p[2])/2]},dep);
  const ring=(sc,z,dep)=>hexs(sc,z).map(q=>paint(q,dep));
  const facets=(A,B,dA,dB,t)=>{for(let i=0;i<6;i++){const j=(i+1)%6;const M=mid(A[i],A[j],dA);tri(A[i],M,B[i],0,t);tri(M,B[j],B[i],0,t);tri(M,A[j],B[j],0,t)}};
  const gh=.07,Gt=ring(1,gh,.3),Gb=ring(1,-gh,.5);
  for(let i=0;i<6;i++){const j=(i+1)%6;tri(Gt[i],Gb[i],Gb[j],0,.1);tri(Gt[i],Gb[j],Gt[j],0,.1)}
  const hc=o.hc,C1=ring((1+o.tab)/2,hc*.62,.15),Tc=ring(o.tab,hc,.05);facets(Gt,C1,.3,.15,.28);facets(C1,Tc,.15,.05,.28);
  const uvq=(q,k)=>({p:q.p,c:[k?1-q.u:q.u,q.v,0],x:q.x,y:q.y});
  const tabl=hexs(o.tab,hc).map((q,i)=>{q.u=FR[i][0]/192;q.v=FR[i][1]/192;return q});
  const cen={p:[0,0,hc],c:[cx/192,cy/192,0],x:cx,y:cy};for(let i=0;i<6;i++){const j=(i+1)%6;tri(cen,uvq(tabl[i]),uvq(tabl[j]),2,0)}
  if(o.sym){const B1=ring((1+o.tab)/2,-hc*.62,.75),Bt=ring(o.tab,-hc,.95);facets(Gb,B1,.5,.75,-.28);facets(B1,Bt,.75,.95,-.28);
   const bt=hexs(o.tab,-hc).map((q,i)=>{q.u=FR[i][0]/192;q.v=FR[i][1]/192;return q});const c2={p:[0,0,-hc],c:[1-cx/192,cy/192,0],x:cx,y:cy};for(let i=0;i<6;i++){const j=(i+1)%6;tri(c2,uvq(bt[j],1),uvq(bt[i],1),2,0)}}
  else{const cul=paint({x:cx,y:cy,z:-o.dp,p:[0,0,-o.dp]},.95),B1=ring(.52,-o.dp*.55,.75);facets(Gb,B1,.5,.75,-.28);for(let i=0;i<6;i++){const j=(i+1)%6;const M=mid(B1[i],B1[j],.8);tri(B1[i],cul,M,0,-.28);tri(M,cul,B1[j],0,-.28)}}
  return new Float32Array(V)};
 const VS='attribute vec3 p;attribute vec3 n;attribute vec3 c;attribute float s;uniform mat4 M;uniform mat4 PV;varying vec3 vn,vc,vp;varying float vs;void main(){vec4 w=M*vec4(p,1.);vp=w.xyz;vn=mat3(M)*n;vc=c;vs=s;gl_Position=PV*w;}';
 const FSH='precision mediump float;varying vec3 vn,vc,vp;varying float vs;uniform vec3 eye;uniform sampler2D tex;void main(){vec3 N=normalize(vn);if(!gl_FrontFacing)N=-N;vec3 V=normalize(eye-vp);vec3 L=normalize(vec3(-.5,.8,.7));vec3 H=normalize(L+V);vec3 base=vc;float df=max(dot(N,L),0.)*.55+.45;float spp=pow(max(dot(N,H),0.),90.);vec3 R=reflect(-V,N);vec3 env=mix(vec3(.10,.12,.18),vec3(1.,.98,.95),smoothstep(-.4,.9,R.y))+vec3(pow(max(dot(R,normalize(vec3(.6,.7,.5))),0.),24.))*.9;float fr=pow(1.-max(dot(N,V),0.),2.5);if(vs>1.5){base=texture2D(tex,vc.xy).rgb;df=.92+max(dot(N,L),0.)*.12;gl_FragColor=vec4(base*df+spp*.25+fr*.1,1.);return;}vec3 col=base*df*1.05+env*(.22+fr*.5)+spp*.9;gl_FragColor=vec4(col,1.);}';
 const m4=()=>new Float32Array(16),persp=(f,a,n,fa)=>{const t=1/Math.tan(f/2),m=m4();m[0]=t/a;m[5]=t;m[10]=(fa+n)/(n-fa);m[11]=-1;m[14]=2*fa*n/(n-fa);return m};
 const mul=(a,b)=>{const o=m4();for(let i=0;i<4;i++)for(let j=0;j<4;j++){let s=0;for(let k=0;k<4;k++)s+=a[k*4+j]*b[i*4+k];o[i*4+j]=s}return o};
 const rotY=a=>{const m=m4(),c=Math.cos(a),s=Math.sin(a);m[0]=c;m[2]=-s;m[5]=1;m[8]=s;m[10]=c;m[15]=1;return m},rotX=a=>{const m=m4(),c=Math.cos(a),s=Math.sin(a);m[0]=1;m[5]=c;m[6]=s;m[9]=-s;m[10]=c;m[15]=1;return m},trans=z=>{const m=m4();m[0]=m[5]=m[10]=m[15]=1;m[14]=z;return m};
 let GLC=null,failed=false,sheet=null,front='',busyGen=0;
 const gfx=()=>{if(GLC||failed)return GLC;try{const c=document.createElement('canvas');c.width=c.height=FS;const gl=c.getContext('webgl',{antialias:true,alpha:true,preserveDrawingBuffer:true});if(!gl)throw 0;
  const mk=(t,s)=>{const x=gl.createShader(t);gl.shaderSource(x,s);gl.compileShader(x);if(!gl.getShaderParameter(x,gl.COMPILE_STATUS))throw 1;return x};
  const pr=gl.createProgram();gl.attachShader(pr,mk(gl.VERTEX_SHADER,VS));gl.attachShader(pr,mk(gl.FRAGMENT_SHADER,FSH));gl.linkProgram(pr);if(!gl.getProgramParameter(pr,gl.LINK_STATUS))throw 2;gl.useProgram(pr);
  const tex=gl.createTexture();gl.bindTexture(gl.TEXTURE_2D,tex);[[gl.TEXTURE_MIN_FILTER,gl.LINEAR],[gl.TEXTURE_MAG_FILTER,gl.LINEAR],[gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE],[gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE]].forEach(a=>gl.texParameteri(gl.TEXTURE_2D,a[0],a[1]));
  GLC={c,gl,pr,tex,buf:gl.createBuffer()};gl.enable(gl.DEPTH_TEST)}catch(e){failed=true;GLC=null}return GLC};
 const gen=(st,bd)=>{const G=gfx();if(!G)return null;const{c,gl,pr,tex,buf}=G;
  gl.bindTexture(gl.TEXTURE_2D,tex);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,gl.RGBA,gl.UNSIGNED_BYTE,logoCanvas(BGS[bd]||BGS.dark));
  const d=build(OPT[st]||OPT.gemc),dist=4.6,PV=mul(persp(.5,1,.1,20),trans(-dist));
  gl.bindBuffer(gl.ARRAY_BUFFER,buf);gl.bufferData(gl.ARRAY_BUFFER,d,gl.STATIC_DRAW);
  [['p',3,0],['n',3,12],['c',3,24],['s',1,36]].forEach(([nm,sz,off])=>{const l=gl.getAttribLocation(pr,nm);gl.enableVertexAttribArray(l);gl.vertexAttribPointer(l,sz,gl.FLOAT,false,40,off)});
  gl.uniformMatrix4fv(gl.getUniformLocation(pr,'PV'),false,PV);gl.uniform3fv(gl.getUniformLocation(pr,'eye'),[0,0,dist]);gl.uniform1i(gl.getUniformLocation(pr,'tex'),0);
  const sh=document.createElement('canvas');sh.width=FS*COLS;sh.height=FS*Math.ceil(N/COLS);const x=sh.getContext('2d');let fr='';
  for(let i=0;i<N;i++){gl.viewport(0,0,FS,FS);gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
   gl.uniformMatrix4fv(gl.getUniformLocation(pr,'M'),false,mul(rotX(-.2),rotY(i/N*Math.PI*2)));gl.drawArrays(gl.TRIANGLES,0,d.length/10);
   x.drawImage(c,(i%COLS)*FS,((i/COLS)|0)*FS);if(!i)fr=c.toDataURL()}
  return{sh,fr}};
 // Zeichnen: nächstes Drehbild + weicher Schein + Glanz
 let curA=0;const cfg=()=>({st:lsGet('lgst','klass'),bd:'dark',gl:'dez'});
 const draw=(a,tm)=>{curA=a;const c=cv.getContext('2d'),Wp=cv.width,m=Wp/2,fs=Wp/2.2*1.15,G=(LG.g==null?1:LG.g),load=LG.mode==='load',cf=cfg();
  c.setTransform(1,0,0,1,0,0);c.clearRect(0,0,Wp,Wp);
  if(G>.02&&!load){const g=c.createRadialGradient(m,m,fs*.18,m,m,fs*.62);g.addColorStop(0,'rgba(140,110,255,'+(.34*G).toFixed(2)+')');g.addColorStop(.5,'rgba(60,160,230,'+(.12*G).toFixed(2)+')');g.addColorStop(1,'rgba(60,160,230,0)');c.fillStyle=g;c.fillRect(0,0,Wp,Wp)}
  const i=((Math.round(a/(Math.PI*2)*N)%N)+N)%N,sx=(i%COLS)*FS,sy=((i/COLS)|0)*FS,x0=m-fs/2;
  let gp=-1;if(cf.gl!=='aus'){const bu=load||(FL&&FL.ps&&FL.ps.length),st=cf.gl==='stark',per=bu?(st?1700:2600):(st?4200:7500),ph=((tm||0)%per)/per;if(ph<.3)gp=ph/.3}
  if(gp<0){c.drawImage(sheet,sx,sy,FS,FS,x0,x0,fs,fs)}
  else{const t=document.createElement('canvas');t.width=t.height=Math.ceil(fs);const q=t.getContext('2d');q.drawImage(sheet,sx,sy,FS,FS,0,0,fs,fs);q.globalCompositeOperation='source-atop';
   const k=-.5+gp*2,w=fs*.22,al=(cf.gl==='stark'?.8:.45)*Math.sin(gp*Math.PI),gr=q.createLinearGradient(fs*k-w,fs*(k+.3)*0+fs*k-w,fs*k+w,fs*k+w);
   const xa=fs*(k-.15),xb=fs*(k+.15);const g2=q.createLinearGradient(xa,xa,xb,xb);g2.addColorStop(0,'rgba(255,255,255,0)');g2.addColorStop(.5,'rgba(255,255,255,'+al.toFixed(2)+')');g2.addColorStop(1,'rgba(255,255,255,0)');q.fillStyle=g2;q.fillRect(0,0,fs,fs);c.drawImage(t,x0,x0)}
  if(load){const r=Math.min(1,+LG.rv||0);c.save();c.globalCompositeOperation='source-atop';c.fillStyle='rgba(235,20,12,'+(.7*r).toFixed(3)+')';c.fillRect(0,0,Wp,Wp);c.restore()}};
 const orig={};const imgs=()=>[...document.querySelectorAll('#side .brand img')];
 let sty=document.getElementById('lgsty');if(!sty){sty=document.createElement('style');sty.id='lgsty';document.head.appendChild(sty)}
 const icon=document.querySelector('link[rel=icon]');if(icon)orig.icon=icon.href;
 const note=document.getElementById('set_lgnote');
 let timer=0,gen_t=0;
 const apply=()=>{const cf=cfg();clearInterval(timer);timer=0;
  if(cf.st==='klass'){LG.draw=old;LG.spr=null;sty.textContent='';imgs().forEach(b=>{if(orig.src)b.src=orig.src;b.classList.remove('spr');b._bp=null;b.style.backgroundPosition=''});document.querySelectorAll('.lbci').forEach(e=>{e._bp=null;e.style.backgroundPosition=''});if(icon&&orig.icon)icon.href=orig.icon;LG.last=null;if(note)note.textContent='';return}
  clearTimeout(gen_t);gen_t=setTimeout(()=>{let r=null;try{r=gen(cf.st,cf.bd)}catch(e){r=null}
   if(!r){LG.draw=old;if(note)note.textContent='Dieses Gerät kann das 3D-Logo nicht berechnen (kein WebGL) – es bleibt beim klassischen Logo.';return}
   if(note)note.textContent='';sheet=r.sh;front=r.fr;
   const ROWS=Math.ceil(N/COLS),sUrl=sheet.toDataURL('image/png'),TG='data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7';
   imgs().forEach(b=>{if(!orig.src)orig.src=b.src;b.src=TG;b.classList.add('spr');b._bp=null});if(icon)icon.href=front;
   sty.textContent='.lbci,#side .brand img.spr{background-image:url('+sUrl+')!important;background-size:'+COLS*135+'% '+ROWS*135+'%!important;background-repeat:no-repeat!important}.lbci{background-position:0 0}#side .brand img{width:32px;height:32px;margin:-3px}';
   LG.spr={n:N,cols:COLS,rows:ROWS};LG.fi=-1;document.querySelectorAll('.lbci').forEach(e=>{e._bp=null});
   LG.draw=draw;LG.last=null;draw(curA,performance.now());
   if(cf.gl!=='aus')timer=setInterval(()=>{if(LG.draw===draw&&!document.hidden)draw(curA,performance.now())},90)},30)};
 window.lgGem=apply;
 const bind=(id,k,def)=>{const e=document.getElementById(id);if(!e)return;e.value=lsGet(k,def);e.onchange=()=>{lsSet(k,e.value);apply()}};
 bind('set_lgst','lgst','klass');
 apply()}})();
// Logo-Zustand: laden = rot und nervös, kurz vor dem Abspielen beruhigt, beim Abspielen wieder normal
(function(){const lg=$('logo'),v=$('player');if(!lg||!v)return;let st='',tm=0,vt=0;
 const vib=on=>{clearInterval(vt);vt=0;if(!navigator.vibrate)return;if(!on){try{navigator.vibrate(0)}catch(e){}return}if(lsGet('vib','0')!=='1')return;vt=setInterval(()=>{try{navigator.vibrate([70,50,70])}catch(e){}},420)};
 const set=s=>{if(s===st)return;vib(s==='load');if(s==='load'){lg.style.setProperty('--lgp','0');LG.t0=performance.now();document.documentElement.style.setProperty('--lgr','0')}st=s;LG.mode=s;lg.classList.toggle('lg-load',s==='load');lg.classList.toggle('lg-calm',s==='calm');const h=document.documentElement.classList;h.toggle('lg-load',s==='load');h.toggle('lg-calm',s==='calm')};
 const idle=()=>{clearTimeout(tm);tm=setTimeout(()=>set(v.paused?'':'play'),1500)};
 const busy=()=>{clearTimeout(tm);if(!v.paused||v.src)set('load')};
 ['loadstart','waiting','stalled','seeking'].forEach(e=>v.addEventListener(e,busy));
 ['loadeddata','canplay','canplaythrough'].forEach(e=>v.addEventListener(e,()=>{if(st==='load'&&v.paused)set('calm')}));
 v.addEventListener('playing',()=>{set(st==='play'?'play':'calm');idle()});
 ['pause','ended','error','emptied'].forEach(e=>v.addEventListener(e,()=>{clearTimeout(tm);set('')}))})();
let resumeSd='',resumeT=0;
(function(){const v=$('player');let lw=0;
 v.addEventListener('loadedmetadata',()=>{if(playInfo&&resumeSd&&playInfo.sd===resumeSd&&resumeT>0){try{v.currentTime=Math.max(0,resumeT-3)}catch(e){}}resumeSd=''});
 const save=()=>{if(!playInfo||!playInfo.sd||!(v.duration>0)||!isFinite(v.duration))return;const n=Date.now();if(n-lw<4000&&!v.ended)return;lw=n;seenMap[playInfo.sd]={t:Math.round(n/1000),p:Math.floor(v.currentTime),d:Math.floor(v.duration),ti:String(playInfo.title||'').slice(0,160),id:String(playInfo.claim_id||'').slice(0,40),th:String(playInfo.thumb||'').slice(0,240),ch:String((playInfo.chan&&playInfo.chan.name)||'').slice(0,80)};seenSave()};
 v.addEventListener('timeupdate',save);v.addEventListener('pause',()=>{lw=0;save()});v.addEventListener('ended',()=>{lw=0;save();libSig=''})})();
let playLive=false;let playInfo=null;
/* Autoplay: Ist ein Video zu Ende, startet nach 5 s das nächste aus der Liste „Als Nächstes“ (abbrechbar, einstellbar) */
(function(){const v=$('player');let tm=0,left=0,box=null;
 const stop=()=>{clearInterval(tm);tm=0;if(box)box.hidden=true};
 const mk=()=>{if(box)return box;box=document.createElement('div');box.id='pauto';box.className='sm';box.hidden=true;box.style.cssText='margin:8px 2px 0;display:flex;gap:8px;align-items:center;flex-wrap:wrap';v.parentNode.insertBefore(box,v.nextSibling);return box};
 v.addEventListener('ended',()=>{
  if(lsGet('autonext','1')==='0'||!NEXTQ||!playInfo||playInfo.claim_id!==NEXTQ.me)return;
  const it=NEXTQ.items.find(z=>z&&z.sd_hash&&z.claim_id!==NEXTQ.me);if(!it)return;
  stop();const b=mk();b.hidden=false;b.textContent='';left=5;
  const t=document.createElement('span');const go=document.createElement('button');go.type='button';go.className='alt';go.textContent=(window.tr?window.tr('Jetzt'):'Jetzt');
  const no=document.createElement('button');no.type='button';no.className='alt';no.textContent=(window.tr?window.tr('Abbrechen'):'Abbrechen');
  const paint=()=>{t.textContent=(window.tr?window.tr('Nächstes Video in'):'Nächstes Video in')+' '+left+' s: '+(it.title||it.name||'')};
  const run=()=>{stop();watch(it)};
  go.onclick=run;no.onclick=stop;b.append(t,go,no);paint();
  const tick=()=>{left--;if(left<=0)run();else paint()};tick.always=true;tm=setInterval(tick,1000)});
 ['play','playing','seeking'].forEach(e=>v.addEventListener(e,()=>{if(tm&&!v.ended)stop()}));
 $('playclose').addEventListener('click',stop)})();
/* Läuft ein Video noch im Live-Modus und hängt oder ist fehlerhaft, wird es nach dem Fertigladen automatisch von vorn aus der fertigen Datei gestartet */
let stkN=0;
setInterval(async()=>{
 const v=$('player');if(!playLive||!playInfo||!v.getAttribute('src')||$('playbox').style.display==='none'){stkN=0;return}
 const stuck=!!v.error||(v.readyState<3&&!v.ended);if(!stuck){stkN=0;return}if(++stkN<3)return;
 let l;try{l=await (await fetch('/api/streams')).json()}catch(e){return}
 if(!Array.isArray(l))return;const x=l.find(z=>z.sd===playInfo.sd);
 if(!x||!x.complete||playLive===false)return;
 const t=v.currentTime||0;playLive=false;v.src='/file/'+playInfo.sd;
 v.addEventListener('loadedmetadata',()=>{if(t>1)try{v.currentTime=t}catch(e){}},{once:true});
 v.play().catch(()=>{});const tt=$('rtoast');if(tt)tt.style.display='none'
},2500);
/* Umschalter unter dem Player */
let ptabPref=lsGet('pside','c');
function ptabSync(){const pb=$('playbox'),tb=$('ptabs');if(!pb||!tb)return;const vis=id=>{const e=$(id);return !!e&&e.style.display!=='none'&&e.parentNode===pb};
 const m={c:vis('cmbox'),n:vis('pnext'),i:vis('pdesc')};let n=0;tb.querySelectorAll('button').forEach(b=>{const v=!!m[b.dataset.s];b.hidden=!v;if(v)n++});
 let sd=m[ptabPref]?ptabPref:(['c','n','i'].find(k=>m[k])||'c');
 pb.dataset.side=sd;tb.hidden=n<2&&!(m.c&&innerWidth>=1000);tb.querySelectorAll('button').forEach(b=>b.classList.toggle('on',b.dataset.s===sd))}
(function(){const tb=$('ptabs');if(!tb)return;tb.querySelectorAll('button').forEach(b=>b.onclick=()=>{ptabPref=b.dataset.s;lsSet('pside',ptabPref);ptabSync()});
 try{const mo=new MutationObserver(ptabSync);['pnext','pdesc','cmbox'].forEach(id=>{const e=$(id);if(e)mo.observe(e,{attributes:true,attributeFilter:['style']})});addEventListener('resize',ptabSync)}catch(e){}ptabSync()})();
/* Kanal des Anbieters unter dem Player: Antippen öffnet den Kanal */
async function pchanPaint(){
 const box=$('pchan');if(!box)return;box.hidden=true;box.textContent='';{const ms=$('pmsub');if(ms)ms.textContent=''}
 const pi=playInfo;if(!pi)return;const sd=pi.sd,mm=(typeof metaMap!=='undefined'&&metaMap[sd])||{};
 let id=(pi.chan&&pi.chan.id)||mm.cid||'',nm=(pi.chan&&pi.chan.name)||mm.ch||'';
 if(!nm){const n0=pi.name||mm.nm,c0=pi.claim_id||mm.id;
  if(n0&&c0){try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://'+n0+'#'+c0))).json();if(!playInfo||playInfo.sd!==sd)return;
   const it=(j.items||[]).find(x=>x.claim_id===c0)||(j.items||[])[0];if(it){id=it.channel_id||id;nm=chanOfUrl(it.url)||cleanName(it._chan)||nm;pi.chan={id:id,name:nm}}}catch(e){return}}}
 if(!nm||!playInfo||playInfo.sd!==sd)return;
 {const ms=$('pmsub');if(ms)ms.textContent=nm}
 box.appendChild(avatar(nm,'av',id));const t=el('div');t.style.minWidth='0';t.appendChild(el('b',null,nm));t.appendChild(el('small',null,T0('Zum Kanal des Anbieters')));box.appendChild(t);
 box.title=nm;box.onclick=()=>{try{playMini(true)}catch(e){}showTab('suchen');window.scrollTo(0,0);if(id){$('chead').textContent='Kanal';loadChannel(id,0,nm)}else doSearch('@'+nm,'channel')};
 box.hidden=false}
/* Videobeschreibung unter dem Player */
async function playDesc(){
 const box=$('pdesc');if(!box)return;box.style.display='none';box.textContent='';box.classList.remove('open');
 const pi=playInfo;if(!pi)return;const sd=pi.sd;
 let d=pi.desc;
 if(d==null){const nm=pi.name||((typeof metaMap!=='undefined'&&metaMap[sd])||{}).nm,cid=pi.claim_id||((typeof metaMap!=='undefined'&&metaMap[sd])||{}).id;
  if(!nm||!cid)return;
  try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://'+nm+'#'+cid))).json();if(!playInfo||playInfo.sd!==sd)return;
   const it=(j.items||[]).find(x=>x.claim_id===cid)||(j.items||[])[0];d=it&&it.description||'';if(playInfo)playInfo.desc=d}catch(e){return}}
 d=String(d||'').trim();if(!d||!playInfo||playInfo.sd!==sd)return;
 const t=el('div','pdt');
 const re=/(https?:\/\/[^\s<>"')]+)|((?:\d{1,2}:)?\d{1,2}:\d{2})/g;let last=0,m;
 while((m=re.exec(d))){if(m.index>last)t.appendChild(document.createTextNode(d.slice(last,m.index)));
  if(m[1]){const a=el('a',null,m[1].length>60?m[1].slice(0,57)+'…':m[1]);a.href=m[1];a.target='_blank';a.rel='noopener noreferrer';t.appendChild(a)}
  else{const q=m[2].split(':').map(Number),sec=q.length===3?q[0]*3600+q[1]*60+q[2]:q[0]*60+q[1];const b=el('button','ts',m[2]);b.type='button';b.onclick=()=>{const v=$('player');try{v.currentTime=sec;v.play().catch(()=>{})}catch(e){}};t.appendChild(b)}
  last=m.index+m[0].length}
 if(last<d.length)t.appendChild(document.createTextNode(d.slice(last)));
 box.appendChild(t);
 if(d.length>110||d.split('\n').length>2){const b=el('button','pdm','Mehr');b.type='button';b.onclick=()=>{const o=box.classList.toggle('open');b.textContent=o?'Weniger':'Mehr'};box.appendChild(b)}
 box.style.display=''}
/* Start-Wächter: Das Video soll immer anlaufen, Metadaten dürfen später kommen. Kommt binnen 2,5 s nichts an, wird die Anfrage neu gestellt (bis 3 Mal). Währenddessen ruhen die Hintergrundabfragen. */
function pStartGuard(sd,url){clearTimeout(window._pw);let n=0,wait=0,got=false;const v=$('player');
 /* Kommen schon Daten an (Ereignis „progress“), ist die Anfrage nicht verloren, nur langsam (SD-Blob und erster Blob brauchen im Netz oft über 2,5 s): dann nicht neu anfragen, sondern weiter warten */
 v.addEventListener('progress',()=>{got=true},{once:true});
 const chk=()=>{if(!playInfo||playInfo.sd!==sd||$('playbox').style.display==='none'){PQ=0;return}
  if(v.readyState>=1||v.currentTime>0||v.error&&n>=3){PQ=0;return}
  if(got&&++wait<=8){window._pw=setTimeout(chk,2500);return}
  if(++n>3){PQ=0;return}
  got=false;v.addEventListener('progress',()=>{got=true},{once:true});
  PQ=Date.now()+8000;v.src=url+(url.indexOf('?')<0?'?':'&')+'r='+n;try{v.load()}catch(e){}
  if(lsGet('autoplay','1')!=='0')v.play().catch(()=>{});window._pw=setTimeout(chk,4000)};
 window._pw=setTimeout(chk,4000);
 v.addEventListener('loadedmetadata',()=>{PQ=0},{once:true})}
function play(sd,title,claimId,size,live){{const pbx=$('playbox');if(pbx.style.display==='none'||pbx.classList.contains('mini')||!window._plBack)window._plBack={y:window.scrollY,tab:(typeof tabNow!=='undefined'?tabNow:'')}}if(!playInfo||playInfo.sd!==sd)playInfo={sd:sd,title:title,claim_id:claimId,size:size,name:''};playClaim=claimId||'';playLive=!!live;$('ptip').style.display=claimId&&!GUEST?'':'none';$('pmore').style.display=claimId&&!GUEST?'':'none';$('pshare').style.display=sd?'':'none';playMini(false);const v=$('player');$('playtitle').textContent=title||'';setTimeout(()=>{if(window.pmapPull)window.pmapPull()},250);if(window.pltReset)window.pltReset();const purl='/file/'+sd+(live?'?live=1'+(size>0?'&size='+Math.round(size):''):'');{const th=thumbs&&playInfo.thumb?thumbSrc(playInfo.thumb):'';th?v.poster=th:v.removeAttribute('poster')}v.src=purl;PQ=Date.now()+8000;pStartGuard(sd,purl);{const vol=parseFloat(lsGet('vol',''));if(vol>=0&&vol<=1)v.volume=vol}$('playbox').style.display='';window.scrollTo(0,0);if(lsGet('autoplay','1')!=='0')v.play().catch(()=>{});cmOpen(claimId||'');playDesc();pchanPaint()}
$('player').addEventListener('volumechange',()=>lsSet('vol',String($('player').volume)));
/* Startzeit-Messung: zeigt unter dem Player, wo die Zeit beim Start bleibt */
var PLT={t:0,e:{}};
(function(){const v=$('player');const box=document.createElement('div');box.id='plt';box.className='sm mut';box.style.cssText='margin:6px 2px 0;font-size:11px';v.parentNode.insertBefore(box,v.nextSibling);
 const nm={loadstart:'Anfrage',loadedmetadata:'Metadaten',loadeddata:'erstes Bild',playing:'läuft'};
 const T=x=>window.tr?window.tr(x):x;const paint=()=>{const a=Object.keys(nm).filter(k=>PLT.e[k]!=null).map(k=>T(nm[k])+' '+(PLT.e[k]/1000).toFixed(1)+' s');box.textContent=a.length?'Start: '+a.join(' · '):''};
 Object.keys(nm).forEach(ev=>v.addEventListener(ev,()=>{if(PLT.t&&PLT.e[ev]==null){PLT.e[ev]=performance.now()-PLT.t;paint()}}));
 v.addEventListener('waiting',()=>{if(PLT.t&&PLT.e.playing!=null){PLT.w=(PLT.w||0)+1;box.textContent=box.textContent.replace(/ · \d+× (Pause|pauses?)$/,'')+' · '+PLT.w+'× '+T('Pause')}});
 window.pltReset=()=>{PLT={t:performance.now(),e:{}};box.textContent='Start: lädt …'}})();


/* ---- Ansicht der Videolisten ---- */
var vmode='big';try{const v=localStorage.getItem('vmode');if(v==='grid'||v==='list')vmode=v}catch(e){}
document.body.dataset.v=vmode;
const VSW=[['big','Groß','<rect x="4" y="4" width="16" height="7" rx="2"/><rect x="4" y="14" width="16" height="6" rx="2"/>'],['grid','Kompakt','<rect x="4" y="4" width="7" height="7" rx="1.5"/><rect x="13" y="4" width="7" height="7" rx="1.5"/><rect x="4" y="13" width="7" height="7" rx="1.5"/><rect x="13" y="13" width="7" height="7" rx="1.5"/>'],['list','Liste','<path d="M4 7h3M10 7h10M4 12h3M10 12h10M4 17h3M10 17h10"/>']];
function vswPaint(){document.querySelectorAll('.seg.vsw button').forEach(b=>b.classList.toggle('on',b.dataset.v===vmode))}
function vswSet(m){vmode=m;document.body.dataset.v=m;try{localStorage.setItem('vmode',m)}catch(e){}vswPaint()}
function vsw(){const d=el('div','seg vsw');VSW.forEach(x=>{const b=el('button');b.dataset.v=x[0];b.title=x[1];b.setAttribute('aria-label',x[1]);b.innerHTML='<svg viewBox="0 0 24 24">'+x[2]+'</svg>';b.onclick=()=>vswSet(x[0]);d.appendChild(b)});setTimeout(vswPaint,0);return d}
(function(){const a=$('discord');if(a)a.appendChild(vsw());
 const f=document.querySelector('#feedabos .inl');if(f)f.appendChild(vsw());
 const c=$('csort');if(c&&c.parentNode)c.parentNode.appendChild(vsw())})();

/* ---- Blobs: live sehen, Fortschritt je Stream, Fehler ---- */
var blTitleAt=0,blTab='live',blTimer=null,blBusy=false,blStreams=[],blMaps={},blTitle={},blLast=0,blKind={timeout:'Zeitüberschreitung',hash:'Hash passt nicht',missing:'Peer hat ihn nicht',busy:'Peer abgewiesen oder voll',other:'Fehler'};
function blAgo(t,now){const d=Math.max(0,(now||Math.floor(Date.now()/1000))-t);return d<5?'jetzt':d<60?'vor '+d+' s':d<3600?'vor '+Math.round(d/60)+' min':'vor '+Math.round(d/3600)+' h'}
function blShort(h){return h&&h.length>12?h.slice(0,4)+'…'+h.slice(-4):(h||'')}
function blRow(dot,main,sub,right){const r=el('div','bl-row');r.appendChild(el('i','bl-dot '+dot));const m=el('div','bl-m');m.appendChild(el('b',null,main));m.appendChild(el('i',null,sub));r.appendChild(m);const t=el('div','bl-t');t.innerHTML=right;r.appendChild(t);return r}
function blName(sd){return blTitle[sd]||blShort(sd)||'Blob'}
function blTabSet(t){blTab=t;document.querySelectorAll('#bltabs .fc').forEach(b=>b.classList.toggle('on',b.dataset.b===t));
 $('bl-live').hidden=t!=='live';$('bl-streams').hidden=t!=='streams';$('bl-fail').hidden=t!=='fail';$('bl-index').hidden=t!=='index';if(t==='index'&&window.biLoad)window.biLoad();blTick(true)}
document.querySelectorAll('#bltabs .fc').forEach(b=>b.onclick=()=>blTabSet(b.dataset.b));
function blPaintLive(j){
 const s=$('blsum');s.textContent='';
 [[j.running.length,'laufen',''],[j.ok10,'ok (10 min)',''],[j.fail10,'fehlgeschlagen',j.fail10?'bad':''],[j.peers10,'Peers','']].forEach(x=>{const d=el('span');d.appendChild(el('b',x[2],String(x[0])));d.appendChild(document.createTextNode(x[1]));s.appendChild(d)});
 $('blfn').textContent=j.failed.length?String(j.failed.length):'';
 const L=$('blev');L.textContent='';
 if(!j.running.length&&!j.events.length){L.className='sm mut';L.textContent='Noch keine Abrufe seit dem Start.';return}
 L.className='';
 j.running.forEach(r=>L.appendChild(blRow('p',blName(r.sd)+(r.num>=0?' · Blob '+(r.num+1):''),r.peer+' · lädt …','läuft')));
 j.events.slice(0,40).forEach(e=>L.appendChild(blRow(e.ok?'':'f',blName(e.sd)+(e.num>=0?' · Blob '+(e.num+1):''),e.peer+(e.ok?'':' · '+(blKind[e.kind]||'Fehler')),(e.ok?fmt(e.bytes)+'<br>':'')+(e.ms>=1000?(e.ms/1000).toFixed(1)+' s':e.ms+' ms')+'<br>'+blAgo(e.at,j.now))))}
function blPaintFail(j){
 const L=$('blfl');L.textContent='';
 if(!j.failed.length){L.className='sm mut';L.textContent='Nichts fehlgeschlagen.';return}
 L.className='';
 j.failed.forEach(f=>L.appendChild(blRow('f',blName(f.sd)+(f.num>=0?' · Blob '+(f.num+1):''),f.peer+' · '+f.tries+(f.tries===1?' Versuch':' Versuche'),'<span style="color:#c9786f">'+esc(blKind[f.kind]||'Fehler')+'</span><br>'+blAgo(f.at,j.now))))}
var blView='bar';try{const v=localStorage.getItem('blview');if(v==='heat'||v==='ranges')blView=v}catch(e){}
function blRuns(map){const r=[];for(let i=0;i<map.length;){let j=i;while(j<map.length&&map[j]===map[i])j++;r.push([map[i],i,j-i]);i=j}return r}
function blRangeText(map,ch){const out=[];blRuns(map).forEach(r=>{if(r[0]===ch)out.push(r[2]===1?String(r[1]+1):(r[1]+1)+'–'+(r[1]+r[2]))});
 return out.length>8?out.slice(0,8).join(', ')+' … (+'+(out.length-8)+')':out.join(', ')}
function blBar(map){const b=el('div','bl-bar');blRuns(map).forEach(r=>{const i=el('i',r[0]==='1'?'ok':r[0]==='p'?'wa':r[0]==='f'?'ba':'');i.style.flexGrow=r[2];if(r[0]==='p'||r[0]==='f')i.style.minWidth='3px';b.appendChild(i)});return b}
function blHeat(map){const n=map.length,cells=Math.min(60,n),g=el('div','bl-heat');g.style.gridTemplateColumns='repeat('+cells+',1fr)';
 for(let c=0;c<cells;c++){const a=Math.floor(c*n/cells),z=Math.max(a+1,Math.floor((c+1)*n/cells));let ok=0,p=0,f=0;for(let k=a;k<z;k++){const ch=map[k];if(ch==='1')ok++;else if(ch==='p')p++;else if(ch==='f')f++}
  const x=el('i');if(f)x.style.background='#c9786f';else if(p)x.style.background='#b99a5b';else if(ok)x.style.background=ok===z-a?'#4f9e86':'color-mix(in srgb,#4f9e86 '+Math.round(100*ok/(z-a))+'%,var(--bd))';g.appendChild(x)}return g}
function blRanges(map){const d=el('div','bl-rng');
 [['1','Da',''],['p','Lädt','y'],['f','Fehlgeschlagen','r'],['0','Fehlt','']].forEach(x=>{const t=blRangeText(map,x[0]);if(!t)return;const l=el('div',x[2]);const b=el('b',null,x[1]+': ');l.appendChild(b);l.appendChild(document.createTextNode('Blob '+t));d.appendChild(l)});return d}
function blVwPaint(){document.querySelectorAll('#blvw button').forEach(b=>b.classList.toggle('on',b.dataset.v===blView))}
document.querySelectorAll('#blvw button').forEach(b=>b.onclick=()=>{blView=b.dataset.v;try{localStorage.setItem('blview',blView)}catch(e){}blVwPaint();blTick(true)});
function blOpen(x,map){const done=!map.includes('0')&&!map.includes('p')&&!map.includes('f');
 if(done){play(x.sd,x.title,'',x.size,false)}else{const pc=Math.round(100*[...map].filter(c=>c==='1').length/Math.max(1,map.length));rToast('<span class="x">Noch nicht fertig:</span> '+'<code style="font:inherit;background:none;padding:0;border:0">'+esc(x.title||'Video')+'</code> ist erst zu '+pc+' % da. Mit „Ansehen“ startet die laufende Wiedergabe.')}}
async function blPaintStreams(){
 let l;try{l=await (await fetch('/api/streams')).json()}catch(e){return}
 if(!Array.isArray(l))return;l.forEach(x=>{blTitle[x.sd]=x.title||blShort(x.sd)});
 l.sort((a,b)=>(a.complete-b.complete)||String(a.title).localeCompare(String(b.title)));blStreams=l;
 const box=$('blst');if(!l.length){box.className='sm mut';box.textContent='Noch keine Streams auf dem Node.';return}
 box.className='';
 const maps={};let fetched=0;
 for(const x of l){if(x.complete)continue;if(fetched>=6)break;fetched++;try{const j=await (await fetch('/api/blobmap?sd='+x.sd)).json();if(j.ok)maps[x.sd]=j.map}catch(e){}}
 if(blTab!=='streams')return;
 box.textContent='';blVwPaint();
 l.forEach(x=>{const map=x.complete?'1'.repeat(x.total):(maps[x.sd]||blMaps[x.sd]||'0'.repeat(x.total));blMaps[x.sd]=map;
  const n=Math.max(1,map.length),have=[...map].filter(ch=>ch==='1').length,run=[...map].filter(ch=>ch==='p').length,bad=[...map].filter(ch=>ch==='f').length,miss=n-have-run-bad;
  const c=el('div','bl-st');
  const t=el('div','t');t.title=x.complete?'Video ansehen':'Noch nicht vollständig';t.appendChild(document.createTextNode(x.title||blShort(x.sd)));t.appendChild(el('span',null,' · '+fmt(x.size)));
  const pc=el('em',null,x.complete?'✓':Math.floor(100*have/n)+' %');if(x.complete)pc.style.color='#4f9e86';t.appendChild(pc);t.onclick=()=>blOpen(x,map);c.appendChild(t);
  const v=blView==='heat'?blHeat(map):blView==='ranges'?null:blBar(map);
  if(blView==='ranges'){const m=blBar(map);m.classList.add('mini');c.appendChild(m)}else{v.onclick=()=>blOpen(x,map);c.appendChild(v)}
  if(blView==='ranges'&&!x.complete)c.appendChild(blRanges(map));
  const st=el('div','sm mut');st.textContent=x.complete?'vollständig · '+x.total+' Blobs':have+' von '+n+(run?' · '+run+' lädt':'')+(bad?' · '+bad+' fehlgeschlagen':'')+(blView==='heat'?' · ein Feld = '+Math.max(1,Math.round(n/Math.min(60,n)))+' Blobs':'');if(x.complete)st.style.color='#4f9e86';c.appendChild(st);
  const a=el('div');a.style.marginTop='4px';
  if(!x.complete){const b=el('button','bl-lnk','Fehlende nachladen');b.onclick=async()=>{b.textContent='gestartet …';try{await fetch('/api/get/'+x.sd+'?watch=1',{method:'POST'})}catch(e){}setTimeout(()=>blTick(true),1500)};a.appendChild(b)}
  if(x.have>0){const b=el('button','bl-lnk g',x.complete?'Abspielen':'Ansehen');b.onclick=()=>play(x.sd,x.title,'',x.size,!x.complete);a.appendChild(b)}
  c.appendChild(a);box.appendChild(c)})}
async function blTick(force){
 if(blBusy||tabNow!=='blobs'||document.hidden)return;
 if(!force&&Date.now()-blLast<(blTab==='streams'?6000:3000))return;
 blBusy=true;blLast=Date.now();
 try{const j=await (await fetch('/api/blobs')).json();if(j&&j.ok){if(blTab!=='streams'&&Date.now()-blTitleAt>30000){blTitleAt=Date.now();try{const l=await (await fetch('/api/streams')).json();if(Array.isArray(l))l.forEach(x=>{blTitle[x.sd]=x.title||blShort(x.sd)})}catch(e){}}
  blPaintLive(j);blPaintFail(j);if(blTab==='streams')await blPaintStreams()}}catch(e){}
 blBusy=false}
$('blretry').onclick=async()=>{$('blmsg').textContent='…';try{const j=await (await fetch('/api/blobs/retry',{method:'POST'})).json();$('blmsg').textContent=j.started?j.started+' Download'+(j.started>1?'s':'')+' gestartet':'nichts zu starten'}catch(e){$('blmsg').textContent='nicht erreichbar'}setTimeout(()=>blTick(true),1500)};
$('blclear').onclick=async()=>{try{await fetch('/api/blobs/clear',{method:'POST'})}catch(e){}blTick(true)};
function blStart(){clearInterval(blTimer);blTimer=setInterval(()=>{if(tabNow!=='blobs'){clearInterval(blTimer);blTimer=null;return}blTick(false)},1500);blTick(true)}
/* ---- Teilen & Gast-Zugang ---- */
var gInfo=null;
async function gLoad(){try{gInfo=await (await fetch('/api/guest')).json()}catch(e){gInfo=null}return gInfo}
async function gPost(a){try{gInfo=await (await fetch('/api/guest/'+a,{method:'POST'})).json()}catch(e){gInfo=null}return gInfo}
const q1=t=>encodeURIComponent(t).replace(/[!'()*]/g,c=>'%'+c.charCodeAt(0).toString(16).toUpperCase());
function gLink(g,v){if(!g||!g.enabled)return'';
 let q='';if(v&&/^[0-9a-f]{96}$/.test(v.sd||'')){q='?v='+v.sd+'&t='+q1(String(v.title||'').slice(0,100))+(/^[0-9a-f]{40}$/.test(v.claim_id||'')?'&c='+v.claim_id:'')+(v.size>0?'&s='+Math.round(v.size):'')+(/^https:\/\/[^\s"'<>]{4,400}$/.test(v.thumb||'')?'&i='+q1(v.thumb):'')}
 if(GUEST)return location.origin+(window.GUEST_LINK||'/')+q;
 return(g.https?g.https:'http://'+(g.ip||location.hostname)+':'+g.port)+'/g/'+g.token+(v&&v.sid?'/'+v.sid:q)}
function copyText(t,msgEl,ok){const done=()=>{if(msgEl){msgEl.textContent=ok||'Kopiert';setTimeout(()=>{msgEl.textContent=''},2500)}};
 const fb=()=>{const i=document.createElement('textarea');i.value=t;i.style.cssText='position:fixed;opacity:0';document.body.appendChild(i);i.select();try{document.execCommand('copy')}catch(e){}i.remove();done()};
 if(navigator.clipboard&&window.isSecureContext)navigator.clipboard.writeText(t).then(done,fb);else fb()}
var shV=null;
function shPaint(){const g=gInfo;$('shoff').style.display=g&&g.enabled?'none':'';$('shon-box').style.display=g&&g.enabled?'':'none';
 if(g&&g.enabled){$('shlink').value=gLink(g,shV);{const n=!!navigator.share;document.querySelectorAll('.shb[data-sh=native]').forEach(b=>b.style.display=n?'':'none')}
  $('shnote').textContent=(g.ip?'':'Die öffentliche Adresse des Servers ist unbekannt, bitte in der Adresse oben von Hand eintragen. ')+'Der Link funktioniert, solange dein Node läuft. Wer ihn hat, kann zusehen und stöbern, mehr nicht. '+(GUEST?'':'Du kannst ihn unter Einstellungen jederzeit sperren.');
  const lb=$('shlbry');const u=shV&&shV.name&&shV.claim_id?'lbry://'+shV.name+'#'+shV.claim_id:'';lb.style.display=u?'':'none';lb.onclick=()=>copyText(u,$('shmsg'),'lbry-Adresse kopiert')}}
async function shareOpen(v){shV=v||null;if(v&&!GUEST&&/^[0-9a-f]{96}$/.test(v.sd||'')){try{const j=await (await fetch('/api/share',{method:'POST',body:JSON.stringify({sd:v.sd,title:v.title||'',thumb:v.thumb||'',claim:v.claim_id||'',size:Math.round(v.size||0)})})).json();if(j&&j.ok)v.sid=j.id}catch(e){}}$('shwho').textContent=v&&v.title?v.title:'Gast-Zugang';$('shmsg').textContent='';$('sharedlg').style.display='flex';if(GUEST)gInfo={enabled:true};else await gLoad();shPaint();shProbe()}
async function shProbe(){const g=gInfo;if(!g||!g.enabled||!g.ip||GUEST||g.https!==undefined)return;const u='https://'+g.ip.replace(/\./g,'-')+'.sslip.io';try{const c=new AbortController();const t=setTimeout(()=>c.abort(),4000);await fetch(u+'/',{mode:'no-cors',signal:c.signal,cache:'no-store'});clearTimeout(t);g.https=u}catch(e){g.https=''}shPaint()}
$('shon').onclick=async()=>{$('shon').disabled=true;await gPost('create');$('shon').disabled=false;shPaint();if(gInfo&&gInfo.enabled)gsPaint()};
document.querySelectorAll('.shb').forEach(b=>b.onclick=()=>{const u=$('shlink').value,t=(shV&&shV.title?shV.title:'Video auf LBRY')+' – '+APPN,e=encodeURIComponent,k=b.dataset.sh;
 if(!u)return;if(k==='native'||k==='sg'||k==='dc'){if(navigator.share){navigator.share({title:t,text:t,url:u}).catch(()=>{});return}copyText(t+'\n'+u,$('shmsg'),'Text kopiert, jetzt in der App einfügen');return}
 const L={wa:'https://wa.me/?text='+e(t+'\n'+u),tg:'https://t.me/share/url?url='+e(u)+'&text='+e(t),x:'https://twitter.com/intent/tweet?text='+e(t)+'&url='+e(u),fb:'https://www.facebook.com/sharer/sharer.php?u='+e(u),rd:'https://www.reddit.com/submit?url='+e(u)+'&title='+e(t),mail:'mailto:?subject='+e(t)+'&body='+e(t+'\n\n'+u),sms:'sms:?&body='+e(t+' '+u)}[k];
 if(L)window.open(L,'_blank','noopener')});
$('shcopy').onclick=()=>copyText($('shlink').value,$('shmsg'),'Link kopiert');
$('shclose').onclick=()=>{$('sharedlg').style.display='none'};
$('sharedlg').onclick=e=>{if(e.target===$('sharedlg'))$('shclose').onclick()};
$('pshare').onclick=()=>{if(playInfo)shareOpen(playInfo)};
function gsPaint(){const g=gInfo;if(!g){$('gsstate').textContent='nicht erreichbar';return}
 const on=!!g.enabled;$('gsstate').textContent=on?'Gast-Zugang ist AN (Port '+g.port+'). Teile den Link nur mit Leuten, denen du vertraust.':'Gast-Zugang ist aus.';
 $('gslink').style.display=on?'':'none';$('gslink').value=on?gLink(g,null):'';
 $('gson').style.display=on?'none':'';$('gscopy').style.display=on?'':'none';$('gsnew').style.display=on?'':'none';$('gsoff').style.display=on?'':'none';if(window.setGs)setGs()}
async function gsLoad(){await gLoad();gsPaint()}
$('gson').onclick=async()=>{await gPost('create');gsPaint()};
$('gsnew').onclick=async()=>{if(!confirm('Neuen Link erzeugen? Der alte Link funktioniert danach nicht mehr.'))return;await gPost('create');gsPaint()};
$('gsoff').onclick=async()=>{await gPost('revoke');gsPaint()};
$('gscopy').onclick=()=>copyText($('gslink').value,$('gsstate'),'Link kopiert');
/* Einladungslink: ?v=<sd>&t=<Titel>&c=<claim>&s=<Größe> öffnet gleich das Video */
function inviteOpen(){let u;try{u=new URL(location.href)}catch(e){return}
 const v=(u.searchParams.get('v')||'').toLowerCase();if(!/^[0-9a-f]{96}$/.test(v))return;
 const c=u.searchParams.get('c')||'';const sz=parseFloat(u.searchParams.get('s')||'0');
 try{history.replaceState(null,'','/')}catch(e){}
 watch({sd_hash:v,title:(u.searchParams.get('t')||'Video').slice(0,120),claim_id:/^[0-9a-f]{40}$/.test(c)?c:'',size:sz>0?sz:0,name:''},true)}
$('playclose').onclick=()=>{playMini(false);cmClose();const v=$('player');v.pause();v.removeAttribute('src');v.load();$('playbox').style.display='none'};
/* ---- LBC-Symbol vor jede Betragsanzeige ---- */
(function(){
 const RX=/\bLBC\b/,SKIP=new Set(['SCRIPT','STYLE','TEXTAREA','INPUT','OPTION','TITLE','SELECT','CODE','PRE']);
 /* Neu gebaute Symbole starten sonst bei 0 Grad, waehrend die alten schon mitten in der Drehung sind: das sah aus wie Zucken. Alle laufen daher nach derselben Uhr. */
 let ICS=[],DUR=0,DT=0;
 function sync(){if(!ICS.length)return;const L=ICS;ICS=[];const n=performance.now();if(!DUR||n-DT>3000){try{DUR=parseFloat(getComputedStyle(L[0]).animationDuration)||11}catch(e){DUR=11}DT=n}const d='-'+((n/1000)%DUR).toFixed(3)+'s';L.forEach(i=>{i.style.animationDelay=d})}
 function fix(t){
  const p=t.parentNode;if(!p||SKIP.has(p.nodeName)||(p.classList&&p.classList.contains('lbcw'))||(p.closest&&p.closest('.cmtext,.lvcl,.fdt,[translate=no]')))return;
  if(window.tr&&!(window.trNo&&t.parentNode&&t.parentNode.closest&&t.parentNode.closest(window.trNo))){const r0=window.tr(t.nodeValue);if(r0!==t.nodeValue)t.nodeValue=r0}const v=t.nodeValue;if(!RX.test(v))return;
  /*Im Handel stehen überall Beträge: dort bleibt das drehende Symbol weg (wie in der App), übersetzt wird trotzdem*/
  if(p.closest&&p.closest('#kd_card'))return;
  const f=document.createDocumentFragment(),re=/(\d[\d.,]*\s*)?\bLBC\b/g;let last=0,m;
  while((m=re.exec(v))){
   if(m.index>last)f.appendChild(document.createTextNode(v.slice(last,m.index)));
   const w=document.createElement('span');w.className='lbcw';
   if(m[1])w.appendChild(document.createTextNode(m[1]));
   const ic=document.createElement('span');ic.className='lbci';ICS.push(ic);w.appendChild(ic);w.appendChild(document.createTextNode('LBC'));f.appendChild(w);
   last=m.index+m[0].length}
  if(last<v.length)f.appendChild(document.createTextNode(v.slice(last)));
  p.replaceChild(f,t);sync()}
 function walk(n){
  if(n.nodeType===3){fix(n);return}
  if(n.nodeType!==1||SKIP.has(n.nodeName)||n.classList.contains('lbcw'))return;
  const w=document.createTreeWalker(n,NodeFilter.SHOW_TEXT),L=[];while(w.nextNode())L.push(w.currentNode);L.forEach(fix)}
 new MutationObserver(ms=>{ms.forEach(m=>{if(m.type==='characterData')fix(m.target);else m.addedNodes.forEach(walk)})})
  .observe(document.body,{childList:true,subtree:true,characterData:true});
 walk(document.body)})();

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
/* ---- Verlauf: Zurück-Taste, Adressen (#/tab) ----
   Jeder Tab und jede offene Ebene (Player, Seitenmenü, Dialoge) bekommt einen Verlaufseintrag.
   Zurück schließt zuerst die oberste Ebene, dann wechselt es den Tab; die Seite wird nie neu geladen. */
const NAVT=['abos','videos','upload','pc','medien','wallet','node','settings','kanal','subs','blobs','speicher','netz','traffic','suchen','shorts','feed','mitmachen','tab'];
const NAVOV=[
 ['cr',()=>tabNow==='upload'&&!!window.crOpen&&crOpen(),()=>crMenu()],
 ['set',()=>tabNow==='settings'&&!!window.setIs&&setIs(),()=>setHome()],
 ['play',()=>{const p=$('playbox');return !!p&&p.style.display!=='none'&&!p.classList.contains('mini')},()=>playMini(true)],
 ['side',()=>{const e=$('side');return !!e&&e.classList.contains('on')&&!document.documentElement.classList.contains('docked')},()=>sideClose()],
 ['lb',()=>!!$('lbdlg')&&!$('lbdlg').hidden,()=>lbClose()],
 ['rd',()=>!!$('rddlg')&&!$('rddlg').hidden,()=>rdClose()],
 ['bk',()=>!!$('bkdlg')&&!$('bkdlg').hidden,()=>bkClose()],
 ['pc',()=>!!$('pcdlg')&&!$('pcdlg').hidden,()=>pcClose()],
 ['f',()=>!!$('fdlg')&&!$('fdlg').hidden,()=>fClose()],
 ['tip',()=>!!$('tipdlg')&&$('tipdlg').style.display==='flex',()=>$('tdclose').click()],
 ['share',()=>!!$('sharedlg')&&$('sharedlg').style.display==='flex',()=>$('shclose').click()],
 ['sh',()=>!!$('shsheet')&&$('shsheet').classList.contains('on'),()=>shCloseSheet()],
 ['bn',()=>!!$('bellp'),()=>bellClose()]
];
const NAV={ov:[],pend:false,want:null,silent:false,ok:!!(window.history&&history.pushState)};
function navUrl(t){return '#/'+t}
function navSync(){
 if(!NAV.ok||NAV.silent||NAV.pend)return;
 try{
  const V=NAVOV.filter(o=>{try{return o[1]()}catch(e){return false}}).map(o=>o[0]);
  NAV.ov=NAV.ov.filter(k=>V.includes(k)).concat(V.filter(k=>!NAV.ov.includes(k)));
  const hs=history.state,st=hs&&typeof hs.t==='string'?hs:{t:null,d:0};
  const wt=tabNow,wd=V.length,sd=st.d|0;
  if(st.t===wt&&sd===wd)return;
  if(st.t!==wt){
   if(sd>0||st.t===null)history.replaceState({t:wt,d:wd},'',navUrl(wt));
   else for(let d=0;d<=wd;d++)history.pushState({t:wt,d:d},'',navUrl(wt));
  }else if(wd>sd){
   for(let d=sd+1;d<=wd;d++)history.pushState({t:wt,d:d},'',navUrl(wt));
  }else{
   NAV.pend=true;NAV.want=wt;history.go(wd-sd);
   setTimeout(()=>{if(NAV.pend){NAV.pend=false;navSync()}},500);
  }
 }catch(e){}
}
if(NAV.ok){
 const _showTab=showTab;
 showTab=function(n){_showTab.apply(this,arguments);navSync()};
 NAVOV.forEach(o=>{});
 const mo=new MutationObserver(()=>navSync());
 ['playbox','side','lbdlg','rddlg','bkdlg','pcdlg','fdlg','tipdlg','sharedlg','shsheet'].forEach(id=>{const e=$(id);if(e)mo.observe(e,{attributes:true,attributeFilter:['hidden','class','style']})});
 window.addEventListener('popstate',e=>{
  NAV.pend=false;
  const s=e.state,want=NAV.want;NAV.want=null;
  if(!s||typeof s.t!=='string'){try{history.replaceState({t:tabNow,d:0},'',navUrl(tabNow))}catch(x){}return}
  /* Ebene wurde geschlossen, nachdem der Tab gewechselt hat (z. B. Seitenmenü → Einstellungen): Tab behalten, neuen Eintrag anlegen */
  if(want&&want===tabNow&&s.t!==want){
   NAV.ov=[];
   try{history.replaceState({t:s.t,d:0},'',navUrl(s.t));history.pushState({t:want,d:0},'',navUrl(want))}catch(x){}
   setTimeout(navSync,0);return;
  }
  const target=s.d|0;
  while(NAV.ov.length>target){const k=NAV.ov.pop();const o=NAVOV.find(z=>z[0]===k);try{o&&o[2]()}catch(x){}}
  if(target>NAV.ov.length){try{history.replaceState({t:s.t,d:NAV.ov.length},'',navUrl(s.t))}catch(x){}}
  if(s.t!==tabNow&&NAVT.includes(s.t)&&document.querySelector('section[data-tab="'+s.t+'"]')){
   NAV.silent=true;try{_showTab(s.t);window.scrollTo(0,0)}catch(x){}NAV.silent=false;lzGo(s.t);
  }
  setTimeout(navSync,0);
 });
 /* Start: Eintrag anlegen ohne neuen Schritt. Welche Seite zuerst kommt, entscheidet start/08-bild.js */
 try{history.replaceState({t:tabNow,d:0},'',navUrl(tabNow))}catch(e){}
}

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
/* ---- Player-Extras: Geschwindigkeit, Tastatur, Doppeltippen ±10 s, Weiter-bei, Bild-in-Bild, Mediensteuerung ---- */
(function(){
 const v=$('player'),box=$('playbox');if(!v||!box)return;
 const RATES=[0.5,0.75,1,1.25,1.5,2],fmt=t=>{t=Math.max(0,Math.floor(t));const h=Math.floor(t/3600),m=Math.floor(t%3600/60),s=t%60;return(h?h+':'+String(m).padStart(2,'0'):m)+':'+String(s).padStart(2,'0')};
 let rate=parseFloat(lsGet('rate',''));if(!RATES.includes(rate))rate=1;
 const acts=box.querySelector('.pacts');
 const mkb=(id,txt,title)=>{const b=document.createElement('button');b.type='button';b.id=id;b.className='ib ibt';b.title=title;b.setAttribute('aria-label',title);b.textContent=txt;return b};
 const rb=mkb('prate',rate+'×','Geschwindigkeit');
 const applyRate=()=>{try{v.defaultPlaybackRate=rate;v.playbackRate=rate}catch(e){}rb.textContent=rate+'×'};
 rb.onclick=()=>{rate=RATES[(RATES.indexOf(rate)+1)%RATES.length];lsSet('rate',String(rate));applyRate();fx(rate+'×')};
 if(acts)acts.insertBefore(rb,acts.firstChild);
 if(document.pictureInPictureEnabled&&acts){const pb=mkb('ppip','PiP','Bild-in-Bild');pb.onclick=async()=>{try{if(document.pictureInPictureElement)await document.exitPictureInPicture();else await v.requestPictureInPicture()}catch(e){}};acts.insertBefore(pb,rb)}
 ['loadedmetadata','play'].forEach(ev=>v.addEventListener(ev,applyRate));
 /* kurze Einblendung über dem Video */
 const fxEl=document.createElement('div');fxEl.id='pfx';document.body.appendChild(fxEl);let fxT=0;
 function fx(txt,cx){const r=v.getBoundingClientRect();if(!r.width)return;const sz=84,x=cx==null?r.left+r.width/2:r.left+r.width*cx,y=r.top+r.height/2;fxEl.textContent=txt;fxEl.style.left=Math.max(4,Math.min(innerWidth-sz-4,x-sz/2))+'px';fxEl.style.top=Math.max(4,y-sz/2)+'px';fxEl.style.display='flex';requestAnimationFrame(()=>fxEl.classList.add('on'));clearTimeout(fxT);fxT=setTimeout(()=>{fxEl.classList.remove('on');setTimeout(()=>{if(!fxEl.classList.contains('on'))fxEl.style.display='none'},180)},650)}
 const seek=d=>{if(!(v.duration>0)||!isFinite(v.duration)){return}v.currentTime=Math.max(0,Math.min(v.duration-0.2,v.currentTime+d))};
 const open=()=>box.style.display!=='none'&&!!v.getAttribute('src');
 /* Tastatur */
 document.addEventListener('keydown',e=>{
  if(e.ctrlKey||e.metaKey||e.altKey||!open())return;
  const t=e.target;if(t&&(/^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName)||t.isContentEditable))return;
  if(NAV&&NAV.ov&&NAV.ov.some(k=>k!=='play'))return;
  const k=e.key;let h=true;
  if(k===' '||k==='k'||k==='K'){if(t&&/^(BUTTON|A)$/.test(t.tagName)&&k===' ')return;v.paused?v.play().catch(()=>{}):v.pause()}
  else if(k==='ArrowLeft'){seek(-5);fx('−5 s',.2)}else if(k==='ArrowRight'){seek(5);fx('+5 s',.8)}
  else if(k==='j'||k==='J'){seek(-10);fx('−10 s',.2)}else if(k==='l'||k==='L'){seek(10);fx('+10 s',.8)}
  else if(k==='ArrowUp'){v.volume=Math.min(1,v.volume+.05);fx(Math.round(v.volume*100)+' %')}else if(k==='ArrowDown'){v.volume=Math.max(0,v.volume-.05);fx(Math.round(v.volume*100)+' %')}
  else if(k==='m'||k==='M'){v.muted=!v.muted;fx(v.muted?'stumm':'Ton')}
  else if(k==='f'||k==='F'){if(document.fullscreenElement)document.exitFullscreen();else if(v.requestFullscreen)v.requestFullscreen().catch(()=>{})}
  else if(k==='>'||k==='.'&&e.shiftKey){rate=RATES[Math.min(RATES.length-1,RATES.indexOf(rate)+1)];lsSet('rate',String(rate));applyRate();fx(rate+'×')}
  else if(k==='<'||k===','&&e.shiftKey){rate=RATES[Math.max(0,RATES.indexOf(rate)-1)];lsSet('rate',String(rate));applyRate();fx(rate+'×')}
  else if(/^[0-9]$/.test(k)&&v.duration>0){v.currentTime=v.duration*(+k)/10}
  else h=false;
  if(h)e.preventDefault()});
 /* Doppeltippen: links −10 s, rechts +10 s, Mitte Pause/Start (unten bleibt die Bedienleiste frei) */
 let lt=0,lx=0;
 v.addEventListener('touchend',e=>{
  if(e.changedTouches.length!==1||!open())return;
  const tc=e.changedTouches[0],r=v.getBoundingClientRect(),x=(tc.clientX-r.left)/r.width,y=(tc.clientY-r.top)/r.height;
  if(y>.8||y<0)return;
  const n=Date.now();
  if(n-lt<320&&Math.abs(x-lx)<.3){
   e.preventDefault();lt=0;
   if(x<.34){seek(-10);fx('−10 s',.18)}else if(x>.66){seek(10);fx('+10 s',.82)}else{v.paused?v.play().catch(()=>{}):v.pause()}
  }else{lt=n;lx=x}
 },{passive:false});
 /* Weiter bei letzter Position (wie bei YouTube), mit "Von vorn" */
 const chip=document.createElement('div');chip.id='presume';const ct=document.createElement('span'),cb=document.createElement('button');cb.type='button';cb.className='alt';cb.textContent='Von vorn';chip.appendChild(ct);chip.appendChild(cb);document.body.appendChild(chip);let chipT=0;
 const chipHide=()=>{chip.style.display='none';clearTimeout(chipT)};cb.onclick=()=>{try{v.currentTime=0}catch(e){}chipHide()};
 v.addEventListener('loadedmetadata',()=>{
  chipHide();
  if(lsGet('autoresume','1')==='0'||typeof playLive!=='undefined'&&playLive||typeof playInfo==='undefined'||!playInfo)return;
  if(v.currentTime>1)return;
  const sm=seenMap[playInfo.sd];if(!sm||seenState(playInfo.sd)!=='part'||!(v.duration>0)||sm.p>=v.duration*.9)return;
  try{v.currentTime=Math.max(0,sm.p-3)}catch(e){return}
  ct.textContent='Weiter bei '+fmt(sm.p);const r=v.getBoundingClientRect();chip.style.left=Math.max(8,r.left+10)+'px';chip.style.top=Math.max(8,r.top+10)+'px';chip.style.display='flex';chipT=setTimeout(chipHide,7000)});
 v.addEventListener('emptied',chipHide);
 /* Mediensteuerung (Sperrbildschirm, Kopfhörertasten, Benachrichtigung) */
 if('mediaSession' in navigator){
  const ms=navigator.mediaSession,set=(a,f)=>{try{ms.setActionHandler(a,f)}catch(e){}};
  set('play',()=>v.play().catch(()=>{}));set('pause',()=>v.pause());
  set('seekbackward',d=>seek(-((d&&d.seekOffset)||10)));set('seekforward',d=>seek((d&&d.seekOffset)||10));
  set('seekto',d=>{if(d&&typeof d.seekTime==='number'){try{v.currentTime=d.seekTime}catch(e){}}});
  /* AUTOPIP-V1: Beim Verlassen von Tab/App Bild-in-Bild öffnen (Chrome ab 134 am PC; abschaltbar in den Einstellungen) */
  set('enterpictureinpicture',async()=>{if(lsGet('autopip','1')==='0'||v.paused||v.ended||document.pictureInPictureElement)return;try{await v.requestPictureInPicture()}catch(e){}});
  const meta=()=>{try{if(!playInfo)return;let m={};try{m=(typeof metaMap!=='undefined'&&metaMap[playInfo.sd])||{}}catch(e){}const th=m.th&&thumbSrc(m.th);ms.metadata=new MediaMetadata({title:playInfo.title||m.t||'',artist:m.ch||'LBRY Oxide',artwork:th?[{src:location.origin+th,sizes:'512x512',type:'image/jpeg'}]:[]})}catch(e){}};
  v.addEventListener('loadedmetadata',meta);v.addEventListener('play',meta);
  let pw=0;v.addEventListener('timeupdate',()=>{const n=Date.now();if(n-pw<1000)return;pw=n;try{if(v.duration>0&&isFinite(v.duration))ms.setPositionState({duration:v.duration,playbackRate:v.playbackRate||1,position:Math.min(v.currentTime,v.duration)})}catch(e){}});
  v.addEventListener('playing',()=>{try{ms.playbackState='playing'}catch(e){}});v.addEventListener('pause',()=>{try{ms.playbackState='paused'}catch(e){}})}
})();

/* ---- Langfristig sichern: Schild am Player, Reiter „Gesichert“ in der Bibliothek, ganze Kanäle. Der Node dazu: pins.rs ---- */
const PNS='<svg class="pns" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3l7 3v5.5c0 4.4-3 7.8-7 9.5-4-1.7-7-5.1-7-9.5V6z"/><path class="hk" d="M8.8 12.2l2.3 2.3 4.2-4.6"/></svg>';
let pnT=0,pnLT=0,pnMeta=0,pnCT=0,pnChans=new Set(),pnInfo={};
const pnOk=h=>/^[0-9a-f]{96}$/.test(h||'');
/*heute, 14:20*/
function pnWhen(t){const d=new Date(t*1000),n=new Date(),day=x=>new Date(x.getFullYear(),x.getMonth(),x.getDate()).getTime(),k=Math.round((day(d)-day(n))/864e5),w={'-1':'gestern',0:'heute',1:'morgen'}[k];
 return(w?T0(w):d.toLocaleDateString(LOC))+', '+d.toLocaleTimeString(LOC,{hour:'2-digit',minute:'2-digit'})}
async function pnCall(p,body){let j;try{j=await (await fetch('/api/pins/'+p,{method:'POST',body:body?JSON.stringify(body):undefined})).json()}catch(e){j={error:'nicht erreichbar'}}if(!j.ok)rToast('<span class="x">'+esc(T0(j.error||'Fehler'))+'</span>');return!!j.ok}
/*In der Liste der Bibliothek sofort zeigen, die nächste Antwort des Nodes bestätigt es*/
function pnMark(l,on){const s=new Set(l);(allStreams||[]).forEach(x=>{if(s.has(x.sd))x.pin=on});libSig=libExSig='';if(!GUEST)showStreams();if(playInfo&&s.has(playInfo.sd))pnLoad();pnList()}
async function pnAdd(l,size){const sz=Object.fromEntries((allStreams||[]).map(x=>[x.sd,x.size])),pi=playInfo||{};
 try{metaPush(l)}catch(e){}
 const items=l.map(sd=>{const m=metaMap[sd]||{},p=pi.sd===sd?pi:{},c=p.chan||{};return{sd,size:sz[sd]||size||p.size||0,claim:m.id||p.claim_id||'',cid:m.cid||c.id||'',ch:m.ch||c.name||'',title:m.t||p.title||'',rt:m.rt||0}});
 if(!await pnCall('add',{items}))return false;if(window.tmpKeep)l.forEach(tmpKeep);pnMark(l,true);return true}
async function pnDel(sd){if(!confirm(T0('Nicht mehr sichern?')+'\n'+T0('Das Video bleibt liegen. Es gilt dann wieder als normales Video und kann bei vollem Speicher gelöscht werden.')))return;if(await pnCall('del?sd='+sd))pnMark([sd],false)}
/*Fünf Punkte und ein Satz: So viele andere haben es. Bis einer ist es selten*/
function pnOthers(p){const n=p.others,w=el('div','pnoth'+(n>=0&&n<2?' low':''));if(n>=0){const d=el('span','pndots');for(let i=0;i<5;i++)d.appendChild(el('i',i<n?'on':''));w.appendChild(d)}
 w.appendChild(document.createTextNode(n<0?T0(cur&&!cur.dht_contacts?'Das LBRY-Netz ist gerade nicht erreichbar':'Zählt gerade, wer es noch hat'):n===0?T0('Im LBRY-Netz nur bei dir'):n+' '+T0(n===1?'anderer Node hat es auch':'andere Nodes haben es auch')));return w}
/*Warum es gerade nicht weitergeht*/
function pnWhy(p,wait,now){return wait==='space'?T0('Dafür reicht der Platz gerade nicht. Erhöhe das Speicher-Limit oder lösche etwas, dann lädt der Node von selbst weiter.'):wait==='wifi'?T0('Lädt von selbst weiter, sobald du WLAN hast.'):wait==='off'?T0('Dein Node ist ausgeschaltet. Er lädt weiter, sobald er wieder läuft.'):p&&p.tries&&p.next>now?T0('Ein Teil ist gerade nirgends zu finden. Nächster Versuch:')+' '+pnWhen(p.next):''}
function pnBar(p){const b=el('div','pnbar'),i=el('i');i.style.width=(p.total?100*p.have/p.total:0)+'%';b.appendChild(i);return b}
const pnPart=p=>p.total?Math.floor(100*p.have/p.total)+' %':T0('wird gesucht');

/* Player: Schild in der Knopfreihe, Karte darunter */
async function pnLoad(){clearTimeout(pnT);const sd=playInfo&&playInfo.sd,b=$('ppin'),c=$('ppinc'),on=()=>!!playInfo&&playInfo.sd===sd&&$('playbox').style.display!=='none';
 if(GUEST||!pnOk(sd)||!on()){b.style.display='none';c.hidden=true;return}
 if(b._sd!==sd){b._sd=sd;pnCard({sd,pin:false})}b.style.display='';let j=null;try{j=await (await fetch('/api/pins/one?sd='+sd)).json()}catch(e){}
 if(!on()||playInfo.sd!==sd)return;if(j&&j.ok)pnCard(j);if(j&&j.pin)pnT=setTimeout(pnLoad,!j.done?2000:j.others<0?5000:60000)}
function pnCard(j){const b=$('ppin'),c=$('ppinc'),sg=JSON.stringify([j,0].map((x,i)=>i?LANG:Object.assign({},x,{now:0})));if(c._sg===sg)return;c._sg=sg;
 const t=T0(j.pin?'Langfristig gesichert':'Langfristig sichern');b.title=t;b.setAttribute('aria-label',t);b.setAttribute('aria-pressed',!!j.pin);b.classList.toggle('on',!!j.pin);b.classList.toggle('run',!!j.pin&&!j.done);
 c.hidden=!j.pin;c.textContent='';if(!j.pin)return;
 const top=el('div','pntop'),tx=el('div'),why=pnWhy(j,j.wait,j.now);top.innerHTML=PNS;tx.appendChild(el('b',null,T0(j.done?'Langfristig gesichert':'Wird gesichert')));
 tx.appendChild(el('div','pnsub',j.done?T0('Liegt ganz bei dir')+' ('+fmt(j.size)+') '+T0('und wird nie von selbst gelöscht.'):why||pnPart(j)+(j.size?' · '+fmt(j.size):'')));
 if(!j.done&&why&&j.total)tx.appendChild(el('div','pnsub',pnPart(j)));
 if(j.chan&&j.ch){const d=el('div','pnsub',T0('Gesichert mit dem Kanal')+' ');const s=el('span',null,'@'+j.ch);s.translate=false;d.appendChild(s);tx.appendChild(d)}
 top.appendChild(tx);c.appendChild(top);if(!j.done)c.appendChild(pnBar(j));
 c.appendChild(pnOthers(j));const f=el('div','pnfoot');f.appendChild(el('span',null,!j.done?'':j.checked?T0('Zuletzt geprüft')+': '+pnWhen(j.checked):''));const x=el('button','pnx',T0('Aufheben'));x.type='button';x.onclick=()=>pnDel(j.sd);f.appendChild(x);c.appendChild(f)}
$('ppin').innerHTML=PNS;$('ppin').onclick=async()=>{const b=$('ppin'),sd=playInfo&&playInfo.sd;if(!pnOk(sd))return;if(b.classList.contains('on')){$('ppinc').scrollIntoView({block:'center',behavior:'smooth'});return}b.disabled=true;await pnAdd([sd]);b.disabled=false};
{const op=window.play;window.play=function(){const r=op.apply(this,arguments);setTimeout(pnLoad,0);return r}}

/* Bibliothek: Reiter „Gesichert“. Oben die Zahlen, darunter die ganze Liste. Sie lädt beim Scrollen nach. */
const PNP=60,pnV={sort:'rare',f:'',ch:'',art:''};let pnL=null,pnSeq=0;try{pnV.sort=localStorage.getItem('pn:sort')||'rare'}catch(e){}
const pnQ=()=>$('q').value.trim(),pnKey=()=>JSON.stringify([pnV,pnQ()]);
const pnGet=async(off,n)=>(await fetch('/api/pins/list?'+new URLSearchParams({off,n,q:pnQ(),sort:pnV.sort,f:pnV.f,ch:pnV.ch,art:pnV.art}))).json();
/*Das Gerüst bleibt stehen, damit Auswahlfelder beim Auffrischen nicht zuklappen*/
function pnFrame(box){if(box._ui&&box._lang===LANG)return box._ui;box.textContent='';box._lang=LANG;const u=box._ui={};['top','chips','bar','hits','list','foot','chans'].forEach(k=>box.appendChild(u[k]=el('div')));
 u.top.className='pntopb';u.chips.className='fchips';u.bar.className='pnflt';u.hits.className='pnhead';u.list.className=u.chans.className='pnlist';
 const S=(k,o)=>{const s=el('select');s.setAttribute('aria-label',T0({sort:'Sortieren',ch:'Kanal',art:'Art'}[k]));o.forEach(([v,t])=>{const x=el('option',null,t);x.value=v;s.appendChild(x)});s.value=pnV[k];s.onchange=()=>{pnV[k]=s.value;if(k==='sort')try{localStorage.setItem('pn:sort',s.value)}catch(e){}pnList()};u.bar.appendChild(s);return s};
 S('sort',[['rare',T0('Seltenste zuerst')],['new',T0('Neueste zuerst')],['added',T0('Zuletzt gesichert')],['big',T0('Größte zuerst')],['name',T0('Nach Titel')]]);
 u.ch=S('ch',[['',T0('Alle Kanäle')]]);u.ch.translate=false;S('art',[['',T0('Alle Arten')],['video',T0('Videos')],['image',T0('Fotos')],['audio',T0('Audio')],['doc',T0('Bücher & Dokumente')],['other',T0('Software & Sonstiges')]]);
 if(window.IntersectionObserver)new IntersectionObserver(e=>{if(e.some(x=>x.isIntersecting))pnMore()},{rootMargin:'800px'}).observe(u.foot);return u}
async function pnList(){clearTimeout(pnLT);const box=$('libpn');if(!box||GUEST||libTab!=='pn'||tabNow!=='videos'||document.hidden)return;
 const key=pnKey(),me=++pnSeq,neu=!pnL||pnL.key!==key;let h=null,l=null;
 try{[h,l]=await Promise.all([fetch('/api/pins?n=0').then(r=>r.json()),pnV.f==='chans'?null:pnGet(0,PNP)])}catch(e){}
 if(me!==pnSeq)return;if(!h||!h.ok||l&&!l.ok){if(!box.childElementCount)box.appendChild(el('div','sm mut',T0('nicht erreichbar')));pnLT=setTimeout(pnList,8000);return}
 if(!box._ui||box._lang!==LANG)pnL=null;
 const u=pnFrame(box);pnChans=new Set(h.channels.map(c=>c.id));pnHead(u,h);if(pnAll!==h.all){pnAll=h.all;libExtra()}
 if(!pnL||pnL.key!==key||neu){u.list.textContent='';pnL={key,rows:new Map(),off:0,end:false,again:false,busy:false}}
 if(l){pnNames(u,l.chans);await pnPage(u,l,0)}if(me!==pnSeq)return;
 u.hits.hidden=!l||!(pnQ()||pnV.f||pnV.ch||pnV.art);if(l&&!u.hits.hidden)u.hits.innerHTML='<span><b>'+nf(l.count)+'</b> '+T0(l.count===1?'Eintrag':'Einträge')+' · <b>'+fmt(l.bytes)+'</b></span>';
 /*Titel und Bilder, die der Node selbst dazugelegt hat (ganze Kanäle)*/
 if(l&&Date.now()-pnMeta>60000&&l.items.some(p=>!metaMap[p.sd])){pnMeta=Date.now();metaPull().then(()=>pnList())}
 clearTimeout(pnLT);pnLT=setTimeout(pnList,h.open&&!h.wait?4000:l&&l.items.some(p=>p.others<0&&!p.kept)||h.channels.some(c=>!c.looked)?6000:30000);pnMore()}
/*Eine Seite eintragen. Was schon dasteht, wird nur ersetzt, wenn sich etwas geändert hat*/
async function pnPage(u,j,off){const L=pnL;
 if(!off&&L.rows.size>PNP&&j.count<L.count){/*Es ist etwas weggefallen: so weit neu holen, wie schon geladen war*/const want=L.rows.size,a=[...j.items];while(a.length<Math.min(want,j.count)){let k=null;try{k=await pnGet(a.length,200)}catch(e){}if(L!==pnL)return;if(!k||!k.ok||!k.items.length)break;a.push(...k.items)}
  const s=new Set(a.map(p=>p.sd));L.rows.forEach((r,sd)=>{if(!s.has(sd)){r.d.remove();L.rows.delete(sd)}})}
 const few=!off&&L.rows.size<=PNP,s=few&&new Set(j.items.map(p=>p.sd));if(few)L.rows.forEach((r,sd)=>{if(!s.has(sd)){r.d.remove();L.rows.delete(sd)}});
 let at=few?u.list.firstChild:null;const first=u.list.firstChild;
 j.items.forEach(p=>{const sg=JSON.stringify([p,pnWhy(p,j.wait,j.now),metaMap[p.sd]?1:0,thumbs,cur&&!cur.dht_contacts].map((x,i)=>i?x:Object.assign({},x,{asked:0,checked:0})));let r=L.rows.get(p.sd);
  if(!r||r.sg!==sg){const d=pnRow(p,j);if(r){if(at===r.d)at=d;r.d.replaceWith(d)}else if(!few)u.list.insertBefore(d,off?null:first);L.rows.set(p.sd,r={d,sg})}
  if(few){if(at===r.d)at=at.nextSibling;else u.list.insertBefore(r.d,at)}});
 L.count=j.count;if(off||few)L.off=Math.max(L.off,off+j.items.length);if(L.rows.size<j.count&&L.end){L.end=false;L.again=false}
 if(L.off>=j.count){if(L.rows.size<j.count&&!L.again){L.again=true;L.off=0}else L.end=true}
 pnFoot(u)}
function pnFoot(u){const L=pnL;u.foot.textContent='';if(pnV.f==='chans')return;if(!L.end)u.foot.appendChild(el('div','sm mut',T0('lade …')));else if(!L.count&&(pnQ()||pnV.f||pnV.ch||pnV.art))u.foot.appendChild(el('div','sm mut',T0('Nichts gefunden.')));else if(L.count)u.foot.appendChild(el('div','pnnote',T0('Gezählt sind Nodes, die sich im LBRY-Netz melden. Server wie die von Odysee fehlen.')))}
async function pnMore(){const L=pnL,u=($('libpn')||{})._ui;if(!L||!u||L.busy||L.end||pnV.f==='chans'||libTab!=='pn'||tabNow!=='videos'||L.key!==pnKey())return;
 if(u.foot.getBoundingClientRect().top>innerHeight+900)return;L.busy=true;let j=null;try{j=await pnGet(L.off,PNP)}catch(e){}L.busy=false;if(L!==pnL||!j||!j.ok)return;
 if(!j.items.length)L.off=j.count;await pnPage(u,j,Math.max(L.off,1));requestAnimationFrame(pnMore)}
function pnHead(u,j){const sg=JSON.stringify([Object.assign({},j,{now:0,loading:0}),pnV.f]);if(u.sg===sg)return;u.sg=sg;const b=x=>'<b>'+x+'</b>',t=u.top;t.textContent='';
 if(!j.all&&!j.channels.length){const e=el('div','pnempty');e.innerHTML=PNS;e.appendChild(el('div','sm mut',T0('Tippe bei einem Video auf das Schild, dann behält dein Node es dauerhaft: Er löscht es nie von selbst, prüft es regelmäßig und zeigt dir, wie viele andere es noch haben.')));t.appendChild(e)}
 else{const a=el('div','pnsum');a.innerHTML=b(nf(j.all))+' '+T0(j.all===1?'Eintrag':'Einträge')+' · '+b(fmt(j.all_bytes));t.appendChild(a);
  if(j.count)t.appendChild(el('div','pnsub',T0('In den letzten 30 Tagen ganz geprüft')+': '+nf(j.checked)+' '+T0('von')+' '+nf(j.count)));
  if(j.kept)t.appendChild(el('div','pnsub',T0('Dazu von „Seltenes sichern“ geholt')+': '+nf(j.kept)));
  if(j.open){const w=el('div','pnsub');w.innerHTML=T0('Noch zu laden')+': '+b(nf(j.open))+' · '+b(fmt(j.open_bytes));t.appendChild(w);const y=pnWhy(null,j.wait,j.now);if(y)t.appendChild(el('div','pnwhy',y))}}
 const r=el('div','pnact');if(!j.viewer){const x=el('button','pnadd');x.type='button';x.innerHTML=PNS;x.appendChild(el('span',null,T0('Ganzen Kanal sichern')));x.onclick=pnPick;r.appendChild(x)}
 if(j.all){const x=el('button','alt',T0('Liste herunterladen'));x.type='button';x.onclick=()=>{const a=el('a');a.href='/api/pins.csv';a.download='lbry-gesichert-'+new Date().toISOString().slice(0,10)+'.csv';document.body.appendChild(a);a.click();a.remove()};r.appendChild(x)}
 if(!j.viewer){const f=el('input'),x=el('button','alt',T0('Liste einlesen'));f.type='file';f.accept='.csv,text/csv,text/plain';f.id='pnfile';f.hidden=true;f.onchange=()=>{const z=f.files[0];f.value='';if(z)pnRead(z)};x.type='button';x.onclick=()=>f.click();r.append(x,f)}t.appendChild(r);
 const c=u.chips;c.textContent='';[['','Alle',j.all],['only','Nur bei dir',j.only],['rare','Selten',j.rare],['open','Noch zu laden',j.open],['broken','Wird repariert',j.broken],['chans','Kanäle',j.channels.length]].forEach(([f,n,k])=>{if(f&&!k&&pnV.f!==f)return;const x=el('button','fc'+(pnV.f===f?' on':''),T0(n));x.type='button';x.appendChild(el('small',null,nf(k)));if(f==='rare')x.title=T0('Höchstens ein anderer Node hat es noch');x.onclick=()=>{pnV.f=f;u.sg='';pnList()};c.appendChild(x)});c.hidden=c.childElementCount<2;
 const ch=pnV.f==='chans';u.bar.hidden=ch||j.all<4;u.list.hidden=ch;u.chans.hidden=!ch;u.chans.textContent='';if(ch){u.foot.textContent='';j.channels.forEach(x=>u.chans.appendChild(pnChanRow(x,j.now)))}}
/*Kanäle zum Auswählen, die meisten Einträge zuerst*/
function pnNames(u,l){const sg=JSON.stringify(l);if(u.ch._sg===sg||document.activeElement===u.ch)return;u.ch._sg=sg;while(u.ch.options.length>1)u.ch.remove(1);
 l.forEach(c=>{const o=el('option',null,c.n+' ('+nf(c.k)+')');o.value=c.n;u.ch.appendChild(o)});if(pnV.ch&&!l.some(c=>c.n===pnV.ch)){pnV.ch='';setTimeout(pnList,0)}u.ch.value=pnV.ch}
/*Bestandsliste lesen: Hash -> Größe, Titel, Kanal und Kennungen. Halb Geladenes zählt nur mit, wenn `halb` gesetzt ist*/
function bestandsListe(t,halb){const R=csvRows(t),H=(R[0]||[]).map(x=>x.trim().toLowerCase()),at=k=>H.indexOf(k),sd=at('sd_hash');if(sd<0)throw new Error('Das ist keine Bestandsliste. Es fehlt die Spalte sd_hash.');
 const co=at('complete'),m=new Map(),g=(r,k)=>{const i=at(k);return i<0?'':(r[i]||'').trim()};
 R.slice(1).forEach(r=>{if(!halb&&co>=0&&g(r,'complete')==='0')return;const h=(r[sd]||'').trim().toLowerCase();if(/^[0-9a-f]{96}$/.test(h)&&!m.has(h))m.set(h,{h,size:+g(r,'size_bytes')||0,title:g(r,'title'),ch:g(r,'channel'),claim:g(r,'claim_id'),cid:g(r,'channel_id'),rt:+g(r,'release_time')||0})});return m}
/*Eine Liste einlesen: erst zeigen, was dazukäme, dann sichern. Gelöscht wird dafür nie etwas*/
async function pnRead(file){let l,have;try{l=bestandsListe(await file.text(),true);have=bestandsListe(await (await fetch('/api/pins.csv')).text(),true)}catch(e){rToast('<span class="x">'+esc(T0(e.message||'Die Liste ließ sich nicht lesen'))+'</span>');return}
 const neu=[...l.values()].filter(x=>!have.has(x.h)),here=new Set((allStreams||[]).filter(x=>x.complete).map(x=>x.sd)),sum=a=>a.reduce((p,x)=>p+x.size,0),need=sum(neu.filter(x=>!here.has(x.h))),free=cur?Math.max(0,cur.limit_bytes-cur.used_bytes):0;
 const box=pnSheet(),t=el('div','pntext'),sz=el('div','pnsz'),row=(a,b)=>{const d=el('div');d.append(el('span',null,a),el('b',null,b));sz.appendChild(d)};box.appendChild(el('div','lmt',T0('Liste einlesen')));
 row(T0('In der Liste'),nf(l.size)+' · '+fmt(sum([...l.values()])));row(T0('Schon gesichert'),nf(l.size-neu.length));row(T0('Kommt dazu'),nf(neu.length));if(neu.length)row(T0('Davon zu laden'),fmt(need));if(cur&&neu.length)row(T0('Frei bis zum Speicher-Limit'),fmt(free));
 t.appendChild(sz);if(neu.length){if(cur&&need>free)t.appendChild(el('div','pnwhy',T0('Alles passt gerade nicht. Der Node beginnt mit dem Neuesten, lädt, solange Platz ist, und löscht dafür nichts anderes.')));t.appendChild(el('div','pnsub',T0('Nimm nur Listen von Leuten, denen du vertraust: Du bist dafür verantwortlich, was dein Gerät verbreitet.')))}box.appendChild(t);
 if(neu.length){const go=pnItem(PNS,T0('Liste sichern'),async()=>{go.disabled=true;let n=0;for(let i=0;i<neu.length;i+=500){let j=null;try{j=await (await fetch('/api/pins/add',{method:'POST',body:JSON.stringify({list:true,items:neu.slice(i,i+500).map(x=>({sd:x.h,size:x.size,claim:x.claim,cid:x.cid,ch:x.ch,title:x.title,rt:x.rt}))})})).json()}catch(e){j={error:'nicht erreichbar'}}
   if(!j.ok){rToast('<span class="x">'+esc(T0(j.error||'Fehler'))+'</span>');break}n+=j.added}lsClose();if(n)rToast('<span class="x">✓</span> '+T0('Neu gesichert')+': '+nf(n));loadStreams();pnList()});box.appendChild(go)}
 box.appendChild(pnItem(PNB,T0(neu.length?'Abbrechen':'Schließen'),lsClose))}
{let t=0;$('q').addEventListener('input',()=>{if(libTab!=='pn')return;clearTimeout(t);t=setTimeout(pnList,250)})}
function pnRow(p,j){const s=(allStreams||[]).find(x=>x.sd===p.sd)||{},m=metaMap[p.sd]||{},file=s.title||'',type=ftype(file||m.t),title=m.t||p.title||file||('Stream '+p.sd.slice(0,8));
 const d=el('div','pnrow'),th=el('div','pnth');th.appendChild(el('div','ph',(type!=='video'&&fext(file)||[...title.trim()][0]||'?').toUpperCase()));const poster=()=>lazyPoster(th,p.sd,p.done?type:'');
 if(thumbs&&m.th&&thumbSrc(m.th)){const i=new Image();i.alt='';i.decoding='async';i.onload=()=>{th._done=true;const h=th.querySelector('.ph');if(h)h.remove();th.insertBefore(i,th.firstChild)};i.onerror=poster;i.src=thumbSrc(m.th)}else poster();
 const tx=el('div','pntx'),ch=cleanName(m.ch||p.ch);tx.appendChild(el('div','tt',title));const sub=el('div','pnsub');if(ch){const c=el('span',null,'@'+ch);c.translate=false;sub.append(c,' · ')}sub.append(fmt(p.size)+(p.done?'':' · '+pnPart(p)));tx.appendChild(sub);
 if(p.kept)tx.appendChild(el('div','pnsub',T0('Von „Seltenes sichern“ geholt')));else if(p.done)tx.appendChild(pnOthers(p));else{const y=j.wait?'':pnWhy(p,'',j.now);if(y)tx.appendChild(el('div','pnsub',y));tx.appendChild(pnBar(p))}
 const open=()=>p.done&&file?libOpenItem({sd:p.sd,title:file,size:p.size},title,Object.assign({id:p.claim},m)):play(p.sd,title,m.id||p.claim,p.size,!p.done);d.onclick=open;
 const k=el('button','dots','⋯');k.type='button';k.title=T0('Mehr');k.setAttribute('aria-label',T0('Mehr'));k.onclick=e=>{e.stopPropagation();openMenu(k,[[T0('Abspielen'),open],p.kept?[T0('Langfristig sichern'),async()=>{if(await pnCall('add',{items:[{sd:p.sd,size:p.size,title:p.title,ch:p.ch}]}))pnMark([p.sd],true)}]:[T0('Nicht mehr sichern'),()=>pnDel(p.sd)],[T0('Löschen'),()=>delStreams([p.sd],title),'d']])};
 d.append(th,tx,k);return d}
function pnChanRow(c,now){const d=el('div','pnrow'),tx=el('div','pntx'),nm=c.name||c.id.slice(0,8),open=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(c.id,0,nm)};d.appendChild(avatar(nm,'av',c.id));tx.appendChild(el('div','tt',nm));
 tx.appendChild(el('div','pnsub',!c.looked&&c.wait>now?T0('Der Suchserver antwortet nicht'):!c.looked&&!c.count?T0('wird durchgesehen …'):nf(c.have)+' '+T0('von')+' '+nf(c.count)+' · '+fmt(c.have_bytes)+(c.have<c.count?' '+T0('von')+' '+fmt(c.bytes):'')));if(c.have<c.count)tx.appendChild(pnBar({have:c.have_bytes,total:c.bytes}));d.onclick=open;
 const k=el('button','dots','⋯');k.type='button';k.title=T0('Mehr');k.setAttribute('aria-label',T0('Mehr'));k.onclick=e=>{e.stopPropagation();openMenu(k,[[T0('Kanal öffnen'),open],[T0('Nicht mehr sichern'),()=>pnChanDel(c.id)]])};d.append(tx,k);return d}

/* Ganze Kanäle */
/*Welche es sind, höchstens alle `max` ms neu gefragt. true: Es hat sich etwas geändert*/
async function pnChanLoad(max){if(max&&Date.now()-pnCT<max)return false;pnCT=Date.now();try{const j=await (await fetch('/api/pins?n=0')).json(),o=[...pnChans].join();if(j.ok){pnChans=new Set(j.channels.map(c=>c.id));pnInfo=Object.fromEntries(j.channels.map(c=>[c.id,c]))}return[...pnChans].join()!==o}catch(e){return false}}
async function pnChanDel(id){if(!confirm(T0('Den Kanal nicht mehr sichern?')+'\n'+T0('Die Videos bleiben liegen, gelten dann aber wieder als normale Videos. Einzeln Gesichertes bleibt gesichert.'))||!await pnCall('channel/del?id='+id))return false;pnChans.delete(id);libSig=libExSig='';loadStreams();pnList();return true}
function pnSheet(){lsClose();const m=el('div','lmenu');m.id='lmenu';const bg=el('div','lmbg');bg.onclick=lsClose;const box=el('div','lmbox');m.append(bg,box);document.body.appendChild(m);return box}
function pnItem(svg,t,fn){const b=el('button','lmi');b.type='button';b.innerHTML=svg;b.appendChild(el('span',null,t));b.onclick=fn;return b}
const PNB='<svg viewBox="0 0 24 24"><path d="M15 6l-6 6 6 6"/></svg>';
/*Auswahl: gefolgte Kanäle und solche aus der Bibliothek*/
async function pnPick(){const box=pnSheet(),l=new Map();(subList||[]).forEach(s=>l.set(s.id,cleanName(s.name)||s.id.slice(0,8)));libChanStats().forEach(c=>{if(c.id&&!l.has(c.id))l.set(c.id,c.n)});pnChans.forEach(id=>l.delete(id));
 box.appendChild(el('div','lmt',T0('Welchen Kanal sichern?')));if(!l.size)box.appendChild(el('div','pntext',T0('Folge zuerst einem Kanal oder lade ein Video von ihm. Auf jeder Kanalseite geht es auch direkt über das Menü mit den drei Punkten.')));
 const at={};[...l].sort((a,b)=>a[1].localeCompare(b[1])).forEach(([id,n])=>{const b=el('button','lmi');b.type='button';b.appendChild(avatar(n,'av',id));const t=el('span','pntx');t.appendChild(el('span','tt',n));at[id]=el('small','pnsub');t.appendChild(at[id]);b.appendChild(t);b.onclick=()=>pnChan(id,n);box.appendChild(b)});
 box.appendChild(pnItem(PNB,T0('Schließen'),lsClose));
 const ids=[...l.keys()];for(let i=0;i<ids.length;i+=100){try{const j=await (await fetch('/api/chansize?ids='+ids.slice(i,i+100).join(','))).json();for(const id in j.sizes||{}){const s=j.sizes[id];if(s.cnt&&at[id])at[id].textContent=nf(s.cnt)+' '+T0(s.cnt===1?'Eintrag':'Einträge')+' · '+fmt(s.bytes)}}catch(e){}}}
/*Vorher zeigen, wie viel Platz es braucht*/
function pnChan(id,name,done){const box=pnSheet(),nm=cleanName(name)||name;box.appendChild(el('div','lmt',T0('Ganzen Kanal sichern')));const t=el('div','pntext'),h=el('b',null,'@'+nm);h.translate=false;t.appendChild(h);
 t.appendChild(el('div',null,T0('Dein Node lädt alles aus diesem Kanal, auch was neu dazukommt. Er löscht es nie von selbst und prüft es regelmäßig.')));const sz=el('div','pnsz',T0('wird gezählt …')),w=el('div','pnwhy');w.hidden=true;t.append(sz,w);box.appendChild(t);
 const go=pnItem(PNS,T0('Kanal sichern'),async()=>{go.disabled=true;if(await pnCall('channel/add?id='+id+'&name='+encodeURIComponent(nm))){pnChans.add(id);lsClose();rToast('<span class="x">✓</span> '+T0('Der Kanal wird gesichert. Du findest ihn in der Bibliothek unter „Gesichert“.'));if(done)done();pnList()}else go.disabled=false});box.append(go,pnItem(PNB,T0('Abbrechen'),lsClose));
 (async function ask(){let s=null;try{s=((await (await fetch('/api/chansize?ids='+id+'&want=1')).json()).sizes||{})[id]}catch(e){}if(!sz.isConnected)return;
  const p=s&&(s.cnt?s:s.part);if(p&&p.cnt){const need=Math.max(0,p.bytes-(p.local||0)),free=cur?Math.max(0,cur.limit_bytes-cur.used_bytes):0,row=(a,b)=>{const d=el('div');d.append(el('span',null,a),el('b',null,b));sz.appendChild(d)};sz.textContent='';
   row(T0('Kanal'),(s.cnt?'':'≥ ')+nf(p.cnt)+' '+T0(p.cnt===1?'Eintrag':'Einträge')+', '+fmt(p.bytes));if(p.local)row(T0('Schon auf deinem Node'),fmt(p.local));if(cur)row(T0('Frei bis zum Speicher-Limit'),fmt(free));
   w.hidden=!cur||need<=free;w.textContent=T0('Alles passt gerade nicht. Der Node beginnt mit dem Neuesten, lädt, solange Platz ist, und löscht dafür nichts anderes.')}
  if(!s||!s.cnt)setTimeout(ask,3000)})()}

{const st=window.showTab;window.showTab=function(n){const r=st.apply(this,arguments);if(tabNow==='videos'){pnList();libFill()}return r}}
document.addEventListener('visibilitychange',()=>{if(!document.hidden){pnList();pnLoad()}});
/* ---- App-Installation (PWA): Service Worker und Installieren-Knopf ---- */
(function(){
 let ev=null;const card=$('pwacard'),go=$('pwago');
 const standalone=()=>{try{return matchMedia('(display-mode: standalone)').matches||navigator.standalone===true}catch(e){return false}};
 if('serviceWorker' in navigator&&window.isSecureContext&&!standalone()){try{navigator.serviceWorker.register('/sw.js').catch(()=>{})}catch(e){}}
 window.addEventListener('beforeinstallprompt',e=>{e.preventDefault();ev=e;if(card&&!GUEST)card.style.display=''});
 window.addEventListener('appinstalled',()=>{ev=null;if(card)card.style.display='none'});
 if(go)go.onclick=async()=>{if(!ev)return;try{ev.prompt();await ev.userChoice}catch(e){}ev=null;if(card)card.style.display='none'};
})();

/*Anonym-Modus (Tor): Karte in den Einstellungen und Warnleiste, wenn er an ist.*/
(function(){
 let st=null;
 const tt=x=>(typeof T0==='function'?T0(x):x);
 function bar(){let b=document.getElementById('an_bar');
  if(!st||!st.on){if(b)b.remove();return}
  if(!b){b=document.createElement('div');b.id='an_bar';b.style.cssText='position:fixed;left:0;right:0;bottom:0;z-index:99999;padding:6px 10px;font-size:12px;text-align:center;color:#fff;cursor:pointer';b.onclick=()=>{try{showTab('settings')}catch(e){}};document.body.appendChild(b)}
  if(st.proxy_ok){b.style.background='#5b3a8c';b.textContent='🧅 '+tt('Anonym-Modus an: alle Verbindungen laufen über')+' '+st.socks}
  else{b.style.background='#b3261e';b.textContent='⚠ '+tt('Anonym-Modus: Tor-Proxy nicht erreichbar. Es geht nichts ins Netz.')+' ('+st.socks+')'}}
 function card(){const box=document.getElementById('an_body');if(!box||!st)return;box.textContent='';
  const el=(t,tx,c)=>{const e=document.createElement(t);if(tx!=null)e.textContent=tx;if(c)e.className=c;return e};
  box.appendChild(el('div',tt('Alle ausgehenden Verbindungen laufen über Tor (SOCKS5). Geht der Proxy nicht, geht gar nichts raus. Es gibt keinen Rückfall auf eine direkte Verbindung.')));
  const s=el('div',null);s.style.cssText='margin:8px 0;font-weight:600';
  s.textContent=st.on?(st.proxy_ok?'🧅 '+tt('An. Proxy erreichbar')+' ('+st.socks+')':'⚠ '+tt('An. Proxy nicht erreichbar')+' ('+st.socks+'): '+st.proxy_err):tt('Aus');box.appendChild(s);
  if(st.restart){const r=el('div','⟳ '+tt('Änderung wirkt nach einem Neustart des Nodes.'));r.style.color='#b3261e';box.appendChild(r)}
  const row=el('div');row.style.cssText='display:flex;gap:8px;align-items:center;flex-wrap:wrap;margin:8px 0';
  const lb=el('label',null,'sm');lb.style.cssText='display:flex;gap:6px;align-items:center';const cb=document.createElement('input');cb.type='checkbox';cb.checked=!!st.want;lb.appendChild(cb);lb.appendChild(document.createTextNode(tt('Anonym-Modus')));row.appendChild(lb);
  const inp=document.createElement('input');inp.value=st.socks;inp.size=18;inp.setAttribute('aria-label','SOCKS5');inp.style.cssText='padding:8px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';row.appendChild(inp);
  const go=el('button',tt('Speichern'));const m=el('span',null,'sm mut');row.appendChild(go);row.appendChild(m);box.appendChild(row);
  go.onclick=async()=>{m.textContent='…';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({anon_socks:inp.value.trim(),anon_mode:cb.checked?'1':'0'})})).json();m.textContent=j.ok?tt('gespeichert'):(j.error||'Fehler');load()}catch(e){m.textContent='Fehler'}};
  const d=el('details');d.appendChild(el('summary',tt('Was geschützt ist, und was nicht')));
  const ul=el('ul',null,'sm');ul.style.cssText='margin:6px 0 0 18px';
  ['✔ '+tt('Verbindungen zu Hubs, Peers, Reflektoren und Webseiten gehen über Tor. Namen löst Tor auf (kein DNS-Leck).'),
   '✔ '+tt('Aus: DHT, Portfreigabe (UPnP), Feed, Brücke, Marktankündigungen, Handel (KDF), Seeding und eingehende Verbindungen.'),
   '✘ '+tt('Tor selbst ist nicht dabei: Du musst Tor starten (zum Beispiel das Tor Expert Bundle oder den Tor Browser, dann ist der Port 9050 oder 9150).'),
   '✘ '+tt('Alles auf der Blockchain ist öffentlich (Veröffentlichungen, Zahlungen, Likes mit LBC).'),
   '✘ '+tt('Der Betreiber des Tor-Ausgangs sieht unverschlüsselten Verkehr (zum Beispiel Hub-Abfragen). Wer beide Enden beobachtet, kann Zeiten abgleichen.'),
   '✘ '+tt('Spuren auf diesem Gerät bleiben (Browser-Speicher, Verlauf, Weiterschauen).'),
   '⚠ '+tt('Ohne DHT gibt es weniger Quellen: geladen wird nur von Hubs und Reflektoren. Es kann sein, dass nicht jedes Video lädt.'),
   '⚠ '+tt('Am besten schützt ein System, das nur über Tor ins Netz kommt. Getestet nur mit einem lokalen Test-Proxy, nicht mit echtem Tor.')].forEach(x=>ul.appendChild(el('li',x)));
  d.appendChild(ul);box.appendChild(d)}
 async function load(){try{st=await (await fetch('/api/anon')).json()}catch(e){return}bar();card()}
 load();setInterval(()=>{if(st&&st.on)load()},15000);window.anonLoad=load;
})();
/*Schriftart: pro Gerät (localStorage), gilt für die ganze Oberfläche über die CSS-Variable --ff.*/
(function(){
const ST={inter:'InterUI,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif',system:'system-ui,-apple-system,"Segoe UI",Roboto,sans-serif',serif:'Georgia,"Times New Roman",serif',oxanium:'OxaniumUI,InterUI,system-ui,sans-serif',mono:'ui-monospace,SFMono-Regular,Menlo,Consolas,monospace'};
function apply(k){const h=document.documentElement;if(k&&ST[k]){h.style.setProperty('--ff',ST[k]);h.dataset.ff=k}else{h.style.removeProperty('--ff');delete h.dataset.ff}}
let k='';try{k=localStorage.getItem('ui:ff')||''}catch(e){}
apply(k);
const sel=document.getElementById('set_ff');
if(sel){sel.value=ST[k]?k:'';sel.addEventListener('change',()=>{const v=sel.value;try{if(v)localStorage.setItem('ui:ff',v);else localStorage.removeItem('ui:ff')}catch(e){}apply(v)})}
})();
/* ---- Startbild: merkt sich, wie die Startseite aussieht. Beim nächsten Öffnen steht dieses Bild sofort da (start/06-s1.js und 08-bild.js) ---- */
(function(){if(GUEST)return;
 const r=document.documentElement;let t=0;
 function save(){clearTimeout(t);t=0;try{
  if(r.classList.contains('boot')||document.querySelector('#who .chmenu'))return;
  const m=feedMode||'disc',g=$({abos:'feed',disc:'discgrid',resume:'resgrid'}[m]),l=[...g.children].filter(e=>!e.classList.contains('skel')).slice(0,innerWidth<700?4:8);
  if(!modeInit||(!l.length&&m!=='resume'))return;
  localStorage.setItem('boot',JSON.stringify({u:UIV,l:LANG,t:r.dataset.theme,lo:loOn(),hs:r.style.cssText,ph:r.classList.contains('phone'),
   m:m,o:disc.order,n:$('whoami').textContent,h:$('hello').innerHTML,c:$('chips').innerHTML,k:$('trk').innerHTML,g:l.map(e=>e.outerHTML).join('')}))}catch(e){try{localStorage.removeItem('boot')}catch(x){}}}
 window.bootSave=()=>{clearTimeout(t);t=setTimeout(save,1200)};
 addEventListener('pagehide',save);document.addEventListener('visibilitychange',()=>{if(document.hidden)save()});
 setTimeout(save,5000);
 /*Alles geladen: die gemerkte Ansicht gleich mit Leben füllen, nicht erst nach der Antwort zu den Abos*/
 document.addEventListener('DOMContentLoaded',()=>{if(tabNow==='abos'&&feedMode&&!modeInit){modeInit=true;setFeedMode(feedMode,false)}})})();
