/*STUDIO-SCHNITT-V1: Videos aus „Hochladen“ schneiden, teilen, verbinden, umwandeln. Gerechnet wird auf dem Node (FFmpeg), das Original bleibt.*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet)return;
const $=id=>document.getElementById(id),tr=x=>(window.tr?window.tr(x):x);
const raw=(t,c)=>window.rawEl?window.rawEl(t,c):document.createTextNode(t);
function el(t,c,x,css){const e=document.createElement(t);if(c)e.className=c;if(x!=null)e.textContent=x;if(css)e.style.cssText=css;return e}
const F=n=>typeof fmt==='function'?fmt(n):Math.round(n/1e6)+' MB';
const clock=t=>{t=Math.max(0,Math.round((t||0)*10)/10);const h=Math.floor(t/3600),m=Math.floor(t/60)%60,q=(t%60).toFixed(1).padStart(4,'0');return h?h+':'+String(m).padStart(2,'0')+':'+q:m+':'+q};
const parse=x=>{const p=String(x).trim().replace(',','.').split(':').map(Number);if(!p.length||p.length>3||p.some(n=>!isFinite(n)||n<0))return null;return p.reduce((a,b)=>a*60+b,0)};
const get=async u=>(await fetch(u)).json();
const st=el('style');st.textContent='#st_card .sttl{position:relative;height:44px;margin-top:10px;border-radius:10px;background:var(--soft);border:1px solid var(--bd);touch-action:none;cursor:pointer;overflow:hidden}#st_card .stsel{position:absolute;top:0;bottom:0;background:rgba(46,158,91,.28)}#st_card .sth{position:absolute;top:0;bottom:0;width:26px;margin-left:-13px;cursor:ew-resize;touch-action:none}#st_card .sth:after{content:"";position:absolute;left:11px;top:0;bottom:0;width:4px;border-radius:2px;background:var(--ac,#2e9e5b)}#st_card .stph{position:absolute;top:0;bottom:0;width:2px;background:var(--fg);pointer-events:none}#st_card .strow{display:flex;gap:8px;align-items:center;padding:9px 0;border-top:1px solid var(--bd);cursor:pointer}#st_card .strow.on .stn{color:var(--ac,#2e9e5b);font-weight:650}#st_card .stb{display:flex;gap:6px;flex-wrap:wrap;margin-top:8px}#st_card .stb button{padding:7px 12px;font-size:13px}#st_card .stt{width:92px;padding:8px 10px;margin:0}';document.head.appendChild(st);
const c=el('div','card');c.id='st_card';c.dataset.cpc='st';s.appendChild(c);
{const b=el('button','fc',tr('Studio'));b.type='button';b.dataset.k='st';b.onclick=()=>window.crSet('st');bar.appendChild(b)}
c.appendChild(el('h2',null,tr('Studio')));
c.appendChild(el('div','sm mut',tr('Schneide, teile und verbinde deine Videos vor dem Veröffentlichen. Gerechnet wird auf dem Gerät, auf dem der Node läuft. Das Original bleibt unverändert.'),'margin-top:6px'));
const warn=el('div','sm',null,'margin-top:10px;line-height:1.5');c.appendChild(warn);
const main=el('div');c.appendChild(main);
/* Datei wählen */
const pick=el('div',null,null,'margin-top:14px');pick.id='st_files';
const mkb=(x,fn,main)=>{const b=el('button',main?null:'alt',tr(x));b.type='button';b.onclick=fn;return b};
main.appendChild(pick);
/*Knöpfe unter der Liste; 24e hängt „Aufnehmen“ dahinter*/
const tools=el('div','inl',null,'margin-top:10px;gap:8px;flex-wrap:wrap'),upb=mkb('Datei hochladen',()=>window.crSet('up'));upb.id='st_file';tools.appendChild(upb);main.appendChild(tools);
const msg=el('div','sm mut',null,'margin-top:6px');msg.id='st_msg';main.appendChild(msg);
/* Vorschau und Zeitleiste */
const ed=el('div');ed.hidden=true;main.appendChild(ed);
const v=el('video');v.id='st_v';v.playsInline=true;v.preload='metadata';v.style.cssText='width:100%;max-height:46vh;background:#000;border-radius:12px;margin-top:10px;display:block';v.onclick=()=>v.paused?v.play().catch(()=>{}):v.pause();ed.appendChild(v);
const tl=el('div','sttl'),so=el('div','stsel'),ph=el('div','stph'),ha=el('div','sth'),hb=el('div','sth');[so,ph,ha,hb].forEach(x=>tl.appendChild(x));ed.appendChild(tl);
const r1=el('div','stb');const now=el('span','sm mut','0:00.0','align-self:center;min-width:64px;font-variant-numeric:tabular-nums');
const pb=mkb('▶',()=>{if(!v.paused){v.pause();return}playAll=false;const k=CL[cur];if(k&&(v.currentTime<k.a-.05||v.currentTime>=k.b-.05))v.currentTime=k.a;v.play().catch(()=>{})});pb.setAttribute('aria-label',tr('Abspielen oder Pause'));r1.appendChild(pb);r1.appendChild(now);
r1.appendChild(mkb('Anfang hier',()=>setA(v.currentTime)));r1.appendChild(mkb('Ende hier',()=>setB(v.currentTime)));
const spb=mkb('Hier teilen',split);spb.id='st_split';r1.appendChild(spb);ed.appendChild(r1);
const r2=el('div','stb');const ia=el('input','pf stt'),ib=el('input','pf stt');ia.id='st_a';ib.id='st_b';[ia,ib].forEach(i=>{i.type='text';i.inputMode='decimal';i.autocomplete='off'});
r2.appendChild(el('span','sm mut',tr('Von'),'align-self:center'));r2.appendChild(ia);r2.appendChild(el('span','sm mut',tr('Bis'),'align-self:center'));r2.appendChild(ib);ed.appendChild(r2);
ia.onchange=()=>{const t=parse(ia.value);if(t!=null)setA(t);else paint()};ib.onchange=()=>{const t=parse(ib.value);if(t!=null)setB(t);else paint()};
const kinfo=el('div','sm mut',null,'margin-top:6px;min-height:18px');ed.appendChild(kinfo);
/* Teile */
const lh=el('div',null,null,'display:flex;justify-content:space-between;align-items:center;margin-top:12px');lh.appendChild(el('b',null,tr('Deine Teile')));const tot=el('span','sm mut');lh.appendChild(tot);ed.appendChild(lh);
const list=el('div');list.id='st_list';ed.appendChild(list);
const r3=el('div','stb');const pa=mkb('Alles ansehen',()=>{if(!CL.length)return;playAll=true;pick2(0,true)});r3.appendChild(pa);ed.appendChild(r3);
/* Ausgabe */
const og=el('div',null,null,'margin-top:14px;padding-top:12px;border-top:1px solid var(--bd)');ed.appendChild(og);og.appendChild(el('b',null,tr('Ergebnis')));
const mode=(val,t,d)=>{const l=el('label','sm',null,'display:flex;gap:10px;align-items:flex-start;margin-top:10px');const i=el('input');i.type='radio';i.name='st_mode';i.value=val;i.checked=val==='copy';i.onchange=modeUi;l.appendChild(i);const x=el('span');x.appendChild(el('b',null,tr(t)));x.appendChild(el('div','mut',tr(d),'margin-top:2px;line-height:1.45'));l.appendChild(x);og.appendChild(l);return i};
mode('copy','Schnell','Fertig in Sekunden und ohne Qualitätsverlust. Ein Teil kann etwas früher beginnen, weil nur an bestimmten Bildern geschnitten werden kann.');
const mx=mode('exact','Genau','Schneidet auf das Bild genau und gleicht verschiedene Videos an. Das Video wird neu berechnet und braucht deutlich länger.');mx.id='st_exact';
const xo=el('div',null,null,'margin:10px 0 0 26px');xo.hidden=true;og.appendChild(xo);
const hs=el('select','pf');hs.id='st_h';hs.style.margin='0';[['0','Größe wie im Original'],['1080','Höchstens 1080p'],['720','Höchstens 720p'],['480','Höchstens 480p']].forEach(o=>{const x=el('option',null,tr(o[1]));x.value=o[0];hs.appendChild(x)});xo.appendChild(hs);
const ck=(id,t)=>{const l=el('label','sm',null,'display:flex;gap:8px;align-items:center;margin-top:10px');const i=el('input');i.type='checkbox';i.id=id;l.appendChild(i);l.appendChild(el('span',null,tr(t)));xo.appendChild(l);return i};
const vt=ck('st_vert','Hochformat für Shorts (Seiten werden abgeschnitten)'),ld=ck('st_loud','Lautstärke angleichen');
/* Gestaltung: Filter, Rahmen, Text. Vorschau zeichnet das aktuelle Bild, der Node legt dieselben Bilder auf das Video */
const D={look:'',frame:'',fcol:'#ffffff',text:'',font:'anton',size:90,color:'#ffffff',style:'out',ax:'center',ay:'bottom',secs:0};
const de=el('details','sm');de.id='st_design';de.style.marginTop='12px';de.appendChild(el('summary',null,tr('Filter, Rahmen, Text und Logo')));xo.appendChild(de);
const pv=el('canvas');pv.id='st_pv';pv.style.cssText='display:block;margin:10px auto 0;max-width:100%;max-height:44vh;border-radius:10px;background:#000';de.appendChild(pv);de.appendChild(el('div','mut',tr('Vorschau des aktuellen Bildes'),'text-align:center;font-size:11px;margin-top:3px'));
function outSize(){const k=CL.find(x=>x.v)||CL[0];if(!k||!k.w)return[1280,720];if(vt.checked)return[1080,1920];return[k.w,k.h]}
function grab(x,w,h){x.fillStyle='#000';x.fillRect(0,0,w,h);if(!(v.videoWidth>0))return;const f=(vt.checked?Math.max:Math.min)(w/v.videoWidth,h/v.videoHeight),a=v.videoWidth*f,b=v.videoHeight*f;x.drawImage(v,(w-a)/2,(h-b)/2,a,b)}
/*Logo und Untertitel. SUBH: Höhe des Untertitelstreifens, passend zu SUB_STRIP in studio.rs*/
const SUBH=.34,L={img:null,pos:'tr',size:.14},U={list:[],size:46,style:'box',color:'#ffffff',font:'std'};
function logo(x,w,h){if(!L.img)return;const u=Math.min(w,h),f=u*L.size/Math.max(L.img.width,L.img.height)*1.4,a=L.img.width*f,b=L.img.height*f,d=u*.045;x.save();x.globalAlpha=.92;x.imageSmoothingQuality='high';x.drawImage(L.img,L.pos[1]==='r'?w-a-d:d,L.pos[0]==='t'?d:h-b-d,a,b);x.restore()}
const outT=()=>{let t=0;for(let i=0;i<cur;i++)t+=CL[i].b-CL[i].a;const k=CL[cur];return k?t+Math.max(0,Math.min(k.b-k.a,v.currentTime-k.a)):0};
const subDraw=(x,w,h,t)=>StArt.text(x,w,h,{text:t,font:U.font,size:U.size,color:U.color,style:U.style,ax:'center',ay:'bottom'});
let ti=[];function draw(all){if(xo.hidden||!de.open)return;const[ow,oh]=outSize(),f=Math.min(1,900/Math.max(ow,oh)),w=Math.round(ow*f),h=Math.round(oh*f);if(pv.width!==w||pv.height!==h){pv.width=w;pv.height=h}const x=pv.getContext('2d',{willReadFrequently:true});grab(x,w,h);StArt.look(x,w,h,D.look);StArt.frame(x,w,h,D.frame,D.fcol);logo(x,w,h);StArt.text(x,w,h,D);{const t=outT(),q=U.list.find(z=>t>=z.a-.02&&t<z.b);if(q)subDraw(x,w,h,q.t)}if(all!==false)ti.forEach(t=>t.redraw())}
/*Logo*/
function logoUi(put){const b=el('div',null,null,'margin-top:14px;padding-top:12px;border-top:1px solid var(--bd)');put(b);b.appendChild(el('b',null,tr('Eigenes Logo')));
 const fi=el('input');fi.type='file';fi.accept='image/png,image/jpeg,image/webp';fi.hidden=true;fi.id='st_logo';b.appendChild(fi);const r=el('div','stb');const rm=mkb('Entfernen',()=>{L.img=null;try{localStorage.removeItem('st_logo')}catch(e){}ui()});r.appendChild(mkb('Bild wählen …',()=>fi.click()));r.appendChild(rm);b.appendChild(r);
 const o=el('div');b.appendChild(o);o.appendChild(StArt.choice('Ecke',[['tl','Oben links'],['tr','Oben rechts'],['bl','Unten links'],['br','Unten rechts']],L.pos,q=>{L.pos=q;draw(false)}));o.appendChild(StArt.choice('Größe',[['0.09','Klein'],['0.14','Mittel'],['0.22','Groß']],'0.14',q=>{L.size=+q;draw(false)}));
 const ui=()=>{rm.hidden=o.hidden=!L.img;draw(false)};
 const use=u=>new Promise((ok,no)=>{const i=new Image();i.onload=()=>{L.img=i;ui();ok(i)};i.onerror=no;i.src=u});
 fi.onchange=async()=>{const f=fi.files[0];fi.value='';if(!f)return;const u=URL.createObjectURL(f);try{const i=await use(u),m=Math.min(1,500/Math.max(i.width,i.height)),q=el('canvas');q.width=Math.max(1,Math.round(i.width*m));q.height=Math.max(1,Math.round(i.height*m));q.getContext('2d').drawImage(i,0,0,q.width,q.height);const d=q.toDataURL('image/png');await use(d);try{localStorage.setItem('st_logo',d)}catch(e){}}catch(e){say(tr('Das Bild lässt sich nicht lesen'))}URL.revokeObjectURL(u)};
 ui();let d='';try{d=localStorage.getItem('st_logo')||''}catch(e){}if(d.startsWith('data:image/'))use(d).catch(()=>{})}
