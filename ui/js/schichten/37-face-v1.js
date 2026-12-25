/*FACE-V1*/
/* Kleine LBC-Zeichen (Betraege, Seitenmenue, Tab-Symbol) bekommen dasselbe Gesicht wie das Zeichen oben, solange das 3D-Logo nicht aktiv ist */
(function(){let n=0;const H=document.documentElement;
 const go=()=>{const lg=document.getElementById('logo');let v='';try{v=(lg&&(lg.style.getPropertyValue('--logo')||getComputedStyle(lg).getPropertyValue('--logo')))||''}catch(e){}
  const m=/url\((["']?)(data:image\/png;base64,[^"')]+)\1\)/.exec(v);
  if(!m){if(n++<60)setTimeout(go,150);return}
  const u=m[2];H.style.setProperty('--lbcface','url('+u+')');
  document.querySelectorAll('#side .brand img').forEach(b=>{if(!b.classList.contains('spr'))b.src=u});
  const ic=document.querySelector('link[rel=icon]');if(ic&&!(window.LG&&LG.spr))ic.href=u}
 setTimeout(go,300)})();
