/*FACE-V2*/
/* Klassisches Logo: dieselben Drehbilder wie oben, einmal gezeichnet, fuer Seitenmenue, Betraege und Tab-Symbol */
(function(){const N=72,COLS=9,ROWS=8,FS=192,TG='data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7';let mine=false,busy=false;
 function build(){if(busy)return;busy=true;try{
  if(typeof LG==='undefined'||LG.spr||!LG.cv||!LG.draw||LG.mode==='load'){busy=false;return}
  const cv=LG.cv,cw=cv.width,side=cw*242/277,off=(cw-side)/2;
  const sh=document.createElement('canvas');sh.width=COLS*FS;sh.height=ROWS*FS;const x=sh.getContext('2d');
  const g0=LG.g,sk0=LG.sk;LG.g=0;let fr='';
  try{for(let i=0;i<N;i++){LG.draw(i/N*Math.PI*2,0);x.drawImage(cv,off,off,side,side,(i%COLS)*FS,((i/COLS)|0)*FS,FS,FS);if(!i)fr=(()=>{const f=document.createElement('canvas');f.width=f.height=128;f.getContext('2d').drawImage(cv,off,off,side,side,0,0,128,128);return f.toDataURL('image/png')})()}}
  finally{LG.g=g0;LG.sk=sk0;LG.last=null}
  const url=sh.toDataURL('image/png');
  let sty=document.getElementById('lgsty');if(!sty){sty=document.createElement('style');sty.id='lgsty';document.head.appendChild(sty)}
  sty.textContent='.lbci,#side .brand img.spr{background-image:url('+url+')!important;background-size:'+COLS*135+'% '+ROWS*135+'%!important;background-repeat:no-repeat!important}.lbci{background-position:0 0}#side .brand img{width:32px;height:32px;margin:-3px}';
  document.querySelectorAll('#side .brand img').forEach(b=>{b.src=TG;b.classList.add('spr');b._bp=null});
  document.querySelectorAll('.lbci').forEach(e=>{e._bp=null});
  LG.spr={n:N,cols:COLS,rows:ROWS};LG.fi=-1;mine=true;
  const ic=document.querySelector('link[rel=icon]');if(ic&&fr)ic.href=fr;
 }catch(e){}busy=false}
 setInterval(()=>{if(document.hidden)return;if(typeof LG!=='undefined'&&!LG.spr&&LG.cv&&LG.draw&&(window.lgReady===undefined||true))build()},1500);
})();
