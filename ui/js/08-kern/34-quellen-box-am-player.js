/* ---- Quellen-Box am Player: woher die Blöcke kommen (lokal, feste Server, DHT-Peers) und wie schnell je Peer ---- */
(function(){const pb=$('playbox'),box=$('psrc');if(!pb||!box)return;let open=lsGet('srcopen','0')==='1',curSd='',data=null;
 const fm=b=>b>=1e6?(b/1e6).toFixed(1)+' MB/s':b>=1e3?Math.round(b/1e3)+' kB/s':'0 kB/s',fs=b=>b>=1e6?(b/1e6).toFixed(1)+' MB':Math.round(b/1e3)+' kB';
 function paint(){box.textContent='';const d=data;if(!d||!d.ok||!d.total){box.hidden=true;return}
  const fx=d.peers.filter(p=>p.kind==='fixed'),dh=d.peers.filter(p=>p.kind==='dht'),di=d.peers.filter(p=>p.kind==='direct'),cdi=0,sum=a=>a.reduce((x,p)=>x+p.ok,0),T=d.total,cl=d.local,cd=sum(dh),cf=sum(fx);cdi=sum(di);
  if(!cl&&!cd&&!cf&&!cdi){box.hidden=true;return}box.hidden=false;
  const live=d.peers.filter(p=>p.age<=6&&p.last>0).reduce((x,p)=>x+p.last,0),bits=[];
  if(cl)bits.push(T0('lokal')+' '+Math.round(cl/T*100)+' %');if(di.length)bits.push(T0('direkt')+' '+di.length);if(dh.length)bits.push('DHT '+dh.length+' '+T0(dh.length===1?'Peer':'Peers'));if(fx.length)bits.push(T0('Feste Server')+' '+fx.length);if(live>0)bits.push(fm(live));
  const hd=el('button','srch',T0('Quelle')+': '+bits.join(' · ')+'  '+(open?'▾':'▸'));hd.type='button';hd.setAttribute('aria-expanded',open?'true':'false');
  hd.onclick=()=>{open=!open;lsSet('srcopen',open?'1':'0');paint()};box.appendChild(hd);
  if(!open)return;
  const bar=el('div','srcbar'),seg=(n,c)=>{if(n>0){const i=el('i');i.style.width=(n/T*100)+'%';i.style.background=c;bar.appendChild(i)}};seg(cl,'#8aa0b8');seg(cdi,'#c06ae0');seg(cd,'#1e9e8c');seg(cf,'#e0a040');box.appendChild(bar);
  const lg=el('div','sm');lg.style.cssText='display:flex;gap:12px;flex-wrap:wrap;margin-bottom:4px';
  [[cl,'#8aa0b8',T0('lokal')],[cdi,'#c06ae0',T0('direkt')],[cd,'#1e9e8c','DHT'],[cf,'#e0a040',T0('Feste Server')]].forEach(z=>{if(z[0]>0){const x=el('span');const dt=el('i','srcdot');dt.style.cssText='display:inline-block;width:9px;height:9px;border-radius:50%;margin-right:4px;background:'+z[1];x.appendChild(dt);x.appendChild(document.createTextNode(z[2]+' '+z[0]));lg.appendChild(x)}});box.appendChild(lg);
  d.peers.forEach(p=>{const r=el('div','srcrow'),dt=el('span','srcdot');dt.style.background='hsl('+p.hue+' 62% 55%)';r.appendChild(dt);
   const nm=el('span',null,p.peer+' · '+(p.kind==='fixed'?T0('fester Server'):p.kind==='direct'?T0('direkt (iroh)'):'DHT'));r.appendChild(nm);
   const live=p.age<=6&&p.last>0;
   const rt=el('span','r',p.ok+' '+T0('Blöcke')+' · '+fs(p.bytes)+' · Ø '+fm(p.avg)+(live?' · '+T0('jetzt')+' '+fm(p.last):'')+(p.fail?' · '+p.fail+' '+T0('Fehler'):''));r.appendChild(rt);box.appendChild(r)});
  const nt=el('div','sm mut',T0('Seit dem Start des Nodes. Peer-Adressen sind gekürzt. Der Hub liefert nur den Katalog, keine Video-Daten.'));nt.style.cssText='font-size:11.5px;opacity:.75;margin-top:6px';box.appendChild(nt)}
 async function tick(){if(document.hidden||pb.style.display==='none')return;const sd=playInfo&&playInfo.sd;if(!sd){box.hidden=true;return}
  if(sd!==curSd){curSd=sd;data=null;box.hidden=true}
  try{data=await (await fetch('/api/source?sd='+encodeURIComponent(sd))).json();if(curSd===sd)paint()}catch(e){}}
 setInterval(qi(tick),2000)})();