/*Untertitel: Zeiten gelten im fertigen Video*/
const su=el('details','sm');su.id='st_subs';su.style.marginTop='12px';const ssu=el('summary',null,tr('Untertitel'));su.appendChild(ssu);xo.appendChild(su);
const stm=x=>{const m=/^(?:(\d+):)?(\d{1,2}):(\d{1,2})(?:[.,](\d{1,3}))?$/.exec(x.trim());return m?(+m[1]||0)*3600+ +m[2]*60+ +m[3]+(m[4]?+('0.'+m[4]):0):null};
function srt(t){const out=[];String(t).replace(/^\uFEFF/,'').replace(/\r/g,'').split(/\n[ \t]*\n/).forEach(b=>{const l=b.split('\n'),i=l.findIndex(z=>z.includes('-->'));if(i<0)return;const p=l[i].split('-->'),a=stm(p[0]),e=stm((p[1]||'').trim().split(/\s+/)[0]||'');const x=l.slice(i+1).join('\n').replace(/<[^>]*>|\{\\[^}]*\}/g,'').trim();if(a!=null&&e!=null&&e>a&&x)out.push({a:a,b:e,t:x.slice(0,300)})});return out}
function tidy(){U.list.sort((a,b)=>a.a-b.a);U.list.forEach((x,i)=>{const n=U.list[i+1];if(n&&x.b>n.a)x.b=Math.max(x.a+.1,n.a)})}
let subUi=()=>{};
{const at=el('textarea','pf');at.id='st_sub';at.rows=2;at.maxLength=300;at.placeholder=tr('Text des Untertitels');at.style.marginTop='10px';su.appendChild(at);const r=el('div','stb');
 r.appendChild(mkb('An dieser Stelle einfügen',()=>{const t=at.value.trim();if(!t||!CL.length)return;if(U.list.length>=400){say(tr('Höchstens 400 Untertitel pro Video'));return}const a=+outT().toFixed(2);if(U.list.some(z=>Math.abs(z.a-a)<.1)){say(tr('An dieser Stelle steht schon ein Untertitel.'));return}say('');U.list.push({a:a,b:a+Math.min(7,Math.max(2,t.length/14)),t:t});at.value='';subUi()},true));
 const fi=el('input');fi.type='file';fi.accept='.srt,.vtt,text/plain';fi.hidden=true;fi.id='st_srt';su.appendChild(fi);r.appendChild(mkb('SRT-Datei laden …',()=>fi.click()));su.appendChild(r);
 fi.onchange=async()=>{const f=fi.files[0];fi.value='';if(!f)return;const q=srt(await f.text());if(!q.length){say(tr('In dieser Datei stehen keine Untertitel.'));return}say(q.length>400?tr('Höchstens 400 Untertitel pro Video'):'');U.list=q.slice(0,400);subUi()};
 su.appendChild(el('div','mut',tr('Die Zeiten gelten für das fertige Video. Schneide deshalb zuerst und setze die Untertitel danach. Sie werden fest ins Bild geschrieben.'),'margin-top:8px;line-height:1.5'));
 const lb=el('div');lb.id='st_sublist';lb.style.cssText='max-height:260px;overflow:auto;margin-top:8px';su.appendChild(lb);
 let sb=false;su.ontoggle=()=>{if(!su.open||sb)return;sb=true;const rd=()=>draw(false);su.insertBefore(StArt.choice('Schriftgröße',[['34','Klein'],['46','Mittel'],['62','Groß']],'46',q=>{U.size=+q;rd()}),lb);su.insertBefore(StArt.choice('Textstil',StArt.STYLES,U.style,q=>{U.style=q;rd()}),lb);su.insertBefore(StArt.colors('Textfarbe',U.color,q=>{U.color=q;rd()}),lb)};
 subUi=()=>{tidy();ssu.textContent=tr('Untertitel')+(U.list.length?' ('+U.list.length+')':'');lb.textContent='';U.list.forEach((x,i)=>{const q=el('div',null,null,'display:flex;gap:6px;align-items:center;margin-top:6px');const f=(k,l)=>{const e=el('input','pf stt');e.type='text';e.inputMode='decimal';e.value=clock(x[k]);e.setAttribute('aria-label',tr(l));e.onchange=()=>{const t=parse(e.value);if(t!=null&&(k==='a'?t<x.b:t>x.a))x[k]=t;subUi()};q.appendChild(e)};f('a','Von');f('b','Bis');
   const t=el('input','pf');t.type='text';t.value=x.t.replace(/\n/g,' / ');t.maxLength=300;t.style.cssText='flex:1;min-width:0;margin:0';t.setAttribute('aria-label',tr('Text des Untertitels'));t.onchange=()=>{const z=t.value.split(' / ').join('\n').trim();if(z)x.t=z;subUi()};q.appendChild(t);
   const d=el('button','alt','✕','flex:none;padding:5px 9px');d.type='button';d.setAttribute('aria-label',tr('Entfernen'));d.onclick=()=>{U.list.splice(i,1);subUi()};q.appendChild(d);lb.appendChild(q)});if(U.list.length&&!de.open)de.open=true;draw(false)}}
