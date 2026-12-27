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
