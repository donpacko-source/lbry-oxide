/* ---- Herzschlag: welche lokalen Videos werden gerade von anderen geladen ---- */
let PULSE={};
function pulsePaint(root){(root||document).querySelectorAll('.vc[data-sd]').forEach(d=>{const p=PULSE[d.dataset.sd],th=d.querySelector('.th');if(!th)return;
 const old=th.querySelector('.bdg');
 if(!p){d.classList.remove('beat');if(old)old.remove();return}
 const dur=Math.max(.7,2.6-Math.min(p.n,40)*.05).toFixed(2)+'s';d.style.setProperty('--bt',dur);d.classList.add('beat');
 const txt=p.ago<90?'wird geladen':'von '+Math.max(1,Math.round(p.n))+' Blöcken geliefert';
 let b=old;if(!b){b=el('div','bdg');b.appendChild(el('i'));b.appendChild(el('span'));th.appendChild(b)}
 b.lastChild.textContent=txt;b.title=p.n+' Blöcke dieses Videos in der letzten Stunde an andere geliefert'})}
async function pulsePoll(){if(GUEST||document.hidden)return;try{const j=await (await fetch('/api/pulse')).json();if(j&&j.ok){PULSE=j.items||{};pulsePaint()}}catch(e){}}
if(!GUEST){setInterval(qi(pulsePoll),15000);setTimeout(pulsePoll,1500);
 new MutationObserver(ms=>{if(Object.keys(PULSE).length)ms.forEach(m=>m.addedNodes.forEach(n=>{if(n.nodeType===1)pulsePaint(n.matches&&n.matches('.vc')?n.parentNode:n)}))}).observe(document.body,{childList:true,subtree:true})}

