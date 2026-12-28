/*S1*/document.documentElement.classList.add('s1');
/*HUELLE-V1: Beim Öffnen steht sofort das letzte Bild der Startseite da (siehe 08-bild.js, gemerkt von 71-startbild.js). Bis dahin bleibt die
 Seite unsichtbar (html.boot): Vorher liefen in der ersten Sekunde Teile anderer Seiten, leere Listen und deutsche Texte durchs Bild.*/
var BOOT=null;(function(){const r=document.documentElement,g=k=>{try{return localStorage.getItem(k)}catch(e){return null}};r.classList.add('boot');
 try{let t=g('theme')||'auto';if(t==='auto')t=matchMedia('(prefers-color-scheme: light)').matches?'light':'dark';r.dataset.theme=t;
  /*Am PC ist alles größer und das Menü bleibt offen (Bedeutung siehe 50-seiten-wischen…, 51-layout-reiter)*/
  const pc=matchMedia('(pointer:fine)').matches&&screen.width>820,z=g('fsize')||(pc?'115':'100');r.classList.toggle('ampc',pc);document.body.style.zoom=z==='100'?'':z/100;
  if(!window.GUEST_MODE&&(g('sidepin')||(pc?'1':'0'))==='1'&&innerWidth>=(pc?1000:760))r.classList.add('docked');
  /*Zweiter Look (Einstellungen → Aussehen): eigene Datei, muss vor der Seite da sein, sonst blitzt der andere auf*/
  if(!window.GUEST_MODE&&g('look')==='klassisch'){r.classList.add('kl');if(pc&&innerWidth>=1000)r.classList.add('docked');
   document.write('<script src="/ui/klassisch.js?v='+encodeURIComponent(document.querySelector('meta[name=ui-v]').content)+'"><\/script>')}
  const b=window.GUEST_MODE?null:JSON.parse(g('boot')||'null');
  if(b&&b.u===document.querySelector('meta[name=ui-v]').content&&b.l===LANG&&b.lo===r.classList.contains('lo')){BOOT=b;if(b.t===t)r.style.cssText=b.hs;if(b.ph)r.classList.add('phone')}}catch(e){}
 document.body.dataset.v=g('vmode')||'big'})()