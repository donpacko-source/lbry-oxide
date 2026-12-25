/*HOCHLADEN-V1: erkennt vor dem Hochladen am Namen und am Anfang der Datei, was es ist, und führt durch die nächsten Schritte. Veröffentlicht wird erst nach „Prüfen“ und Passwort*/
(function(){
const T=T0,view=async(f,a,b)=>new DataView(await f.slice(a,b).arrayBuffer());
/* ---------- Inhaltsverzeichnis einer ZIP-Datei lesen, auch über 4 GB (ZIP64) ---------- */
async function zipList(f){
 const from=Math.max(0,f.size-65558),d=await view(f,from,f.size);let e=-1;
 for(let i=d.byteLength-22;i>=0;i--)if(d.getUint32(i,true)===0x06054b50){e=i;break}
 if(e<0)throw new Error(T('Diese Datei ist kein vollständiges ZIP. Lade sie noch einmal bei Google herunter.'));
 let cs=d.getUint32(e+12,true),co=d.getUint32(e+16,true);
 if((co===0xffffffff||cs===0xffffffff||d.getUint16(e+10,true)===0xffff)&&e>=20&&d.getUint32(e-20,true)===0x07064b50){
  const o=Number(d.getBigUint64(e-12,true)),z=await view(f,o,o+56);if(z.getUint32(0,true)!==0x06064b50)throw new Error(T('Die ZIP-Datei ist beschädigt'));
  cs=Number(z.getBigUint64(40,true));co=Number(z.getBigUint64(48,true))}
 if(co+cs>f.size||cs>3e8)throw new Error(T('Die ZIP-Datei ist beschädigt'));
 const c=await view(f,co,co+cs),out=[];let o=0;
 while(o+46<=c.byteLength&&c.getUint32(o,true)===0x02014b50){
  const nl=c.getUint16(o+28,true),xl=c.getUint16(o+30,true),kl=c.getUint16(o+32,true);
  const r={f,m:c.getUint16(o+10,true),enc:c.getUint16(o+8,true)&1,cs:c.getUint32(o+20,true),size:c.getUint32(o+24,true),lo:c.getUint32(o+42,true),name:new TextDecoder().decode(new Uint8Array(c.buffer,o+46,nl))};
  for(let x=o+46+nl,end=x+xl;x+4<=end;){const id=c.getUint16(x,true),l=c.getUint16(x+2,true);
   if(id===1){let p=x+4;const big=()=>{const v=Number(c.getBigUint64(p,true));p+=8;return v};if(r.size===0xffffffff)r.size=big();if(r.cs===0xffffffff)r.cs=big();if(r.lo===0xffffffff)r.lo=big()}
   x+=4+l}
  if(!r.name.endsWith('/'))out.push(r);o+=46+nl+xl+kl}
 return out}
window.zipList=zipList;
const s=document.querySelector('section[data-tab=upload]'),card=document.getElementById('up_card');if(!s||!card||GUEST)return;
/* ---------- Erkennen ---------- */
const X={video:/^(mp4|m4v|mov|webm|mkv|avi|wmv|flv|mpe?g|3gp|ts|m2ts)$/,audio:/^(mp3|m4a|aac|ogg|oga|opus|flac|wav|wma|aiff?)$/,image:/^(jpe?g|png|gif|webp|avif|heic|heif|bmp|tiff?|svg|dng|raw)$/,doc:/^(pdf|epub|mobi|azw3?|fb2|djvu|cbz|cbr|docx?|odt|rtf|xlsx?|ods|pptx?|odp)$/,prog:/^(exe|msi|msix|msixbundle|appx|appxbundle|apk|aab|dmg|pkg|deb|rpm|appimage|flatpak|snap|run|jar)$/,post:/^(md|markdown|txt)$/,side:/^(sha\d*|sha\d*sums?|asc|sig|minisig|blockmap|sbom)$/};
const ext=n=>(/\.([a-z0-9]{1,12})$/i.exec(n)||[])[1]?.toLowerCase()||'',kindOf=e=>['video','audio','image','doc','prog','post'].find(k=>X[k].test(e))||'file';
const SECRET=/^(default_wallet|wallet(\.(dat|json|aes))?|id_(rsa|ed25519|ecdsa|dsa)|\.env.*|.*\.(pem|key|kdbx|keystore|jks|p12|pfx|ovpn))$/i;
const FOTO=/^(jpe?g|heic|heif|tiff?|dng|raw)$/;
/*Kennung am Dateianfang: {k: Art, os, cpu, what}. Leer heißt: nichts Eindeutiges*/
function magic(d,n){const at=(o,...b)=>o+b.length<=d.byteLength&&b.every((x,i)=>d.getUint8(o+i)===x),st=(o,l)=>{let r='';for(let i=o;i<o+l&&i<d.byteLength;i++)r+=String.fromCharCode(d.getUint8(i));return r};
 if(st(4,4)==='ftyp'){const b=st(8,4);return{k:/^M4[AB]/.test(b)?'audio':/^(heic|heix|hevc|mif1|msf1|avif|avis)/.test(b)?'image':'video'}}
 if(at(0,0x1A,0x45,0xDF,0xA3)||st(0,3)==='FLV'||at(0,0x30,0x26,0xB2,0x75)&&ext(n)!=='wma'||at(0,0,0,1,0xBA))return{k:'video'};
 if(st(0,4)==='RIFF')return{k:st(8,4)==='WAVE'?'audio':st(8,4)==='WEBP'?'image':'video'};
 if(st(0,3)==='ID3'||st(0,4)==='fLaC'||d.byteLength>1&&d.getUint8(0)===0xFF&&(d.getUint8(1)&0xE0)===0xE0&&d.getUint8(1)!==0xFE&&d.getUint8(1)!==0xFF)return{k:'audio'};
 if(st(0,4)==='OggS')return{k:/theora/.test(st(0,200))?'video':'audio'};
 if(at(0,0x89,0x50,0x4E,0x47)||at(0,0xFF,0xD8,0xFF)||st(0,4)==='GIF8'||st(0,2)==='BM'&&/^bmp$/.test(ext(n)))return{k:'image'};
 if(st(0,5)==='%PDF-')return{k:'doc'};if(/^# v\d git bundle\n/.test(st(0,20)))return{k:'git'};
 if(st(0,2)==='MZ'){let cpu='';const p=d.byteLength>64?d.getUint32(60,true):0;if(p&&p+6<=d.byteLength&&st(p,2)==='PE')cpu={0x8664:'x86-64',0xAA64:'ARM64',0x14c:'x86'}[d.getUint16(p+4,true)]||'';return{k:'prog',os:'Windows',cpu:/setup|install/i.test(n)&&cpu==='x86'?'':cpu}}
 if(at(0,0x7F,0x45,0x4C,0x46))return{k:'prog',os:'Linux',cpu:{0x3E:'x86-64',0xB7:'ARM64',0x28:'ARM',3:'x86'}[d.byteLength>20?d.getUint16(18,true):0]||''};
 if(d.byteLength>8&&[0xFEEDFACF,0xCFFAEDFE,0xFEEDFACE,0xCEFAEDFE].includes(d.getUint32(0)))return{k:'prog',os:'macOS',cpu:''};
 if(st(0,4)==='xar!')return{k:'prog',os:'macOS',cpu:''};if(at(0,0xED,0xAB,0xEE,0xDB))return{k:'prog',os:'Linux',cpu:''};if(st(0,21)==='!<arch>\ndebian-binary')return{k:'prog',os:'Linux',cpu:''};
 return null}
/*In ein ZIP hineinschauen*/
async function zip(f){let l;try{l=await zipList(f)}catch(e){return{k:'file',warn:'Das ZIP ist unvollständig oder beschädigt.'}}const N=l.map(r=>r.name),has=re=>N.some(n=>re.test(n));
 if(N[0]==='mimetype'&&/^application\/epub/.test(new TextDecoder().decode(await f.slice(38,70).arrayBuffer())))return{k:'doc'};
 if(has(/^\[Content_Types\]\.xml$/)||N[0]==='mimetype')return{k:'doc'};if(has(/^AndroidManifest\.xml$/)){const a=[...new Set(N.map(n=>(/^lib\/([^/]+)\/./.exec(n)||[])[1]).filter(Boolean))];return{k:'prog',os:'Android',cpu:a.length===1?{'arm64-v8a':'ARM64','x86_64':'x86-64','armeabi-v7a':'ARM',x86:'x86'}[a[0]]||'':''}}
 const apk=l.filter(r=>/\.apk$/i.test(r.name)&&!r.enc);if(apk.length===1&&N.every(n=>n===apk[0].name||n.endsWith('/')||X.side.test(ext(n))))return{k:'prog',os:'Android',cpu:'',apk:apk[0]};if(has(/^META-INF\/MANIFEST\.MF$/i)&&ext(f.name)==='jar')return{k:'prog'};
 if(has(/(^|\/)youtube( |%20|_)?(and|und|y|et|e|en|i)?.*\/.*\.(csv|mp4|mov|webm|mkv)$/i)||/^takeout-/i.test(f.name)&&has(/\.(csv|mp4|mov|webm|mkv)$/i))return{k:'yt'};
 const g=relGuess(f.name),bin=N.find(n=>/\.(exe|msi|appimage|dll|so|dylib)$/i.test(n))||has(/\.app\/Contents\/MacOS\//)&&'app',src=has(/(^|\/)(Cargo\.toml|package\.json|go\.mod|CMakeLists\.txt|Makefile|setup\.py|pyproject\.toml|pom\.xml|build\.gradle)$/);
 if(bin||g.os)return{k:'prog',os:g.os||(/\.(exe|msi|dll)$/i.test(bin)?'Windows':bin==='app'||/\.dylib$/i.test(bin)?'macOS':'Linux'),n:N.length};
 if(src||g.version)return{k:'file',ask:['prog','file'],n:N.length};return{k:'file',n:N.length}}
/*Eine APK steckt oft in einem ZIP, so liefert sie zum Beispiel GitHub. Veröffentlicht wird die APK selbst*/
async function unpack(r){const h=await view(r.f,r.lo,r.lo+30),st=r.lo+30+h.getUint16(26,true)+h.getUint16(28,true),b=r.f.slice(st,st+r.cs),x=r.m===8?await new Response(b.stream().pipeThrough(new DecompressionStream('deflate-raw'))).blob():r.m===0?b:null;
 if(!x||x.size!==r.size)throw new Error('zip');return new File([x],r.name.split('/').pop())}
/*Eine Datei beurteilen*/
async function look(f){const e=ext(f.name),byName=kindOf(e),r={f,k:byName,os:'',cpu:'',n:0};
 if(SECRET.test(f.name))return Object.assign(r,{k:'secret'});
 try{const d=await view(f,0,Math.min(f.size,4096)),u=new Uint8Array(d.buffer),m=u[0]===0x50&&u[1]===0x4B&&u[2]===3?await zip(f):magic(d,f.name);
  if(m&&m.apk){try{const g=await look(await unpack(m.apk));g.zip=f.name;return g}catch(x){return Object.assign(r,{k:'file',warn:'Das ZIP ist unvollständig oder beschädigt.'})}}
  if(m){Object.assign(r,m);if(byName!=='file'&&byName!==r.k&&!(byName==='doc'||r.k==='yt'))r.warn='Die Endung passt nicht zum Inhalt. Sieh dir die Datei an, bevor du sie veröffentlichst.';if(byName==='doc'&&r.k==='file')r.k='doc'}
  else if(!u.includes(0)){let t='';try{t=new TextDecoder('utf-8',{fatal:true}).decode(u.slice(0,Math.max(0,u.length-4)))}catch(x){}
   if(/-----BEGIN [A-Z ]*PRIVATE KEY|"(private_key|private-key|seed|signing_private_key)"\s*:|"encrypt-on-disk"/.test(t))r.k='secret';else if(r.k==='post')r.ask=/^(readme|liesmich)/i.test(f.name)?null:['post','readme'],r.k=/^(readme|liesmich)/i.test(f.name)?'readme':'post'}
  else if(r.k==='post')r.k='file'}catch(x){}
 if(r.k==='prog'){const g=relGuess(f.name);r.os=g.os||r.os;r.cpu=g.cpu||r.cpu;r.ver=g.version}
 if(r.k==='file'&&/^(gz|xz|bz2|zst|tgz|7z|rar)$/.test(e)&&relAuto({file_name:f.name,title:''})){const g=relGuess(f.name);Object.assign(r,{k:'prog',os:g.os,cpu:g.cpu,ver:g.version})}
 else if(r.k==='file'&&!r.ask&&/^(gz|xz|bz2|zst|tgz|7z|rar)$/.test(e)&&relGuess(f.name).version)r.ask=['prog','file'];
 return r}
/*Maße und Länge, wenn der Browser das Format kennt*/
const media=(f,k)=>new Promise(ok=>{const u=URL.createObjectURL(f),v=document.createElement(k==='image'?'img':k==='audio'?'audio':'video'),end=x=>{clearTimeout(t);URL.revokeObjectURL(u);v.removeAttribute('src');ok(x)},t=setTimeout(()=>end(''),3000);
 const dur=()=>{const n=Math.round(v.duration);return isFinite(n)&&n>0?(n>=3600?Math.floor(n/3600)+':'+String(Math.floor(n%3600/60)).padStart(2,'0'):Math.floor(n/60))+':'+String(n%60).padStart(2,'0'):''};
 if(k==='image')v.onload=()=>end(v.naturalWidth+' × '+v.naturalHeight);else{v.preload='metadata';v.onloadedmetadata=()=>end([dur(),v.videoWidth?v.videoWidth+' × '+v.videoHeight:''].filter(Boolean).join(' · '))}v.onerror=()=>end('');v.src=u});
/* ---------- Arten ---------- */
const PUB=['Hochladen','Vorbereiten','Titel, Vorschaubild und Preis','Prüfen und mit Passwort bestätigen'];
const K={video:['Video',PUB],audio:['Musik oder Ton',PUB],image:['Bild',PUB],doc:['Buch oder Dokument',PUB],file:['Datei',PUB],post:['Textbeitrag',PUB],
 prog:['Programm',['Hochladen','System, Version und Neuerungen prüfen','Kosten sehen und mit Passwort bestätigen']],git:['Quellcode (Git-Bundle)',['Hochladen','Ansehen und nach Zugangsdaten suchen','Kosten sehen und mit Passwort bestätigen']],readme:['README für ein Projekt',['In den Entwurf übernehmen','Ansehen und ändern','Veröffentlichen, wenn sie fertig ist']],
 yt:['YouTube-Export',['Export lesen','Videos auswählen','Kosten sehen und mit Passwort bestätigen']],many:['Mehrere Dateien',['Titel und Schlagworte prüfen','Kosten sehen und mit Passwort bestätigen','Hochladen und veröffentlichen läuft dann von selbst']],secret:['Schlüssel oder Wallet-Datei',[]],proj:['Ganzes Projekt',['Hochladen','Angaben prüfen','Kosten sehen und alles mit einem Passwort veröffentlichen']]};
/* ---------- Ansicht ---------- */
card.textContent='';card.translate=false;const h2=el('h2',null,T('Hochladen')),inp=el('input'),pick=el('button','',T('Dateien auswählen')),lead=el('div','sm mut',T('Wähle eine oder mehrere Dateien. Der Node erkennt, was es ist, und zeigt dir die nächsten Schritte.')),box=el('div'),msg=el('div','sm');
inp.type='file';inp.multiple=true;inp.hidden=true;inp.id='upf';pick.type='button';pick.id='up_pick';pick.style.marginTop='12px';box.id='up_box';msg.id='upmsg';msg.style.marginTop='8px';msg.setAttribute('aria-live','polite');card.append(h2,lead,pick,inp,msg,box);
{const st=document.createElement('style');st.textContent='.upk{margin-top:14px;padding:14px;border:1px solid var(--bd);border-radius:var(--rc);background:var(--card)}.upk b{font-size:16px}.upk ol{margin:12px 0 0;padding-left:20px;line-height:1.7;font-size:14px;color:var(--mut)}.upk ol .now{color:var(--fg);font-weight:600}.upk ol .ok{color:var(--ac)}.upk .inl{margin-top:14px;gap:8px;flex-wrap:wrap}.upk [hidden]{display:none!important}#up_go,#up_pick{background:var(--glow)!important;color:var(--ac)!important;border:1px solid var(--ac)!important;border-radius:var(--rc);padding:10px 16px}.upk .upw{margin-top:10px;padding:10px 12px;border-radius:10px;background:rgba(255,170,60,.12);line-height:1.5;font-size:13px}.upk select,.upk input[type=text]{width:100%;padding:12px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);margin-top:4px}#up_card.drop{outline:2px dashed var(--ac);outline-offset:6px;border-radius:var(--rc)}.upbar{height:6px;border-radius:3px;background:var(--soft);overflow:hidden;margin-top:12px}.upbar i{display:block;height:100%;width:0;background:var(--ac)}';document.head.appendChild(st)}
let run=0,xhr=null,busy=false;const btn=(t,fn,alt)=>{const b=el('button',alt?'alt':'',T(t));b.type='button';b.onclick=fn;return b},say=t=>{msg.textContent=t?T(t):''};
pick.onclick=()=>inp.click();inp.onchange=()=>{const f=[...inp.files];inp.value='';if(f.length)take(f)};
/*Vom großen Knopf in der Übersicht: gleich die Dateiauswahl öffnen*/
window.upPick=()=>{if(!busy)inp.click()};
card.addEventListener('dragover',e=>{e.preventDefault();card.classList.add('drop')});card.addEventListener('dragleave',()=>card.classList.remove('drop'));card.addEventListener('drop',e=>{e.preventDefault();card.classList.remove('drop');const f=[...(e.dataTransfer.files||[])];if(f.length&&!busy)take(f)});
addEventListener('beforeunload',e=>{if(xhr)e.preventDefault()});
async function take(fs){const me=++run;say('');box.textContent='';fs=fs.filter(f=>f.size>0);if(!fs.length){say('Diese Datei ist leer.');return}
 say('Sehe mir die Auswahl an …');const R=[];for(const f of fs.slice(0,40)){R.push(await look(f));if(me!==run)return}say('');
 fs=fs.map((f,i)=>R[i]?R[i].f:f);const main=R.filter(r=>!X.side.test(ext(r.f.name))&&!/checksum|sha256sum/i.test(r.f.name)),bad=R.find(r=>r.k==='secret');let k,ask=null;
 if(bad)k='secret';else if(fs.length===1){k=R[0].k;ask=R[0].ask}
 else if(main.some(r=>r.k==='yt'))k='yt';else if(fs.length<=40&&main.length&&main.every(r=>r.k==='prog'))k='prog';
 else if(fs.length<=40&&main.every(r=>['prog','git','readme'].includes(r.k))&&['git','readme'].every(x=>main.filter(r=>r.k===x).length<2)&&main.some(r=>r.k!=='prog'))k='proj';else k='many';
 const sel={me,fs,R,k,ask,first:bad||main[0]||R[0]};show(sel);
 if(fs.length===1&&['video','audio','image'].includes(k)){const m=await media(fs[0],k);if(me===run&&m){const i=$('up_info');if(i)i.append(' · '+m)}}}
/*Bekannte Projekte des Kanals und die gemerkten*/
async function projects(){const o=new Map();try{JSON.parse(localStorage.getItem('sw_projects')||'[]').forEach(p=>p&&p.project&&o.set(relKey(p.project),p.project))}catch(e){}const a=activeCh();if(a)try{(await relChan(a.claim_id)).forEach(z=>{if(!z.r.mirror&&!z.r.auto&&!o.has(relKey(z.r.project)))o.set(relKey(z.r.project),z.r.project)})}catch(e){}return[...o.values()]}
const guess=n=>{const r=relAuto({file_name:n,title:''});if(r)return r.project;return n.replace(/\.[a-z0-9]{1,10}$/i,'').split(/(?:^|[\s_.(-]+)v?\d+\.\d|[-_ .(](?:win(?:dows|32|64)?|linux|mac(?:os)?|android|x86|x64|amd64|arm\w*|setup|installer|portable)(?![a-z])/i)[0].replace(/[-_\s]+/g,' ').trim().slice(0,60)};
function show(S){box.textContent='';const c=el('div','upk'),r=S.first,k=S.k;c.id='up_kind';c.dataset.k=S.ask?'ask':k;box.appendChild(c);
 const total=S.fs.reduce((a,f)=>a+f.size,0),os=[...new Set(S.R.map(x=>x.os).filter(Boolean))].join(', '),ver=(S.R.find(x=>x.ver)||{}).ver||'';
 const t=el('div');t.append(el('span','mut',S.ask?'':T(S.own?'Ausgewählt':'Erkannt')+': '),el('b',null,S.ask?T('Was ist das?'):T(K[k][0])+(k==='prog'?(os?' · '+os:'')+(ver?' · '+T('Version')+' '+ver:''):'')));c.appendChild(t);
 const i=el('div','sm mut',S.fs.length===1?r.f.name+' · '+fmt(total):S.fs.length+' '+T('Dateien')+' · '+fmt(total));i.id='up_info';i.style.cssText='margin-top:4px;overflow-wrap:anywhere';c.appendChild(i);
 const warn=x=>{const w=el('div','upw',T(x));c.appendChild(w)};if(S.R.some(x=>x.k==='secret'))warn('Das sieht nach Schlüsseln oder einer Wallet-Datei aus. Wer sie hat, kann an dein Guthaben oder deine Zugänge. Veröffentliche sie nicht.');S.R.map(x=>x.warn).filter((x,j,a)=>x&&a.indexOf(x)===j).forEach(warn);if(S.R.some(x=>FOTO.test(ext(x.f.name)))&&k!=='many')warn('In Fotos steckt oft der Aufnahmeort. Er wird mit veröffentlicht und lässt sich nicht zurückholen.');
 const w=el('div','inl');
 if(S.ask){S.ask.forEach((x,j)=>{const b=btn(K[x][0],()=>{S.k=x;S.ask=null;S.own=true;show(S)},j>0);b.dataset.k=x;w.appendChild(b)});c.appendChild(w);return}
 let pr=null;if(k==='proj'){const u=el('div','sm');u.id='up_parts';u.style.cssText='margin-top:10px;line-height:1.7;overflow-wrap:anywhere';S.R.filter(x=>K[x.k]).forEach(x=>{const d=el('div');d.append(el('b',null,x.k==='prog'?[x.os||T('Programm'),x.cpu].filter(Boolean).join(', '):x.k==='git'?T('Quellcode'):'README'),el('span','mut',' · '+x.f.name));u.appendChild(d)});c.appendChild(u)}
 if(['prog','readme','git','proj'].includes(k)){const l=el('label','sm',T('Projekt'));l.style.cssText='display:block;margin-top:12px';pr=el('input');pr.type='text';pr.id='up_proj';pr.maxLength=60;pr.autocomplete='off';pr.setAttribute('list','up_dl');const dl=el('datalist');dl.id='up_dl';l.append(pr,dl);c.appendChild(l);const g=k==='readme'?'':guess(k==='proj'?(S.R.find(x=>x.k==='git')||S.R.find(x=>x.k==='prog')||r).f.name:r.f.name);pr.value=g;let touched=false;pr.oninput=()=>{touched=true};projects().then(P=>{P.forEach(p=>{const o=el('option');o.value=p;dl.appendChild(o)});if(touched||!pr.isConnected)return;const q=relKey(g),hit=q&&P.find(p=>relKey(p)===q)||q&&P.find(p=>relKey(p).startsWith(q)||q.startsWith(relKey(p)));if(hit)pr.value=hit;else if(k==='readme'&&P.length===1)pr.value=P[0]})}
 if(K[k][1].length){const ol=el('ol');ol.id='up_steps';K[k][1].forEach(x=>ol.appendChild(el('li',null,T(x))));c.appendChild(ol)}
 const need=()=>{const p=pr.value.replace(/\s+/g,' ').trim();if(!p){say('Gib einen Projektnamen ein');pr.focus();return''}say('');return p};
 const go=(n,fn,alt)=>{const b=btn(n,fn,alt);if(!alt)b.id='up_go';w.appendChild(b);return b};
 if(k==='yt')go('Weiter zur Übernahme',()=>hand('yt','youtube',()=>window.ytRead(S.fs)));
 else if(k==='many')go('Weiter',()=>hand('od','ordner',()=>window.odRead(S.fs)));
 else if(k==='readme')go('In den Entwurf übernehmen',async()=>{const p=need();if(!p)return;let x;try{x=new TextDecoder('utf-8',{fatal:true}).decode(await r.f.arrayBuffer())}catch(e){say('Das ist keine Textdatei (UTF-8)');return}window.rmText={p,t:x};hand('sw','software',()=>{window.swKeep(p);window.swGo('rm',p)})});
 else if(k==='prog')go('Hochladen und weiter',()=>{const p=need();if(p)upload(S,c,n=>{const m={};S.R.forEach((x,j)=>{m[n[j]]={os:x.os,cpu:x.cpu,side:X.side.test(ext(x.f.name))||/checksum|sha256sum/i.test(x.f.name)}});hand('sw','software',()=>{window.swGo('rel',p);window.swLocal(m,ver)})})});
 else if(k==='proj')go('Hochladen und weiter',async()=>{const p=need();if(!p)return;const md=S.R.find(x=>x.k==='readme'),L=S.R.filter(x=>x.k!=='readme');let x=null;if(md)try{x=new TextDecoder('utf-8',{fatal:true}).decode(await md.f.arrayBuffer())}catch(e){say('Das ist keine Textdatei (UTF-8)');return}
  upload(Object.assign({},S,{fs:L.map(y=>y.f)}),c,async n=>{/*Die README wird zum Entwurf des Projekts. Einen vorhandenen hebt der Node als frühere Fassung auf*/
   if(md)try{const q='/api/readme?project='+encodeURIComponent(p),d=await (await fetch(q)).json();if(!d.ok)throw new Error(d.error);const j=await (await fetch('/api/readme/save?project='+encodeURIComponent(p)+'&base='+(d.sha384||'')+'&keep=1',{method:'POST',body:x})).json();if(!j.ok)throw new Error(j.error)}catch(e){box.textContent='';say(e.message||'nicht erreichbar');return}
   const m={};let gf='';L.forEach((y,j)=>{if(y.k==='git')gf=n[j];else m[n[j]]={os:y.os,cpu:y.cpu,side:X.side.test(ext(y.f.name))||/checksum|sha256sum/i.test(y.f.name)}});hand('sw','software',()=>{window.swKeep(p);window.rmText=null;window.swGo('rel',p);window.swLocal(m,ver,gf)})})});
 else if(k==='git')go('Hochladen und weiter',()=>{const p=need();if(p)upload(S,c,n=>hand('sw','software',()=>{window.swKeep(p);window.swGo('gc',p);window.gcOpen(n[0])}))});
 else if(k!=='secret'){go('Hochladen und weiter',()=>upload(S,c,n=>prepare(S,c,n[0])));if(k==='video')go('Erst im Studio bearbeiten',()=>upload(S,c,n=>{done(S);window.studioOpen(n[0])},true),true).id='up_studio'}
 go('Verwerfen',()=>{run++;box.textContent='';say('')},true).id='up_no';c.appendChild(w);
 /*Falsch erkannt? Art selbst wählen*/
 const kinds=(S.fs.length>1?['many','prog','yt',...(S.R.some(x=>x.k==='git'||x.k==='readme')?['proj']:[])]:['video','audio','image','doc','prog','git','post','readme','yt','file']).filter(x=>x!==k),d=el('details','sm'),q=el('select');d.style.marginTop='12px';d.appendChild(el('summary','mut',T('Ist etwas anderes')));q.id='up_other';q.setAttribute('aria-label',T('Ist etwas anderes'));q.appendChild(el('option',null,T('Bitte wählen')));kinds.forEach(x=>{const o=el('option',null,T(K[x][0]));o.value=x;q.appendChild(o)});q.onchange=()=>{if(!K[q.value])return;S.k=q.value;S.own=true;show(S)};d.appendChild(q);c.appendChild(d)}
/*An einen anderen Bereich übergeben: crSet zeigt ihn, danach bekommt er die Auswahl*/
function hand(cp,group,fn){run++;window.crSet(cp);window.scrollTo(0,0);teil(group).then(()=>{fn();box.textContent='';say('')}).catch(()=>{})}
const done=S=>{if(S.me===run)box.textContent=''},seen=()=>s.dataset.cp==='up'&&!s.hidden;
const step=(c,n)=>{const l=c.querySelectorAll('#up_steps li');l.forEach((x,i)=>{x.className=i<n?'ok':i===n?'now':''})};
/*Dateien nacheinander auf den Node laden*/
async function upload(S,c,next){if(busy)return;busy=true;pick.disabled=true;const me=S.me,w=c.querySelector('.inl'),det=c.querySelector('details'),bar=el('div','upbar'),fill=el('i'),tx=el('div','sm mut');bar.appendChild(fill);tx.id='up_prog';tx.style.marginTop='6px';w.hidden=true;if(det)det.hidden=true;[...c.querySelectorAll('input')].forEach(x=>{x.disabled=true});step(c,0);
 const total=S.fs.reduce((a,f)=>a+f.size,0),st=btn('Abbrechen',()=>{stop=true;if(xhr)xhr.abort()},true),names=[],t0=Date.now();let sum=0,stop=false;st.style.marginTop='10px';c.append(bar,tx,st);
 const one=f=>new Promise((ok,no)=>{const x=xhr=new XMLHttpRequest();x.open('POST','/api/upload/put?name='+encodeURIComponent(f.name));x.upload.onprogress=e=>{const n=sum+e.loaded,p=Math.min(100,100*n/total),q=(Date.now()-t0)/1000,left=n>0&&q>4?q*(total-n)/n:0;fill.style.width=p+'%';tx.textContent=(p>=100?T('Der Node speichert die Datei …'):Math.floor(p)+' % · '+fmt(n)+' '+T('von')+' '+fmt(total)+(left>5?' · '+T('noch etwa')+' '+(left<90?Math.ceil(left)+' s':Math.ceil(left/60)+' min'):''))};
  x.onerror=()=>no(new Error('Verbindung abgebrochen'));x.onabort=()=>no(new Error('Abgebrochen'));x.onload=()=>{let j={};try{j=JSON.parse(x.responseText)}catch(e){}j.ok?ok(j.name):no(new Error(j.error||'Fehler'))};x.send(f)});
 let err=null;try{const j=await (await fetch('/api/upload')).json();if(j.max_bytes&&S.fs.some(f=>f.size>j.max_bytes))throw new Error(T('Die Datei ist größer als erlaubt. Die Grenze stellst du weiter unten bei „Große Dateien“ ein.'));for(const f of S.fs){if(stop)throw new Error('Abgebrochen');names.push(await one(f));sum+=f.size}}catch(e){err=e}
 xhr=null;busy=false;pick.disabled=false;upLoad();[bar,tx,st].forEach(x=>x.remove());
 if(err){w.hidden=false;if(det)det.hidden=false;[...c.querySelectorAll('input')].forEach(x=>{x.disabled=false});c.querySelectorAll('#up_steps li').forEach(x=>{x.className=''});say(err.message);if(names.length)msg.append(' '+T('Bereits geladene Dateien liegen unten bei „Dateien auf dem Node“.'));return}
 if(me!==run)return;if(!seen()){box.textContent='';say('Fertig hochgeladen. Die Datei liegt unten bei „Dateien auf dem Node“.');return}
 next(names)}
/*In Blobs zerlegen und das Formular öffnen. Bei Videos vorher sagen, wenn sie schlecht laufen würden: Danach lässt sich die Datei nicht mehr ändern*/
async function prepare(S,c,name){step(c,1);
 if(S.k==='video'){const tx=el('div','sm mut',T('Prüfe das Video …'));tx.style.marginTop='12px';c.appendChild(tx);let j=null;try{j=await (await fetch('/api/studio/info?name='+encodeURIComponent(name))).json()}catch(e){}tx.remove();if(S.me!==run)return;
  if(j&&j.ok){const ex=j.mbit>10||!/^(h264|vp8|vp9|av1)$/.test(j.v),a=[];if(j.late)a.push('Startet langsam (Inhaltsverzeichnis am Ende).');if(j.mbit>10)a.push('Braucht viel Bandbreite und kann stocken.');if(!/^(h264|vp8|vp9|av1)$/.test(j.v))a.push('Viele Browser spielen dieses Format nicht ab.');
   if(a.length&&seen()){const h=el('div','upw',a.map(T).join(' '));h.id='up_hint';const w=el('div','inl');const y=await new Promise(ok=>{w.append(btn('Im Studio beheben',()=>ok(false)),btn('Trotzdem weiter',()=>ok(true),true));c.append(h,w)});h.remove();w.remove();if(!y){done(S);window.studioOpen(name,ex);return}}}}
 const bar=el('div','upbar'),fill=el('i'),tx=el('div','sm mut');bar.appendChild(fill);tx.style.marginTop='6px';c.append(bar,tx);const fail=t=>{bar.remove();tx.remove();say(t);if(S.me===run)box.textContent=''};
 const p=await upPost('/api/upload/prepare?name='+encodeURIComponent(name)+'&del='+($('updel').checked?1:0));if(!p.ok){fail(p.error||'Fehler');return}
 for(;;){await new Promise(r=>setTimeout(r,700));let j;try{j=await (await fetch('/api/upload')).json()}catch(e){continue}if(!j.ok)continue;const x=(j.jobs||[]).find(y=>y.name===name);if(!x){fail('Die Vorbereitung ist abgebrochen. Die Datei liegt unten bei „Dateien auf dem Node“.');return}
  if(x.state==='läuft'){const q=x.total?100*x.done/x.total:0;fill.style.width=q+'%';tx.textContent=Math.floor(q)+' %';continue}
  upRender(j);if(x.state!=='fertig'){fail(x.error||'Fehler');return}
  const m=(j.mine||[]).find(y=>y.sd_hash===x.sd_hash);bar.remove();tx.remove();if(S.me!==run)return;box.textContent='';
  if((x.parts||1)>1||!m||!m.publishable||!seen()){say('Fertig vorbereitet. Weiter geht es unter „Vorbereitet“.');if(seen())window.crSet('ve');return}
  await window.pubOpen(m);{const t=$('pubtitle');if(t.value===m.name.replace(/\.[^.]+$/,'')&&/_/.test(t.value)){t.value=t.value.replace(/_+/g,' ').trim();t.dispatchEvent(new Event('input'))}}const cat=$('pubcat');if(cat&&!cat.value&&['doc','file','image'].includes(S.k)){cat.value='datei';pubTagPaint()}return}}
})();