/*Blenden*/
const fd=el('select','pf');fd.id='st_fade';fd.style.margin='12px 0 0';[['0','Ohne Ein- und Ausblenden'],['0.5','Kurz ein- und ausblenden (0,5 s)'],['1.5','Weich ein- und ausblenden (1,5 s)']].forEach(o=>{const x=el('option',null,tr(o[1]));x.value=o[0];fd.appendChild(x)});xo.appendChild(fd);
let built=false;de.ontoggle=()=>{if(!de.open)return;if(!built){built=true;const put=x=>{de.appendChild(x);return x};
 ti.push(put(StArt.tiles('Filter',StArt.LOOKS,D.look,q=>{D.look=q;draw(false)},(x,w,h,q)=>{grab(x,w,h);StArt.look(x,w,h,q)})));
 ti.push(put(StArt.tiles('Rahmen',StArt.FRAMES,D.frame,q=>{D.frame=q;draw(false)},(x,w,h,q)=>{grab(x,w,h);StArt.frame(x,w,h,q,D.fcol)})));put(StArt.colors('Rahmenfarbe',D.fcol,q=>{D.fcol=q;draw()}));
 const ta=el('textarea','pf');ta.id='st_text';ta.rows=2;ta.maxLength=160;ta.placeholder=tr('Text im Video (optional)');ta.style.marginTop='12px';ta.oninput=()=>{D.text=ta.value;draw(false)};put(ta);
 put(StArt.choice('Text zeigen',[['0','Die ganze Zeit'],['3','Erste 3 Sekunden'],['5','Erste 5 Sekunden'],['10','Erste 10 Sekunden']],'0',q=>{D.secs=+q}));
 put(StArt.fonts(D.font,async q=>{D.font=q;await StArt.font(q);draw(false)}));put(StArt.choice('Schriftgröße',[['50','Klein'],['90','Mittel'],['140','Groß']],'90',q=>{D.size=+q;draw(false)}));put(StArt.choice('Textstil',StArt.STYLES,D.style,q=>{D.style=q;draw(false)}));put(StArt.colors('Textfarbe',D.color,q=>{D.color=q;draw(false)}));
 put(StArt.choice('Höhe',[['top','Oben'],['middle','Mitte'],['bottom','Unten']],D.ay,q=>{D.ay=q;draw(false)}));put(StArt.choice('Ausrichtung',[['left','Links'],['center','Mitte'],['right','Rechts']],D.ax,q=>{D.ax=q;draw(false)}));logoUi(put)}
 StArt.font(D.font).then(()=>draw())};
