/* ---- Mini-Player: Zeit, Play/Pause, ±10 s, Nächstes, Fortschritt, Ladestand ---- */
(function(){const pb=$('playbox'),v=$('player');if(!pb||!v)return;const tm=$('pmtm'),ic=$('pmppi'),pg=$('pmprogi'),st=$('pmst'),rem=$('pmrem'),nx=$('pmnx'),T=x=>window.tr?window.tr(x):x;
 const f=x=>{if(!(x>=0)||!isFinite(x))return'0:00';x=Math.floor(x);const h=Math.floor(x/3600),m=Math.floor(x%3600/60),s=x%60;return(h?h+':'+String(m).padStart(2,'0'):m)+':'+String(s).padStart(2,'0')};
 const PL='M9 6l9 6-9 6z',PA='M7 6h3.5v12H7zM13.5 6H17v12h-3.5z';let lh=0,lt=0,sp=0;
 const upd=()=>{if(!pb.classList.contains('mini'))return;const d=v.duration,c=v.currentTime||0,ok=d>0&&isFinite(d);
  tm.innerHTML='<b>'+f(c)+'</b>'+(ok?' / '+f(d):'');pg.style.width=ok?Math.min(100,c/d*100)+'%':'0';rem.textContent=ok?T('noch')+' '+f(Math.max(0,d-c)):'';
  ic.setAttribute('d',v.paused?PL:PA);nx.hidden=!(typeof NEXTQ!=='undefined'&&NEXTQ&&NEXTQ.items&&NEXTQ.items.some(z=>z&&z.sd_hash&&z.claim_id!==NEXTQ.me));
  const sd=playInfo&&playInfo.sd,L=window.LIVE,le=sd&&L&&Date.now()-L.t<2500&&L.s.find(z=>z.sd===sd);
  if(le&&typeof le.map==='string'&&le.map.length){const n=le.map.length,h=[...le.map].filter(x=>x==='1').length,now=Date.now();
   if(h>=n){st.textContent=T('komplett geladen');sp=0;lh=h;lt=now}
   else{if(lt&&h>lh&&now>lt){const r=(h-lh)*2.0/((now-lt)/1000);sp=sp?sp*.6+r*.4:r;lh=h;lt=now}else if(!lt){lh=h;lt=now}
    st.textContent=h+' / '+n+' '+T('Blöcke')+(sp>0.05?' · '+sp.toFixed(1)+' MB/s':'')}}
  else{st.textContent='';lh=0;lt=0;sp=0}};
 ['timeupdate','play','pause','durationchange','loadedmetadata','emptied'].forEach(e=>v.addEventListener(e,upd));setInterval(upd,500);
 new MutationObserver(()=>{const m=pb.classList.contains('mini');v.controls=!m;upd()}).observe(pb,{attributes:true,attributeFilter:['class']});
 const sk=d=>{if(v.duration>0&&isFinite(v.duration))v.currentTime=Math.max(0,Math.min(v.duration-.2,v.currentTime+d))};
 $('pmb10').onclick=()=>sk(-10);$('pmf10').onclick=()=>sk(10);$('pmpp').onclick=()=>{v.paused?v.play().catch(()=>{}):v.pause()};
 nx.onclick=()=>{try{const it=NEXTQ.items.find(z=>z&&z.sd_hash&&z.claim_id!==NEXTQ.me);if(it)watch(it)}catch(e){}};
 const pr=$('pmprog'),seekAt=e=>{const r=pr.getBoundingClientRect();if(v.duration>0&&isFinite(v.duration))v.currentTime=Math.max(0,Math.min(1,(e.clientX-r.left)/r.width))*v.duration};
 pr.addEventListener('pointerdown',e=>{seekAt(e);try{pr.setPointerCapture(e.pointerId)}catch(x){}pr.onpointermove=ev=>seekAt(ev)});pr.addEventListener('pointerup',()=>{pr.onpointermove=null});pr.addEventListener('pointercancel',()=>{pr.onpointermove=null})})();

