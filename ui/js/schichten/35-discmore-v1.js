/*DISCMORE-V1*/
/* Entdecken: endloses Nachladen. Der Knopf "Mehr" bleibt als Rückfall, die Seite füllt sich aber von selbst, solange er in Sichtweite ist. */
(function(){
const b=document.getElementById('discmore');if(!b)return;
let last=0;
function tick(){
 try{
  if(document.visibilityState!=='visible'||b.style.display==='none'||!b.offsetParent||b.disabled)return;
  if(typeof disc==='undefined'||disc.busy||!disc.more||disc.items.length>=300)return;
  const r=b.getBoundingClientRect();
  if(r.top<window.innerHeight+900&&Date.now()-last>600){last=Date.now();discLoad(true)}
 }catch(e){}
}
setInterval(tick,500);
window.addEventListener('scroll',tick,{passive:true});
})();