vt.addEventListener('change',()=>draw());v.addEventListener('seeked',()=>draw());v.addEventListener('loadeddata',()=>draw());v.addEventListener('pause',()=>draw());
/*Rahmen und Text als durchsichtige Bilder an den Node geben*/
async function sendArt(k,fn,part){const[ow,oh]=outSize(),f=Math.min(1,1920/Math.max(ow,oh)),w=Math.round(ow*f),h=Math.round(oh*f),c2=document.createElement('canvas');c2.width=w;c2.height=part?Math.round(h*part):h;const q=c2.getContext('2d');q.translate(0,c2.height-h);fn(q,w,h);const b=await new Promise(r=>c2.toBlob(r,'image/png'));const j=await (await fetch('/api/studio/overlay?k='+k,{method:'POST',headers:{'Content-Type':'image/png'},body:b})).json();if(!j.ok)throw new Error(j.error)}
const nm=el('input','pf');nm.type='text';nm.id='st_name';nm.maxLength=100;nm.placeholder=tr('Name der neuen Datei (optional)');nm.style.marginTop='12px';og.appendChild(nm);
const go=mkb('Video erstellen',run,true);go.id='st_go';go.style.marginTop='10px';og.appendChild(go);
const jb=el('div','sm',null,'margin-top:12px');jb.id='st_job';main.appendChild(jb);
let CL=[],cur=-1,playAll=false,busy=false,ffm=null,kT=0,pt=0,shown='';
function modeUi(){xo.hidden=!mx.checked;keyInfo();draw()}
const say=x=>{msg.textContent=x||''};
/*Sichtbare Liste der Dateien auf dem Node, neueste zuerst. Solange das Studio offen ist, wird sie alle 5 Sekunden geprüft*/
const MED=/\.(mp4|m4v|mov|webm|mkv|avi|wmv|flv|mpe?g|ts|mp3|m4a|ogg|opus|wav|flac)$/i;let fT=0,fSig='',fAll=false,fJ=null;
const seen=()=>s.dataset.cp==='st'&&!s.hidden&&!document.hidden;
async function files(){clearTimeout(fT);fT=setTimeout(()=>{if(seen())files();else fT=setTimeout(files,5000)},5000);
 try{const j=await get('/api/upload');if(!j.ok)throw 0;fJ=j;filesUi()}catch(e){if(!fJ){fSig='';pick.textContent='';pick.appendChild(el('div','sm',tr('Die Dateiliste ließ sich nicht laden. Neuer Versuch in 5 Sekunden.'),'color:var(--bad,#d9534f)'))}}}
