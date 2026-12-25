/* ---- Datenverkehr: Summen, Tage/Monate/Jahre, offene Verbindungen, Peers (Einstellungen) ---- */
(function(){
 if(GUEST)return;const box=$('trf');if(!box)return;
 const T=x=>window.tr?window.tr(x):x;
 let mode=lsGet('trmode','days'),data=null,last=0,busy=false;
 const KIND={in:'Eingehend',out:'Wir laden',web:'Browser'};
 const dur=s=>s<60?s+' s':s<3600?Math.floor(s/60)+' min':s<86400?Math.floor(s/3600)+' h '+Math.floor(s%3600/60)+' min':Math.floor(s/86400)+' d';
 const c=(tag,cls,txt)=>{const e=document.createElement(tag);if(cls)e.className=cls;if(txt!=null)e.textContent=txt;return e};
 const sum=t=>(t.tx||0)+(t.rx||0)+(t.web||0);
 const trow=(cells,head)=>{const r=c('tr');cells.forEach(x=>{const d=c(head?'th':'td');if(x&&x.nodeType)d.appendChild(x);else d.textContent=x==null?'':String(x);r.appendChild(d)});return r};
 const tbl=(heads,rows)=>{const t=c('table');const h=c('thead');h.appendChild(trow(heads.map(T),true));t.appendChild(h);const b=c('tbody');rows.forEach(r=>b.appendChild(r));t.appendChild(b);const w=c('div','trscroll');w.appendChild(t);return w};
 const tile=(label,t,extra)=>{const d=c('div','trt');d.appendChild(c('span','sm mut',T(label)));d.appendChild(c('b',null,fmt(sum(t))));d.appendChild(c('span','sm mut','↑ '+fmt(t.tx||0)+' · ↓ '+fmt(t.rx||0)+' · '+T('Web')+' '+fmt(t.web||0)));if(extra)d.appendChild(c('span','sm mut',extra));return d};
 const bar=(v,max)=>{const b=c('div','trbar'),i=c('i');i.style.width=(max>0?Math.max(2,Math.round(100*v/max)):0)+'%';b.appendChild(i);return b};
 const hours=d=>{
  const NS='http://www.w3.org/2000/svg',W=480,H=78,mid=H/2,hi=Math.floor(d.now/3600),n=48;
  const map={};(d.hours||[]).forEach(h=>map[h[0]]=h);
  let max=1;for(let k=0;k<n;k++){const h=map[hi-n+1+k];if(h)max=Math.max(max,h[1],h[2])}
  const svg=document.createElementNS(NS,'svg');svg.setAttribute('viewBox','0 0 '+W+' '+H);svg.setAttribute('class','trh');svg.setAttribute('preserveAspectRatio','none');
  const bw=W/n;
  const ln=document.createElementNS(NS,'line');ln.setAttribute('x1',0);ln.setAttribute('x2',W);ln.setAttribute('y1',mid);ln.setAttribute('y2',mid);ln.setAttribute('stroke','currentColor');ln.setAttribute('opacity','.25');svg.appendChild(ln);
  for(let k=0;k<n;k++){const h=map[hi-n+1+k];if(!h)continue;
   [[h[1],-1,'var(--ac)'],[h[2],1,'var(--ac2)']].forEach(([v,dir,col])=>{if(!v)return;const hh=Math.max(1,(mid-3)*v/max),r=document.createElementNS(NS,'rect');r.setAttribute('x',k*bw+1);r.setAttribute('width',Math.max(1,bw-2));r.setAttribute('height',hh);r.setAttribute('y',dir<0?mid-hh:mid);r.setAttribute('fill',col);svg.appendChild(r)})}
  return svg};
 /* Ausgeliefert (Blobs an andere Nodes): Stunden, Tage, Monate, aus dem dauerhaften Verlauf des Nodes */
 let sMode=lsGet('srvmode','d'),sData={},sAt={};
 const sNeed=()=>sMode==='h'?{res:'h',n:72}:{res:'d',n:800};
 async function sLoad(force){const q=sNeed(),key=q.res;if(!force&&sAt[key]&&Date.now()-sAt[key]<20000)return;sAt[key]=Date.now();try{sData[key]=await (await fetch('/api/served?res='+q.res+'&n='+q.n)).json()}catch(e){}if(tabNow==='traffic'&&data)paint()}
 function servedBox(){
  const det=c('details');det.open=true;det.id='srvbox';const key=sMode==='h'?'h':'d',j=sData[key];
  const tot=j&&j.total?j.total:[0,0,0,0,0];
  det.appendChild(c('summary','sm',T('Ausgeliefert an andere Nodes')+(j?': '+tot[0].toLocaleString()+' Blobs · '+fmt(tot[1])+' '+T('seit')+' '+(j.since?new Date(j.since*1000).toLocaleDateString():'–'):'')));
  const seg=c('div','trseg');[['h','Stunden'],['d','Tage'],['m','Monate']].forEach(([k,l])=>{const b=c('button',sMode===k?'on':'alt',T(l));b.type='button';b.onclick=()=>{sMode=k;lsSet('srvmode',k);sLoad(true);paint()};seg.appendChild(b)});det.appendChild(seg);
  if(!j||!j.ok){det.appendChild(c('div','sm mut',T('lade …')));if(!sAt[key])sLoad(true);return det}
  /* Zeilen je Zeitraum, leere Zeiträume mit 0 auffüllen */
  const map={};j.rows.forEach(r=>map[r[0]]=r);
  const rows=[];const now=j.now;
  if(sMode==='h'){const h0=Math.floor(now/3600)*3600;for(let k=0;k<72;k++){const t0=h0-k*3600;rows.push(map[t0]||[t0,0,0,0,0,0])}}
  else if(sMode==='d'){const d0=Math.floor(now/86400)*86400;for(let k=0;k<60;k++){const t0=d0-k*86400;rows.push(map[t0]||[t0,0,0,0,0,0])}}
  else{const mm={};j.rows.forEach(r=>{const dt=new Date(r[0]*1000),k=dt.getUTCFullYear()+'-'+String(dt.getUTCMonth()+1).padStart(2,'0');const e=mm[k]||(mm[k]=[k,0,0,0,0,0]);for(let i=1;i<6;i++)e[i]+=r[i]});Object.keys(mm).sort().reverse().forEach(k=>rows.push(mm[k]))}
  /* Säulen: Blobs je Zeitraum, älteste links */
  const NS='http://www.w3.org/2000/svg',N=sMode==='m'?Math.min(rows.length,24):sMode==='d'?30:48,use=rows.slice(0,N).reverse();let mx=1;use.forEach(r=>mx=Math.max(mx,r[1]));
  const svg=document.createElementNS(NS,'svg');svg.setAttribute('viewBox','0 0 480 70');svg.setAttribute('class','trh');svg.setAttribute('preserveAspectRatio','none');
  const bw=480/Math.max(1,use.length);use.forEach((r,i)=>{const hh=r[1]?Math.max(2,66*r[1]/mx):1,e=document.createElementNS(NS,'rect');e.setAttribute('x',i*bw+1);e.setAttribute('width',Math.max(1,bw-2));e.setAttribute('height',hh);e.setAttribute('y',69-hh);e.setAttribute('fill',r[1]?'var(--ac)':'currentColor');e.setAttribute('opacity',r[1]?'1':'.2');const tt=document.createElementNS(NS,'title');tt.textContent=r[1]+' Blobs · '+fmt(r[2]);e.appendChild(tt);svg.appendChild(e)});
  det.appendChild(svg);
  det.appendChild(c('div','sm mut',T(sMode==='h'?'Blobs je Stunde, rechts = jetzt':sMode==='d'?'Blobs je Tag, rechts = heute':'Blobs je Monat, rechts = dieser Monat')));
  const lab=r=>{const dt=new Date(r[0]*1000);return sMode==='h'?dt.toLocaleString([], {day:'2-digit',month:'2-digit',hour:'2-digit',minute:'2-digit'}):sMode==='d'?dt.toLocaleDateString([], {day:'2-digit',month:'2-digit',year:'2-digit',timeZone:'UTC'}):String(r[0])};
  det.appendChild(tbl([sMode==='h'?'Stunde':sMode==='d'?'Tag (UTC)':'Monat (UTC)','Blobs','Menge','Peers','Scanner','fehlt'],rows.map(r=>trow([lab(r),r[1],fmt(r[2]),r[3],r[4],r[5]]))));
  det.appendChild(c('div','sm mut',T('Peers = echte Verbindungen mit Anfrage, Scanner = Verbindungen ohne Anfrage, fehlt = als nicht vorhanden gemeldet. Der Verlauf wird dauerhaft gespeichert (Datei served.tsv, bis zu 800 Tage).')));
  return det}

 function paint(){
  const d=data;if(!d||!d.ok){box.textContent=T('keine Daten');return}
  const y=String(new Date(d.now*1000).getUTCFullYear()),yr=(d.years||[]).find(r=>r[0]===y),yt=yr?{tx:yr[1],rx:yr[2],web:yr[3]}:{};
  const keep=box.querySelector('details')?[...box.querySelectorAll('details')].map(x=>x.open):null;
  box.textContent='';
  /* Jetzt: Durchschnitt der letzten 10 s, pro Sekunde */
  const rt=d.rate||{},mb=v=>(v*8/1e6).toFixed(v*8>=1e7?0:1)+' Mbit/s';
  const live=c('div','trg');live.style.gridTemplateColumns='repeat(3,1fr)';live.style.gap='6px';live.style.margin='2px 0 8px';
  [['↑',rt.tx,'gesendet'],['↓',rt.rx,'geladen'],['Web',rt.web,'Browser']].forEach(([a,v,l])=>{const t=c('div','trt');t.style.padding='6px 10px';t.appendChild(c('span','sm mut',a+' '+T(l)));const bb=c('b',null,fmt(v||0)+'/s');bb.style.fontSize='15px';bb.style.margin='0';t.appendChild(bb);t.appendChild(c('span','sm mut',mb(v||0)));live.appendChild(t)});
  box.appendChild(c('div','sm mut',T('Jetzt')+' ('+T('Durchschnitt der letzten 10 Sekunden')+')'));box.appendChild(live);
  const per=[['Heute',d.today],['Dieser Monat',d.month],['Dieses Jahr',yt],['Gesamt',d.total]];
  const pt=tbl(['Zeitraum','↑','↓','Web','Summe'],per.map(([l,x])=>{const r=trow([T(l),fmt(x.tx||0),fmt(x.rx||0),fmt(x.web||0),fmt(sum(x))]);r.lastChild.style.fontWeight='700';return r}));pt.style.maxHeight='none';box.appendChild(pt);
  box.appendChild(c('div','sm mut','↑ '+T('gesendet an andere Nodes')+' · ↓ '+T('von anderen Nodes geladen')+' · '+T('Web')+' = '+T('an Browser und Gäste ausgeliefert')+' · '+T('seit')+' '+new Date(d.since*1000).toLocaleDateString()));
  /* Zeitraum */
  const seg=c('div','trseg');[['days','Pro Tag'],['months','Pro Monat'],['years','Pro Jahr']].forEach(([k,l])=>{const b=c('button',mode===k?'on':'alt',T(l));b.type='button';b.onclick=()=>{mode=k;lsSet('trmode',k);paint()};seg.appendChild(b)});box.appendChild(seg);
  const list=(d[mode]||[]).slice().reverse();let max=0;list.forEach(r=>max=Math.max(max,r[1]+r[2]+r[3]));
  box.appendChild(tbl([mode==='days'?'Tag (UTC)':mode==='months'?'Monat (UTC)':'Jahr (UTC)','↑','↓','Web',''],list.map(r=>trow([r[0],fmt(r[1]),fmt(r[2]),fmt(r[3]),bar(r[1]+r[2]+r[3],max)]))));
  /* Stunden */
  box.appendChild(c('div','sm mut',T('Letzte 48 Stunden')+' (↑ '+T('oben')+', ↓ '+T('unten')+')'));box.appendChild(hours(d));
  /* Ausgeliefert: dauerhafter Verlauf */
  box.appendChild(servedBox());
  /* Verbindungen */
  const cn=d.conns||[],cnt=k=>cn.filter(x=>x.k===k).length;
  const dc=c('details');dc.open=true;dc.appendChild(c('summary','sm',T('Offene Verbindungen')+': '+cn.length+' ('+T('Eingehend')+' '+cnt('in')+' · '+T('Wir laden')+' '+cnt('out')+' · '+T('Browser')+' '+cnt('web')+')'));
  dc.appendChild(cn.length?tbl(['Art','Adresse','Dauer','↑','↓'],cn.map(x=>trow([T(KIND[x.k]||x.k),x.a,dur(x.age),fmt(x.tx),fmt(x.rx)]))):c('div','sm mut',T('keine offen')));
  box.appendChild(dc);
  /* Peers */
  const dp=c('details');dp.appendChild(c('summary','sm',T('Peers')+' ('+d.peer_n+', '+T('die größten 50')+')'));
  dp.appendChild(tbl(['Adresse','↑ gesendet','↓ geladen','Blobs ↑/↓','zuletzt'],(d.peers||[]).map(p=>trow([p.ip,fmt(p.tx),fmt(p.rx),p.tb+' / '+p.rb,dur(Math.max(0,d.now-p.last))]))));
  box.appendChild(dp);
  if(keep)[...box.querySelectorAll('details')].forEach((x,i)=>{if(keep[i]!==undefined)x.open=keep[i]});
  box.appendChild(c('div','sm mut',T('Gezählt werden Blob-Nutzdaten. Tage und Monate nach UTC. DHT, Wallet-Server und Protokollköpfe sind nicht eingerechnet. Die Werte bleiben über Neustarts erhalten (Datei traffic.dat).')))}
 async function load(){if(busy)return;busy=true;try{const r=await fetch('/api/traffic');data=await r.json();last=Date.now();paint();sLoad(false)}catch(e){if(!data)box.textContent=T('nicht erreichbar')}busy=false}
 window.trafficLoad=load;
 setInterval(()=>{if(document.hidden||tabNow!=='traffic')return;if(Date.now()-last>2000)load()},1500);
})();

