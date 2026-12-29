/* ---- Laden-Knopf der Kacheln: zeigt, wie weit ein Video ist, und wenn es fertig ist. Antippen hält an und macht weiter. Die Zahlen kommen mit den
   Aufträgen aus /api/status. ---- */
const LD=new Map(); /* sd → {s:'run'|'hold'|'ok'|'err', h, n: Stücke da und gesamt, t: seit wann} */
const ldW=(de,en)=>LANG==='de'?de:en,ldAn=()=>ldW('Anhalten','Pause'),ldAuf=()=>ldW('Fortsetzen','Resume'),ldIs=(sd,s)=>(LD.get(sd)||{}).s===s;
const ldMine=new Set(),ldQuiet=new Set(),ldPend=new Set();let ldTimer=0; /* hier angetippt; nur vorgeladen, danach hat niemand gefragt; Anfrage unterwegs */
const LDI={neu:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v11"/><path d="M7 11l5 5 5-5"/><path d="M5 20h14"/></svg>',
 run:'<svg viewBox="0 0 24 24" aria-hidden="true"><circle class="r" cx="12" cy="12" r="9.5"/><circle class="p" cx="12" cy="12" r="9.5" pathLength="100"/><path d="M9.700 9.300v5.400M14.300 9.300v5.400"/></svg>',
 hold:'<svg viewBox="0 0 24 24" aria-hidden="true"><circle class="r" cx="12" cy="12" r="9.5"/><circle class="p" cx="12" cy="12" r="9.5" pathLength="100"/><path d="M12 7.800v8M8.800 12.800l3.200 3.200 3.200-3.200"/></svg>',
 ok:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.6 4.6L19 7.5"/></svg>',
 err:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 11.5a8 8 0 1 0-2.4 6.2"/><path d="M20 5.5v6h-6"/></svg>'};
const ldPc=o=>o.n?Math.min(99,Math.floor(100*o.h/o.n)):0;
function ldFace(b,o){const k=o?o.s:'neu',on=k==='run'||k==='hold',p=on?ldPc(o):0;
 if(b._k!==k){b._k=k;b.className='alt ld ld-'+k;b.innerHTML=LDI[k];b.appendChild(el('span'));b.disabled=k==='ok'}
 b.classList.toggle('wait',k==='run'&&!p);if(on)b.querySelector('.p').style.strokeDasharray=(p||(k==='run'?28:0))+' 100';
 const t=k==='run'?p+' %':k==='hold'?ldAuf():k==='ok'?'Fertig':k==='err'?'Nochmal':'Laden';if(b._t!==t){b._t=t;b.lastChild.textContent=t}
 b.title=on?(k==='run'?ldAn():ldW('Angehalten bei ','Paused at ')+p+' %')+(o.n?' ('+o.h+' / '+o.n+' Blobs)':''):'';if(k==='run')b.setAttribute('aria-label',ldAn()+', '+p+' %');else b.removeAttribute('aria-label')}
function ldTile(d,o){const b=d.querySelector('.ld'),th=d.querySelector('.th');if(b)ldFace(b,o);if(!th)return;
 let g=th.querySelector('.ldb');if(o&&(o.s==='run'||o.s==='hold')){if(!g){g=el('div','badge g ldb');th.appendChild(g)}g.classList.toggle('hold',o.s==='hold');g.textContent=ldPc(o)+' %'}else if(g)g.remove();
 g=th.querySelector('.badge.here');if(o&&o.s==='ok'){d.dataset.loc='1';if(!g&&!th.querySelector('.badge:not(.fee)'))th.appendChild(el('div','badge here','lokal'))}else if(g&&!o){g.remove();delete d.dataset.loc}}
let ldRt=0;/*die Bibliothek zeigt es auch, dort zeichnet sie selbst neu*/
function ldSet(sd,o){const a=LD.get(sd);if((a&&a.s)!==(o&&o.s)&&tabNow==='videos'){clearTimeout(ldRt);ldRt=setTimeout(()=>showStreams(),60)}if(o){o.t=a&&a.s===o.s?a.t:Date.now();LD.set(sd,o)}else LD.delete(sd);
 document.querySelectorAll('.vc[data-sd="'+sd+'"]:not(.lib)').forEach(d=>ldTile(d,o))}
/* Knopf für eine Kachel */
function ldBtn(x){const sd=x.sd_hash,b=el('button');b.type='button';ldFace(b,LD.get(sd));
 b.onclick=()=>{const go=()=>{ldMine.add(sd);start(sd)},o=LD.get(sd);o&&o.s==='run'?ldHold(sd):o&&(o.s==='err'||o.s==='hold')?go():askLoad(x.title||x.name,x.size,go,!!(x.channel_id&&subIds.has(x.channel_id)))};return b}
function ldFail(sd,msg){ldSet(sd,{s:'err'});const m=msg.match(/^unvollständig: (\d+) von (\d+)/);
 rToast('<span class="x">'+T0('Nicht fertig geladen')+':</span> '+(m?T0('Ein Teil des Videos ist gerade nirgends zu finden')+' ('+m[1]+' / '+m[2]+'). '+T0('Mit „Nochmal“ geht es an derselben Stelle weiter.'):/^Fehler: |^keine Peers|^SD-Blob/.test(msg)&&!/speicher|space|denied/i.test(msg)?T0('Gerade bietet niemand dieses Video an. Versuch es später noch einmal.'):esc(T0(msg.replace(/^Fehler: /,'')))))}
/* Anhalten: Was da ist, bleibt liegen, „Fortsetzen“ macht an derselben Stelle weiter */
async function ldHold(sd){const o=LD.get(sd)||{};if(ldPend.has(sd))return;ldPend.add(sd);ldSet(sd,{s:'hold',h:o.h||0,n:o.n||0});
 try{const j=await (await fetch('/api/pause/'+sd,{method:'POST'})).json();if(!j.ok)ldSet(sd,null)}catch(e){ldSet(sd,o.s?{s:o.s,h:o.h,n:o.n}:null);rToast(T0('nicht erreichbar'))}finally{ldPend.delete(sd);load();loadStreams()}}
function ldJobs(l){let run=false;const seen=new Set(),now=Date.now();
 l.forEach(j=>{const sd=j.hash,o=LD.get(sd);seen.add(sd);
  if(j.state==='angehalten'){if(!ldPend.has(sd)&&!(o&&o.s==='hold'&&o.h===j.have&&o.n===j.total))ldSet(sd,{s:'hold',h:j.have,n:j.total});return}
  if(!o&&(ldQuiet.has(sd)||window.tmpPlay&&tmpPlay(sd)))return;
  if(j.running){run=true;ldSet(sd,{s:'run',h:j.have,n:j.total})}
  else if(!o||o.s==='ok'||o.s==='err'||ldPend.has(sd))return;
  else if(j.state==='fertig'){ldSet(sd,{s:'ok'});ldDone(allStreams||[])}
  else if(now-o.t>2500){if(ldMine.has(sd))ldFail(sd,j.state);else ldSet(sd,null)}});
 LD.forEach((o,sd)=>{if((o.s==='run'||o.s==='hold')&&!seen.has(sd)&&!ldPend.has(sd)&&now-o.t>2500)ldSet(sd,null)}); /* gelöscht, oder der Node hat neu gestartet */
 clearTimeout(ldTimer);if(run)ldTimer=setTimeout(()=>{if(!document.hidden)load()},idleSlow()?6000:1200)}
/* Die Liste vom Node ist bis zu zehn Sekunden alt: Was eben fertig wurde, stünde in der Bibliothek noch als unvollständig */
function ldDone(l){l.forEach(x=>{const o=x.complete?null:LD.get(x.sd);if(o&&o.s==='ok'&&Date.now()-o.t<25000){x.complete=true;x.have=x.total}})}
/* Inzwischen wieder gelöscht? Dann gibt es wieder etwas zu laden */
function ldKeep(l){ldDone(l);let c=null;LD.forEach((o,sd)=>{if(o.s!=='ok'||Date.now()-o.t<25000)return;if(!c)c=new Set(l.filter(x=>x.complete).map(x=>x.sd));if(!c.has(sd))ldSet(sd,null)})}
