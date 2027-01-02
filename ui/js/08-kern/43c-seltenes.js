/*Seltenes sichern und Zuletzt gelöscht: zwei Karten unter Speicher*/
(function(){
const box=$('kp_body'),dl=$('dl_card');if(!box||GUEST)return;box.translate=false;
const EN=()=>document.documentElement.lang==='en',n0=n=>Number(n).toLocaleString(EN()?'en-US':'de-DE'),day=t=>new Date(t*1000).toLocaleDateString(EN()?'en-US':'de-DE',{day:'numeric',month:'short'});
const CSS='padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';
let sig='',msg='';
async function set(o){msg='';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify(o)})).json();if(!j.ok)msg=T0(j.error||'Fehler')}catch(e){msg=T0('nicht erreichbar')}sig='';kpLoad(true)}
function sel(label,opts,val,fn){const l=el('label','sm');l.style.cssText='display:flex;align-items:center;justify-content:space-between;gap:12px;margin-top:10px';l.appendChild(el('span',null,T0(label)));
 const s=el('select');s.style.cssText=CSS+';width:auto;max-width:60%';if(!opts.some(o=>o[0]===val))opts.unshift([val,n0(val)]);opts.forEach(([v,t])=>{const o=el('option',null,t);o.value=v;o.selected=v===val;s.appendChild(o)});s.onchange=()=>fn(s.value);l.appendChild(s);return l}
const gb=(a)=>a.map(v=>[v,v>=1000?n0(v/1000)+' TB':n0(v)+' GB']);
function draw(j){box.textContent='';const on=j.gb>0;
 const hd=el('div');hd.style.cssText='display:flex;align-items:center;gap:8px;margin-top:4px';const dot=el('i');dot.style.cssText='width:9px;height:9px;border-radius:50%;flex:none;background:'+(on&&!j.off?'var(--ac)':'var(--bd)');
 hd.append(dot,el('b',null,!on?T0('Ausgeschaltet'):j.off?T0('Pausiert, der Node ist unsichtbar'):T0(j.note||'Startet')+(j.note&&j.current?' …':'')));box.appendChild(hd);
 if(on&&j.current)box.appendChild(el('div','sm mut',j.current));
 if(on||j.count){const p=j.gb?Math.min(100,100*j.bytes/(j.gb*1073741824)):0;const b=el('div');b.style.cssText='height:8px;border-radius:6px;background:var(--soft);overflow:hidden;margin-top:12px';const f=el('div');f.style.cssText='height:100%;border-radius:6px;background:var(--ac);width:'+(j.bytes?Math.max(1,p):0)+'%';b.appendChild(f);if(on)box.appendChild(b);
  box.appendChild(el('div','sm mut',n0(j.count)+' '+T0(j.count===1?'Video gesichert':'Videos gesichert')+' · '+fmt(j.bytes)+(on?' '+T0('von')+' '+n0(j.gb)+' GB':'')+(on?' · '+T0('heute')+' '+fmt(j.day_bytes):''))).style.marginTop='6px';
  if(on&&j.asked)box.appendChild(el('div','sm mut',n0(j.asked)+' '+T0('geprüft')+' · '+n0(j.common)+' '+T0('sind schon gut verteilt')+(j.failed?' · '+n0(j.failed)+' '+T0('nicht mehr ladbar'):'')))}
 box.appendChild(sel('Dein Anteil',[[0,T0('Aus')]].concat(gb([10,50,100,250,500,1000,2000,5000,10000,20000])),j.gb,v=>set({rescue_gb:v})));
 if(on){box.appendChild(sel('Höchstens am Tag',gb([5,20,50,100,250,1000]),j.day_gb,v=>set({rescue_day_gb:v})));
  box.appendChild(sel('Nur wenn es höchstens so viele andere haben',[0,1,2,5,10].map(v=>[v,v?n0(v):T0('niemand')]),j.max,v=>set({rescue_max:v})));
  const src=j.src.split(',').filter(Boolean),q=el('div','sm');q.style.marginTop='12px';q.appendChild(el('div',null,T0('Woher')));
  [['subs','Kanäle, denen du folgst'],['top','Die beliebtesten Inhalte im ganzen Netz'],...(j.list||src.includes('list')?[['list','Eigene Liste (rescue_list.csv)']]:[])].forEach(([k,t])=>{const l=el('label');l.style.cssText='display:flex;gap:8px;align-items:center;margin-top:8px;min-height:28px';const c=el('input');c.type='checkbox';c.checked=src.includes(k);
   c.onchange=()=>{const a=src.filter(z=>z!==k);if(c.checked)a.push(k);if(!a.length){c.checked=true;return}
    if(k==='top'&&c.checked&&!confirm(T0('Dein Node lädt dann Inhalte fremder Kanäle, die du nicht ausgesucht hast, und bietet sie anderen an. Du bist dafür verantwortlich, was dein Gerät verbreitet. Gesperrte Kanäle und Inhalte für Erwachsene bleiben außen vor. Einschalten?'))){c.checked=false;return}
    set({rescue_src:a.join(',')})};l.append(c,el('span',null,T0(t)));q.appendChild(l)});box.appendChild(q)}
 if(msg)box.appendChild(el('div','sm',msg)).style.cssText='margin-top:8px;color:var(--bad,#e5484d)';
 if(j.items.length){const d=el('details','mdet');d.open=draw.open;d.ontoggle=()=>{draw.open=d.open};d.appendChild(el('summary','sm',T0('Zuletzt gesichert')));j.items.forEach(x=>{const r=el('div','lrow'),t=el('div','lt');t.appendChild(el('b',null,x.title||x.sd.slice(0,16)+'…'));t.appendChild(el('small',null,day(x.t)+' · '+fmt(x.bytes)+' · '+(x.holders?n0(x.holders)+' '+T0(x.holders===1?'anderer Anbieter':'andere Anbieter'):T0('kein anderer Anbieter gefunden'))));r.appendChild(t);d.appendChild(r)});if(j.count>j.items.length){const m=el('button','alt',T0('Alle ansehen')+' ('+n0(j.count)+')');m.type='button';m.style.marginTop='8px';m.onclick=()=>{showTab('videos');libSetTab('pn');window.scrollTo(0,0)};d.appendChild(m)}box.appendChild(d)}}
