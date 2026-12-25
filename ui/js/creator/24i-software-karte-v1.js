/*KARTEN SOFTWARE UND ORDNER: Platzhalter im Creator-Bereich, der Rest (24j, 24k) lädt erst beim Öffnen*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet||GUEST)return;
[['sw','Software','software',()=>window.swShow()],['od','Ordner','ordner',()=>window.odShow()]].forEach(([k,name,group,show])=>{
 const c=document.createElement('div');c.className='card';c.id=k+'_card';c.dataset.cpc=k;c.innerHTML='<h2>'+name+'</h2><div id="'+k+'_body"></div>';s.appendChild(c);
 const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k=k;b.textContent=name;b.onclick=()=>window.crSet(k);bar.appendChild(b);
 const cs=window.crSet;window.crSet=function(x){const r=cs.apply(this,arguments);if(x===k)teil(group).then(show).catch(()=>{});return r};
 if(s.dataset.cp===k)teil(group).then(show).catch(()=>{})});
})();