function filesUi(){const j=fJ;if(!j)return;const all=j.files||[],f=all.filter(x=>MED.test(x.name)).sort((a,b)=>(b.time||0)-(a.time||0)||a.name.localeCompare(b.name)),job=n=>(j.jobs||[]).some(x=>x.name===n&&x.state==='läuft'),done=n=>(j.mine||[]).some(x=>x.name===n);
 const g=JSON.stringify([f,fAll,CL.length>0,f.map(x=>[job(x.name),done(x.name)]),all.length,document.documentElement.lang]);if(g===fSig)return;fSig=g;pick.textContent='';
 const h=el('div',null,null,'display:flex;justify-content:space-between;align-items:center;gap:8px');h.appendChild(el('b',null,tr('Dateien auf dem Node')+(f.length?' ('+f.length+')':'')));pick.appendChild(h);
 if(!f.length)pick.appendChild(el('div','sm mut',tr('Keine Videodatei da. Lade zuerst eine hoch.'),'margin-top:6px'));
 (fAll?f:f.slice(0,5)).forEach(x=>{const r=el('div',null,null,'display:flex;align-items:center;gap:8px;padding:9px 0;border-top:1px solid var(--bd)');r.dataset.f=x.name;const n=el('div',null,null,'flex:1;min-width:0'),q=el('div',null,null,'word-break:break-word');q.appendChild(raw(x.name));n.appendChild(q);
  n.appendChild(el('div','mut sm',[F(x.size),x.time?new Date(x.time*1000).toLocaleString(document.documentElement.lang==='en'?'en-US':'de-DE',{day:'2-digit',month:'2-digit',hour:'2-digit',minute:'2-digit'}):'',job(x.name)?tr('wird gerade vorbereitet'):done(x.name)?tr('schon vorbereitet'):''].filter(Boolean).join(' · ')));r.appendChild(n);
  const e=mkb(CL.length?'Anhängen':'Bearbeiten',()=>addClip(x.name,e),true);e.style.flex='none';r.appendChild(e);const d=mkb('Löschen',null);d.style.cssText='flex:none;color:var(--mut)';d.disabled=job(x.name);d.onclick=async()=>{if(!confirm(tr('Datei löschen?')+'\n'+x.name))return;const k=await upPost('/api/upload/del?name='+encodeURIComponent(x.name));if(!k.ok){say(tr(k.error||'Fehler'));return}if(CL.some(z=>z.name===x.name)){CL=CL.filter(z=>z.name!==x.name);pick2(Math.min(cur,CL.length-1))}fJ=k;filesUi()};r.appendChild(d);pick.appendChild(r)});
 if(f.length>5){const m=mkb(fAll?'Weniger zeigen':'Alle zeigen',()=>{fAll=!fAll;filesUi()});pick.appendChild(m)}
 if(all.length>f.length)pick.appendChild(el('div','sm mut',tr('Dateien, die kein Video und kein Ton sind, findest du unter „Hochladen“')+': '+(all.length-f.length),'margin-top:8px'))}
