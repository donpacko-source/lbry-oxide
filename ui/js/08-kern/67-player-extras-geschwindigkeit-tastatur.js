/* ---- Player-Extras: Geschwindigkeit, Tastatur, Doppeltippen ±10 s, Weiter-bei, Bild-in-Bild, Mediensteuerung ---- */
(function(){
 const v=$('player'),box=$('playbox');if(!v||!box)return;
 const RATES=[0.5,0.75,1,1.25,1.5,2],fmt=t=>{t=Math.max(0,Math.floor(t));const h=Math.floor(t/3600),m=Math.floor(t%3600/60),s=t%60;return(h?h+':'+String(m).padStart(2,'0'):m)+':'+String(s).padStart(2,'0')};
 let rate=parseFloat(lsGet('rate',''));if(!RATES.includes(rate))rate=1;
 const acts=box.querySelector('.pacts');
 const mkb=(id,txt,title)=>{const b=document.createElement('button');b.type='button';b.id=id;b.className='ib ibt';b.title=title;b.setAttribute('aria-label',title);b.textContent=txt;return b};
 const rb=mkb('prate',rate+'×','Geschwindigkeit');
 const applyRate=()=>{try{v.defaultPlaybackRate=rate;v.playbackRate=rate}catch(e){}rb.textContent=rate+'×'};
 rb.onclick=()=>{rate=RATES[(RATES.indexOf(rate)+1)%RATES.length];lsSet('rate',String(rate));applyRate();fx(rate+'×')};
 if(acts)acts.insertBefore(rb,acts.firstChild);
 if(document.pictureInPictureEnabled&&acts){const pb=mkb('ppip','PiP','Bild-in-Bild');pb.onclick=async()=>{try{if(document.pictureInPictureElement)await document.exitPictureInPicture();else await v.requestPictureInPicture()}catch(e){}};acts.insertBefore(pb,rb)}
 ['loadedmetadata','play'].forEach(ev=>v.addEventListener(ev,applyRate));
 /* kurze Einblendung über dem Video */
 const fxEl=document.createElement('div');fxEl.id='pfx';document.body.appendChild(fxEl);let fxT=0;
 function fx(txt,cx){const r=v.getBoundingClientRect();if(!r.width)return;const sz=84,x=cx==null?r.left+r.width/2:r.left+r.width*cx,y=r.top+r.height/2;fxEl.textContent=txt;fxEl.style.left=Math.max(4,Math.min(innerWidth-sz-4,x-sz/2))+'px';fxEl.style.top=Math.max(4,y-sz/2)+'px';fxEl.style.display='flex';requestAnimationFrame(()=>fxEl.classList.add('on'));clearTimeout(fxT);fxT=setTimeout(()=>{fxEl.classList.remove('on');setTimeout(()=>{if(!fxEl.classList.contains('on'))fxEl.style.display='none'},180)},650)}
 const seek=d=>{if(!(v.duration>0)||!isFinite(v.duration)){return}v.currentTime=Math.max(0,Math.min(v.duration-0.2,v.currentTime+d))};
 const open=()=>box.style.display!=='none'&&!!v.getAttribute('src');
 /* Tastatur */
 document.addEventListener('keydown',e=>{
  if(e.ctrlKey||e.metaKey||e.altKey||!open())return;
  const t=e.target;if(t&&(/^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName)||t.isContentEditable))return;
  if(NAV&&NAV.ov&&NAV.ov.some(k=>k!=='play'))return;
  const k=e.key;let h=true;
  if(k===' '||k==='k'||k==='K'){if(t&&/^(BUTTON|A)$/.test(t.tagName)&&k===' ')return;v.paused?v.play().catch(()=>{}):v.pause()}
  else if(k==='ArrowLeft'){seek(-5);fx('−5 s',.2)}else if(k==='ArrowRight'){seek(5);fx('+5 s',.8)}
  else if(k==='j'||k==='J'){seek(-10);fx('−10 s',.2)}else if(k==='l'||k==='L'){seek(10);fx('+10 s',.8)}
  else if(k==='ArrowUp'){v.volume=Math.min(1,v.volume+.05);fx(Math.round(v.volume*100)+' %')}else if(k==='ArrowDown'){v.volume=Math.max(0,v.volume-.05);fx(Math.round(v.volume*100)+' %')}
  else if(k==='m'||k==='M'){v.muted=!v.muted;fx(v.muted?'stumm':'Ton')}
  else if(k==='f'||k==='F'){if(document.fullscreenElement)document.exitFullscreen();else if(v.requestFullscreen)v.requestFullscreen().catch(()=>{})}
  else if(k==='>'||k==='.'&&e.shiftKey){rate=RATES[Math.min(RATES.length-1,RATES.indexOf(rate)+1)];lsSet('rate',String(rate));applyRate();fx(rate+'×')}
  else if(k==='<'||k===','&&e.shiftKey){rate=RATES[Math.max(0,RATES.indexOf(rate)-1)];lsSet('rate',String(rate));applyRate();fx(rate+'×')}
  else if(/^[0-9]$/.test(k)&&v.duration>0){v.currentTime=v.duration*(+k)/10}
  else h=false;
  if(h)e.preventDefault()});
 /* Doppeltippen: links −10 s, rechts +10 s, Mitte Pause/Start (unten bleibt die Bedienleiste frei) */
 let lt=0,lx=0;
 v.addEventListener('touchend',e=>{
  if(e.changedTouches.length!==1||!open())return;
  const tc=e.changedTouches[0],r=v.getBoundingClientRect(),x=(tc.clientX-r.left)/r.width,y=(tc.clientY-r.top)/r.height;
  if(y>.8||y<0)return;
  const n=Date.now();
  if(n-lt<320&&Math.abs(x-lx)<.3){
   e.preventDefault();lt=0;
   if(x<.34){seek(-10);fx('−10 s',.18)}else if(x>.66){seek(10);fx('+10 s',.82)}else{v.paused?v.play().catch(()=>{}):v.pause()}
  }else{lt=n;lx=x}
 },{passive:false});
 /* Weiter bei letzter Position (wie bei YouTube), mit "Von vorn" */
 const chip=document.createElement('div');chip.id='presume';const ct=document.createElement('span'),cb=document.createElement('button');cb.type='button';cb.className='alt';cb.textContent='Von vorn';chip.appendChild(ct);chip.appendChild(cb);document.body.appendChild(chip);let chipT=0;
 const chipHide=()=>{chip.style.display='none';clearTimeout(chipT)};cb.onclick=()=>{try{v.currentTime=0}catch(e){}chipHide()};
 v.addEventListener('loadedmetadata',()=>{
  chipHide();
  if(lsGet('autoresume','1')==='0'||typeof playLive!=='undefined'&&playLive||typeof playInfo==='undefined'||!playInfo)return;
  if(v.currentTime>1)return;
  const sm=seenMap[playInfo.sd];if(!sm||seenState(playInfo.sd)!=='part'||!(v.duration>0)||sm.p>=v.duration*.9)return;
  try{v.currentTime=Math.max(0,sm.p-3)}catch(e){return}
  ct.textContent='Weiter bei '+fmt(sm.p);const r=v.getBoundingClientRect();chip.style.left=Math.max(8,r.left+10)+'px';chip.style.top=Math.max(8,r.top+10)+'px';chip.style.display='flex';chipT=setTimeout(chipHide,7000)});
 v.addEventListener('emptied',chipHide);
 /* Mediensteuerung (Sperrbildschirm, Kopfhörertasten, Benachrichtigung) */
 if('mediaSession' in navigator){
  const ms=navigator.mediaSession,set=(a,f)=>{try{ms.setActionHandler(a,f)}catch(e){}};
  set('play',()=>v.play().catch(()=>{}));set('pause',()=>v.pause());
  set('seekbackward',d=>seek(-((d&&d.seekOffset)||10)));set('seekforward',d=>seek((d&&d.seekOffset)||10));
  set('seekto',d=>{if(d&&typeof d.seekTime==='number'){try{v.currentTime=d.seekTime}catch(e){}}});
  /* AUTOPIP-V1: Beim Verlassen von Tab/App Bild-in-Bild öffnen (Chrome ab 134 am PC; abschaltbar in den Einstellungen) */
  set('enterpictureinpicture',async()=>{if(lsGet('autopip','1')==='0'||v.paused||v.ended||document.pictureInPictureElement)return;try{await v.requestPictureInPicture()}catch(e){}});
  const meta=()=>{try{if(!playInfo)return;let m={};try{m=(typeof metaMap!=='undefined'&&metaMap[playInfo.sd])||{}}catch(e){}const th=m.th&&thumbSrc(m.th);ms.metadata=new MediaMetadata({title:playInfo.title||m.t||'',artist:m.ch||'LBRY Oxide',artwork:th?[{src:location.origin+th,sizes:'512x512',type:'image/jpeg'}]:[]})}catch(e){}};
  v.addEventListener('loadedmetadata',meta);v.addEventListener('play',meta);
  let pw=0;v.addEventListener('timeupdate',()=>{const n=Date.now();if(n-pw<1000)return;pw=n;try{if(v.duration>0&&isFinite(v.duration))ms.setPositionState({duration:v.duration,playbackRate:v.playbackRate||1,position:Math.min(v.currentTime,v.duration)})}catch(e){}});
  v.addEventListener('playing',()=>{try{ms.playbackState='playing'}catch(e){}});v.addEventListener('pause',()=>{try{ms.playbackState='paused'}catch(e){}})}
})();

