/*VIEWDEL-V1*/
(function(){
const H=document.documentElement,P=document.getElementById('player');if(!P)return;
let cur='';
const vo=()=>H.classList.contains('rl-vo');
const ok=h=>/^[0-9a-f]{96}$/i.test(h||'');
function del(h,beacon){if(!ok(h))return;try{if(beacon&&navigator.sendBeacon){navigator.sendBeacon('/api/streams/del/'+h)}else{fetch('/api/streams/del/'+h,{method:'POST',keepalive:true}).then(()=>{try{if(window.loadStreams)loadStreams()}catch(e){}}).catch(()=>{})}}catch(e){}}
function flush(beacon){if(vo()&&cur){const h=cur;cur='';del(h,beacon)}}
const op=window.play;
if(typeof op==='function')window.play=function(sd){if(vo()&&cur&&cur!==sd){const h=cur;cur='';del(h)}let l=[];try{l=allStreams||[]}catch(e){}/*Was schon da war (oder wenn die Liste noch fehlt): nicht löschen*/cur=l.length&&!l.some(z=>z.sd===sd&&(z.have>0||z.complete))?sd||'':'';return op.apply(this,arguments)};
P.addEventListener('ended',()=>setTimeout(()=>flush(false),400));
const pc=document.getElementById('playclose');if(pc)pc.addEventListener('click',()=>setTimeout(()=>flush(false),500));
window.addEventListener('pagehide',()=>flush(true));
document.addEventListener('visibilitychange',()=>{if(document.visibilityState==='hidden'&&P.paused&&P.ended)flush(true)});
})();
