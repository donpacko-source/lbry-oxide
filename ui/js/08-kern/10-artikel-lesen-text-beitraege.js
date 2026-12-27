/* ---- Artikel lesen (Text-Beiträge) ---- */
function isSoftItem(x){const m=String(x.media_type||'');return !!x.sd_hash&&m!==''&&!/^(video|audio|image|text)\//.test(m)&&!/pdf|epub/i.test(m)&&!/\.(md|markdown|txt|pdf|epub)$/i.test(x.file_name||'')}
function xKind(x){const n=x.file_name||'',m=String(x.media_type||'');if(/\.[a-z0-9]{2,5}$/i.test(n)){const k=ftype(n);return k}
 if(/^video\//.test(m))return'video';if(/^audio\//.test(m))return'audio';if(/^image\//.test(m))return'image';if(/pdf|epub|^text\//.test(m))return'doc';return m?'app':''}
function typeBadge(x){const k=xKind(x);if(!k||k==='video')return null;const n=x.file_name||'';const e=(fext(n)||{audio:'AUDIO',image:'FOTO',doc:'DOK',model:'3D',app:'SOFTWARE'}[k]||'').toUpperCase();const b=el('div','tb'+(k==='app'?' w':''),e);b.title=(FT.find(f=>f[0]===k)||[0,''])[1];return b}
let showSoft=false;
function softExt(x){const m=/\.([A-Za-z0-9]{1,6})$/.exec(x.file_name||'');return m?m[1].toUpperCase():'Software'}
function isTextItem(x){return /^text\//.test(x.media_type||'')||/\.(md|markdown|txt)$/i.test(x.file_name||'')}
/*Beim Zeichnen eines Textes: base = GitHub-Projekt für relative Adressen, ask = Bilder erst auf Tipp laden*/
let MDO={};
function mdUrl(u,img){if(/^https?:\/\//i.test(u))return u;const g=/^https:\/\/github\.com\/([\w.-]+)\/([\w.-]+?)\/?$/.exec(MDO.base||'');if(!g||/^[a-z][a-z0-9+.-]*:|^#|^\/\//i.test(u))return'';const r=(img?'https://raw.githubusercontent.com/':'https://github.com/')+g[1]+'/'+g[2]+(img?'/HEAD/':'/blob/HEAD/');try{const x=new URL(u.replace(/^\//,''),r).href;return x.startsWith(r)?x:''}catch(e){return''}}
/*Verweise wie [name]: adresse einsammeln und einsetzen. Bilder als data:-Adresse bleiben draußen und werden erst beim Zeichnen geholt*/
const MDDATA=/^data:image\/(png|jpeg|webp|gif);base64,[A-Za-z0-9+/]+=*$/;
function mdRefs(src,o){const m=new Map();o.refs=[];let t=mdParts(src).map((p,i)=>i%2?p:p.replace(/^ {0,3}\[([^\]\n]{1,100})\]:[ \t]*<?([^\s>]+)>?[^\n]*$/gm,(a,k,u)=>{m.set(k.toLowerCase(),MDDATA.test(u)?'ref:'+(o.refs.push(u)-1):u);return''})).join('');if(!m.size)return t;
 return mdParts(t).map((p,i)=>i%2?p:p.replace(/(!?)\[([^\]\n]*)\](?:\[([^\]\n]*)\])?(?!\(|:)/g,(a,b,x,k)=>{if(k===undefined&&!b)return m.has(x.toLowerCase())?'['+x+']('+m.get(x.toLowerCase())+')':a;const u=m.get((k||x).toLowerCase());return u?b+'['+x+']('+u+')':a})).join('')}
function mdImg(alt,u,par){const own=/^ref:(\d+)$/.exec(u),d=own?(MDO.refs||[])[+own[1]]:/^bild:/.test(u)&&MDO.img?MDO.img(u.slice(5)):MDDATA.test(u)?u:'';if(d){const im=new Image();im.alt=alt;im.onerror=()=>im.replaceWith(document.createTextNode(alt||T0('Bild nicht erreichbar')));im.src=d;par.appendChild(im);return}const s=thumbSrc(mdUrl(u,true));if(!s){if(alt)par.appendChild(document.createTextNode(alt));return}
 const show=()=>{const im=new Image();im.loading='lazy';im.alt=alt;im.onerror=()=>im.replaceWith(document.createTextNode(alt||T0('Bild nicht erreichbar')));im.src=s;return im};
 if(!MDO.ask){par.appendChild(show());return}const b=el('button','chip',T0('Bild laden')+(alt?': '+alt.slice(0,60):''));b.type='button';b.translate=false;b.onclick=()=>b.replaceWith(show());par.appendChild(b)}
/*HTML in Markdown übersetzen. Es wird nie als HTML eingesetzt, alles Unbekannte fällt weg. Code bleibt, wie er ist*/
function mdPlain(s){const at=(t,n)=>{const m=new RegExp('\\s'+n+'\\s*=\\s*("([^"]*)"|\'([^\']*)\'|([^\\s>]+))','i').exec(t);return m?(m[2]||m[3]||m[4]||''):''};
 return s.replace(/<!--[\s\S]*?-->/g,'').replace(/<(script|style)\b[\s\S]{0,20000}?<\/\1>/gi,'').replace(/\[!\[([^\]]*)\]\(([^)\s]+)[^)]*\)\]\(([^)\s]+)[^)]*\)/g,(m,a,i,u)=>MDO.ask?'['+(a||'Link')+']('+u+') ':'!['+a+']('+i+')').replace(/\]\(<?([^)\s>]+)>?\s+["'][^)]*\)/g,']($1)')
  .replace(/<img\b[^>]*>/gi,t=>{const u=at(t,'src');return u?'!['+at(t,'alt').replace(/[\[\]\n]/g,' ')+']('+u.replace(/[()\s]/g,c=>encodeURIComponent(c).replace('(','%28').replace(')','%29'))+')':''})
  .replace(/<a\b([^>]*)>([^<]{0,2000})<\/a>/gi,(m,t,x)=>{const u=at(' '+t,'href');return u&&x.trim()&&!/!\[/.test(x)?'['+x.replace(/[\[\]\n]/g,' ').trim()+']('+u.replace(/[()\s]/g,'')+')':x})
  .replace(/<h([1-6])\b[^>]*>([^\n]*?)<\/h\1>/gi,(m,n,x)=>'\n'+'#'.repeat(n)+' '+x.trim()+'\n').replace(/<(b|strong)>([^<\n]*)<\/\1>/gi,'**$2**').replace(/<(i|em)>([^<\n]*)<\/\1>/gi,'*$2*').replace(/<(code|kbd|tt)>([^<`\n]*)<\/\1>/gi,'`$2`').replace(/<summary>([^<\n]*)<\/summary>/gi,'\n**$1**\n').replace(/<li\b[^>]*>/gi,'\n- ')
  .replace(/<br\s*\/?>/gi,(m,o,all)=>/^\s*\|/.test(all.slice(all.lastIndexOf('\n',o)+1,o+1))?' ':'\n').replace(/<hr\b[^>]*>/gi,'\n---\n').replace(/<\/?(p|div|center|details|ul|ol|table|tr|section|h[1-6]|picture)\b[^>]*>/gi,'\n').replace(/<\/?(a|b|strong|i|em|span|font|sub|sup|u|s|small|big|li|td|th|tbody|thead|source|summary|code|kbd|tt|ins|del|video|align)\b[^>]*>/gi,'')
  .replace(/&nbsp;/g,' ').replace(/&lt;/g,'<').replace(/&gt;/g,'>').replace(/&quot;/g,'"').replace(/&copy;/g,'©').replace(/&amp;/g,'&')}
const mdParts=src=>src.split(/(^[ \t]*(?:```|~~~)[^\n]*\n[\s\S]*?^[ \t]*(?:```|~~~)[ \t]*$|`[^`\n]+`)/m);
function mdPre(src){return mdParts(src).map((p,i)=>i%2?p:mdPlain(p)).join('')}
/*Relative Adressen einer README von GitHub ausschreiben, damit Links und Bilder überall gehen*/
function mdAbs(src,base){const old=MDO;MDO={base};const f=(u,img)=>mdUrl(u,img)||u;try{return mdParts(src).map((p,i)=>i%2?p:p.replace(/(!?)(\[[^\]]*\]\()([^)\s]+)/g,(m,b,a,u)=>b+a+f(u,!!b)).replace(/(\]\([^)\s]+\)\]\()([^)\s]+)/g,(m,a,u)=>a+f(u)).replace(/(<img\b[^>]*?\ssrc=["'])([^"'>]+)/gi,(m,a,u)=>a+f(u,true)).replace(/(<a\b[^>]*?\shref=["'])([^"'>]+)/gi,(m,a,u)=>a+f(u))).join('')}finally{MDO=old}}
/*Lange Texte: in Stücken an Leerzeilen, das nächste kommt beim Weiterblättern*/
function mdLong(src,box,o){o=Object.assign({},o);box.textContent='';const L=mdPreOpt(mdRefs(src.replace(/\r\n?/g,'\n'),o),o).split('\n');let i=0;
 const next=()=>{const a=[];let n=0,code=false;while(i<L.length){const l=L[i++];a.push(l);n+=l.length+1;if(/^\s*(```|~~~)/.test(l))code=!code;if((n>60000&&!code&&!l.trim())||n>400000)break}const old=MDO;MDO=o;try{mdRender(a.join('\n'),box)}finally{MDO=old}
  if(i<L.length){const b=el('button','alt',T0('Weiterlesen'));b.type='button';b.translate=false;const go=()=>{if(!b.isConnected)return;b.remove();next()};b.onclick=go;box.appendChild(b);if(window.IntersectionObserver){const w=new IntersectionObserver(e=>{if(e.some(x=>x.isIntersecting)){w.disconnect();go()}},{rootMargin:'800px'});w.observe(b)}}};next()}
function mdPreOpt(s,o){const old=MDO;MDO=o||{};try{return mdPre(s)}finally{MDO=old}}
function mdInline(t,par){const re=/!\[([^\]]*)\]\((\S+?)\)|\[([^\]]+)\]\((\S+?)\)|\*\*([^*]+)\*\*|__([^_]+)__|\*([^*\n]+)\*|`([^`]+)`|(https?:\/\/[^\s<)\]]+)/g;let p=0,m;
 const txt=z=>par.appendChild(document.createTextNode(z));
 while((m=re.exec(t))){if(m.index>p)txt(t.slice(p,m.index));p=m.index+m[0].length;
  if(m[2]!==undefined)mdImg(m[1]||'',m[2],par);
  else if(m[4]!==undefined){const u=mdUrl(m[4]);if(/^lbry:\/\/\S{3,300}$/i.test(m[4])){const a=el('a','',m[3].replace(/[*`]/g,''));a.href=m[4];a.onclick=e=>{e.preventDefault();mdLbry(m4)};const m4=m[4];par.appendChild(a)}else if(u){const a=el('a','',m[3].replace(/[*`]/g,''));a.href=u;a.target='_blank';a.rel='noopener noreferrer';par.appendChild(a)}else txt(m[3])}
  else if(m[5]!==undefined||m[6]!==undefined){const b=el('strong','');mdInline(m[5]||m[6],b);par.appendChild(b)}
  else if(m[7]!==undefined){const b=el('em','');mdInline(m[7],b);par.appendChild(b)}
  else if(m[8]!==undefined)par.appendChild(el('code','',m[8]));
  else{const a=el('a','',m[9]);a.href=m[9];a.target='_blank';a.rel='noopener noreferrer';par.appendChild(a)}}
 if(p<t.length)txt(t.slice(p))}
/*Beschreibungen: Zeilen bleiben, wie sie sind, nur Links, Fettes und Bilder (auf Tipp) werden umgesetzt*/
function mdLines(t,box){const old=MDO;MDO={ask:true};box.translate=false;try{String(t).replace(/\r\n?/g,'\n').split('\n').forEach((l,i)=>{if(i)box.appendChild(document.createTextNode('\n'));mdInline(l,box)})}finally{MDO=old}}
/*Verweis auf einen Eintrag im LBRY-Netz: gleich hier öffnen*/
async function mdLbry(u){try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent(u))).json(),x=j.ok&&(j.items||[])[0];if(x&&x.sd_hash){pcOpen(x);return}}catch(e){}pcClose();showTab('suchen');window.scrollTo(0,0);doSearch(u,'resolve')}
function mdRender(src,box){const L=src.replace(/\r\n?/g,'\n').split('\n');let i=0,para=[];
 const flush=()=>{if(para.length){const p=el('p','');mdInline(para.join(' '),p);box.appendChild(p);para=[]}};
 while(i<L.length){const l=L[i];
  if(/^\s*(```|~~~)/.test(l)){flush();const code=[],fe=l.trim().slice(0,3);i++;while(i<L.length&&!L[i].trim().startsWith(fe)){code.push(L[i]);i++}i++;const pr=el('pre','');pr.appendChild(el('code','',code.join('\n')));box.appendChild(pr);continue}
  let m=/^(#{1,6})\s+(.*)$/.exec(l);if(m){flush();const h=el('h'+Math.min(4,m[1].length),'');mdInline(m[2],h);box.appendChild(h);i++;continue}
  if(para.length===1&&/^\s{0,3}(=+|-+)\s*$/.test(l)){const h=el(l.trim()[0]==='='?'h1':'h2','');mdInline(para[0],h);para=[];box.appendChild(h);i++;continue}
  if(/^\s*([-*_])(\s*\1){2,}\s*$/.test(l)){flush();box.appendChild(el('hr',''));i++;continue}
  if(/^>\s?/.test(l)){flush();const q=[];while(i<L.length&&/^>\s?/.test(L[i])){q.push(L[i].replace(/^>\s?/,''));i++}const bq=el('blockquote','');mdRender(q.join('\n'),bq);box.appendChild(bq);continue}
  if(l.includes('|')&&i+1<L.length&&L[i+1].includes('-')&&/^[\s|:-]+$/.test(L[i+1])&&L[i+1].includes('|')){flush();const cells=x=>x.trim().replace(/\\\|/g,'\u0001').replace(/^\||\|$/g,'').split('|').map(c=>c.replace(/\u0001/g,'|').trim()),w=el('div','mdt'),tb=el('table',''),row=(x,k)=>{const tr=el('tr','');cells(x).forEach(c=>{const d=el(k,'');mdInline(c,d);tr.appendChild(d)});tb.appendChild(tr)};row(l,'th');i+=2;while(i<L.length&&L[i].includes('|')&&L[i].trim()){row(L[i],'td');i++}w.appendChild(tb);box.appendChild(w);continue}
  m=/^(\s*)([-*+]|\d+[.)])\s+(.*)$/.exec(l);if(m){flush();const ord=/\d/.test(m[2]),ul=el(ord?'ol':'ul','');while(i<L.length&&(m=/^(\s*)([-*+]|\d+[.)])\s+(.*)$/.exec(L[i]))){const li=el('li',''),lv=Math.min(5,Math.floor(m[1].replace(/\t/g,'    ').length/2));let t=m[3].replace(/^\[ \]\s/,'☐ ').replace(/^\[x\]\s/i,'☑ ');i++;while(i<L.length&&/^\s{2,}\S/.test(L[i])&&!/^\s*([-*+]|\d+[.)])\s|^\s*(```|~~~)/.test(L[i]))t+=' '+L[i++].trim();if(lv)li.style.marginLeft=lv*14+'px';mdInline(t,li);ul.appendChild(li)}box.appendChild(ul);continue}
  if(!l.trim()){flush();i++;continue}
  para.push(l.trim());i++}
 flush()}
/* Kommentare unter dem Artikel: derselbe Kasten wie unter dem Video, solange der Artikel offen ist. Danach kommt er an seinen Platz zurück. */
let rdAt=null,rdPrev='';
function rdTalk(x){const c=$('cmbox');if(!rdAt){rdPrev=cmClaim;rdAt=document.createComment('cm');c.parentNode.insertBefore(rdAt,c);$('rdbody').after(c);c.style.marginTop='24px'}
 if(cmClaim!==(x.claim_id||'')||!x.claim_id)cmOpen(x.claim_id||'',1)}
function rdClose(){$('rddlg').hidden=true;$('rdbody').textContent='';$('rdmeta').textContent='';if(!rdAt)return;const c=$('cmbox');c.style.marginTop='12px';rdAt.replaceWith(c);rdAt=null;if(rdPrev)cmOpen(rdPrev);else cmClose()}
$('rdclose').onclick=rdClose;$('rddlg').onclick=e=>{if(e.target===$('rddlg'))rdClose()};
async function readOpen(x){const b=$('rdbody'),mt=$('rdmeta');b.textContent='';mt.textContent='';{const h=$('rdtitle');h.translate=false;h.textContent=x.title||x.name||T0('Artikel')}$('rddlg').hidden=false;
 const cn=chanOfUrl(x.url),cid=x.channel_id;
 const sub=el('div','sm mut');sub.style.cssText='display:flex;flex-wrap:wrap;align-items:center;gap:4px 8px';
 if(cn&&cid)sub.appendChild(pcChanChip(cid,cn));
 sub.appendChild(document.createTextNode([cn&&!cid?cn:'',x.release_time?relDate(x.release_time):'',x.size?fmt(x.size):''].filter(Boolean).join(' · ')));mt.appendChild(sub);{const al=amtLine(x);if(al)mt.appendChild(al)}
 const acts=el('div','acts');acts.style.cssText='display:flex;gap:6px;flex-wrap:wrap;margin-top:8px';
 if(!GUEST&&x.claim_id&&x.name){tipBtns(x,acts);acts.appendChild(pickBtn({kind:'stream',id:x.claim_id,name:x.name,author:cn||'',title:x.title||x.name}))}
 if(x.sd_hash){const sh=el('button','alt','Teilen');sh.type='button';sh.onclick=()=>shareOpen({sd:x.sd_hash,title:x.title||x.name,claim_id:x.claim_id,size:x.size,name:x.name,thumb:x.thumbnail||''});acts.appendChild(sh)}
 mt.appendChild(acts);
 /*Das Vorschaubild ist meist dasselbe wie das erste Bild im Text, nur unter anderer Adresse. Es bleibt, solange der Text lädt, und wenn er kein eigenes Bild zeigen kann*/
 const cov=(ts=>{if(!ts)return null;const im=new Image();im.alt='';im.src=ts;im.style.cssText='width:100%;max-height:220px;object-fit:cover;border-radius:12px;margin:10px 0 0;display:block';mt.appendChild(im);return im})(thumbSrc(x.thumbnail));
 rdTalk(x);
 if(!x.sd_hash){const w=el('div',null,x.description||'');w.translate=false;b.appendChild(w);return}
 if(x.size>8388608){b.appendChild(el('div','sm mut','Dieser Text ist zu groß für die Ansicht ('+fmt(x.size)+').'));return}
 const wait=el('div','sm mut','lädt …');b.appendChild(wait);
 let tm=0,to=0;
 try{if(!(allStreams||[]).find(z=>z.sd===x.sd_hash))metaPush&&metaPush([x.sd_hash]);
  /* Erst dem Node sagen, dass er den Text aus dem Netz holen soll (sonst wartet /file/ nur, ohne dass etwas geladen wird) */
  try{await pcPrep(x);await fetch('/api/get/'+x.sd_hash+'?watch=1',{method:'POST'})}catch(e){}
  const t0=Date.now();tm=setInterval(()=>{if($('rddlg').hidden){clearInterval(tm);return}wait.textContent='lädt … '+Math.round((Date.now()-t0)/1000)+' s'},1000);
  const ac=new AbortController();to=setTimeout(()=>ac.abort(),120000);
  const r=await fetch('/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):''),{signal:ac.signal});clearTimeout(to);clearInterval(tm);if(!r.ok)throw 0;const t=await r.text();
  if($('rddlg').hidden)return;b.textContent='';
  if(!t.trim()){b.appendChild(el('div','sm mut','Der Text ist leer.'));return}
  const w=el('div');w.translate=false;b.appendChild(w);mdLong(t,w);
  /*Ein Bild, das nicht lädt, nimmt sich selbst aus dem Text. Ist keins mehr übrig, kommt das Vorschaubild zurück*/
  if(cov&&w.querySelector('img')){cov.style.display='none';w.addEventListener('error',()=>setTimeout(()=>{if(!w.querySelector('img'))cov.style.display='block'}),true)}}
 catch(e){clearTimeout(to);clearInterval(tm);if($('rddlg').hidden)return;b.textContent='';b.appendChild(el('div','sm mut','Der Text konnte nicht geladen werden. Vielleicht fehlen gerade Peers, versuche es gleich noch einmal.'));const rt=el('button','alt','Nochmal versuchen');rt.type='button';rt.style.marginTop='8px';rt.onclick=()=>readOpen(x);b.appendChild(rt)}}

