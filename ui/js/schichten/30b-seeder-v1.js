/*SEEDER-V1: Reiter „Home-Seeder“ und „Offen“ in der Szene der Brücke, Liste darunter und das Feld zum Einstellen eines Seeders*/
(function(){
const cv=document.getElementById('sz_c'),cap=document.getElementById('sz_cap');if(!cv||!cap)return;
const T=x=>window.tr?window.tr(x):x,MAX=12;
const mk=(t,c,x)=>{const e=document.createElement(t);if(c)e.className=c;if(x!==undefined)e.textContent=x;return e};
const st=document.createElement('style');st.textContent='.sd-t[hidden],.sd-l[hidden]{display:none!important}.sd-t{display:flex;background:var(--soft);border-radius:999px;padding:4px;margin:8px 0 2px}.sd-t button{flex:1;background:none!important;border:0!important;box-shadow:none!important;border-radius:999px;padding:9px 6px;min-height:40px;color:var(--mut);font-weight:600;font-size:14px}.sd-t button.on{background:var(--card)!important;color:var(--fg)}.sd-t small{color:var(--ac);font-size:12px;margin-left:5px;font-weight:600}'
+'.sd-l{margin:4px 0 8px}.sd-l button{display:flex;width:100%;align-items:center;gap:12px;padding:10px 2px;background:none!important;border:0!important;border-top:1px solid var(--bd)!important;border-radius:0!important;box-shadow:none!important;color:var(--fg);text-align:left;font-weight:400;min-height:52px}.sd-l i{width:10px;height:10px;border-radius:50%;background:var(--ac);flex:none;box-sizing:border-box}.sd-l .off i{background:none;border:1.5px dashed var(--mut)}.sd-l span{flex:1;min-width:0}.sd-l b{display:block;font-weight:600;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.sd-l small{color:var(--mut);font-size:12px}.sd-l em{font-style:normal;font-size:14px}.sd-e{font-size:13px;line-height:1.5;color:var(--mut);margin:6px 0 12px}'
+'.sd-s{display:flex;gap:8px;margin:14px 0}.sd-s div{flex:1;min-width:0;background:var(--soft);border-radius:12px;padding:10px}.sd-s b{display:block;font-size:15px}.sd-s small,.sd-r small{color:var(--mut);font-size:12px}.sd-r{display:block;margin-top:14px;font-size:14px}.sd-r>span{display:flex;justify-content:space-between;gap:10px}.sd-r input[type=range]{width:100%;margin-top:8px}.sd-r input[type=text]{width:100%;margin-top:6px;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)}';
st.textContent+='.sd-i{margin-top:10px}.sd-ir{display:flex;align-items:center;gap:10px;padding:9px 0;border-top:1px solid var(--bd)}.sd-ip{flex:none;width:76px;height:43px;border-radius:8px;overflow:hidden;background:var(--soft);color:var(--mut);display:grid;place-items:center;font-size:11px;font-weight:600}.sd-ip img{width:100%;height:100%;object-fit:cover}.sd-it{flex:1;min-width:0}.sd-it b{display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden;font-size:14px;font-weight:600;line-height:1.3;overflow-wrap:anywhere}.sd-it small{display:block;color:var(--mut);font-size:12px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.sd-ir button{flex:none;font-size:13px;padding:7px 10px}.sd-ir.off .sd-ip,.sd-ir.off .sd-it{opacity:.45}#sd_items{margin:2px 0 4px;border:1px solid var(--bd)!important;color:var(--fg)!important}';
document.head.appendChild(st);
const tabs=mk('div','sd-t'),list=mk('div','sd-l');tabs.hidden=list.hidden=true;tabs.id='sd_tabs';list.id='sd_list';tabs.setAttribute('role','tablist');cv.parentNode.insertBefore(tabs,cv);cap.parentNode.insertBefore(list,cap.nextSibling);
let all=[],tab='',sel='',sig='',more=false,D=null,cur=null,prev={},rate={};
try{tab=localStorage.getItem('sd_tab')||''}catch(e){}
const nf=n=>Number(n).toLocaleString(typeof LANG!=='undefined'&&LANG==='en'?'en':'de-DE');
const gb=b=>b>=1e9?nf(+(b/1e9).toFixed(1))+' GB':b>=1e6?nf(Math.round(b/1e6))+' MB':b>0?nf(Math.ceil(b/1e3))+' KB':'0 MB';
const sp=k=>k>=1000?nf(+(k/1000).toFixed(k<10000?1:0))+' Mbit/s':nf(k)+' kbit/s';
const nm=x=>x.name||T('Seeder')+' '+x.id.slice(0,4);
const sub=x=>x.blocked?T('ausgesperrt'):x.connected?gb(x.bytes_today||0):T('offline');
const which=()=>tab||(all.some(x=>x.home)?'home':'open');
const mine=t=>all.filter(x=>!!x.home===(t==='home'));
/*In der Karte stehen höchstens zwölf: die mit dem meisten Datenverkehr. Die Reihenfolge folgt der ID, damit kein Punkt springt.*/
function shown(){const l=mine(which()).filter(x=>!x.blocked).sort((a,b)=>(b.connected-a.connected)||(b.bytes_today||0)-(a.bytes_today||0)||(a.id<b.id?-1:1)).slice(0,MAX);
 const s=all.find(x=>x.id===sel);if(s&&!s.blocked&&!l.includes(s)&&mine(which()).includes(s)){l.pop();l.push(s)}
 return l.sort((a,b)=>a.id<b.id?-1:1)}
function place(W,H,me){const l=shown(),n=l.length,names=n<=5,top=Math.max(1,...l.map(x=>x.bytes_today||0));
 return l.map((x,i)=>{const a=Math.PI*(1-(i+.5)/n),far=n<=5||i%2===1,rx=Math.min(W*.37,190)*(far?1:.74),ry=H*(far?.4:.27),on=x.connected,s=x.id===sel;
  return{id:x.id,x:me.x+rx*Math.cos(a),y:me.y+14+ry*Math.sin(a),ok:on,sel:s,w:1.2+4*Math.sqrt((x.bytes_today||0)/top),r:5.5+Math.min(6,Math.sqrt(x.hashes||0)/40),name:names||s?nm(x).slice(0,18):'',sub:names||s?sub(x):''}})}
/*Lichtpunkte laufen von den Seedern, die gerade wirklich liefern*/
function source(p){const c=p.filter(s=>s.ok);if(!c.length)return null;const t=c.reduce((a,s)=>a+(rate[s.id]||0),0);if(!t)return c[Math.random()*c.length|0];let r=Math.random()*t;for(const s of c){r-=rate[s.id]||0;if(r<=0)return s}return c[0]}
const redraw=()=>{try{window.__scene.redraw()}catch(e){}};
/*neue Seeder melden ganze Dateien, alte jeden Blob einzeln*/
const cnt=x=>x.videos!=null?nf(x.videos)+' '+T('Items'):nf(x.hashes)+' '+T('Teile');
function paint(){const w=which(),s=JSON.stringify([w,more,document.documentElement.lang,all.map(x=>[x.id,x.name,x.connected,x.blocked,x.home,x.hashes,x.videos,gb(x.bytes_today||0)])]);if(s===sig)return;sig=s;
 tabs.textContent='';[['home','Home-Seeder'],['open','Offen']].forEach(([k,t])=>{const l=mine(k),b=mk('button',k===w?'on':'',T(t));b.type='button';b.setAttribute('role','tab');b.setAttribute('aria-selected',k===w);b.dataset.k=k;b.appendChild(mk('small',null,l.filter(x=>x.connected).length+'/'+l.length));b.onclick=()=>{tab=k;more=false;sel='';try{localStorage.setItem('sd_tab',k)}catch(e){}paint();redraw()};tabs.appendChild(b)});
 list.textContent='';const l=mine(w).sort((a,b)=>(b.connected-a.connected)||(b.bytes_today||0)-(a.bytes_today||0)||(a.id<b.id?-1:1));
 if(!l.length){list.appendChild(mk('div','sd-e',T(w==='open'?(all.length?'Alle Seeder sind als deine markiert.':'Noch kein Seeder verbunden.'):all.length?'Tippe unter „Offen“ dein Gerät an und schalte „Home-Seeder“ ein.':'Hier erscheinen deine eigenen Geräte, sobald sie mit der Brücke verbunden und markiert sind.')));return}
 (more?l:l.slice(0,6)).forEach(x=>{const b=mk('button',x.connected&&!x.blocked?'':'off');b.type='button';b.dataset.id=x.id;const t=mk('span'),n=mk('b');n.appendChild(window.rawEl(nm(x)));t.append(n,mk('small',null,cnt(x)));b.append(mk('i'),t,mk('em',null,sub(x)),mk('small',null,'›'));b.onclick=()=>open(x.id);list.appendChild(b)});
 if(l.length>6){const b=mk('button',null,more?T('Weniger anzeigen'):T('Alle anzeigen')+' ('+l.length+')');b.type='button';b.id='sd_more';b.style.justifyContent='center';b.onclick=()=>{more=!more;paint()};list.appendChild(b)}}
async function load(on){tabs.hidden=list.hidden=!on;const s=document.getElementById('nz_strip');if(s)s.style.display=on?'none':'';if(!on){if(D&&!D.hidden)shut();return}
 try{const j=await (await fetch('/api/bridge/seeders')).json();if(!j||!j.ok)return;const now=Date.now();
  j.seeders.forEach(x=>{const p=prev[x.id];if(p&&now-p.t<1000)return;if(p)rate[x.id]=Math.max(0,((x.bytes_today||0)-p.b)/(now-p.t));prev[x.id]={b:x.bytes_today||0,t:now}});
  all=j.seeders;paint();if(cur&&D&&!D.hidden)stats()}catch(e){}}

/* ---- Feld für einen Seeder ---- */
const BW=['',0,1000,2000,5000,10000,20000,30000,50000,100000,200000,500000],CAP=['',1000,10000,50000,100000,250000,500000,1000000,2000000,5000000,10000000];
/*ein eigener, schon gespeicherter Wert bekommt seinen Platz in der Reihe*/
const steps=(a,v)=>{const l=a.slice();if(v!=null&&!l.includes(v)){const i=l.findIndex(x=>x!==''&&x>v);l.splice(i<0?l.length:i,0,v)}return l};
function stats(){const x=all.find(y=>y.id===cur);if(!x)return;const s=D.querySelector('.sd-s');if(!s)return;s.textContent='';[[gb(x.bytes_today||0),'heute'],[x.tempo?sp(x.tempo):'–','Tempo, letzte Minute'],[nf(x.videos!=null?x.videos:x.hashes),x.videos!=null?'Items':'Teile']].forEach(([a,b])=>{const d=mk('div');d.append(mk('b',null,a),mk('small',null,T(b)));s.appendChild(d)});
 const o=D.querySelector('.sd-o');o.textContent='● '+(x.blocked?T('ausgesperrt'):x.connected?T('verbunden'):T('offline'));o.style.color=x.blocked?'var(--bad)':x.connected?'var(--ac)':'var(--mut)'}
function shut(){if(D)D.hidden=true;cur=null;sel='';redraw()}
function open(id){const x=all.find(y=>y.id===id);if(!x)return;cur=sel=id;redraw();
 if(!D){D=mk('div','fdlg');D.id='sd_dlg';D.onclick=e=>{if(e.target===D)shut()};document.addEventListener('keydown',e=>{if(e.key==='Escape'&&D&&!D.hidden)shut()});document.body.appendChild(D)}
 D.textContent='';D.hidden=false;const f=mk('div','fbox');f.setAttribute('role','dialog');const h=mk('div','fh'),ti=mk('b');ti.appendChild(window.rawEl(nm(x)));const c=mk('button','ghost',T('Schließen'));c.type='button';c.onclick=shut;h.append(ti,c);
 const o=mk('div','sm sd-o');f.append(h,o,mk('div','sd-s'));
 const ib=mk('button','alt',T('Items anzeigen'));ib.type='button';ib.id='sd_items';ib.style.width='100%';ib.disabled=!x.connected;ib.onclick=()=>items(x);f.appendChild(ib);
 const name=mk('input');name.type='text';name.maxLength=40;name.value=x.name||'';name.placeholder=T('zum Beispiel Pi im Keller');name.id='sd_name';const r0=mk('label','sd-r');r0.append(mk('span',null,T('Name')),name);f.appendChild(r0);
 const range=(id,l,v,vals,show)=>{const a=steps(vals,v),r=mk('label','sd-r'),t=mk('span'),b=mk('b'),i=mk('input');i.type='range';i.id=id;i.min=0;i.max=a.length-1;i.step=1;i.value=Math.max(0,a.indexOf(v==null?'':v));const p=()=>{b.textContent=show(a[i.value]);i.setAttribute('aria-valuetext',b.textContent)};i.oninput=p;t.append(mk('span',null,T(l)),b);r.append(t,i);p();f.appendChild(r);return()=>a[i.value]};
 const bw=range('sd_bw','Höchstes Tempo',x.bw,BW,v=>v===''?T('Voreinstellung'):v===0?T('unbegrenzt'):sp(v)),cp=range('sd_cap','Höchstens Einträge',x.cap,CAP,v=>v===''?T('Voreinstellung'):nf(v));
 f.appendChild(mk('small','mut',T('Eine Datei braucht 2 Einträge, egal wie groß sie ist. Ältere Seeder brauchen einen je Blob.')));
 const hr=mk('label','sd-r'),hs=mk('span'),ht=mk('span',null,T('Home-Seeder')),hb=mk('input');hb.type='checkbox';hb.checked=!!x.home;hb.id='sd_home';hs.append(ht,hb);hr.append(hs,mk('small',null,T('Dein eigenes Gerät. Das ordnet nur die Anzeige, an den Rechten ändert sich nichts.')));f.appendChild(hr);
 const i0=mk('details','sm mut');i0.style.marginTop='14px';const code=mk('code',null,x.id);code.style.cssText='word-break:break-all;user-select:all;display:block;margin-top:6px';i0.append(mk('summary',null,'ID'),code);f.appendChild(i0);
 const bt=mk('div','inl');bt.style.cssText='margin-top:18px;gap:10px;align-items:center;flex-wrap:wrap';const sv=mk('button',null,T('Speichern'));sv.type='button';sv.id='sdr_save';const bl=mk('button','alt',T(x.blocked?'Sperre aufheben':'Sperren'));bl.type='button';bl.id='sd_block';if(!x.blocked)bl.style.color='var(--bad)';const m=mk('span','sm mut');bt.append(sv,bl,m);f.appendChild(bt);
 const send=async b=>{sv.disabled=bl.disabled=true;m.textContent='…';try{const q=new URLSearchParams({id:x.id,name:name.value,cap:String(cp()),bw:String(bw()),blocked:b?'1':'0',home:hb.checked?'1':'0'});const j=await (await fetch('/api/bridge/seeder?'+q,{method:'POST'})).json();if(!j.ok)throw new Error(j.error||'Fehler');
   const was=!!x.home;shut();if(hb.checked!==was){tab=hb.checked?'home':'open';try{localStorage.setItem('sd_tab',tab)}catch(e){}}Object.assign(x,{name:name.value.trim(),home:hb.checked,blocked:b,cap:cp()===''?null:cp(),bw:bw()===''?null:bw()});paint();redraw()}
  catch(e){m.textContent=T(e.message||'Fehler');sv.disabled=bl.disabled=false}};
 sv.onclick=()=>send(!!x.blocked);let sure=false;bl.onclick=()=>{if(!x.blocked&&!sure){sure=true;bl.textContent=T('Wirklich sperren?');setTimeout(()=>{sure=false;if(!x.blocked)bl.textContent=T('Sperren')},4000);return}send(!x.blocked)};
 D.appendChild(f);stats()}
/* ---- Was ein Seeder anbietet ---- */
const KIND={video:'Video',audio:'Musik',image:'Bild',doc:'Dokument',model:'3D-Modell',app:'Software'};
const kind=(n,c)=>{const e=/\.[a-z0-9]{2,12}$/i.test(n||'');return e||c&&c.media_type?KIND[xKind({file_name:e?n:'',media_type:(c||{}).media_type})]||'Datei':'Datei'};
const size=b=>b>=1e9?nf(+(b/1e9).toFixed(1))+' GB':b>=1e6?nf(Math.round(b/1e6))+' MB':nf(Math.max(1,Math.round(b/1e3)))+' KB';
function items(x){D.textContent='';const f=mk('div','fbox'),h=mk('div','fh'),ti=mk('b'),l=mk('div','sd-i'),foot=mk('div','sm mut');f.setAttribute('role','dialog');
 ti.append(mk('span',null,T('Items von')),' ');ti.appendChild(window.rawEl(nm(x)));const c=mk('button','ghost',T('Zurück'));c.type='button';c.onclick=()=>open(x.id);h.append(ti,c);f.append(h,l,foot);D.appendChild(f);let off=0;
 const row=i=>{const r=mk('div','sd-ir'),p=mk('div','sd-ip'),t=mk('div','sd-it'),n=mk('b'),s=mk('small'),b=mk('button','alt',T('Sperren'));b.type='button';let on=false,sure=0;r.dataset.sd=i.sd;
  const show=c=>{const k=kind(i.name,c),u=c&&thumbSrc(c.thumbnail);n.textContent='';n.appendChild(window.rawEl(c&&c.title||i.name||i.sd.slice(0,16)+'…'));s.textContent='';
   const ch=c&&/^(?:lbry:\/\/)?(@[^#/:]+)/.exec(c.url||'');if(ch){s.appendChild(window.rawEl(ch[1]));s.append(' · ')}s.append(T(k)+(i.size?' · '+size(i.size):''));
   p.textContent='';if(u){const m=new Image();m.alt='';m.loading='lazy';m.onerror=()=>{p.textContent=(/\.([a-z0-9]{1,5})$/i.exec(i.name||'')||[0,T(k)])[1].toUpperCase()};m.src=u;p.appendChild(m)}else p.textContent=(/\.([a-z0-9]{1,5})$/i.exec(i.name||'')||[0,T(k)])[1].toUpperCase()};
  b.onclick=async()=>{if(!on&&!sure){sure=setTimeout(()=>{sure=0;if(!on)b.textContent=T('Sperren')},4000);b.textContent=T('Wirklich sperren?');return}clearTimeout(sure);sure=0;b.disabled=true;
   try{const j=await (await fetch('/api/bridge/block?hash='+i.sd+'&on='+(on?0:1),{method:'POST'})).json();if(!j.ok)throw 0;on=!on;r.classList.toggle('off',on);b.textContent=T(on?'Freigeben':'Sperren')}catch(e){b.textContent=T('Fehler')}b.disabled=false};
  show();r.show=show;t.append(n,s);r.append(p,t,b);return r};
 const more=async()=>{foot.textContent=T('Lade …');let j;try{j=await (await fetch('/api/bridge/items?id='+x.id+'&off='+off)).json()}catch(e){j=null}
  if(!f.isConnected)return;if(!j||!j.ok){foot.textContent=T('Der Node antwortet nicht.');return}
  if(!j.known){foot.textContent=T('Dieser Seeder läuft mit einer älteren Version. Sie meldet nur einzelne Teile, deshalb gibt es keine Liste.');return}
  const rows=j.items.map(row);l.append(...rows);off+=j.items.length;foot.textContent='';
  if(!j.total)foot.textContent=T('Dieser Seeder bietet gerade nichts an.');else if(off<j.total&&j.items.length){const b=mk('button','alt',T('Weitere anzeigen')+' ('+nf(j.total-off)+')');b.type='button';b.style.width='100%';b.onclick=more;foot.appendChild(b)}
  for(let a=0;a<rows.length&&f.isConnected;a+=10){const g=rows.slice(a,a+10);try{const q=await (await fetch('/api/bridge/titles?sd='+g.map(r=>r.dataset.sd).join(','))).json();(q.items||[]).forEach(c=>{const r=g.find(r=>r.dataset.sd===String(c.sd_hash).toLowerCase()&&!r.named);if(r){r.named=true;r.show(c)}})}catch(e){break}}};
 more()}
window.brSeed={load,place,source,open,get all(){return all}};
})();
