/*AUFNAHME-V1: Bildschirm und Kamera aufnehmen (Studio) und dieselben Quellen für Live. Aufgenommen wird im Browser, danach geht die Datei an den Node.*/
(function(){
const T=x=>window.tr?window.tr(x):x,md=navigator.mediaDevices;
const canScreen=!!(window.isSecureContext&&md&&md.getDisplayMedia),canCam=!!(window.isSecureContext&&md&&md.getUserMedia);
const mk=(t,c,x,st)=>{const e=document.createElement(t);if(c)e.className=c;if(x)e.textContent=T(x);if(st)e.style.cssText=st;return e};
/*Takt aus einem Worker: normale Zeitgeber bremst der Browser, sobald der Tab im Hintergrund ist*/
function ticker(fps,fn){let w=null,u='',t=0;try{u=URL.createObjectURL(new Blob(['setInterval(()=>postMessage(0),'+Math.round(1000/fps)+')'],{type:'text/javascript'}));w=new Worker(u);w.onmessage=fn}catch(e){t=setInterval(fn,1000/fps)}return()=>{if(w)w.terminate();clearInterval(t);if(u)URL.revokeObjectURL(u)}}
/*kind: cam | back | screen | both. Liefert {stream, stop, warn}. Alles, was geöffnet wurde, schließt stop() wieder.*/
window.recSource=async o=>{const open=[],end=[];let warn='';
 const stop=()=>{end.splice(0).forEach(f=>{try{f()}catch(e){}});open.forEach(s=>s.getTracks().forEach(t=>t.stop()))};
 try{const h=o.h||720,w=Math.round(h*16/9),scr=o.kind==='screen'||o.kind==='both';let video,main;
  if(scr){const s=await md.getDisplayMedia({video:{width:{max:w},height:{max:h},frameRate:{ideal:30,max:30}},audio:true});open.push(s);main=s;video=s.getVideoTracks()[0]}
  const cam=o.kind!=='screen';let cs=null;
  if(cam||o.mic){const v=cam?{width:{ideal:o.kind==='both'?640:w},height:{ideal:o.kind==='both'?360:h},frameRate:{ideal:30},facingMode:o.kind==='back'?'environment':'user'}:false;
   try{cs=await md.getUserMedia({video:v,audio:o.mic?{echoCancellation:true,noiseSuppression:true}:false})}catch(e){if(!scr)throw e;warn=T('Kamera oder Mikrofon nicht freigegeben, es läuft nur der Bildschirm.')}
   if(cs)open.push(cs)}
  if(!main){main=cs;video=cs.getVideoTracks()[0]}
  if(o.kind==='both'&&cs){const play=s=>{const e=document.createElement('video');e.muted=true;e.playsInline=true;e.srcObject=new MediaStream(s.getVideoTracks());return e.play().then(()=>e)};
   const a=await play(main),b=await play(cs),c=document.createElement('canvas'),x=c.getContext('2d',{alpha:false});c.width=a.videoWidth&~1;c.height=a.videoHeight&~1;
   const draw=()=>{const W=c.width,H=c.height;x.fillStyle='#000';x.fillRect(0,0,W,H);const f=Math.min(W/a.videoWidth,H/a.videoHeight),aw=a.videoWidth*f,ah=a.videoHeight*f;x.drawImage(a,(W-aw)/2,(H-ah)/2,aw,ah);
    const d=Math.round(Math.min(W,H)*.26),m=Math.round(d*.12),q=Math.min(b.videoWidth,b.videoHeight),X=W-d-m,Y=H-d-m;x.save();x.beginPath();x.arc(X+d/2,Y+d/2,d/2,0,7);x.clip();x.translate(2*X+d,0);x.scale(-1,1);x.drawImage(b,(b.videoWidth-q)/2,(b.videoHeight-q)/2,q,q,X,Y,d,d);x.restore();x.lineWidth=Math.max(2,d*.02);x.strokeStyle='rgba(255,255,255,.85)';x.beginPath();x.arc(X+d/2,Y+d/2,d/2,0,7);x.stroke()};
   draw();end.push(ticker(30,draw));const s=c.captureStream(30);open.push(s);video=s.getVideoTracks()[0];end.push(()=>{a.srcObject=null;b.srcObject=null})}
  /*Ton: Bildschirm und Mikrofon zusammenmischen*/
  const au=[main,cs].filter((s,i,l)=>s&&l.indexOf(s)===i&&s.getAudioTracks().length);let audio=null;
  if(au.length>1){const ac=new AudioContext();if(ac.state==='suspended')await ac.resume();const d=ac.createMediaStreamDestination();au.forEach(s=>ac.createMediaStreamSource(new MediaStream(s.getAudioTracks())).connect(d));audio=d.stream.getAudioTracks()[0];end.push(()=>ac.close())}else if(au.length)audio=au[0].getAudioTracks()[0];
  if(scr&&o.mic&&cs&&!cs.getAudioTracks().length)warn=warn||T('Kein Mikrofon gefunden.');
  const st=new MediaStream(audio?[video,audio]:[video]);
  /*„Freigabe beenden“ im Browser beendet auch die Aufnahme*/
  main.getVideoTracks()[0].addEventListener('ended',()=>{if(o.onend)o.onend()});
  return{stream:st,stop,warn}}catch(e){stop();throw e}};
window.recCan={screen:canScreen,cam:canCam};
const noScreen='Bildschirm aufnehmen geht im Browser nur am PC. Auf dem Handy nimm den Bildschirmrekorder deines Telefons und lade die Datei hier hoch.';

/* ---- Aufnahme im Studio ---- */
const card=document.getElementById('st_card'),file=document.getElementById('st_file');if(!card||!file)return;
const box=mk('div',null,null,'margin-top:12px;padding:14px;border:1px solid var(--bd);border-radius:12px');box.id='rc_box';box.hidden=true;file.parentNode.after(box);
const ob=mk('button','alt','Aufnehmen');ob.type='button';ob.id='rc_open';ob.onclick=()=>{if(R)return;box.hidden=!box.hidden};file.parentNode.appendChild(ob);
box.appendChild(mk('b',null,'Aufnehmen'));
const sel=(id,l,a)=>{const s=mk('select','pf');s.id=id;s.setAttribute('aria-label',T(l));s.style.margin='10px 0 0';a.forEach(([v,t,off])=>{const p=mk('option',null,t);p.value=v;p.disabled=!!off;s.appendChild(p)});set.appendChild(s);return s};
const set=mk('div');box.appendChild(set);
const kind=sel('rc_k','Quelle',[['screen','Bildschirm',!canScreen],['both','Bildschirm mit Kamera in der Ecke',!canScreen||!canCam],['cam','Kamera',!canCam],['back','Rückkamera (Handy)',!canCam]]);kind.value=canScreen?'screen':'cam';
const qual=sel('rc_h','Qualität',[['720','Normal (720p)'],['1080','Hoch (1080p)']]);
const ml=mk('label','sm',null,'display:flex;gap:8px;align-items:center;margin-top:10px'),mic=mk('input');mic.type='checkbox';mic.id='rc_m';mic.checked=true;ml.append(mic,mk('span',null,'Mikrofon aufnehmen'));set.appendChild(ml);
if(!canCam)set.appendChild(mk('div','sm mut','Aufnehmen geht hier nicht: Der Browser erlaubt Kamera und Bildschirm nur über localhost oder HTTPS.','margin-top:10px;line-height:1.5'));else if(!canScreen)set.appendChild(mk('div','sm mut',noScreen,'margin-top:10px;line-height:1.5'));
const pv=mk('video',null,null,'width:100%;max-height:40vh;background:#000;border-radius:10px;margin-top:10px');pv.id='rc_v';pv.muted=true;pv.playsInline=true;pv.hidden=true;box.appendChild(pv);
const row=mk('div','inl',null,'margin-top:12px;align-items:center'),go=mk('button',null,'Aufnahme starten'),pa=mk('button','alt','Pause'),tm=mk('span','sm mut',null,'font-variant-numeric:tabular-nums');go.id='rc_go';pa.id='rc_pa';tm.id='rc_t';[go,pa].forEach(b=>b.type='button');pa.style.display='none';go.disabled=!canCam;row.append(go,pa,tm);box.appendChild(row);
const msg=mk('div','sm mut',null,'margin-top:8px;line-height:1.5');msg.id='rc_msg';box.appendChild(msg);const keep=mk('div','inl',null,'margin-top:8px');box.appendChild(keep);
const say=t=>{msg.textContent=t||''};let R=null;
/*MP4 mit H.264 spielt überall, sonst WebM*/
const TY=[['video/mp4;codecs=avc1.640028,mp4a.40.2','mp4'],['video/webm;codecs=vp9,opus','webm'],['video/webm;codecs=vp8,opus','webm'],['video/webm','webm']];
const ty=()=>window.MediaRecorder&&TY.find(t=>MediaRecorder.isTypeSupported(t[0]));
const lock=e=>{e.preventDefault();e.returnValue=''};
const clock=s=>{s=Math.floor(s);const h=Math.floor(s/3600);return(h?h+':':'')+String(Math.floor(s/60)%60).padStart(h?2:1,'0')+':'+String(s%60).padStart(2,'0')};
function ui(on){set.hidden=on;pv.hidden=!on;pa.style.display=on?'':'none';go.textContent=T(on?'Aufnahme beenden':'Aufnahme starten');pa.textContent=T('Pause');if(!on)tm.textContent=''}
async function start(){const t=ty();if(!t){say(T('Dieser Browser kann nicht aufnehmen.'));return}go.disabled=true;keep.textContent='';say('');let src=null;
 try{src=await window.recSource({kind:kind.value,h:+qual.value,mic:mic.checked,onend:()=>finish()});const hi=qual.value==='1080';
  const rec=new MediaRecorder(src.stream,{mimeType:t[0],videoBitsPerSecond:hi?6000000:3000000,audioBitsPerSecond:128000});
  const r=R={src,rec,ext:t[1],type:t[0].split(';')[0],parts:[],size:0,t:0,at:performance.now(),bad:''};
  rec.ondataavailable=e=>{if(e.data&&e.data.size){r.parts.push(e.data);r.size+=e.data.size}};rec.onerror=e=>{r.bad=String(e.error&&e.error.message||'');finish()};
  rec.start(1000);pv.srcObject=src.stream;pv.play().catch(()=>{});ui(true);say(src.warn);window.addEventListener('beforeunload',lock);
  r.iv=setInterval(()=>{tm.textContent='● '+clock(len(r))+' · '+Math.round(r.size/1048576)+' MB'},500)
 }catch(e){if(src)src.stop();R=null;ui(false);say(e&&e.name==='NotAllowedError'?T('Nicht freigegeben. Erlaube Kamera, Mikrofon oder Bildschirm im Browser und versuche es noch einmal.'):e&&/^(NotFound|Overconstrained)Error$/.test(e.name)?T('Keine Kamera oder kein Mikrofon gefunden.'):T('Aufnahme nicht möglich')+': '+(e&&e.message||e))}finally{go.disabled=false}}
const len=r=>(r.t+(r.rec.state==='recording'?performance.now()-r.at:0))/1000;
pa.onclick=()=>{const r=R;if(!r)return;if(r.rec.state==='recording'){r.t+=performance.now()-r.at;r.rec.pause();pa.textContent=T('Weiter')}else if(r.rec.state==='paused'){r.at=performance.now();r.rec.resume();pa.textContent=T('Pause')}};
async function finish(){const r=R;if(!r||r.done)return;r.done=true;go.disabled=pa.disabled=true;clearInterval(r.iv);
 if(r.rec.state!=='inactive')await new Promise(ok=>{r.rec.addEventListener('stop',ok,{once:true});try{r.rec.stop()}catch(e){ok()}});
 r.src.stop();pv.srcObject=null;ui(false);go.disabled=pa.disabled=false;
 const d=new Date(),z=n=>String(n).padStart(2,'0'),name='aufnahme-'+d.getFullYear()+z(d.getMonth()+1)+z(d.getDate())+'-'+z(d.getHours())+z(d.getMinutes())+z(d.getSeconds())+'.'+r.ext;
 const blob=new Blob(r.parts,{type:r.type});if(!blob.size){R=null;window.removeEventListener('beforeunload',lock);say(T('Es wurde nichts aufgenommen.'));return}
 send(blob,name)}
/*Die Aufnahme bleibt im Browser, bis der Node sie sicher hat*/
function send(blob,name){keep.textContent='';go.disabled=true;const x=new XMLHttpRequest();x.open('POST','/api/upload/put?name='+encodeURIComponent(name));say(T('Aufnahme wird übertragen')+' …');
 x.upload.onprogress=e=>{if(e.lengthComputable)say(T('Aufnahme wird übertragen')+' … '+Math.floor(100*e.loaded/e.total)+' %')};
 const fail=t=>{go.disabled=false;R=null;say(T('Übertragung fehlgeschlagen')+': '+T(t)+'. '+T('Die Aufnahme ist noch hier. Schließe die Seite nicht, bevor sie gesichert ist.'));
  const a=mk('button',null,'Noch einmal übertragen');a.type='button';a.onclick=()=>send(blob,name);const s=mk('button','alt','Auf diesem Gerät speichern');s.type='button';s.onclick=()=>{const l=document.createElement('a'),u=URL.createObjectURL(blob);l.href=u;l.download=name;document.body.appendChild(l);l.click();l.remove();setTimeout(()=>URL.revokeObjectURL(u),60000);window.removeEventListener('beforeunload',lock)};keep.append(a,s)};
 x.onerror=()=>fail('nicht erreichbar');
 x.onload=async()=>{let j={};try{j=JSON.parse(x.responseText)}catch(e){}if(!j.ok){fail(j.error||'Fehler');return}
  window.removeEventListener('beforeunload',lock);say(T('Aufnahme wird fertig gemacht')+' …');
  try{const m=await (await fetch('/api/studio/mend?name='+encodeURIComponent(j.name),{method:'POST'})).json();if(!m.ok)say(T(m.error))}catch(e){}
  R=null;go.disabled=false;say('');box.hidden=true;window.studioOpen(j.name)};
 x.send(blob)}
go.onclick=()=>{if(R)finish();else start()};
if(!canScreen){const k=document.getElementById('fd_lvk');if(k)k.querySelectorAll('option').forEach(o=>{if(o.value==='screen'||o.value==='both')o.disabled=true})}
})();
