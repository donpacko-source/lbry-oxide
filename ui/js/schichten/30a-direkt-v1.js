/*DIREKT-V1: Zwei Fragen, jede nur einmal. Alle: Was du schaust, auch weitergeben? (Start) Wer schon Seeder war: Auch ohne Brücke abgeben? (Node-Seite und „Netz“)*/
(function(){
const T=x=>window.tr?window.tr(x):x;
const way=()=>cur&&cur.way||null,done={},guest=()=>typeof GUEST!=='undefined'&&GUEST;
const Q={
 share:{key:'share_watched',b:'Was du schaust, auch weitergeben?',y:'Ja, weitergeben',n:'Nein, nur schauen',
  open:w=>!!w.share&&w.share.set==='',
  t:w=>['Beim Schauen lädt dein Node das Video ohnehin ganz. Mit Ja bleibt es liegen, bis er den Platz braucht, und andere laden es direkt bei dir. So kommt das Netz ohne große Server aus.',
   'Angeboten wird dann alles, was vollständig bei dir liegt, und deine IP-Adresse steht öffentlich dabei. Rechtlich bist du damit Anbieter, bei geschützten Filmen oder Musik kann das teuer werden.',
   w.phone?'Dein Handy gibt nur im WLAN ab, höchstens 2 GB am Tag. Ändern kannst du das jederzeit unter „Mitmachen“.':'Ändern kannst du das jederzeit unter „Mitmachen“.']},
 seed:{key:'seed_direct',b:'Auch ohne Brücke abgeben?',y:'Ja, direkt abgeben',n:'Nein, nur über eine Brücke',
  open:w=>!!w.mesh&&!w.mesh.asked&&w.role==='seed'&&!w.always&&w.giving!=='viewer',
  t:()=>['Andere LBRY Oxide können jetzt direkt bei dir laden, auch wenn dein Router zu ist. Dein Node trägt dafür deine vollständigen Videos mit deiner IP-Adresse ins LBRY-Netz ein, wie jeder LBRY-Seeder.']}};
function set(q,v){done[q.key]=1;paint();const b={};b[q.key]=v;fetch('/api/settings',{method:'POST',body:JSON.stringify(b)}).then(r=>r.json()).then(j=>{if(!j.ok)throw 0;if(cur&&cur.way&&cur.way.share&&q===Q.share)cur.way.share.set=v;if(typeof load==='function')setTimeout(load,2500)}).catch(()=>{done[q.key]=0;paint()})}
window.shareSet=v=>set(Q.share,v);
function paint(){const w=way();document.querySelectorAll('.mq').forEach(h=>{const q=Q[h.dataset.q||'seed'],on=!!w&&!guest()&&!done[q.key]&&q.open(w),k=on?T(q.b)+w.phone:'';if(h._k===k)return;h._k=k;h.hidden=!on;h.textContent='';if(!on)return;
  h.append(el('b',null,T(q.b)));q.t(w).forEach(x=>h.append(el('span',null,T(x))));const r=el('div'),y=el('button',null,T(q.y)),n=el('button','alt',T(q.n));y.type=n.type='button';y.onclick=()=>set(q,'1');n.onclick=()=>set(q,'0');r.append(y,n);h.append(r)})}
paint();setInterval(()=>{if(document.visibilityState==='visible')paint()},2000);
})();
