/*Portfolio: Einstand und realisierter Gewinn je Paar aus dem Swap-Verlauf (nur Anzeige, nichts wird gesendet).*/
function pfoCalc(sw){const by={};sw.sort((a,b)=>a.t-b.t).forEach(x=>{const p=by[x.rel]||(by[x.rel]={rel:x.rel,n:0,bl:0,bc:0,sl:0,sc:0,qty:0,cost:0,pnl:0});p.n++;
 if(x.buy){p.bl+=x.lbc;p.bc+=x.lbc*x.price;p.qty+=x.lbc;p.cost+=x.lbc*x.price}
 else{p.sl+=x.lbc;p.sc+=x.lbc*x.price;const avg=p.qty>0?p.cost/p.qty:null;if(avg!==null){const q=Math.min(x.lbc,p.qty);p.pnl+=q*(x.price-avg);p.qty-=q;p.cost-=q*avg}}});
 return Object.values(by).sort((a,b)=>b.n-a.n)}
function pfoFmt(v,d){if(!isFinite(v))return '–';const a=Math.abs(v);return v.toFixed(d!==undefined?d:(a>=100?2:a>=1?4:8))}
async function pfoLoad(force){const box=$('kd_pf');if(!box)return;if(!window.kdKonto){box.textContent='';const n=document.createElement('div');n.className='sm mut';n.textContent=T0('Das Portfolio braucht das Handelskonto (mit Passwort einschalten).');box.appendChild(n);return}
 if(!force&&Date.now()-(window.pfoAt||0)<60000&&window.pfoRows)return pfoPaint();window.pfoAt=Date.now();
 let sw=[];try{const a=await (await fetch('/api/kdf/trade/list?kind=swaps_all')).json();((((a.result||{}).result||{}).swaps)||[]).forEach(x=>{if(!x.is_finished||kdSwBad(x))return;const i=x.my_info||{};const buy=i.other_coin==='LBC';const lbc=parseFloat(buy?i.other_amount:i.my_amount)||0,rl=parseFloat(buy?i.my_amount:i.other_amount)||0,rel=buy?i.my_coin:i.other_coin;if(!(lbc>0&&rl>0))return;sw.push({t:(i.started_at||0)*1000,price:rl/lbc,buy,rel:String(rel).split('-')[0],lbc,rl,id:x.uuid||''})})}catch(e){}
 window.pfoSw=sw.slice();window.pfoRows=pfoCalc(sw);pfoPaint()}
