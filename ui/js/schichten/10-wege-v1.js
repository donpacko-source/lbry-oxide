/*WEGE-V1*/
(function(){
const $=id=>document.getElementById(id),T=x=>window.tr?window.tr(x):x;
const ROWS=[
 {k:'load_direct',n:'Direkt holen',t:'Gibt ein anderes LBRY Oxide ein Video von zu Hause ab, lädt dein Node direkt bei ihm, auch wenn beide Router zu sind.',w:'Der Seeder sieht deine IP-Adresse',roles:['aus','seed','serve'],def:'1'},
 {k:'seed_direct',n:'Direkt abgeben',t:'Andere LBRY Oxide laden direkt bei dir, auch wenn dein Port zu ist. Dein Node trägt dafür deine vollständigen Videos ins LBRY-Netz ein.',w:'Deine IP-Adresse steht dort dabei',roles:['seed'],def:'0',why:'Nur in der Rolle Seeder'},
 {k:'share_watched',n:'Weitergeben, was ich schaue',t:'Gesehenes bleibt auf deinem Node, bis er den Platz braucht, und andere LBRY Oxide laden es direkt bei dir, auch ohne offenen Port.',w:'Deine IP-Adresse steht öffentlich bei diesen Videos',roles:['aus','seed','serve'],def:'0'},
 {k:'portmap',n:'Ports automatisch freigeben',t:'Dein Node bittet den Router, den Port zu öffnen (UPnP, NAT-PMP, IPv6). Klappt das, gibst du direkt ab, ohne Brücke. Von Hand geöffnete Ports gehen genauso.',w:'',roles:['aus','seed','serve'],def:'1',why:'Wähle zuerst im Reiter „Netz“ eine Rolle.'}];
let role='aus',roleAt=0,cfg={},pm=null;
function sw(on,dis,fn,label){const b=document.createElement('button');b.type='button';b.className='wg-sw';b.setAttribute('role','switch');b.setAttribute('aria-checked',on?'true':'false');b.setAttribute('aria-label',label);b.disabled=!!dis;if(!dis)b.onclick=fn;return b}
function val(k,def){const v=cfg[k];return (v===undefined||v==='')?def:v}
function row(n,t,w,on,dis,why,fn){const d=document.createElement('div');d.className='wg-row'+(dis?' off':'');const x=document.createElement('div');x.className='wg-tx';
 const b=document.createElement('b');b.textContent=T(n);x.appendChild(b);const s=document.createElement('small');s.textContent=T(t);x.appendChild(s);
 if(dis){const e=document.createElement('em');e.textContent=T(why);x.appendChild(e)}else if(w){const e=document.createElement('em');e.textContent=T(w);x.appendChild(e)}
 d.appendChild(x);if(fn)d.appendChild(sw(on,dis,fn,T(n)));return d}
/*Was der Router zuletzt geantwortet hat. Ein Server mit eigener öffentlicher Adresse hat keinen*/
function router(){return !pm||pm.local_public||pm.v4==='aus'?'':pm.v4==='ok'||pm.v6==='ok'?'Freigegeben':pm.v4==='suche'?'Der Node fragt deinen Router …':'Keine Freigabe'}
function paint(){
 const box=$('wg_rows'),dir=$('wg_dir');if(!box||!dir)return;
 const sig=role+!!(window.szWay?szWay():{}).always+document.documentElement.classList.contains('phone')+JSON.stringify(cfg)+router()+FW.sig;if(paint.s===sig)return;paint.s=sig;
 box.textContent='';dir.textContent='';
 ROWS.forEach(R=>{if(R.k==='portmap'&&document.documentElement.classList.contains('phone')||R.k==='seed_direct'&&role!=='seed')return;const br=R.k==='seed_direct'&&role==='seed'&&!!(window.szWay?szWay():{}).always,ok=R.roles.indexOf(role)>=0&&!br,on=val(R.k,R.def)==='1'&&!br;
  box.appendChild(row(R.n,R.t,R.k==='portmap'&&on?router():R.w,on,!ok,br?'Du nutzt immer eine Brücke.':role==='aus'?'Wähle zuerst im Reiter „Netz“ eine Rolle.':R.why,()=>{const b={};b[R.k]=on?'0':'1';fetch('/api/settings',{method:'POST',body:JSON.stringify(b)}).then(()=>{cfg[R.k]=on?'0':'1';paint.s='';paint()})}))});
 if(FW.win)box.appendChild(row('Windows-Firewall',FW.text(),FW.note(),FW.on,!FW.can,FW.note(),()=>FW.set(!FW.on)));
 const isb=role==='serve';
 dir.appendChild(row('Verzeichnis','Du merkst dir, welcher Seeder welche Blobs hat, und sagst anderen, wo sie fragen sollen. Bei einer Brücke ist das immer an.','',true,!isb,'Nur in der Rolle Brücke',null));
}
async function tick(){
 try{const b=await (await fetch('/api/bridge')).json();const m=b&&b.mode;if(m==='seed'||m==='serve'){role=m;roleAt=Date.now()}else if(Date.now()-roleAt>15000)role='aus'}catch(e){}
 try{pm=await (await fetch('/api/portmap')).json()}catch(e){}
 await FW.load();
 try{const j=await (await fetch('/api/settings')).json();const c={};(j.settings||[]).forEach(x=>{c[x.key]=x.value===''?'':x.value});cfg=c}catch(e){}
 paint();
}
document.addEventListener('fw',paint);tick();setInterval(()=>{if(document.visibilityState==='visible'&&$('wg_rows')&&$('wg_rows').offsetParent)tick()},3000);
const b=document.querySelector('#br_tabs [data-bp=wg]');if(b)b.addEventListener('click',()=>setTimeout(tick,50));
})();
