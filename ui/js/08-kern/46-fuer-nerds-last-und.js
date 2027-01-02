/* ---- Für Nerds: Last und Ressourcen ---- */
const pfDur=n=>{n=Math.round(n);return n<60?n+' s':n<3600?Math.round(n/60)+' Min':Math.floor(n/3600)+' Std '+Math.round(n%3600/60)+' Min'};
const PF_ACT=[['idle','Leerlauf'],['serve','Liefert an Peers'],['load','Lädt herunter'],['mixed','Lädt und liefert'],['play','Spielt Video aus']];
const PF_PAR=[['0','Keine Sitzung'],['1-4','1 bis 4 Sitzungen'],['5-16','5 bis 16 Sitzungen'],['17+','Über 16 Sitzungen']];
function pfSpark(title,vals,fm,color){const box=el('div','pfc');const mx=Math.max(...vals,0),mn=0;const h=el('div','pfh');h.appendChild(el('span',null,title));h.appendChild(el('span',null,'max '+fm(mx)));box.appendChild(h);
 const W=300,H=54,n=vals.length;const ns='http://www.w3.org/2000/svg';const svg=document.createElementNS(ns,'svg');svg.setAttribute('viewBox','0 0 '+W+' '+H);svg.setAttribute('preserveAspectRatio','none');
 if(n>1&&mx>0){const pts=vals.map((v,i)=>[i*W/(n-1),H-3-(v-mn)/(mx-mn)*(H-8)]);const d='M'+pts.map(p=>p[0].toFixed(1)+','+p[1].toFixed(1)).join(' L');
  const ar=document.createElementNS(ns,'path');ar.setAttribute('d',d+' L'+W+','+H+' L0,'+H+' Z');ar.setAttribute('fill',color);ar.setAttribute('opacity','.18');svg.appendChild(ar);
  const ln=document.createElementNS(ns,'path');ln.setAttribute('d',d);ln.setAttribute('fill','none');ln.setAttribute('stroke',color);ln.setAttribute('stroke-width','1.5');ln.setAttribute('vector-effect','non-scaling-stroke');svg.appendChild(ln)}
 box.appendChild(svg);return box}
function pfTable(t,rows,all,defs){t.textContent='';let any=false;
 defs.forEach(d=>{const r=rows[d[0]];if(!r||!r.n)return;any=true;const row=el('div','pfr');const h=el('div','pfrh');h.appendChild(el('b',null,d[1]));h.appendChild(el('span',null,Math.round(1000*r.n/Math.max(1,all.n))/10+' % der Zeit ('+pfDur(r.n*5)+')'));row.appendChild(h);
  const g=el('div','pfrg');[['CPU',r.cpu_avg.toFixed(1)+' / '+r.cpu_max.toFixed(1)+' %'],['RAM',fmt(r.rss_avg)+' / '+fmt(r.rss_max)],['Senden',fmt(r.tx_avg)+'/s'],['Sitzungen max',String(r.sess_max)]].forEach(x=>{const c=el('div');c.appendChild(el('small',null,x[0]));c.appendChild(el('span',null,x[1]));g.appendChild(c)});row.appendChild(g);t.appendChild(row)});
 if(!any)t.appendChild(el('div','sm mut','noch keine Messung'))}
async function pfLoad(){if(GUEST||!$('pf_ch'))return;
 try{const j=await (await fetch('/api/perf')).json();if(!j.ok)return;const n=j.now,p=j.peaks,ago=t=>t?' (vor '+pfDur(Math.max(1,n.t-t))+')':'';
  $('pf_rss').textContent=fmt(p.rss[0])+ago(p.rss[1]);$('pf_cpu').textContent=p.cpu[0].toFixed(1)+' %'+ago(p.cpu[1]);
  $('pf_sess').textContent=n.sessions+' / '+p.sessions[0]+ago(p.sessions[1]);$('pf_thr').textContent=n.threads+' / '+p.threads[0];
  $('pf_tx').textContent=fmt(n.tx)+'/s';$('pf_act').textContent=n.jobs+' Downloads · '+n.plays+' Videos';
  $('pf_mem').textContent=j.mem_total?fmt(j.mem_avail)+' von '+fmt(j.mem_total):'–';
  const ix={};j.cols.forEach((c,i)=>ix[c]=i);const col=c=>j.series.map(r=>r[ix[c]]);const ch=$('pf_ch');ch.textContent='';
  ch.appendChild(pfSpark('Arbeitsspeicher',col('rss'),v=>fmt(v),'#4f9e86'));ch.appendChild(pfSpark('CPU',col('cpu'),v=>v.toFixed(1)+' %','#2f7df6'));ch.appendChild(pfSpark('Peer-Sitzungen',col('sessions'),v=>String(v),'#c9a14f'));ch.appendChild(pfSpark('Senderate',col('tx'),v=>fmt(v)+'/s','#8a6fd1'));
  pfTable($('pf_t1'),j.act||{},j.all||{n:1},PF_ACT);pfTable($('pf_t2'),j.par||{},j.all||{n:1},PF_PAR)
 }catch(e){}}