async function addClip(n,e){if(!n)return;if(e)e.disabled=true;say(tr('lese Datei …'));try{let j=await get('/api/studio/info?name='+encodeURIComponent(n));if(!j.ok&&/Länge der Datei ist unbekannt/.test(j.error||'')){/*Aufnahmen aus dem Browser fehlt die Länge*/const m=await (await fetch('/api/studio/mend?name='+encodeURIComponent(n),{method:'POST'})).json();if(m.ok)j=await get('/api/studio/info?name='+encodeURIComponent(n))}if(!j.ok){say(j.error);return}say('');CL.push({name:j.name,a:0,b:j.dur,dur:j.dur,w:j.w,h:j.h,v:j.v});ed.hidden=false;pick2(CL.length-1)}catch(e){say(tr('nicht erreichbar'))}finally{if(e)e.disabled=false;filesUi()}}
function pick2(i,play){cur=i;const k=CL[i];if(!k){ed.hidden=!CL.length;v.pause();v.removeAttribute('src');shown='';return paint()}
 const go2=()=>{try{v.currentTime=k.a}catch(e){}if(play)v.play().catch(()=>{})};
 if(shown!==k.name){shown=k.name;v.src='/api/studio/src?name='+encodeURIComponent(k.name);v.onloadedmetadata=()=>{v.onloadedmetadata=null;go2()}}else go2();paint();keyInfo()}
v.onerror=()=>{if(v.getAttribute('src'))say(tr('Dieser Browser kann die Vorschau nicht zeigen. Schneiden geht trotzdem, trage die Zeiten von Hand ein.'))};
v.onplay=v.onpause=()=>{pb.textContent=v.paused?'▶':'❚❚'};
function tick(){const k=CL[cur];now.textContent=clock(v.currentTime);if(!k)return;ph.style.left=(v.currentTime/k.dur*100)+'%';
 if(!v.paused&&v.currentTime>=k.b-.03){if(playAll&&cur+1<CL.length)pick2(cur+1,true);else{playAll=false;v.pause()}}}
v.addEventListener('timeupdate',tick);v.addEventListener('seeked',tick);
setInterval(()=>{if(!v.paused&&!document.hidden)tick()},100);
function setA(t){const k=CL[cur];if(!k)return;k.a=Math.max(0,Math.min(t,k.b-.2));paint();keyInfo()}
function setB(t){const k=CL[cur];if(!k)return;k.b=Math.min(k.dur,Math.max(t,k.a+.2));paint()}
function split(){const k=CL[cur],t=v.currentTime;if(!k)return;if(t<k.a+.2||t>k.b-.2){say(tr('Stelle die Zeit in die Mitte des Teils, dann lässt er sich teilen.'));return}say('');CL.splice(cur+1,0,Object.assign({},k,{a:t}));k.b=t;pick2(cur+1)}
/*Beim schnellen Weg zeigt der Node, wo der Teil wirklich beginnt*/
function keyInfo(){clearTimeout(kT);kinfo.textContent='';const k=CL[cur];if(!k||mx.checked||!k.v||k.a<.05)return;kT=setTimeout(async()=>{try{const a=k.a,j=await get('/api/studio/key?name='+encodeURIComponent(k.name)+'&t='+a);if(j.ok&&CL[cur]===k&&k.a===a&&!mx.checked){k.key=j.t;kinfo.textContent=a-j.t<.06?tr('Der Anfang passt genau.'):tr('Schnell beginnt dieser Teil bei')+' '+clock(j.t)+'.'}}catch(e){}},350)}
function paint(){const k=CL[cur];list.textContent='';let sum=0;CL.forEach((x,i)=>{sum+=x.b-x.a;const r=el('div','strow'+(i===cur?' on':''));r.onclick=()=>{playAll=false;pick2(i)};r.appendChild(el('span','mut sm',String(i+1),'width:18px;flex:none'));
  const n=el('div','stn',null,'flex:1;min-width:0');const t=el('div',null,null,'overflow:hidden;text-overflow:ellipsis;white-space:nowrap');t.appendChild(raw(x.name,'white-space:nowrap'));n.appendChild(t);n.appendChild(el('div','mut sm',clock(x.a)+' – '+clock(x.b)+' · '+clock(x.b-x.a),'font-weight:400'));r.appendChild(n);
  const b=(t,l,fn,dis)=>{const q=el('button','alt',t,'flex:none;padding:5px 9px');q.type='button';q.disabled=dis;q.setAttribute('aria-label',tr(l));q.onclick=e=>{e.stopPropagation();fn()};r.appendChild(q)};
  const mv=d=>{const y=CL.splice(i,1)[0];CL.splice(i+d,0,y);pick2(i+d)};b('▲','Nach oben',()=>mv(-1),i===0);b('▼','Nach unten',()=>mv(1),i===CL.length-1);b('✕','Teil entfernen',()=>{CL.splice(i,1);pick2(Math.min(i,CL.length-1))},false);list.appendChild(r)});
 tot.textContent=CL.length?tr('Gesamtlänge')+' '+clock(sum):'';go.disabled=busy||!CL.length||ffm===false;
 if(!k)return;so.style.left=k.a/k.dur*100+'%';so.style.width=(k.b-k.a)/k.dur*100+'%';ha.style.left=k.a/k.dur*100+'%';hb.style.left=k.b/k.dur*100+'%';if(document.activeElement!==ia)ia.value=clock(k.a);if(document.activeElement!==ib)ib.value=clock(k.b)}
