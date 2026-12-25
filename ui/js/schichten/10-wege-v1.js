/*WEGE-V1*/
(function(){
const $=id=>document.getElementById(id),T=x=>window.tr?window.tr(x):x;
const ROWS=[
 {k:'direct_client',n:'Direkt holen',t:'Du holst Blobs selbst bei einem Seeder, wenn du ihn erreichen kannst. Die Brücke nennt nur den Seeder.',w:'Der Seeder sieht deine IP-Adresse',roles:['seed'],def:'0',why:'Nur in der Rolle Seeder'},
 {k:'direct_first',n:'Direkt zuerst (Test)',t:'Zum Prüfen: Blöcke zuerst direkt bei dem Seeder holen, der auf „Wer hat das noch?“ geantwortet hat, erst danach über Brücke und Peers. Wirkt nur mit „Direkt holen“ und nach „Wer hat das noch?“.',w:'Der Seeder sieht deine IP-Adresse',roles:['seed'],def:'0',why:'Nur in der Rolle Seeder'},
 {k:'offer_direct_ok',n:'Direkt verbinden',t:'Andere LBRY-Oxide-Nodes holen Blobs über iroh direkt bei dir, auch wenn dein Port zu ist. Schneller und entlastet die Brücke.',w:'Andere sehen deine IP-Adresse',roles:['seed'],def:'0',why:'Nur in der Rolle Seeder'},
 {k:'portmap',n:'Ports automatisch freigeben',t:'Dein Node bittet den Router, den Port zu öffnen (UPnP, NAT-PMP, IPv6). Klappt das, gibst du direkt ab, ohne Brücke. Von Hand geöffnete Ports gehen genauso.',w:'',roles:['aus','seed','serve'],def:'1',why:'Wähle zuerst im Reiter „Netz“ eine Rolle.'}];
let role='aus',roleAt=0,cfg={};
function sw(on,dis,fn,label){const b=document.createElement('button');b.type='button';b.className='wg-sw';b.setAttribute('role','switch');b.setAttribute('aria-checked',on?'true':'false');b.setAttribute('aria-label',label);b.disabled=!!dis;if(!dis)b.onclick=fn;return b}
function val(k,def){const v=cfg[k];return (v===undefined||v==='')?def:v}
function row(n,t,w,on,dis,why,fn){const d=document.createElement('div');d.className='wg-row'+(dis?' off':'');const x=document.createElement('div');x.className='wg-tx';
 const b=document.createElement('b');b.textContent=T(n);x.appendChild(b);const s=document.createElement('small');s.textContent=T(t);x.appendChild(s);
 if(dis){const e=document.createElement('em');e.textContent=T(why);x.appendChild(e)}else if(w){const e=document.createElement('em');e.textContent=T(w);x.appendChild(e)}
 d.appendChild(x);if(fn)d.appendChild(sw(on,dis,fn,T(n)));return d}
function paint(){
 const box=$('wg_rows'),dir=$('wg_dir');if(!box||!dir)return;
 const sig=role+document.documentElement.classList.contains('phone')+JSON.stringify(cfg);if(paint.s===sig)return;paint.s=sig;
 box.textContent='';dir.textContent='';
 ROWS.forEach(R=>{if(R.k==='portmap'&&document.documentElement.classList.contains('phone'))return;const ok=R.roles.indexOf(role)>=0,on=val(R.k,R.def)==='1';
  box.appendChild(row(R.n,R.t,R.w,on,!ok,role==='aus'?'Wähle zuerst im Reiter „Netz“ eine Rolle.':R.why,()=>{const b={};b[R.k]=on?'0':'1';fetch('/api/settings',{method:'POST',body:JSON.stringify(b)}).then(()=>{cfg[R.k]=on?'0':'1';paint.s='';paint()})}))});
 const isb=role==='serve';
 dir.appendChild(row('Verzeichnis','Du merkst dir, welcher Seeder welche Blobs hat, und sagst anderen, wo sie fragen sollen. Bei einer Brücke ist das immer an.','',true,!isb,'Nur in der Rolle Brücke',null));
}
async function tick(){
 try{const b=await (await fetch('/api/bridge')).json();const m=b&&b.mode;if(m==='seed'||m==='serve'){role=m;roleAt=Date.now()}else if(Date.now()-roleAt>15000)role='aus'}catch(e){}
 try{const j=await (await fetch('/api/settings')).json();const c={};(j.settings||[]).forEach(x=>{c[x.key]=x.value===''?'':x.value});cfg=c}catch(e){}
 paint();
}
tick();setInterval(()=>{if(document.visibilityState==='visible'&&$('wg_rows')&&$('wg_rows').offsetParent)tick()},3000);
const b=document.querySelector('#br_tabs [data-bp=wg]');if(b)b.addEventListener('click',()=>setTimeout(tick,50));
})();
