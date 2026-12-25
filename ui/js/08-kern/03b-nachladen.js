/*Große Bereiche (Handel, Studio) erst beim Öffnen laden. teil(gruppe) lädt einmal, ein Fehlversuch darf wiederholt werden*/
const TEILE={},UIV=(document.querySelector('meta[name=ui-v]')||{}).content||'';
/*Adresse eines Teils mit der Kennung dieser Seite. Ist die Seite älter als der Node, lädt sie sich einmal neu (lazy_script in ui.rs)*/
const teilUrl=g=>{let f=0;try{f=Date.now()-(+sessionStorage.getItem('ui_neu')||0)<60000}catch(e){}return'/ui/'+g+'.js?v='+encodeURIComponent(UIV)+(f?'&f=1':'')};
/*Der Node wurde aktualisiert, während die Seite offen war: Hinweis mit Knopf*/
setInterval(()=>{try{if(!UIV||!cur||!cur.uiv||cur.uiv===UIV||document.getElementById('uineu'))return;const b=document.createElement('div');b.id='uineu';b.style.cssText='position:fixed;left:12px;right:12px;bottom:calc(76px + env(safe-area-inset-bottom));z-index:9998;margin:auto;max-width:460px;display:flex;gap:12px;align-items:center;justify-content:space-between;padding:12px 14px;border-radius:14px;background:var(--card);border:1px solid var(--bd);box-shadow:0 6px 24px rgba(0,0,0,.35)';const t=document.createElement('span');t.className='sm';t.textContent=T0('Der Node wurde aktualisiert.');const n=document.createElement('button');n.type='button';n.textContent=T0('Neu laden');n.onclick=()=>location.reload();b.append(t,n);document.body.appendChild(b)}catch(e){}},5000);
window.teil=g=>TEILE[g]=TEILE[g]||new Promise((ok,no)=>{const s=document.createElement('script');s.src=teilUrl(g);s.onload=()=>ok();s.onerror=()=>{delete TEILE[g];s.remove();const t='Dieser Bereich ließ sich nicht laden. Ist der Node erreichbar?';try{rToast('<span class="x">'+(window.tr?window.tr(t):t)+'</span>')}catch(e){}no(new Error(t))};document.head.appendChild(s)});
/*Welche Gruppen ein Bereich braucht (in dieser Reihenfolge). Beim ersten Öffnen werden sie geladen, dann läuft showTab noch einmal*/
const LZT={upload:['creator','studio'],node:['netz'],netz:['netz'],speicher:['netz'],traffic:['netz'],blobs:['netz']},LZD={};
function lzGo(n){const g=GUEST?null:LZT[n];if(!g||LZD[g[0]])return;const s=document.querySelector('section[data-tab='+n+']');LZD[g[0]]=1;
 /*Der Creator-Bereich sortiert seine Karten erst selbst: bis dahin nicht zeigen*/
 let wait=null;const tm=[];if(n==='upload'&&s){s.style.visibility='hidden';
  tm.push(setTimeout(()=>{wait=document.createElement('div');wait.className='sm mut';wait.id='lzwait';wait.style.cssText='padding:40px 16px;text-align:center';wait.textContent=T0('Der Bereich wird geladen')+' …';s.before(wait);const f=()=>{if(wait&&wait.isConnected){wait.hidden=tabNow!==n;tm.push(setTimeout(f,300))}};f()},700));
  tm.push(setTimeout(()=>{if(!wait)return;wait.textContent=T0('Die Verbindung zum Node ist gerade langsam.')+' ';const b=document.createElement('button');b.className='alt';b.type='button';b.textContent=T0('Seite neu laden');b.onclick=()=>location.reload();wait.appendChild(b)},12000))}
 g.reduce((p,x)=>p.then(()=>teil(x)),Promise.resolve()).then(()=>{if(LZT[tabNow]&&LZT[tabNow][0]===g[0])window.showTab(tabNow)}).catch(()=>{delete LZD[g[0]]}).then(()=>{tm.forEach(clearTimeout);if(wait)wait.remove();if(s)s.style.visibility=''})}
/*Die Creator-Teile in Ruhe vorab holen: Danach öffnet der Bereich ohne neue Anfrage*/
if(!GUEST)addEventListener('load',()=>setTimeout(()=>{['creator','studio'].reduce((p,g)=>p.then(()=>TEILE[g]?0:fetch(teilUrl(g),{priority:'low'}).then(r=>r.text())),Promise.resolve()).catch(()=>{})},6000));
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
