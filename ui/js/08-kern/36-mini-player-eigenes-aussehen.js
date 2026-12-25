/* ---- Mini-Player: Größe des kleinen Videos ---- */
const mpScale=()=>({klein:.8,gross:1.35}[lsGet('mp_size','mittel')]||1);
(function(){const x=$('mp_size');x.value=lsGet('mp_size','mittel');x.onchange=()=>{lsSet('mp_size',x.value);if(window.mpFit)mpFit()}})();
