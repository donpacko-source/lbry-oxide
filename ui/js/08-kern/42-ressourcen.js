/* ---- Ressourcen ---- */
let rsTimer=null;
const fmtUp=s=>s>=86400?Math.floor(s/86400)+' T '+Math.floor(s%86400/3600)+' h':s>=3600?Math.floor(s/3600)+' h '+Math.floor(s%3600/60)+' min':Math.floor(s/60)+' min';
function uiMem(){const e=$('ui_ram');if(!e||!e.offsetParent)return;const m=performance&&performance.memory;
 if(m&&m.usedJSHeapSize){e.textContent=fmt(m.usedJSHeapSize);$('ui_note').textContent='(JS-Speicher)'}else{e.textContent='nicht messbar';$('ui_note').textContent=''}
 $('ui_dom').textContent=document.getElementsByTagName('*').length.toLocaleString(LOC)+' Elemente'}
setInterval(qi(uiMem),3000);setTimeout(uiMem,800);
