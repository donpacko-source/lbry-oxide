/*YOUTUBE-KARTE-V1: Platzhalter im Creator-Bereich, der Rest (24f) lädt erst beim Öffnen*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet||GUEST)return;
const c=document.createElement('div');c.className='card';c.id='yt_card';c.dataset.cpc='yt';c.innerHTML='<h2>YouTube</h2><div id="yt_body"></div>';s.appendChild(c);
const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k='yt';b.textContent='YouTube';b.onclick=()=>window.crSet('yt');bar.appendChild(b);
const cs=window.crSet;window.crSet=function(k){const r=cs.apply(this,arguments);if(k==='yt')teil('youtube').then(()=>window.ytShow()).catch(()=>{});return r};
if(s.dataset.cp==='yt')teil('youtube').catch(()=>{});
})();
