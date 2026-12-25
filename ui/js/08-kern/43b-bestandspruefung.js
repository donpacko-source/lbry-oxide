/*Bestandsprüfung: Karte unter Speicher. Stand, Fortschritt, Schäden, Jetzt prüfen*/
(function(){
const box=$('sc_body');if(!box||GUEST)return;box.translate=false;/*Texte werden hier zusammengesetzt und selbst übersetzt*/
const EN=()=>document.documentElement.lang==='en',day=t=>new Date(t*1000).toLocaleDateString(EN()?'en-US':'de-DE',{day:'numeric',month:'long',year:'numeric'});
const n0=n=>Number(n).toLocaleString(EN()?'en-US':'de-DE');
let sig='',busy=false,msg='',all=false;
const pl=(n,a,b)=>n0(n)+' '+T0(n===1?a:b);
async function send(url,opt){if(busy)return;busy=true;msg='';try{const j=await (await fetch(url,Object.assign({method:'POST'},opt||{}))).json();if(!j.ok)msg=j.error||T0('Fehler')}catch(e){msg=T0('nicht erreichbar')}busy=false;sig='';await window.scLoad()}
function state(j){
 if(j.halted)return['Angehalten: viele Schäden kurz hintereinander','Das spricht für ein defektes Laufwerk oder Kabel. Sichere wichtige Daten, prüfe das Laufwerk und starte dann neu.','--bad'];
 if(j.open)return[pl(j.open,'Blob beschädigt','Blobs beschädigt'),j.repairing?'Der Node sucht gerade Ersatz.':'Der Node sucht Ersatz im Netz und versucht es von selbst wieder.','--bad'];
 if(j.viewer)return['Ausgeschaltet','Dieser Node läuft als reiner Zuschauer, Blobs liegen hier nur kurz.',''];
 if(!j.days&&!j.fast)return['Ausgeschaltet','Schäden auf der Festplatte bleiben unbemerkt.',''];
 if(!j.prev_done&&!j.checked)return['Noch nicht geprüft',j.fast?'':'Die Prüfung beginnt eine Viertelstunde nach dem Start des Nodes.',''];
 return['Keine Schäden bekannt','','--ac']}
function draw(j){box.textContent='';
 const [h,sub,c]=state(j),hd=el('div');hd.style.cssText='display:flex;align-items:center;gap:8px;margin-top:4px';
 const dot=el('i');dot.style.cssText='width:9px;height:9px;border-radius:50%;flex:none;background:'+(c?'var('+c+(c==='--bad'?',#e5484d)':')'):'var(--bd)');hd.append(dot,el('b',null,T0(h)));box.appendChild(hd);
 if(sub)box.appendChild(el('div','sm mut',T0(sub)));
 if(j.started){const p=j.total?Math.min(100,100*j.checked/j.total):0,run=j.fast||(j.days&&!j.halted);
  const b=el('div');b.style.cssText='height:8px;border-radius:6px;background:var(--soft);overflow:hidden;margin-top:12px';const f=el('div');f.style.cssText='height:100%;border-radius:6px;background:var(--ac);width:'+Math.max(1,p)+'%';b.appendChild(f);box.appendChild(b);
  box.appendChild(el('div','sm mut',T0(!run?'Pausiert':j.fast?'Prüft zügig':'Prüft langsam im Hintergrund')+' · '+n0(j.checked)+' '+T0('von')+' '+n0(j.total)+' '+T0('Blobs')+' · '+fmt(j.bytes))).style.marginTop='6px'}
 if(j.prev_done)box.appendChild(el('div','sm mut',T0('Letzter Durchgang')+': '+day(j.prev_done)+' · '+n0(j.prev_checked)+' '+T0('Blobs')+' · '+(j.prev_found?pl(j.prev_found,'Schaden','Schäden'):T0('keine Schäden'))+(j.next?' · '+T0('nächster ab')+' '+day(j.next):''))).style.marginTop='6px';
 if(j.flaky)box.appendChild(el('div','sm mut',pl(j.flaky,'Blob war','Blobs waren')+' '+T0('erst beim zweiten Lesen in Ordnung. Häuft sich das, können Kabel oder Arbeitsspeicher die Ursache sein.'))).style.marginTop='6px';
 const a=el('div','inl');a.style.cssText='gap:8px;flex-wrap:wrap;align-items:center;margin-top:12px';
 const go=el('button',j.fast?'alt':'',T0(j.fast?'Zügiges Prüfen beenden':j.halted?'Weiter prüfen':'Jetzt prüfen'));go.type='button';go.onclick=()=>send('/api/scrub?act='+(j.fast?'stop':'start'));a.appendChild(go);
 if(!j.viewer){const s=el('select');s.setAttribute('aria-label',T0('Wie oft prüfen'));s.style.cssText='padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);width:auto';
  const o=[[30,'Einmal im Monat'],[90,'Alle 3 Monate'],[180,'Alle 6 Monate'],[0,'Nicht von selbst']];if(!o.some(x=>x[0]===j.days))o.unshift([j.days,null]);
  o.forEach(([v,t])=>{const x=el('option',null,t?T0(t):v+' '+T0('Tage'));x.value=v;x.selected=v===j.days;s.appendChild(x)});
  s.onchange=()=>send('/api/settings',{body:JSON.stringify({scrub_days:s.value})});a.appendChild(s)}
 box.appendChild(a);if(msg)box.appendChild(el('div','sm',msg)).style.cssText='margin-top:8px;color:var(--bad,#e5484d)';
 if(j.items.length){const w=el('div');w.style.marginTop='12px';
  (all?j.items:j.items.slice(0,5)).forEach(x=>{const r=el('div','lrow'),t=el('div','lt');t.appendChild(el('b',null,x.title||T0('Blob ohne Video')));
   const st=x.fixed?T0('ersetzt am')+' '+day(x.fixed):x.tries?T0('kein Ersatz gefunden')+' · '+T0('nächster Versuch')+' '+day(x.next):T0('Ersatz wird gesucht');
   t.appendChild(el('small',null,T0(x.io?'nicht lesbar':x.size?'Inhalt verändert':'Datei leer')+' · '+st+' · '+x.h.slice(0,12)+'…'));r.appendChild(t);
   const d=el('span',null,x.fixed?'✓':'!');d.style.cssText='font-weight:700;padding:0 6px;color:var('+(x.fixed?'--ac)':'--bad,#e5484d)');r.appendChild(d);w.appendChild(r)});
  box.appendChild(w);const z=el('div','inl');z.style.cssText='gap:8px;flex-wrap:wrap;margin-top:8px';
  if(j.items.length>5){const m=el('button','alt',all?T0('Weniger zeigen'):T0('Alle zeigen')+' ('+n0(j.items.length)+')');m.type='button';m.onclick=()=>{all=!all;draw(j)};z.appendChild(m)}
  if(j.items.some(x=>!x.fixed&&x.tries)){const m=el('button','alt',T0('Ersatz jetzt noch einmal suchen'));m.type='button';m.onclick=()=>send('/api/scrub?act=retry');z.appendChild(m)}
  if(z.children.length)box.appendChild(z)}}
window.scLoad=async()=>{if(document.activeElement&&document.activeElement.tagName==='SELECT'&&box.contains(document.activeElement)&&sig)return;
 try{const j=await (await fetch('/api/scrub')).json();if(!j.ok)return;const s=JSON.stringify(j)+EN()+msg;if(s!==sig){sig=s;draw(j)}}catch(e){if(!sig){box.textContent=T0('nicht erreichbar')}}};
if(tabNow==='speicher')window.scLoad()})();