const at=e=>{const r=tl.getBoundingClientRect(),k=CL[cur];return k?Math.max(0,Math.min(1,(e.clientX-r.left)/(r.width||1)))*k.dur:0};
let drag=null;const dn=w=>e=>{e.stopPropagation();e.preventDefault();drag=w;try{tl.setPointerCapture(e.pointerId)}catch(x){}mv(e)};
const mv=e=>{if(!drag)return;const t=at(e);if(drag==='a')setA(t);else if(drag==='b')setB(t);const k=CL[cur];if(k)try{v.currentTime=drag==='a'?k.a:drag==='b'?Math.max(k.a,k.b-.05):t}catch(x){}};
ha.onpointerdown=dn('a');hb.onpointerdown=dn('b');tl.onpointerdown=dn('p');tl.onpointermove=mv;tl.onpointerup=tl.onpointercancel=()=>{drag=null};
async function run(){if(busy||!CL.length)return;v.pause();go.disabled=true;say('');const x=mx.checked,fr=x&&!!(D.frame||L.img),tx=x&&!!D.text.trim(),tot2=CL.reduce((a,k)=>a+k.b-k.a,0),sb=x&&CL.some(k=>k.v)?U.list.filter(z=>z.a<tot2-.1).map(z=>({a:+z.a.toFixed(3),b:+Math.min(z.b,tot2).toFixed(3),t:z.t})):[];go.disabled=true;try{if(fr)await sendArt('frame',(q,w,h)=>{StArt.frame(q,w,h,D.frame,D.fcol);logo(q,w,h)});
 if(sb.length){await StArt.font(U.font);await sendArt('sub0',()=>{},SUBH);for(let i=0;i<sb.length;i++){if(i%10===0)say(tr('Untertitel werden vorbereitet')+' … '+i+'/'+sb.length);await sendArt('sub'+(i+1),(q,w,h)=>subDraw(q,w,h,sb[i].t),SUBH)}say('')}
 if(tx){await StArt.font(D.font);await sendArt('text',(q,w,h)=>StArt.text(q,w,h,D))}
 const j=await (await fetch('/api/studio/run',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({clips:CL.map(k=>({name:k.name,a:+k.a.toFixed(3),b:+k.b.toFixed(3)})),exact:x,height:x?+hs.value:0,vertical:x&&vt.checked,loud:x&&ld.checked,look:x?D.look:'',frame:fr,text:tx,text_secs:D.secs,subs:sb.map(z=>({a:z.a,b:z.b})),fade:x?+fd.value:0,title:nm.value.trim()})})).json();if(!j.ok){say(j.error);go.disabled=false;return}show(j)}catch(e){say(tr(e&&e.message&&!/fetch/i.test(e.message)?e.message:'nicht erreichbar'));go.disabled=false}}
