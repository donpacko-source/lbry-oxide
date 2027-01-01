/*POLISH-V1*/
(function(){
const RX=/^(Noch kein|Nichts gefunden|Nichts in dieser|Keine [^.]{0,40} gefunden|Keine Videos|Keine Seiten|Keine Dreiecke|nicht erreichbar(?! [(·])|No [^.]{0,40}(yet|found)|Nothing found|Nothing in this|not reachable(?! [(·])|unreachable(?! [(·]))/i;
const ERX=/^(nicht erreichbar|not reachable|unreachable)/i;
let tm=0;
function scan(){tm=0;
 document.querySelectorAll('.nz-empty').forEach(e=>{const t=(e.textContent||'').trim();if(!RX.test(t)||t.length>150){e.classList.remove('nz-empty','nz-err')}});
 document.querySelectorAll('section div.mut,section div.sm,section p.mut,section div[id$=list],section div[id$=msg],section div[id$=box]').forEach(e=>{
  if(e.classList.contains('nz-empty')||e.children.length||e.closest('#chat,.chatlist,#player,.player,.rnr'))return;
  const t=(e.textContent||'').trim();if(!t||t.length>150||!RX.test(t))return;
  e.classList.add('nz-empty');if(ERX.test(t))e.classList.add('nz-err')})}
function q(){if(!tm)tm=setTimeout(scan,300)}
try{new MutationObserver(q).observe(document.body,{childList:true,subtree:true,characterData:true})}catch(e){}
scan();
})();