(function(){const d=document.querySelector('details.nerd');if(!d)return;d.addEventListener('toggle',()=>{if(d.open)pfLoad()});setInterval(qi(()=>{if(d.open&&tabNow==='node')pfLoad()}),5000)})();
let lastRes=null;
/*Nummer des Updates und wann es gepackt wurde*/
const verText=j=>(j&&j.ver||'?')+(j&&j.built?' · '+new Date(j.built*1000).toLocaleString(LOC,{dateStyle:'medium',timeStyle:'short'}):'');
async function loadRes(){
 try{const j=await (await fetch('/api/resources')).json();if(!j.ok)return;lastRes=j;$('rs_ver').textContent=verText(j);
  $('rs_ram').textContent=fmt(j.rss);uiMem();if(j.cpu>=0)$('rs_cpu').textContent=j.cpu.toFixed(1).replace('.',DEC)+' %';
  $('rs_up').textContent=fmtUp(j.uptime);$('rs_conn').textContent=String(j.conns);
  $('rs_sram').textContent=fmt(j.mem_total-j.mem_avail)+' von '+fmt(j.mem_total);$('rs_thr').textContent=String(j.threads);$('rs_load').textContent=j.load1;
  $('rs_bar').style.width=(j.disk_total?Math.min(100,100*j.disk_used/j.disk_total):0)+'%';
  $('rs_bar').style.background=j.disk_warning?'var(--bad)':'var(--ac)';
  $('rs_blobs').textContent=(j.blob_files||0).toLocaleString(LOC);$('rs_refl').textContent=j.reflector_gb?j.reflector_gb+' GB':'aus';
  if(!limDirty&&document.activeElement!==$('lim_in'))$('lim_in').value=j.limit_gb;
  {const G=1073741824,other=Math.max(0,j.disk_used-j.blobs),res=j.reserve||0,usable=Math.max(0,Math.floor((j.disk_total-other-res)/G));
   const S=$('lim_sug');const sig=usable+'|'+j.limit_gb;if(S._sig!==sig){S._sig=sig;S.textContent='';
    if(usable>=1)[[25,'25 %'],[50,'50 %'],[75,'75 %'],[100,'Maximum']].forEach(p=>{const v=Math.max(1,Math.floor(usable*p[0]/100));
     const b=el('button','fc'+(v===j.limit_gb?' on':''),p[1]+' · '+v+' GB');b.type='button';b.onclick=()=>{$('lim_in').value=v;limDirty=true;$('lim_msg').textContent='Noch nicht gespeichert – „Limit setzen“ drücken'};S.appendChild(b)})}
   $('lim_meas').textContent='Gemessen: Platte '+fmt(j.disk_total)+', davon '+fmt(other)+' von System und anderen Dateien belegt. '+fmt(res)+' bleiben immer frei. Du kannst bis zu '+usable+' GB für LBRY freigeben.'}
  $('rs_hdr').textContent=fmt(j.headers);$('rs_upl').textContent=fmt(j.uploads);
  const w=$('rs_warn');
  if(j.disk_warning){w.style.display='';w.textContent='Achtung: Das Speicher-Limit ('+j.limit_gb+' GB) passt nicht auf die Platte. Wenn die Blobs bis zum Limit wachsen, wird sie voll. Setze das Limit niedriger, so dass mindestens etwa 5 % der Platte frei bleiben.'}
  else if(j.reflector_gb>j.limit_gb){w.style.display='';w.textContent='Die Reflector-Quota ('+j.reflector_gb+' GB) ist größer als das Speicher-Limit ('+j.limit_gb+' GB).'}
  else w.style.display='none';
  if(window.nodePaint)nodePaint();
  /*Die Spitzen einmal laden: Sie sollen auch in der Diagnose stehen, wenn der Bereich zu ist*/
  if(Date.now()-pfAt>60000&&tabNow==='node'){pfAt=Date.now();pfLoad()}
 }catch(e){}
}
let limDirty=false,pfAt=0;

