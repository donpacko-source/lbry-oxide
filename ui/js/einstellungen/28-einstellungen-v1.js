/*EINSTELLUNGEN-V1: eine Liste mit dem aktuellen Stand, je Bereich eine kurze Seite, dazu die Suche über alles*/
(function(){
const sec=document.querySelector('section[data-tab=settings]'),home=$('set_home'),list=$('set_list'),q=$('set_q'),head=$('set_head'),none=$('set_none'),T=T0;if(!sec||!home)return;
const opt=id=>{const s=$(id);return s&&s.selectedOptions[0]?T(s.selectedOptions[0].textContent.trim()):''},def=id=>{const e=$(id);return e.value||(/[\d.]+/.exec(e.placeholder)||[''])[0]};
/*Schlüssel, Name, Zeichen, aktueller Stand*/
const A=[['look','Aussehen','<path d="M12 3a9 9 0 100 18c1.3 0 2-.9 2-1.9 0-1.5-1.2-1.7-1.2-2.9 0-1 .8-1.7 1.9-1.7H17a4 4 0 004-4C21 6.200 17 3 12 3z"/><path d="M7.500 11h.01M10 7.500h.01M14.500 7.500h.01"/>',()=>[$('set_look').value?opt('set_look'):'',opt('set_theme'),$('set_look').value?'':T((LAY_AC.find(x=>x[0]===lsGet('lay_ac',''))||LAY_AC[0])[1]),T('Schrift')+' '+opt('set_font').toLowerCase()]],
 ['anim','Animationen','<path d="M12 4l1.800 5.200L19 11l-5.200 1.800L12 18l-1.800-5.200L5 11l5.200-1.800z"/><path d="M19 16v4M17 18h4"/>',()=>[opt('set_anim'),opt('set_ring'),'Blobs '+opt('set_gfx').toLowerCase()]],
 ['play','Wiedergabe','<path d="M8 5.500v13l10.500-6.500z"/>',()=>[T($('set_autoplay').checked?'Sofort abspielen':'Startet nicht von selbst'),T({0:'fragt nie',1:'fragt beim Laden',2:'fragt immer'}[$('set_askm').value])]],
 ['nt','Benachrichtigungen','<path d="M6 16.500V11a6 6 0 0112 0v5.500l1.500 2h-15z"/><path d="M10 21h4"/>',()=>{const n=window.bellOff?bellOff():0;return[n?n+' '+T('abgewählt'):T('alles an')]}],
 ['wal','Wallet','<rect x="3" y="6" width="18" height="13" rx="3"/><path d="M3 10h18"/><circle cx="16.500" cy="14.500" r="1.200"/>',()=>{const p=def('st_pay'),l=def('st_lock');return[p?T('Grenze')+' '+p+' LBC':'',l?+l>0?T('sperrt nach')+' '+l+' min':T('sperrt nie'):'']}],
 ['acc','Zugriff','<circle cx="9" cy="8" r="3.200"/><path d="M3 20c.8-3.600 3-5.500 6-5.500s5.200 1.900 6 5.500"/><path d="M17 5.500a3 3 0 010 5.600M18.500 14.800c1.600.8 2.600 2.400 3 5.200"/>',()=>[window.hmOn?T('Heimnetz an'):'',gInfo&&(gInfo.enabled||!window.hmOn)?T(gInfo.enabled?'Gäste an':'Gäste aus'):'',T($('set_vis').checked?'im LBRY-Netz sichtbar':'im LBRY-Netz unsichtbar')]],
 ['srv','Server','<rect x="3" y="4" width="18" height="6" rx="2"/><rect x="3" y="14" width="18" height="6" rx="2"/><path d="M7 7h.01M7 17h.01"/>',()=>[T(['st_refl','st_hubs','st_cmt'].some(i=>$(i).value)?'Eigene Server':'Alles Standard')]]];
if(DROID)A.unshift(['mob','Handy & Akku','<rect x="7" y="2.500" width="10" height="19" rx="2.500"/><path d="M11 18.500h2"/>',()=>[T(enName()),droid.app?T(droid.bat?'läuft im Hintergrund weiter':'Android darf die App beenden'):'']]);
const areas=()=>GUEST?A.slice(0,3):A;A.forEach(a=>sec.querySelectorAll('[data-sc='+a[0]+']').forEach(c=>{c.dataset.n=T(a[1])}));
let cur='',tm=[];
function paint(){list.textContent='';areas().forEach(([k,n,ic,st])=>{const b=document.createElement('button');b.type='button';b.className='seta';b.dataset.k=k;b.translate=false;b.innerHTML='<svg viewBox="0 0 24 24" aria-hidden="true">'+ic+'</svg><span><b></b><small></small></span><i aria-hidden="true">›</i>';b.querySelector('b').textContent=T(n);let s='';try{s=st().filter(Boolean).join(' · ')}catch(e){}b.querySelector('small').textContent=s;b.onclick=()=>open(k);list.appendChild(b)})}
/*Gast-Link und Sichtbarkeit kommen erst vom Node*/
function later(){tm.forEach(clearTimeout);tm=[500,2000].map(t=>setTimeout(()=>{if(!cur&&!q.value&&!sec.hidden)paint();gs()},t))}
const gs=window.setGs=()=>{$('acc_gsv').textContent=gInfo?T(gInfo.enabled?'an':'aus'):''};
function state(){sec.dataset.set=cur;home.hidden=!!cur;head.hidden=!cur;if(typeof navSync==='function')setTimeout(navSync,0)}
function open(k){const a=areas().find(x=>x[0]===k);if(!a)return;clear();cur=k;$('set_title').textContent=T(a[1]);if(k==='srv')hubLoad();if(k==='nt')bellRows();gs();flDiag();state();window.scrollTo(0,0)}
function start(){clear();cur='';paint();state();later()}
window.setOpen=open;window.setHome=()=>{start();window.scrollTo(0,0)};window.setIs=()=>!!cur;
$('set_back').textContent='‹ '+T('Einstellungen');$('set_back').onclick=window.setHome;
{const b=document.querySelector('#side [data-go=settings]');if(b)b.addEventListener('click',start,true)}
/*Suche: blendet in allen Bereichen nur die passenden Zeilen ein, die Schalter wirken dort sofort*/
const units=()=>[...sec.querySelectorAll('.sr,.srb')];let opened=[];
function clear(){q.value='';none.hidden=true;list.hidden=false;sec.querySelectorAll('.nohit').forEach(e=>e.classList.remove('nohit'));opened.forEach(d=>{d.open=false});opened=[]}
q.oninput=()=>{const v=q.value.trim().toLowerCase();if(!v){clear();sec.dataset.set='';paint();return}
 const ok=areas().map(a=>a[0]);sec.dataset.set='*';list.hidden=true;units().forEach(u=>{const t=u.nextElementSibling,i=t&&t.classList.contains('srt')?t:null,txt=(u.textContent+' '+(u.getAttribute('aria-label')||'')+' '+(i?i.textContent:'')).toLowerCase(),hit=txt.includes(v);u.classList.toggle('nohit',!hit);if(i)i.classList.toggle('nohit',!hit)});
 let n=0;sec.querySelectorAll('[data-sc]').forEach(c=>{const h=ok.includes(c.dataset.sc)&&[...c.querySelectorAll('.sr,.srb')].some(u=>!u.classList.contains('nohit')&&u.style.display!=='none');c.classList.toggle('nohit',!h);if(h&&c.style.display!=='none')n++});
 sec.querySelectorAll('.srm').forEach(d=>{const h=[...d.querySelectorAll('.sr')].some(u=>!u.classList.contains('nohit'));d.classList.toggle('nohit',!h);if(h&&!d.open){d.open=true;opened.push(d)}});sec.querySelectorAll('.srs').forEach(e=>e.classList.toggle('nohit',$('st_pay').closest('.sr').classList.contains('nohit')&&$('st_lock').closest('.sr').classList.contains('nohit')));none.hidden=n>0};
q.addEventListener('focus',()=>{if(!GUEST)hubLoad()});
sec.addEventListener('click',e=>{const b=e.target.closest('.sri');if(!b)return;const t=b.closest('.sr').nextElementSibling;t.hidden=!t.hidden;b.setAttribute('aria-expanded',String(!t.hidden))});
$('acc_ki').addEventListener('toggle',()=>{if($('acc_ki').open&&window.fdKiRender)window.fdKiRender()});
start()})();
