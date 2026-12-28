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
