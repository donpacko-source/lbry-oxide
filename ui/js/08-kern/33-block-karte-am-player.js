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

