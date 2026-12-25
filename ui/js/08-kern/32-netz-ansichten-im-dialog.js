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

