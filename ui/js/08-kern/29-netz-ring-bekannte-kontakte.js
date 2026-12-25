/* ---- Netz-Ring: bekannte Kontakte auf dem ID-Kreis, Suchpfade als Lichtstrahl, Auslieferungen als Welle ---- */
/* Farben für Ring, Globus und Blob-Flug: a = Hauptfarbe, h = heller Ton (Kontakte), d = dunkler Ton, g0/g1 = Grund. Gesetzt von colApply() */
const RCOL={a:'111,184,168',b:'111,184,168',h:'170,250,240',d:'60,130,140',g0:'14,40,52',g1:'5,14,22',bl:'111,184,168',k:''};
const RG={self:0,nodes:[],net:null,traces:[],seen:{},anims:[],waves:[],blobs:[],tr:[],tseen:new Set(),tin:0,tout:0,lastBlobs:null,open:false,ok:false,geo:false,gstate:0,me:null,g:[]};
function ringAng(p){return (p-RG.self)*Math.PI*2-Math.PI/2}
function ringPt(p,R,cx,cy){const a=ringAng(p);return [cx+Math.cos(a)*R,cy+Math.sin(a)*R]}
async function ringPoll(){if(GUEST||document.hidden)return;
 try{const j=await (await fetch('/api/ring')).json();if(!j.ok)return;RG.ok=true;RG.self=j.self;RG.nodes=j.nodes||[];RG.net=j.netsize;RG.geo=!!j.geo;RG.gstate=j.geo_state||0;RG.me=j.me||null;RG.g=j.gnodes||[];
  {const nowp=performance.now();let ti=0,to=0;(j.traffic||[]).forEach(q=>{const id=Math.round((Date.now()-q[3])/25)+':'+q[0]+':'+q[1]+':'+q[2];if(q[2])ti++;else to++;if(RG.tseen.has(id)||q[3]>1600)return;RG.tseen.add(id);RG.tr.push({t0:nowp-q[3],ll:[q[0],q[1]],dir:q[2]});RV.log([q[0],q[1]],q[2]?'in':'out');if(RG.tr.length>140)RG.tr.shift()});RG.tin=ti;RG.tout=to;if(RG.tseen.size>1500)RG.tseen=new Set()}
  (j.traces||[]).slice().reverse().forEach(t=>{const id=Math.round((Date.now()-t.ago_ms)/50);if(RG.seen[id])return;RG.seen[id]=1;
   if(Date.now()-(Date.now()-t.ago_ms)>20000&&RG.anims.length===0&&Object.keys(RG.seen).length>1)return;RG.anims.push({t0:performance.now(),g:t.ghops||[],hops:t.hops,key:t.key,value:t.value,ago:t.ago_ms})});
  RG.traces=j.traces||[];
  if(Object.keys(RG.seen).length>200)RG.seen={};
  if(RG.open)ringInfo()}catch(e){}}
function ringWave(){RG.waves.push({t0:performance.now()})}
function ringReg(){const el=$('ringreg');if(!el)return;const cnt=(arr,f)=>{const m={};arr.forEach(q=>{const k=regOf(f(q)[0],f(q)[1]);m[k]=(m[k]||0)+1});return Object.entries(m).sort((a,b)=>b[1]-a[1]).map(x=>x[0]+' '+x[1]).join(' · ')};
 let t='';if(RG.g&&RG.g.length)t+='Deine Kontakte nach Region: '+cnt(RG.g,q=>q);const bl=(RG.blobs||[]).filter(b=>b.ll);if(bl.length)t+=(t?'\n':'')+'Blobs der letzten Videos kamen aus: '+cnt(bl,b=>b.ll);if(RG.tin||RG.tout)t+=(t?'\n':'')+'Live (20 s): '+RG.tin+' Anfragen an dich (blau), '+RG.tout+' von dir (orange)';el.style.whiteSpace='pre-line';el.textContent=t}
function ringInfo(){ringReg();RV.chips();if(RV.sel)RV.upd();else if(!RG.sel&&$('ringsel'))$('ringsel').textContent=RV.hint[RV.view()]||'';const t=RG.traces[0];$('rings').textContent=(RG.net?'ca. '+nf(RG.net)+' aktive Nodes im Netz (geschätzt), ':'')+RG.nodes.length+' davon kennt dein Node direkt.'+(RG.geo&&RV.view()!=='ring'?' Orte auf ca. 25 km gerundet, keine IPs. IP-Ortung: DB-IP.com (CC BY 4.0).':(RG.gstate===1?' Ortsdaten werden geladen …':''))+(t?' Letzte Suche: '+t.hops.length+' Schritte, vor '+Math.max(1,Math.round(t.ago_ms/1000))+' s.':'')}
