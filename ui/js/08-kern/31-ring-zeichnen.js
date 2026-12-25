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

