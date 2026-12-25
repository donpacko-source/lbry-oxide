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
