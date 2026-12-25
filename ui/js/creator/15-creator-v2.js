/*CREATOR-V2*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet)return;
const tr=x=>(window.tr?window.tr(x):x);
const um=document.getElementById('upmine'),pc=document.getElementById('pubcard');
const c1=um&&um.closest('.card');if(c1)c1.dataset.cpc='ve';if(pc)pc.dataset.cpc='ve';
const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k='ve';b.textContent=tr('Veröffentlichen');b.onclick=()=>window.crSet('ve');bar.appendChild(b);
if(typeof pubOpen==='function'){const po=pubOpen;pubOpen=function(){window.crSet('ve',false);window.scrollTo(0,0);return po.apply(this,arguments)}}
})();
