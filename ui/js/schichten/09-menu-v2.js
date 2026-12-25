/*MENU-V2*/
(function(){
const tr=s=>(window.tr?window.tr(s):s);
function mk(items,cur,cb,cls){const d=document.createElement('div');d.className='fchips ntb '+(cls||'');items.forEach(([k,t,own])=>{const b=document.createElement('button');b.type='button';b.className='fc'+(k===cur?' on':'')+(own?' ownonly':'');b.dataset.k=k;b.textContent=t;b.onclick=()=>cb(k);d.appendChild(b)});return d}
/* Node: Übersicht / Speicher / Datenverkehr / Blobs */
const NI=[['node','Übersicht'],['speicher','Speicher',1],['traffic','Datenverkehr',1],['blobs','Blobs',1]];
NI.forEach(([k])=>{const s=document.querySelector('section[data-tab='+k+']');if(!s)return;const bar=mk(NI,k,x=>showTab(x),'ownonly');bar.id='ntb_'+k;s.insertBefore(bar,s.firstChild)});
/* Netzwerk: Brücke / Reflector / Netz & Abgabe */
const ns=document.querySelector('section[data-tab=netz]');
if(ns){
 const kids=[].slice.call(ns.children);
 kids.forEach(c=>{let g='sz';if(c.id==='br_card')g='br';else if(c.id==='rn')g='rf';c.dataset.ngc=g});
 const NG=[['br','iroh'],['rf','Reflector'],['sz','Netz & Abgabe'],['cz','Gewicht']];
 let cur='br';try{const v=localStorage.getItem('nzg');if(v&&NG.some(x=>x[0]===v)&&!(v==='rf'&&DROID))cur=v}catch(e){}
 const set=k=>{cur=k;ns.dataset.ng=k;ns.querySelectorAll('.ntb .fc').forEach(b=>b.classList.toggle('on',b.dataset.k===k));try{localStorage.setItem('nzg',k)}catch(e){}};
 const bar=mk(NG,cur,set);bar.id='ntb_netz';[].forEach.call(bar.querySelectorAll('.fc'),b=>{if(b.dataset.k==='rf')b.classList.add('noph')});ns.insertBefore(bar,ns.firstChild);set(cur);
}
})();
