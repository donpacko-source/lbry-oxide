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

