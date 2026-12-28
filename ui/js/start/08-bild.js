/*STARTBILD-V1: Welche Seite zuerst kommt, und was auf der Startseite steht, bis die echten Karten da sind*/
var STAB='abos';(function(){const r=document.documentElement,g=k=>{try{return localStorage.getItem(k)}catch(e){return null}},$=i=>document.getElementById(i),sec=t=>document.querySelector('section[data-tab="'+t+'"]');
 try{
  if(!window.GUEST_MODE){const t=g('tab');if(t&&['shorts','feed','suchen'].indexOf(t)<0&&sec(t))STAB=t;
   if(g('mseen')!=='1'){STAB='mitmachen';localStorage.setItem('mseen','1')}
   /*Die Adresse #/seite hat Vorrang*/
   const m=/^#\/([a-z]+)$/.exec(location.hash||'');if(m&&sec(m[1]))STAB=m[1];
   if(r.classList.contains('lo')&&['kanal','upload','wallet','subs'].indexOf(STAB)>=0)STAB='abos'}
  document.querySelectorAll('section[data-tab]').forEach(s=>{s.hidden=s.dataset.tab!==STAB});document.body.dataset.tab=STAB;
  document.querySelectorAll('#tabs button').forEach(b=>b.classList.toggle('on',b.dataset.t===STAB));document.querySelectorAll('#side [data-go]').forEach(b=>b.classList.toggle('on',b.dataset.go===STAB));
  if(r.classList.contains('docked'))$('side').classList.add('on');
  const B=BOOT,m=(B&&B.m)||g('feedmode')||'disc',grid={abos:'feed',disc:'discgrid',resume:'resgrid'}[m];
  [['feedabos','abos'],['feeddisc','disc'],['feedresume','resume']].forEach(x=>{$(x[0]).style.display=x[1]===m?'':'none'});
  document.querySelectorAll('#feedmode .fc').forEach(b=>b.classList.toggle('on',b.dataset.m===m));
  if(B){$('whoami').textContent=B.n;$('swc').hidden=false;const d=new Date(),z=n=>String(n).padStart(2,'0');$('hello').innerHTML=B.h.replace(/\[\d\d:\d\d\]/,'['+z(d.getHours())+':'+z(d.getMinutes())+']');
   $('chips').innerHTML=B.c;$('trk').innerHTML=B.k;if(grid)$(grid).innerHTML=B.g;document.querySelectorAll('#discord .fc').forEach(b=>b.classList.toggle('on',b.dataset.o===B.o))}
  else if(grid&&m!=='resume')$(grid).innerHTML='<div class="vc skel"><div class="th"></div><div class="l"></div><div class="l s"></div></div>'.repeat(3);
  if(window.i18nNode)['.top','#tabs','#side','section[data-tab="'+STAB+'"]'].forEach(q=>i18nNode(document.querySelector(q)))
 }catch(e){}
 if(window.klBau)try{klBau()}catch(e){}
 r.classList.remove('boot')})()