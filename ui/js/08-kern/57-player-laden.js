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