/*Zuletzt gelöscht*/
const WHY={hand:'von Hand',limit:'Speicher-Limit erreicht',viewer:'Zuschauer-Modus'};let dn=0;
function del(j){const l=j.items.filter(x=>!x.have);dl.hidden=!l.length;const b=$('dl_body');if(!l.length||b.dataset.s===l[0].sd+l.length)return;b.dataset.s=l[0].sd+l.length;b.translate=false;b.textContent='';
 const show=n=>{b.textContent='';l.slice(0,n).forEach(x=>{const r=el('div','lrow'),t=el('div','lt');t.appendChild(el('b',null,x.title||x.sd.slice(0,16)+'…'));t.appendChild(el('small',null,day(x.t)+' · '+fmt(x.bytes)+' · '+T0(WHY[x.why]||x.why)));r.appendChild(t);
   const g=el('button','alt',T0('Wieder laden'));g.type='button';g.onclick=async()=>{g.disabled=true;try{const k=await (await fetch('/api/get/'+x.sd,{method:'POST'})).json();g.textContent=k.ok?T0('lädt')+' …':T0('Fehler')}catch(e){g.disabled=false}};r.appendChild(g);b.appendChild(r)});
  if(l.length>n){const m=el('button','alt',T0('Mehr zeigen')+' ('+n0(l.length)+')');m.type='button';m.style.marginTop='8px';m.onclick=()=>show(n+30);b.appendChild(m)}};show(5)}
window.kpLoad=async f=>{const a=document.activeElement;if(!f&&a&&a.tagName==='SELECT'&&box.contains(a)&&sig)return;
 try{const j=await (await fetch('/api/keeper')).json();const s=JSON.stringify(j)+EN()+msg;if(j.ok&&s!==sig){sig=s;draw(j)}}catch(e){if(!sig)box.textContent=T0('nicht erreichbar')}
 if(f||dn++%6===0)try{del(await (await fetch('/api/deleted')).json())}catch(e){}};
if(tabNow==='speicher')window.kpLoad(true)})();