function pfoCsv(){const rows=[['zeit_utc','paar','richtung','lbc','gegenwert','preis_je_lbc','swap_id']];(window.pfoSw||[]).slice().sort((a,b)=>a.t-b.t).forEach(x=>rows.push([new Date(x.t).toISOString(),'LBC/'+x.rel,x.buy?'kauf':'verkauf',x.lbc,x.rl,x.price,x.id]));
 const t=rows.map(r=>r.map(v=>{v=String(v);return /[",;\n]/.test(v)?'"'+v.replace(/"/g,'""')+'"':v}).join(',')).join('\n');const b=new Blob([t],{type:'text/csv'});const a=document.createElement('a');a.href=URL.createObjectURL(b);a.download='lbc-swaps.csv';document.body.appendChild(a);a.click();setTimeout(()=>{URL.revokeObjectURL(a.href);a.remove()},500)}
function pfoPaint(){const box=$('kd_pf');if(!box)return;box.textContent='';const rows=window.pfoRows||[];const e=(t,x,c)=>{const n=document.createElement(t);if(x!=null)n.textContent=x;if(c)n.className=c;return n};
 const h=e('div',null);h.style.cssText='display:flex;justify-content:space-between;align-items:center;gap:8px;flex-wrap:wrap';h.appendChild(e('b',T0('Portfolio')));const bt=e('button',T0('CSV exportieren'),'alt');bt.type='button';bt.onclick=pfoCsv;h.appendChild(bt);box.appendChild(h);
 const bj=window.kdBalJ;if(bj&&bj.coins){const g=e('div',null,'sm');g.style.cssText='margin-top:8px;display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:4px 12px';bj.coins.forEach(c=>{if(c.balance===''||c.balance===undefined)return;const r=e('div',null);r.style.cssText='display:flex;justify-content:space-between';r.appendChild(e('span',c.coin,'mut'));r.appendChild(e('span',pfoFmt(parseFloat(c.balance)||0)));g.appendChild(r)});box.appendChild(g)}
 if(!rows.length){const n=e('div',T0('Noch keine abgeschlossenen Swaps.'),'sm mut');n.style.marginTop='10px';box.appendChild(n);const al0=e('div',null);al0.id='kd_pfal';al0.style.marginTop='14px';box.appendChild(al0);pfoAlPaint(al0);return}
 const list=e('div',null);list.style.cssText='display:grid;gap:8px;margin-top:10px';
 rows.forEach(p=>{const c=e('div',null);c.style.cssText='border:1px solid var(--bd);border-radius:10px;padding:10px 12px';
  const top=e('div',null);top.style.cssText='display:flex;justify-content:space-between;align-items:baseline;gap:8px';top.appendChild(e('b','LBC / '+p.rel));top.appendChild(e('span',T0('Swaps')+': '+p.n,'sm mut'));c.appendChild(top);
  const g=e('div',null,'sm');g.style.cssText='display:grid;grid-template-columns:1fr auto;gap:2px 12px;margin-top:6px;font-variant-numeric:tabular-nums';
  const line=(k,v,col)=>{g.appendChild(e('span',k,'mut'));const x=e('span',v);x.style.textAlign='right';if(col)x.style.color=col;g.appendChild(x)};
  line(T0('Gekauft (LBC)'),p.bl?pfoFmt(p.bl,2):'–');line(T0('Ø Kauf'),p.bl?pfoFmt(p.bc/p.bl)+' '+p.rel:'–');
  line(T0('Verkauft (LBC)'),p.sl?pfoFmt(p.sl,2):'–');line(T0('Ø Verkauf'),p.sl?pfoFmt(p.sc/p.sl)+' '+p.rel:'–');
  line(T0('Realisiert'),p.sl?(p.pnl>=0?'+':'')+pfoFmt(p.pnl)+' '+p.rel:'–',p.sl?(p.pnl>=0?'#2e9e5b':'#d4483b'):null);
  c.appendChild(g);list.appendChild(c)});box.appendChild(list);
 const al=e('div',null);al.id='kd_pfal';al.style.marginTop='14px';box.appendChild(al);pfoAlPaint(al);
 const n=e('div',T0('Gerechnet je Paar nach der Durchschnittskosten-Methode, nur aus deinen abgeschlossenen Swaps. Gebühren (KDF, Netz) sind nicht eingerechnet. Das ist keine Steuerberatung.'),'sm mut');n.style.marginTop='8px';box.appendChild(n)}

/*Alarme vom Node: Liste, Löschen und Meldung für ausgelöste Alarme (auch wenn die Seite zu war).*/
async function pfoAlLoad(){let j=null;try{j=await (await fetch('/api/kdf/alarms')).json()}catch(e){return}if(!j||!j.ok)return;window.pfoAl=j.alarms||[];pfoAlNote();const b=$('kd_pfal');if(b)pfoAlPaint(b)}
function pfoAlNote(){let seen=[];try{seen=JSON.parse(localStorage.getItem('kdAlSeen')||'[]')}catch(e){}const first=!localStorage.getItem('kdAlSeen');let ch=false;(window.pfoAl||[]).forEach(a=>{if(!a.fired)return;const k=a.id+':'+a.fired;if(seen.includes(k))return;seen.push(k);ch=true;try{window.kdNote('🔔 LBC/'+a.rel+' '+(a.dir==='>'?'≥ ':'≤ ')+a.price+' ('+T0('jetzt')+' '+(+a.fired_px).toPrecision(4)+')',k)}catch(e){}});if(ch||first)try{localStorage.setItem('kdAlSeen',JSON.stringify(seen.slice(-100)))}catch(e){}}
function pfoAlPaint(box){box.textContent='';const e=(t,x,c)=>{const n=document.createElement(t);if(x!=null)n.textContent=x;if(c)n.className=c;return n};const open=(window.pfoAl||[]).filter(a=>!a.fired);
 const h=e('b',T0('Alarme'));box.appendChild(h);
 if(!open.length){const n=e('div',T0('Keine offenen Alarme. Setze einen mit der Glocke beim Preis.'),'sm mut');n.style.marginTop='6px';box.appendChild(n);return}
 open.forEach(a=>{const r=e('div',null);r.style.cssText='display:flex;justify-content:space-between;align-items:center;gap:8px;border:1px solid var(--bd);border-radius:10px;padding:8px 12px;margin-top:6px';r.appendChild(e('span','LBC/'+a.rel+' '+(a.dir==='>'?'≥ ':'≤ ')+a.price,'sm'));const d=e('button','✕','alt');d.type='button';d.setAttribute('aria-label',T0('Alarm löschen'));d.onclick=async()=>{try{await fetch('/api/kdf/alarms/del',{method:'POST',headers:{'X-Trade':'1','Content-Type':'application/json'},body:JSON.stringify({id:a.id})})}catch(x){}pfoAlLoad()};r.appendChild(d);box.appendChild(r)})}
window.pfoAlLoad=pfoAlLoad;setInterval(()=>{if(!document.hidden&&window.kdKonto)pfoAlLoad()},60000);setTimeout(()=>{if(window.kdKonto)pfoAlLoad()},4000);
