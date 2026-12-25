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