/*FFmpeg fehlt: mit einem Klick einrichten, der Node lädt und prüft es selbst*/
function needFf(j){const q=j.setup||{};clearTimeout(pt);warn.appendChild(el('b',null,tr(q.run?'FFmpeg wird eingerichtet …':'Einmal einrichten, dann geht es los')));
 if(q.run){const p=el('progress',null,null,'width:100%;margin-top:10px');p.max=100;p.value=q.pct;warn.appendChild(p);warn.appendChild(el('div','mut',tr(q.step==='entpacke'?'wird entpackt und geprüft':'wird geladen')+' · '+q.pct+' %','margin-top:4px'));pt=setTimeout(poll,1000);return}
 warn.appendChild(el('div','mut',tr('Das Studio rechnet mit dem freien Programm FFmpeg. Es läuft als eigenes Programm neben dem Node.'),'margin-top:4px'));
 if(q.error)warn.appendChild(el('div',null,tr(q.error),'color:var(--bad,#d9534f);margin-top:8px'));
 if(!q.can){warn.appendChild(el('div','mut',tr('Für dieses Gerät gibt es keine fertige Fassung. Installiere FFmpeg über dein Betriebssystem.'),'margin-top:8px'));return}
 const b=mkb('FFmpeg installieren',async()=>{b.disabled=true;try{const r=await (await fetch('/api/studio/setup',{method:'POST'})).json();if(!r.ok){n.textContent=tr(r.error);b.disabled=false;return}show(r)}catch(e){n.textContent=tr('nicht erreichbar');b.disabled=false}},true);b.id='st_ff';b.style.cssText+=';margin-top:12px;padding:11px 18px;border:1px solid var(--ac,#2e9e5b)';warn.appendChild(b);
 const n=el('div','mut',tr('Download')+': '+F(q.size)+'. '+tr('Quelle: PyPI und npm, Lizenz GPL-3.0. Der Node prüft die Dateien vor dem Einrichten.'),'margin-top:8px;font-size:12px;line-height:1.5');warn.appendChild(n)}
function show(j){ffm=j.ffmpeg;warn.textContent='';main.hidden=!j.ffmpeg;if(!j.ffmpeg){needFf(j);return}
 const q=j.job;jb.textContent='';busy=!!(q&&q.state==='läuft');go.disabled=busy||!CL.length;clearTimeout(pt);if(!q)return;
 if(busy){const h=el('div',null,null,'display:flex;justify-content:space-between;gap:8px;align-items:center');h.appendChild(el('span',null,tr('Video wird erstellt')+' … '+Math.floor(q.pct)+' %'));h.appendChild(mkb('Abbrechen',async()=>{try{show(await (await fetch('/api/studio/cancel',{method:'POST'})).json())}catch(e){}}));jb.appendChild(h);const p=el('progress',null,null,'width:100%;margin-top:6px');p.max=100;p.value=q.pct;jb.appendChild(p);
  if(q.pct>3&&q.secs>5)jb.appendChild(el('div','mut',tr('noch etwa')+' '+clock(q.secs/q.pct*(100-q.pct)).replace(/\.\d$/,'')));pt=setTimeout(poll,1000);return}
 if(q.state==='fertig'){const d=el('div');d.appendChild(el('b',null,'✓ '+tr('Fertig')+': ','color:var(--ac,#2e9e5b)'));d.appendChild(raw(q.out));d.appendChild(el('span','mut',' · '+F(q.size)+' · '+clock(q.dur)));jb.appendChild(d);const b=el('div','stb');
  b.appendChild(mkb('Zum Veröffentlichen vorbereiten',async e=>{e.target.disabled=true;const r=await upPost('/api/upload/prepare?name='+encodeURIComponent(q.out)+'&del=0');if(!r.ok){say(r.error);e.target.disabled=false;return}prepWait(q.out)},true));
  b.appendChild(mkb('Ergebnis öffnen',()=>{CL=[];addClip(q.out)}));jb.appendChild(b);files();return}
 jb.appendChild(el('div',null,q.state==='abgebrochen'?tr('Abgebrochen'):tr('Fehler')+': '+tr(q.error),q.state==='abgebrochen'?'':'color:var(--bad,#d9534f)'))}
/*Zerlegen abwarten, dann zum Veröffentlichen wechseln*/
async function prepWait(n){for(;;){let j=null;try{j=await get('/api/upload')}catch(e){}const x=j&&(j.jobs||[]).find(y=>y.name===n);
 if(x&&x.state==='fertig'){say('');if(s.dataset.cp==='st'){window.crSet('ve');upRender(j)}return}if(x&&x.state!=='läuft'){say(tr('Fehler')+': '+x.error);return}
 say(tr('Wird in Blobs zerlegt')+' … '+(x&&x.total?Math.floor(100*x.done/x.total):0)+' %');await new Promise(r=>setTimeout(r,800))}}
async function poll(){try{show(await get('/api/studio'))}catch(e){clearTimeout(pt);pt=setTimeout(poll,4000)}}
const cs=window.crSet;window.crSet=function(k){const r=cs.apply(this,arguments);if(k==='st'){files();poll()}else{v.pause()}return r};
/*Von außen öffnen (Hinweis beim Veröffentlichen): ganze Datei, passende Voreinstellung*/
window.studioOpen=async(n,exact)=>{const hint=exact!==undefined;exact=!!exact;window.crSet('st');const i=exact?mx:c.querySelector('input[name=st_mode][value=copy]');i.checked=true;hs.value=exact?'1080':'0';modeUi();CL=[];cur=-1;await addClip(n);
 if(CL.length&&hint)say(tr(exact?'Tippe auf „Video erstellen“. Das Video wird kleiner gerechnet und startet schneller. Das kann eine Weile dauern.':'Tippe auf „Video erstellen“. Der Inhalt bleibt gleich, das Video startet danach schneller.')+' '+tr('Bereite danach die neue Datei vor und veröffentliche diese.'));c.scrollIntoView({block:'start'})};
paint();
if(s.dataset.cp==='st')window.crSet('st');
})();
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
