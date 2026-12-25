/*CREATOR-STUDIO-V1: Vorschaubild-Editor, Kapitel, Entwürfe und Vorlagen, Prüfung der Datei. Alles läuft im Browser, erst „Übernehmen“ lädt ein Bild hoch.*/
(function(){
const $=id=>document.getElementById(id);
if(!$('pubcard')||typeof pubThSend!=='function'||typeof pubOpen!=='function')return;
const tr=x=>(window.tr?window.tr(x):x);
const raw=(t,c)=>window.rawEl?window.rawEl(t,c):document.createTextNode(t);
function el(t,c,x,css){const e=document.createElement(t);if(c)e.className=c;if(x!=null)e.textContent=x;if(css)e.style.cssText=css;return e}
function btn(x,fn,alt){const b=el('button',alt===false?null:'alt',x);b.type='button';b.onclick=fn;return b}
const clock=s=>{s=Math.max(0,Math.floor(s));const h=Math.floor(s/3600),m=Math.floor(s/60)%60,q=String(s%60).padStart(2,'0');return h?h+':'+String(m).padStart(2,'0')+':'+q:m+':'+q};

/* ================= Vorschaubild-Editor ================= */
const W=1280,H=720;
let E=null;
const sendRaw=pubThSend;
function edClose(){if(E&&E.src&&E.src.close)try{E.src.close()}catch(e){}E=null;const d=$('thed');if(d)d.remove()}
function photo(cx,w,h){const o=E.o;cx.fillStyle='#000';cx.fillRect(0,0,w,h);const f=w/W,base=o.fit?Math.min(W/E.w,H/E.h):Math.max(W/E.w,H/E.h),sc=base*o.zoom,iw=E.w*sc,ih=E.h*sc,mx=Math.max(0,(iw-W)/2),my=Math.max(0,(ih-H)/2);o.x=Math.max(-mx,Math.min(mx,o.x));o.y=Math.max(-my,Math.min(my,o.y));cx.drawImage(E.img,((W-iw)/2+o.x)*f,((H-ih)/2+o.y)*f,iw*f,ih*f)}
function paint(){if(!E)return;const cx=E.cv.getContext('2d',{willReadFrequently:true}),o=E.o;photo(cx,W,H);StArt.look(cx,W,H,o.look);
 if(o.light!==0){cx.fillStyle=o.light>0?'rgba(255,255,255,'+o.light/200+')':'rgba(0,0,0,'+(-o.light)/125+')';cx.fillRect(0,0,W,H)}
 StArt.frame(cx,W,H,o.frame,o.fcol);StArt.text(cx,W,H,o)}
function edOpen(source,w,h){edClose();
 /*Standbild festhalten: das Video darf sich danach weiterbewegen*/
 const im=document.createElement('canvas'),k=Math.min(1,2560/Math.max(w,h));im.width=Math.max(1,Math.round(w*k));im.height=Math.max(1,Math.round(h*k));im.getContext('2d').drawImage(source,0,0,im.width,im.height);
 const cv=document.createElement('canvas');cv.width=W;cv.height=H;cv.style.cssText='width:100%;aspect-ratio:16/9;border-radius:10px;display:block;touch-action:none;cursor:grab;background:#000';
 E={cv,img:im,w:im.width,h:im.height,o:{x:0,y:0,zoom:1,fit:false,light:0,text:'',font:'std',size:110,color:'#ffffff',style:'out',ax:'left',ay:'bottom',frame:'',fcol:'#ffffff',look:''}};const o=E.o;
 const d=el('div',null,null,'margin-top:10px;padding:12px;border:1px solid var(--bd);border-radius:12px');d.id='thed';
 d.appendChild(el('b',null,tr('Vorschaubild bearbeiten')));const hint=el('div','sm mut',tr('Mit dem Finger oder der Maus das Bild verschieben.'),'margin:2px 0 8px');d.appendChild(hint);d.appendChild(cv);
 const ta=el('textarea','pf');ta.id='thed_t';ta.rows=2;ta.maxLength=120;ta.placeholder=tr('Text auf dem Bild (optional)');ta.style.marginTop='10px';ta.oninput=()=>{o.text=ta.value;paint()};d.appendChild(ta);
 const range=(lab,min,max,step,get,set)=>{const r=el('label','sm',null,'display:grid;grid-template-columns:110px 1fr;gap:10px;align-items:center;margin-top:8px');r.appendChild(el('span','mut',tr(lab)));const i=el('input');i.type='range';i.min=min;i.max=max;i.step=step;i.value=get();i.style.cssText='width:100%;padding:0;border:0';i.oninput=()=>{set(+i.value);paint()};r.appendChild(i);d.appendChild(r);return i};
 range('Schriftgröße',50,220,2,()=>o.size,v=>o.size=v);range('Zoom',1,3,.02,()=>o.zoom,v=>o.zoom=v);range('Helligkeit',-100,100,2,()=>0,v=>o.light=v);
 const put=x=>d.appendChild(x);
 put(StArt.fonts(o.font,async v=>{o.font=v;await StArt.font(v);paint()}));
 put(StArt.choice('Textstil',StArt.STYLES,o.style,v=>{o.style=v;paint()}));put(StArt.colors('Textfarbe',o.color,v=>{o.color=v;paint()}));
 put(StArt.choice('Höhe',[['top','Oben'],['middle','Mitte'],['bottom','Unten']],o.ay,v=>{o.ay=v;paint()}));put(StArt.choice('Ausrichtung',[['left','Links'],['center','Mitte'],['right','Rechts']],o.ax,v=>{o.ax=v;paint()}));
 put(StArt.tiles('Filter',StArt.LOOKS,o.look,v=>{o.look=v;paint()},(x,w,h,v)=>{photo(x,w,h);StArt.look(x,w,h,v)}));
 const fr=StArt.tiles('Rahmen',StArt.FRAMES,o.frame,v=>{o.frame=v;paint()},(x,w,h,v)=>{photo(x,w,h);StArt.frame(x,w,h,v,o.fcol)});put(fr);put(StArt.colors('Rahmenfarbe',o.fcol,v=>{o.fcol=v;fr.redraw();paint()}));
 {const l=el('label','sm',null,'display:inline-flex;gap:6px;align-items:center;margin-top:10px'),i=el('input');i.type='checkbox';i.onchange=()=>{o.fit=i.checked;paint()};l.appendChild(i);l.appendChild(el('span',null,tr('Ganzes Bild zeigen (mit Rand)')));put(l)}
 const row=el('div','inl',null,'margin-top:12px');
 /*Klappt das Hochladen nicht, bleibt der Editor offen, damit die Arbeit nicht verloren ist*/
 const take=async(src,w,h)=>{const e=E,i=$('pubthumb'),old=i.value;if(!e)return;row.querySelectorAll('button').forEach(b=>b.disabled=true);i.value='';await sendRaw(src,w,h);if(i.value){if(E===e)edClose()}else{i.value=old;er.textContent=$('pubthmsg').textContent}row.querySelectorAll('button').forEach(b=>b.disabled=false)};
 const ok=btn(tr('Übernehmen'),()=>E&&take(E.cv,W,H),false);ok.id='thed_ok';row.appendChild(ok);
 row.appendChild(btn(tr('Ohne Bearbeitung nehmen'),()=>E&&take(E.img,E.w,E.h)));row.appendChild(btn(tr('Als Datei speichern'),()=>E&&E.cv.toBlob(b=>{if(!b)return;const a=el('a');a.href=URL.createObjectURL(b);a.download='vorschaubild.jpg';a.click();setTimeout(()=>URL.revokeObjectURL(a.href),5000)},'image/jpeg',.9)));row.appendChild(btn(tr('Abbrechen'),edClose));row.style.flexWrap='wrap';d.appendChild(row);const er=el('div','sm mut',null,'margin-top:6px;word-break:break-word');d.appendChild(er);
 $('pubfrm').parentNode.insertBefore(d,$('pubfrm').nextSibling);
 let p=null;cv.onpointerdown=e=>{p=[e.clientX,e.clientY,o.x,o.y];try{cv.setPointerCapture(e.pointerId)}catch(x){}};cv.onpointermove=e=>{if(!p)return;const f=W/(cv.getBoundingClientRect().width||W);o.x=p[2]+(e.clientX-p[0])*f;o.y=p[3]+(e.clientY-p[1])*f;paint()};cv.onpointerup=cv.onpointercancel=()=>{p=null};
 paint();if(document.fonts&&document.fonts.ready)document.fonts.ready.then(paint);d.scrollIntoView({block:'nearest'})}
/*„Bild wählen“ und „Bild aus dem Video“ öffnen jetzt den Editor statt sofort hochzuladen*/
window.pubThSend=async function(source,w,h){if(!(w>0&&h>0))return sendRaw(source,w,h);$('pubthmsg').textContent='';try{edOpen(source,w,h)}catch(e){edClose();return sendRaw(source,w,h)}};

/* ================= Kapitel im Formular (Lesen und Player: 24b0-kapitel.js) ================= */
const chapLines=chapLib.lines,chapCheck=chapLib.check;
/* im Formular */
const cb=el('div','sm',null,'margin-top:6px');cb.id='pubchap';$('pubdesc').parentNode.insertBefore(cb,$('pubdesc').nextSibling);
function chapForm(){cb.textContent='';const a=chapLines($('pubdesc').value),e=chapCheck(a,pubVid?pubVid.dur:0);
 if(!a.length){cb.appendChild(el('span','mut',tr('Kapitel: Schreibe je Zeile eine Zeit und einen Titel, zum Beispiel „0:00 Start“ und „2:30 Thema“.')));}
 else if(e){cb.appendChild(el('span',null,tr(e),'color:#c9a14f'))}
 else{cb.appendChild(el('span',null,tr('Kapitel erkannt')+': '+a.length,'color:var(--ac,#2e9e5b)'))}}
$('pubdesc').addEventListener('input',chapForm);
/*Kapitel an der Stelle einfügen, die im Bildwähler gerade zu sehen ist*/
const cbt=btn(tr('Kapitel hier einfügen'),()=>{const v=$('pubfv'),t=Math.floor(v.currentTime||0),d=$('pubdesc');let s=d.value.replace(/\s+$/,'');const has=chapLines(s);let add='';if(!has.length){add='0:00 '+tr('Start');if(t>0)add+='\n'+clock(t)+' '+tr('Kapitel')}else{if(has.some(x=>x.t===t))return;add=clock(t)+' '+tr('Kapitel')}
 if(has.length&&has[has.length-1].t>t){const ls=s.split('\n'),i=ls.findIndex(l=>{const c=chapLines(l);return c.length&&c[0].t>t});ls.splice(i<0?ls.length:i,0,add);s=ls.join('\n')}else s=s?(has.length?s+'\n'+add:s+'\n\n'+add):add;
 if(s.length>1500){$('pubthmsg').textContent=tr('Die Beschreibung ist voll (höchstens 1500 Zeichen).');return}d.value=s;d.dispatchEvent(new Event('input'));$('pubthmsg').textContent=tr('Kapitel eingefügt. Den Titel änderst du in der Beschreibung.')});
{const r=$('pubfok').parentNode;const tm=el('span','sm mut','0:00');tm.id='pubftm';tm.style.alignSelf='center';r.appendChild(cbt);r.appendChild(tm);const up=()=>{tm.textContent=clock($('pubfv').currentTime||0)};$('pubfv').addEventListener('timeupdate',up);$('pubfv').addEventListener('seeked',up)}
/* ================= Entwürfe und Vorlagen (nur in diesem Browser) ================= */
const F=['pubtitle','pubname','pubdesc','pubthumb','pubcat','pubtags','publang','public','pubauth','pubbid'],TF=['pubcat','pubtags','publang','public','pubauth','pubbid'];
const get=k=>{try{return JSON.parse(localStorage.getItem(k)||'null')}catch(e){return null}},set=(k,v)=>{try{localStorage.setItem(k,JSON.stringify(v));return true}catch(e){return false}};
const dr=el('div','sm');dr.id='pubdraft';dr.hidden=true;dr.style.marginTop='6px';$('pubwho').parentNode.insertBefore(dr,$('pubwho').nextSibling);
let dT=0,dOn=false;
const snap=fs=>{const o={};fs.forEach(i=>o[i]=$(i).value);o.mature=$('pubmature').checked;return o};
function put(o,fs){fs.forEach(i=>{if(o[i]!=null)$(i).value=o[i]});$('pubmature').checked=!!o.mature;pubThShow($('pubthumb').value.trim());pubReset();pubTagPaint();chapForm()}
function dSave(){clearTimeout(dT);if(!dOn||!pubSd)return;dT=setTimeout(()=>{if(!dOn||!pubSd)return;const all=get('crdrafts')||{};all[pubSd]=Object.assign(snap(F),{at:Date.now(),nt:pubNameTouched});Object.keys(all).sort((a,b)=>all[b].at-all[a].at).slice(30).forEach(k=>delete all[k]);set('crdrafts',all)},500)}
function dDrop(sd){clearTimeout(dT);const all=get('crdrafts')||{};delete all[sd];set('crdrafts',all)}
const card=$('pubcard');card.addEventListener('input',dSave);card.addEventListener('change',dSave);
const po0=pubOpen;
window.pubOpen=async function(x){dOn=false;edClose();dr.hidden=true;$('pubdesc').value=''; /*sonst bliebe die Beschreibung des vorigen Videos stehen*/const r=await po0.apply(this,arguments);if(pubSd!==x.sd_hash)return r;const orig=snap(F),nt=pubNameTouched;
 const d=(get('crdrafts')||{})[x.sd_hash];if(d){put(d,F);pubNameTouched=!!d.nt;dr.textContent='';dr.appendChild(el('span','mut',tr('Entwurf geladen')+' · '+new Date(d.at).toLocaleString([], {day:'2-digit',month:'2-digit',hour:'2-digit',minute:'2-digit'})+' '));const b=btn(tr('Verwerfen'),()=>{dDrop(x.sd_hash);put(orig,F);pubNameTouched=nt;dr.hidden=true});b.style.padding='3px 10px';dr.appendChild(b);dr.hidden=false}
 dOn=true;tplPaint();chapForm();check(x);return r};
/*Nach dem Veröffentlichen ist der Entwurf erledigt*/
new MutationObserver(()=>{if(dOn&&pubSd&&$('pubdone').querySelector('a')){dDrop(pubSd);dOn=false;dr.hidden=true}}).observe($('pubdone'),{childList:true});
const tb=el('details','sm');tb.id='pubtpl';tb.style.marginTop='8px';tb.appendChild(el('summary','mut',tr('Vorlagen')));const tl=el('div',null,null,'margin-top:6px');tb.appendChild(tl);
{const r=el('div','inl',null,'margin-top:6px');const n=el('input','pf');n.type='text';n.id='pubtpln';n.maxLength=40;n.placeholder=tr('Name der Vorlage');n.style.cssText='flex:1;min-width:140px;margin:0';r.appendChild(n);
 r.appendChild(btn(tr('Als Vorlage speichern'),()=>{const nm=n.value.trim();if(!nm)return n.focus();const t=(get('crtpl')||[]).filter(x=>x.name!==nm);t.push(Object.assign(snap(TF),{name:nm,desc:$('pubdesc').value}));if(set('crtpl',t.slice(-30))){n.value='';tplPaint()}}));tb.appendChild(r);
 tb.appendChild(el('div','mut',tr('Gespeichert werden Beschreibung, Tags, Kategorie, Sprache, Lizenz, Autor und Einsatz. Vorlagen und Entwürfe liegen nur in diesem Browser.'),'margin-top:6px'))}
dr.parentNode.insertBefore(tb,dr.nextSibling);tb.addEventListener('input',e=>e.stopPropagation());
function tplPaint(){tl.textContent='';const t=get('crtpl')||[];if(!t.length){tl.appendChild(el('div','mut',tr('Noch keine Vorlage.')));return}
 t.forEach(x=>{const r=el('div',null,null,'display:flex;gap:8px;align-items:center;padding:6px 0;border-top:1px solid var(--bd)');const nm=el('span',null,null,'flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis');nm.appendChild(raw(x.name));r.appendChild(nm);
  r.appendChild(btn(tr('Anwenden'),()=>{const d=$('pubdesc'),c=d.value.trim();put(x,TF);if(x.desc&&!c.includes(x.desc.trim()))d.value=(c?c+'\n\n':'')+x.desc;if(d.value.length>1500)d.value=d.value.slice(0,1500);chapForm();dSave()}));
  r.appendChild(btn('✕',()=>{set('crtpl',(get('crtpl')||[]).filter(y=>y.name!==x.name));tplPaint()}));tl.appendChild(r)})}

/* ================= Prüfung der Datei ================= */
const kb=el('div','sm');kb.id='pubchk';kb.style.marginTop='6px';dr.parentNode.insertBefore(kb,dr);
/*Oberste MP4-Kästen: steht „moov“ (Inhaltsverzeichnis) vor „mdat“ (Bilddaten)?*/
window.mp4Info=function(b){const dv=new DataView(b.buffer,b.byteOffset,b.byteLength);let p=0,moov=-1,mdat=-1,first='';const at=o=>String.fromCharCode(b[o],b[o+1],b[o+2],b[o+3]);
 while(p+8<=b.length){let n=dv.getUint32(p);const t=at(p+4);if(!first)first=t;if(t==='moov'&&moov<0)moov=p;if(t==='mdat'&&mdat<0)mdat=p;if(n===1){if(p+16>b.length)break;n=dv.getUint32(p+8)*4294967296+dv.getUint32(p+12)}if(n<8)break;p+=n}
 let codec='';if(moov>=0){for(let i=moov;i+4<=b.length&&!codec;i++){const c=b[i];if(c!==97&&c!==104&&c!==118)continue;const t=at(i);if(/^(avc1|avc3|hvc1|hev1|av01|vp09)$/.test(t))codec=t}}
 return{mp4:first==='ftyp',fast:moov>=0&&(mdat<0||moov<mdat),late:mdat>=0&&moov<0,codec}};
async function check(x){kb.textContent='';if(!/\.(mp4|m4v|mov|webm|mkv|avi|wmv|flv|mpe?g|ts)$/i.test(x.name||''))return;const sd=x.sd_hash,out=[];const say=(t,c)=>out.push([t,c]);const Y='#c9a14f',B='var(--bad,#d9534f)',G='var(--ac,#2e9e5b)';
 kb.appendChild(el('span','mut',tr('Datei wird geprüft …')));
 let mi=null;if(/\.(mp4|m4v|mov)$/i.test(x.name)){try{const r=await fetch('/file/'+sd+'?live=1'+(x.size>0?'&size='+Math.round(x.size):''),{headers:{Range:'bytes=0-524287'}});if(r.status===206){mi=window.mp4Info(new Uint8Array(await r.arrayBuffer()))}else if(r.body)r.body.cancel()}catch(e){}}
 const v=$('pubfv');for(let i=0;i<40&&pubSd===sd&&!(v.readyState>=1)&&!v.error;i++)await new Promise(r=>setTimeout(r,250));
 if(pubSd!==sd)return;
 if(v.error||(v.readyState>=1&&!(v.videoWidth>0)))say('Dieser Browser kann das Video nicht abspielen. Viele Zuschauer sehen dann nur Ton oder gar nichts. Am sichersten ist MP4 mit H.264 und AAC.',B);
 else if(!(v.readyState>=1))say('Die Datei ließ sich nicht rechtzeitig prüfen.',Y);
 if(/\.(mkv|avi|wmv|flv|mpe?g|ts|mov)$/i.test(x.name))say('Dieses Dateiformat spielen nicht alle Browser ab. Am sichersten ist MP4 mit H.264 und AAC.',Y);
 if(mi&&(mi.codec==='hvc1'||mi.codec==='hev1'))say('Das Video ist in H.265 (HEVC). Viele Browser spielen das nicht ab. H.264 läuft fast überall.',Y);
 if(mi&&mi.late)say('Das Inhaltsverzeichnis steht am Ende der Datei. Das Video startet dadurch langsamer. Das Studio behebt das in Sekunden, ohne Qualitätsverlust.',Y);
 let big=false;const dur=v.duration;if(dur>1&&isFinite(dur)&&x.size>0){const mb=x.size*8/dur/1e6;big=mb>10;if(big)say(tr('Die Datei braucht zum Abspielen etwa')+' '+Math.round(mb)+' Mbit/s. '+tr('Bei langsamen Verbindungen wird es stocken.'),Y)}
 kb.textContent='';if(!out.length){kb.appendChild(el('span',null,tr('Datei geprüft: spielt in diesem Browser ab, keine Auffälligkeiten.'),'color:'+G));return}
 out.forEach(([t,c])=>kb.appendChild(el('div',null,tr(t),'color:'+c+';margin-top:4px;line-height:1.45')));
 /*Knopf: Datei mit passender Voreinstellung im Studio öffnen. Geht nur, solange die Originaldatei noch unter „Hochladen“ liegt.*/
 const bad=!!(v.error||(v.readyState>=1&&!(v.videoWidth>0))),hevc=!!(mi&&/^h(vc|ev)1$/.test(mi.codec)),ex=big||bad||hevc,late=!!(mi&&mi.late);if(!window.studioOpen||!(ex||late))return;
 let there=false;try{const u=await (await fetch('/api/upload')).json();there=(u.files||[]).some(f=>f.name===x.name)}catch(e){}if(pubSd!==sd)return;
 if(there){const b=btn(tr('Im Studio beheben'),()=>window.studioOpen(x.name,ex));b.id='pubfix';b.style.marginTop='6px';kb.appendChild(b)}
 else kb.appendChild(el('div','mut',tr('Zum Beheben lade das Original noch einmal hoch und öffne es im Studio.'),'margin-top:4px'))}
chapForm();tplPaint();
})();
