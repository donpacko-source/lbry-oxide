/*CREATOR-V1*/
(function(){
const s=document.querySelector('section[data-tab=upload]');if(!s)return;
const mc=document.getElementById('mycontent');
[].slice.call(s.children).forEach(c=>{if(c.id!=='publist')c.dataset.cpc='up'});
if(mc){mc.dataset.cpc='pub';s.insertBefore(mc,s.firstChild)}
const NI=[['pub','Meine Inhalte'],['up','Hochladen']];
let cur='pub';try{const v=localStorage.getItem('crp');if(v==='up'||v==='pub')cur=v}catch(e){}
const bar=document.createElement('div');bar.className='fchips ntb ownonly';bar.id='ntb_cr';
NI.forEach(([k,t])=>{const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k=k;b.textContent=t;b.onclick=()=>window.crSet(k);bar.appendChild(b)});
s.insertBefore(bar,s.firstChild);
window.crCur=()=>cur;
window.crSet=(k,load)=>{cur=k;s.dataset.cp=k;bar.querySelectorAll('.fc').forEach(b=>b.classList.toggle('on',b.dataset.k===k));try{localStorage.setItem('crp',k)}catch(e){}if(k==='pub'&&load!==false)contentsOpen(true)};
window.crUp=()=>{window.crSet('up',false);showTab('upload')};
window.crSet(cur,false);
const mb=document.querySelector('#side [data-go=upload]');if(mb)mb.addEventListener('click',()=>window.crSet('pub',false),true);
})();
