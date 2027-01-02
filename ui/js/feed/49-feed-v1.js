/*FEED-V1*/
(function(){
const MISS={};const $=id=>document.getElementById(id)||(MISS[id]=MISS[id]||document.createElement('div')),T=x=>window.tr?window.tr(x):x;
setTimeout(()=>{const k=Object.keys(MISS);if(k.length&&window.__fdshow)window.__fdshow('Fehlende Elemente: '+k.join(', '))},1500);
const E=(t,c,x,css)=>{const e=document.createElement(t);if(c)e.className=c;if(x!==undefined)e.textContent=x;if(css)e.style.cssText=css;return e};
const J=async(u,o)=>{const r=await fetch(u,o?{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)}:undefined);return r.json()};
const IC={re:'<path d="M4 5h16v11H9l-5 4z"/>',rp:'<path d="M17 2l4 4-4 4"/><path d="M3 11V9a3 3 0 013-3h15"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v2a3 3 0 01-3 3H3"/>',lk:'<path d="M12 20s-7-4.4-7-10a4 4 0 017-2.6A4 4 0 0119 10c0 5.6-7 10-7 10z"/>',bm:'<path d="M6 3h12v18l-6-4-6 4z"/>',eye:'<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>',more:'<circle cx="5" cy="12" r="1.2"/><circle cx="12" cy="12" r="1.2"/><circle cx="19" cy="12" r="1.2"/>',sh:'<path d="M12 15V3"/><path d="M7 8l5-5 5 5"/><path d="M5 13v6a2 2 0 002 2h14"/><path d="M19 13v6"/>'};
const svg=k=>'<svg viewBox="0 0 24 24">'+IC[k]+'</svg>';
let mode='follow',query='',items=[],status=null,chans=[],detail=null,thread=null,pendingThread=null,pendingShow=null,busy=false,timer=null,lastTop=0;
let modeSet=false;try{const m=localStorage.getItem('fd_mode');modeSet=!!m;mode=m==='all'||m==='saved'||m==='trade'?m:'follow'}catch(e){}
function bmGet(){try{return JSON.parse(localStorage.getItem('fd_bm')||'[]')}catch(e){return[]}}
function bmSet(a){try{localStorage.setItem('fd_bm',JSON.stringify(a.slice(0,200)))}catch(e){}}
function bmHas(id){return bmGet().some(x=>x.post.id===id)}
function bmToggle(v){let a=bmGet();if(a.some(x=>x.post.id===v.post.id))a=a.filter(x=>x.post.id!==v.post.id);else a.unshift({post:v.post,target:v.target||null,likes:0,replies:0,reposts:0,views:0,mine:false,liked_mine:false,reposted_mine:false});bmSet(a)}
function setQ(s){query=s;$('fd_sbar').hidden=!s;$('fd_q').value=s;if(mode==='saved'||mode==='welt'||mode==='trade'){mode='follow';paintMode()}items=[];load(true)}
const nowS=()=>Date.now()/1000;
const vwTxt=n=>window.LANG==='de'?'Von deinem Node an '+n+' Nachbarn ausgeliefert':'Delivered by your node to '+n+(n===1?' neighbor':' neighbors');
function ago(t){const d=Math.max(0,nowS()-t);if(typeof LANG!=='undefined'&&LANG!=='de')return d<90?T('gerade eben'):d<5400?Math.round(d/60)+' min ago':d<172800?Math.round(d/3600)+' h ago':Math.round(d/86400)+' days ago';return d<90?T('gerade eben'):d<5400?T('vor')+' '+Math.round(d/60)+' '+T('Min.'):d<172800?T('vor')+' '+Math.round(d/3600)+' '+T('Std.'):T('vor')+' '+Math.round(d/86400)+' '+T('Tagen')}
function nm(p){return String(p.name||'').replace(/^@/,'')}
function av(p){try{if(typeof avatar==='function')return avatar(p.name,'av',p.ch)}catch(e){}const a=E('div','av',([...nm(p)][0]||'?').toUpperCase());a.style.cssText='border-radius:50%;background:var(--soft);display:flex;align-items:center;justify-content:center;font-weight:700';return a}
/* Text anderer Leute steht in <code> (rawEl): die Übersetzung der Oberfläche lässt ihn in Ruhe */
const U=(s,cls)=>{const c=window.rawEl?window.rawEl(s):E('code',null,s);if(cls)c.className=cls;return c};
function rich(txt){const f=document.createDocumentFragment();String(txt).split(/(#[\p{L}\p{N}_]{1,40}|@[\p{L}\p{N}_.\-]{1,40})/u).forEach((s,i)=>{if(i%2){const c=U(s,'tg');c.style.cursor='pointer';c.onclick=e=>{e.stopPropagation();setQ(s)};f.appendChild(c)}else if(s)f.appendChild(U(s))});return f}
/*Gepostet und geliked wird unter dem Kanal, der oben am Namen gewählt ist. Beim Schreiben gilt eine andere Wahl nur für diesen Beitrag*/
function act(){const a=window.activeCh&&activeCh();return (a&&chans.find(c=>c.claim_id===a.claim_id))||chans[0]||null}
async function loadChans(){try{const j=await J('/api/channel/list');chans=(j&&j.channels)||[]}catch(e){chans=[]}}
function paintLive(){const l=$('fd_live');if(!status||!status.enabled){l.className='fdlive';l.textContent='';return}
 const n=status.nb_total!=null?status.nb_total:(status.topics||[]).reduce((a,t)=>a+t.neighbors,0);l.className='fdlive'+(n>0?' ok':'');l.textContent='';l.appendChild(E('i'));l.appendChild(document.createTextNode(n>0?T('Live mit')+' '+n+' '+T(n===1?'Nachbar':'Nachbarn'):(status.running?T('Suche Nachbarn …'):T('Feed startet …'))))}
async function loadStatus(){try{status=await J('/api/feed/status')}catch(e){status=null}
 const off=!status||!status.enabled;$('fd_off').hidden=!off;$('fd_plus').style.visibility=off?'hidden':'';paintLive();return !off}
const ICO={re:'<path d="M21 11.5a8.4 8.4 0 0 1-9 8.4 8.5 8.5 0 0 1-3.8-.9L3 21l2-5.2A8.4 8.4 0 1 1 21 11.5z"/>',rp:'<path d="M17 1l4 4-4 4"/><path d="M3 11V9a4 4 0 0 1 4-4h14"/><path d="M7 23l-4-4 4-4"/><path d="M21 13v2a4 4 0 0 1-4 4H3"/>',lk:'<path d="M20.8 4.6a5.5 5.5 0 0 0-7.8 0L12 5.7l-1-1.1a5.5 5.5 0 0 0-7.8 7.8l1 1.1L12 21l7.8-7.5 1-1.1a5.5 5.5 0 0 0 0-7.8z"/>',vw:'<path d="M18 20V10"/><path d="M12 20V4"/><path d="M6 20v-6"/>',sh:'<path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/><path d="M16 6l-4-4-4 4"/><path d="M12 2v13"/>'};
const ICL={re:'Antworten',rp:'Weitergeben',lk:'Gefällt',vw:'Ansichten',sh:'Teilen'};
function btnHtml(k,cnt){return '<svg viewBox="0 0 24 24" aria-hidden="true">'+ICO[k]+'</svg>'+(cnt?'<span>'+fmtN(cnt)+'</span>':'')}
function card(v,o){o=o||{};const p=v.post,t=v.target;
 const w=E('div','fdp');w.dataset.id=p.id;
 let main=p,shown=v;
 const b=E('div','fdb');
 if(p.k==='repost'){{const rp=E('div','fdrp','↻ ');rp.appendChild(U(nm(p)));rp.appendChild(document.createTextNode(' '+T('hat geteilt')));b.appendChild(rp)}if(t){main=t}else{const x=E('div','sm mut',T('Der geteilte Beitrag ist noch nicht auf diesem Node.'));w.appendChild(av(p));b.appendChild(x);w.appendChild(b);return w}}
 w.appendChild(av(main));
 const n=E('div','fdn'),a=E('b');a.appendChild(U(nm(main)));a.onclick=e=>{e.stopPropagation();try{if(typeof authorLink==='function'&&main.ch){openCh(main)}}catch(x){}};n.appendChild(a);n.appendChild(E('span',null,ago(main.ts)));b.appendChild(n);
 let ttx=main.t||'';if(main.vid&&!o.novid&&!o.nocard&&/lbry:\/\/\S/.test(ttx)){ttx=ttx.replace(/(?:^|\n)▶[^\n]*/,'').replace(/(?:^|\n)[ \t]*lbry:\/\/\S+/,'').trim()}
 if(ttx||!main.img){const tx=E('div','fdt');tx.appendChild(rich(ttx));tx.onclick=()=>{if(!o.noopen)openDetail(v)};b.appendChild(tx)}
 if(main.img)b.appendChild(imgEl(main.img));
 if(main.vid&&!o.novid){const m1=/(?:^|\n)▶\s*([^\n]{1,200})/.exec(main.t||'');const vt=m1?m1[1]:'';const mu=/(lbry:\/\/[^\s]{3,300})/.exec(main.t||'');
  if(!o.nocard&&(mu||/^[0-9a-f]{40}$/.test(main.vid))){b.appendChild(vcard(mu?mu[1]:'id:'+main.vid,vt,main.vid))}
  else{const vc=E('span','fdvid','▶ '+(vt?vt.slice(0,60):T('Zu einem Video'))+' · '+T('Diskussion'));vc.onclick=e=>{e.stopPropagation();openThread({vid:main.vid,title:vt,chan:'',thumb:''})};b.appendChild(vc)}}
 {const tm=n.querySelector('span');if(tm)tm.onclick=()=>{if(!o.noopen)openDetail(v)}}
 if(p.k==='quote'&&t){const q=E('div','fdq'),qn=E('div','fdn');{const qb=E('b');qb.appendChild(U(nm(t)));qn.appendChild(qb)}qn.appendChild(E('span',null,ago(t.ts)));q.appendChild(qn);const qt=E('div','fdt');qt.appendChild(rich(t.t));q.appendChild(qt);if(t.img)q.appendChild(imgEl(t.img,true));b.appendChild(q)}
 if(!o.noacts){const ac=E('div','fda');
  const mk=(k,cnt,on,fn,rx)=>{const x=E('button',k==='lk'?'lk'+(on?' on':''):(on?'on':''));x.type='button';x.title=x.ariaLabel=T(ICL[k]);x.innerHTML=btnHtml(k,cnt);x.onclick=e=>{e.stopPropagation();fn(x)};if(rx&&cnt){const sp=x.querySelector('span');if(sp){sp.classList.add('fdcn');sp.onclick=e=>{e.stopPropagation();showReacts(main,v,rx)}}}return x};
  const tid=main.id;
  ac.appendChild(mk('re',v.replies,false,()=>openSheet({kind:'reply',ref:p.k==='repost'?tid:p.id,ctx:main}),'reply'));
  ac.appendChild(mk('rp',v.reposts,v.reposted_mine,x=>repMenu(x,w,main,v),'repost'));
  ac.appendChild(mk('lk',v.likes,v.liked_mine,x=>doLike(x,v,main),'like'));
  {const vb=mk('vw',v.views,false,()=>{});vb.classList.add('fdvw');ac.appendChild(vb)}
  ac.appendChild(mk('sh',0,false,x=>shMenu(x,w,main,v,p)));
  b.appendChild(ac)}
 w.appendChild(b);return w}
/* Video-Karte im Beitrag: Vorschaubild, Titel, Dauer; Tipp startet das Video. Die Daten kommen per Auflösung der lbry-Adresse (einmal je Adresse). */
const VCACHE={};let vcBusy=0;const vcQ=[];
function vcResolve(u){if(VCACHE[u])return VCACHE[u];return VCACHE[u]=new Promise(res=>{const run=async()=>{vcBusy++;try{const j=await (await fetch(u.indexOf('id:')===0?'/api/claims?ids='+encodeURIComponent(u.slice(3)):'/api/resolve?u='+encodeURIComponent(u))).json();const it=(j.items||[]).find(x=>x.kind!=='channel')||null;res(j.ok?it:null)}catch(e){res(null)}finally{vcBusy--;const n=vcQ.shift();if(n)n()}};if(vcBusy<2)run();else vcQ.push(run)})}
/* Player in der Karte: ein einziges Video laeuft zugleich; es pausiert, sobald die Karte aus dem Bild ist. "Groesser" oeffnet den normalen Player. */
let vcCur=null;
function vcStop(th){if(!th)return;try{if(th._io)th._io.disconnect();const v=th._v;if(v){v.pause();v.removeAttribute('src');v.load();v.remove()}th.querySelectorAll('.fdvbt').forEach(x=>x.remove())}catch(e){}th._v=null;th.classList.remove('play');if(vcCur===th)vcCur=null}
function vcPlay(th,it){if(vcCur&&vcCur!==th)vcStop(vcCur);
 const have=(typeof allStreams!=='undefined'&&allStreams||[]).find(z=>z.sd===it.sd_hash);const done=!!(have&&have.complete);
 try{if(!done&&!(typeof GUEST!=='undefined'&&GUEST))start(it.sd_hash,1)}catch(e){}
 const v=document.createElement('video');v.className='fdvv';v.controls=true;v.playsInline=true;v.autoplay=true;v.setAttribute('playsinline','');
 try{const vol=parseFloat(lsGet('vol','1'));if(vol>=0&&vol<=1)v.volume=vol}catch(e){}
 v.src='/file/'+it.sd_hash+(done?'':'?live=1'+(it.size>0?'&size='+Math.round(it.size):''));
 v.addEventListener('volumechange',()=>{try{lsSet('vol',String(v.volume))}catch(e){}});
 const er=E('div','fdvem');v.addEventListener('error',()=>{er.textContent=T('Läuft noch nicht: Nachbarn fehlen oder das Format braucht das ganze Video. Tippe auf „Größer“ oder versuche es später.')});v.addEventListener('playing',()=>{er.textContent=''});
 th.classList.add('play');th.appendChild(v);th.appendChild(er);
 const big=E('button','fdvbt fdvbg','⤢ '+T('Größer'));big.type='button';big.onclick=e=>{e.stopPropagation();vcStop(th);if(typeof watch==='function')watch(it)};
 const cl=E('button','fdvbt fdvcl','✕');cl.type='button';cl.title=T('Schließen');cl.onclick=e=>{e.stopPropagation();vcStop(th)};
 th.appendChild(big);th.appendChild(cl);
 th._v=v;vcCur=th;
 try{th._io=new IntersectionObserver(en=>{en.forEach(x=>{if(x.intersectionRatio<.4&&!v.paused)v.pause()})},{threshold:[0,.4,1]});th._io.observe(th)}catch(e){}}
function vcard(url,title,vid){const c=E('div','fdvc');c.onclick=e=>e.stopPropagation();
 const th=E('div','fdvth');const pl=E('span','fdvpl');pl.innerHTML='<svg viewBox="0 0 24 24"><path d="M8 5l11 7-11 7z"/></svg>';th.appendChild(pl);c.appendChild(th);
 const tt=E('div','fdvtt');tt.textContent=title||T('Zu einem Video');c.appendChild(tt);
 const sb=E('div','fdvsb');sb.textContent=url.indexOf('id:')===0?'':url.replace(/^lbry:\/\//,'').replace(/#.*/,'');c.appendChild(sb);
 const di=E('button','fdvdi',T('Diskussion'));di.type='button';di.onclick=e=>{e.stopPropagation();openThread({vid:vid,title:title,chan:'',thumb:''})};c.appendChild(di);
 let it=null;th.onclick=e=>{e.stopPropagation();if(th.classList.contains('play'))return;if(it&&it.sd_hash&&!(typeof isTextItem==='function'&&isTextItem(it))&&!(typeof isSoftItem==='function'&&isSoftItem(it)))vcPlay(th,it);else if(it&&typeof watch==='function')watch(it);else openThread({vid:vid,title:title,chan:'',thumb:''})};
 vcResolve(url).then(x=>{if(!x)return;it=x;if(x.title&&!title)tt.textContent=x.title;if(!sb.textContent)sb.textContent=String(x.channel_name||x.name||'').replace(/^@/,'@');const src=typeof thumbSrc==='function'?thumbSrc(x.thumbnail):null;if(src){const im=new Image();im.alt='';im.loading='lazy';im.onerror=()=>im.remove();im.src=src;th.insertBefore(im,pl)}
  const d=x.duration>0&&typeof fmtDur==='function'?fmtDur(x.duration):'';if(d){const ch=E('span','fdvdu',d);th.appendChild(ch)}
  if(x.local){const lc=E('span','fdvlo',T('Auf deinem Node'));th.appendChild(lc)}});
 return c}
function openCh(p){try{const n=E('span');authorLink(n,p.ch,p.name);n.click()}catch(e){}}
/* Zahlen kompakt: ab 1000 "1,2 Tsd." */
function fmtN(n){n=+n||0;if(n<1000)return String(n);if(n<1000000){const k=n/1000;return (k<10?(Math.round(k*10)/10).toFixed(1).replace('.',',').replace(/,0$/,''):String(Math.round(k)))+' '+T('Tsd.')}return (Math.round(n/100000)/10).toFixed(1).replace('.',',').replace(/,0$/,'')+' '+T('Mio.')}
function copyTxt(t){return new Promise(res=>{try{if(navigator.clipboard&&window.isSecureContext){navigator.clipboard.writeText(t).then(()=>res(true),()=>res(cpOld(t)));return}}catch(e){}res(cpOld(t))})}
function cpOld(t){try{const a=document.createElement('textarea');a.value=t;a.setAttribute('readonly','');a.style.cssText='position:fixed;left:-9999px;top:0';document.body.appendChild(a);a.select();a.setSelectionRange(0,t.length);const ok=document.execCommand('copy');a.remove();return !!ok}catch(e){return false}}
/* Teilen-Menü: Adresse oder Text kopieren, Lesezeichen, Löschen (nur eigene) */
function shMenu(btn,w,main,v,p){const old=w.querySelector('.fdpop.fdshm');if(old){old.remove();return}
 const pop=E('div','fdpop fdshm');
 const mu=/(lbry:\/\/[^\s]{3,300})/.exec(main.t||'');
 const cp=E('button','alt',mu?T('Adresse kopieren'):T('Text kopieren'));cp.type='button';
 cp.onclick=async e=>{e.stopPropagation();const txt=mu?mu[1]:String(main.t||'')+'\n— '+String(main.name||'');const ok=await copyTxt(txt);cp.textContent=ok?T('Kopiert'):T('Kopieren nicht möglich');setTimeout(()=>{pop.remove()},ok?900:2200)};
 const bm=E('button','alt',bmHas(main.id)?T('Gespeichert · entfernen'):T('Speichern'));bm.type='button';
 bm.onclick=e=>{e.stopPropagation();bmToggle(v.target&&p.k==='repost'?{post:v.target,target:null}:v);pop.remove();if(mode==='saved')load(true)};
 const tpb=E('button','alt',T('Unterstützen'));tpb.type='button';tpb.onclick=e=>{e.stopPropagation();pop.remove();const tg=/^[0-9a-f]{40}$/.test(main.vid||'')?main.vid:main.ch;if(typeof tipOpen==='function'&&/^[0-9a-f]{40}$/.test(tg||''))tipOpen('',tg,(main.vid?'':nm(main)),'tip');else alert(T('Unterstützen ist hier nicht möglich.'))};
 pop.appendChild(tpb);pop.appendChild(cp);pop.appendChild(bm);
 if(v.mine){const d=E('button','alt',T('Löschen'));d.type='button';d.onclick=e=>{e.stopPropagation();pop.remove();delAsk(w,p)};pop.appendChild(d)}
 w.querySelector('.fdb').appendChild(pop)}
/* Interaktionen: wer hat geliked, geteilt, geantwortet (nur was dieser Node kennt) */
async function showReacts(main,v,tab){let D=document.getElementById('fd_rx');if(!D){D=E('div');D.id='fd_rx';D.innerHTML='<div class="fdsh"><div class="fdsht"><b>'+T('Interaktionen')+'</b><button class="alt" id="fd_rxx" type="button" style="padding:4px 12px">'+T('Schließen')+'</button></div><div id="fd_rxt" class="fdrxt"></div><div id="fd_rxb"></div></div>';document.body.appendChild(D);D.onclick=e=>{if(e.target===D)D.hidden=true};$('fd_rxx').onclick=()=>{D.hidden=true}}
 D.hidden=false;const B=$('fd_rxb'),TB=$('fd_rxt');B.textContent=T('Lade …');TB.textContent='';
 let j;try{j=await J('/api/feed/reacts?id='+main.id)}catch(e){j=null}
 if(!j||!j.ok){B.textContent=T('Fehler');return}
 const all=j.reacts||[];const grp=k=>all.filter(x=>k==='all'||(k==='repost'?(x.k==='repost'||x.k==='quote'):x.k===k));
 const tabs=[['all',T('Alle')],['reply',T('Antworten')],['repost',T('Weitergaben')],['like',T('Likes')]];let cur=tab||'all';
 const lab={reply:T('hat geantwortet'),repost:T('hat geteilt'),quote:T('hat zitiert'),like:T('gefällt das')};
 function paint(){TB.textContent='';tabs.forEach(([k,t])=>{const n=grp(k).length;const b=E('button',k===cur?'on':'alt',t+(n?' '+fmtN(n):''));b.type='button';b.onclick=()=>{cur=k;paint()};TB.appendChild(b)});
  B.textContent='';const xs=grp(cur);
  xs.forEach(x=>{const r=E('div','fdrxr');r.appendChild(av(x));const c=E('div','fdrxc');const h=E('div');const nb=E('b');nb.appendChild(U(nm(x)));nb.onclick=()=>{D.hidden=true;openCh(x)};h.appendChild(nb);h.appendChild(document.createTextNode(' '));h.appendChild(E('span','mut',lab[x.k]+' · '+ago(x.ts)));c.appendChild(h);
   if((x.k==='reply'||x.k==='quote')&&x.t){const t=E('div','fdrxx');t.appendChild(rich(x.t));c.appendChild(t)}
   r.appendChild(c);B.appendChild(r)});
  if(!xs.length)B.appendChild(E('div','sm mut',T('Dein Node hat dazu noch nichts gesehen.')));
  const nt=E('div','sm mut fdrxn');nt.textContent=(v.views>0?vwTxt(v.views)+'. ':'')+T('Die Liste zeigt nur, was dein Node empfangen hat. Andere Nodes sehen mehr oder weniger.');B.appendChild(nt)}
 paint()}
/* Info: wie der Feed (iroh-gossip) arbeitet */
function gossipInfo(){let D=document.getElementById('fd_gi');if(!D){D=E('div');D.id='fd_gi';D.innerHTML='<div class="fdsh"><div class="fdsht"><b>'+T('So funktioniert der Feed')+'</b><button class="alt" id="fd_gix" type="button" style="padding:4px 12px">'+T('Schließen')+'</button></div><div id="fd_gib"></div></div>';document.body.appendChild(D);D.onclick=e=>{if(e.target===D)D.hidden=true};$('fd_gix').onclick=()=>{D.hidden=true};
  const B=$('fd_gib');
  const K=E('div');K.id='fd_gk';B.appendChild(K);
  const EN=typeof LANG!=='undefined'&&LANG==='en';
  const sec=EN?[
   ['In short','A post is passed from node to node, like word of mouth. No central server stores or distributes it. iroh-gossip does this: a library that delivers messages to everyone who subscribed to a topic.'],
   ['Topics','Every channel is its own topic (its name is a hash of the channel ID). When you follow a channel, your node joins that topic. Each video discussion and each live room has a topic too.'],
   ['Neighbors','In a topic your node knows only a few direct neighbors (a small active group plus a backup list). If one drops out, another steps in. This keeps the network manageable even with very many participants.'],
   ['Entry point','At first your node knows nobody. It searches the LBRY network for other nodes with the feed switched on and for bridges. Every node that can be reached from outside automatically serves as an entry point, so nothing depends on a single server. Entry points bring people with the same channel together, even if they do not follow it themselves. After that, posts travel directly from node to node.'],
   ['Forwarding','A new post goes to the neighbors, who pass it on, each node only once. On the fast paths the whole post is sent, on the others only a short notice in case a path fails. Duplicates are recognized and dropped.'],
   ['Authenticity','Every post is signed with the channel key. Your node checks it and drops forgeries. Deleting sets a deletion mark; the post may still sit on other nodes.'],
   ['What you can miss','Gossip is a live stream without an archive. New neighbors get the latest posts from your node. If you were offline for long, you can miss older posts.'],
   ['Who sees what','Posts are public, connections are encrypted. Neighbors connect directly and so see your IP address. To set up connections iroh uses helper servers from n0 (relay and address directory); they see that a connection is made, not the content. For reachable nodes the LBRY network only shows that the feed runs there, not which channels they follow. The entry points your node asks see which channels it looks for.'],
   ['What gossip cannot do','It checks nothing itself: spam is filtered only by signature checks and the block list. It does not search or sort; your node does that locally. Large files do not travel over it: videos come as LBRY blobs, live streams in pieces from viewer to viewer.'],
   ['Live swarm','In live streams, viewers pass the pieces on: the sender serves only a few directly, each of them up to three more, in at most three levels. Every piece is signed, so a relay cannot tamper with the stream. If one drops out, its viewers switch to another.'],
   ['The numbers','Likes, reposts and replies are what your node received. "Views" shows to how many neighbors your node delivered the post. A worldwide total does not exist without a central server.']]:[
   ['Kurz gesagt','Ein Beitrag wird von Node zu Node weitergereicht, wie Flurfunk. Kein zentraler Server speichert oder verteilt ihn. Das übernimmt iroh-gossip: eine Bibliothek, die Nachrichten an alle verteilt, die ein Thema abonniert haben.'],
   ['Themen','Jeder Kanal ist ein eigenes Thema (der Name ist ein Hash der Kanal-ID). Wer einem Kanal folgt, tritt dem Thema bei. Auch jede Video-Diskussion und jeder Live-Raum hat so ein Thema.'],
   ['Nachbarn','In einem Thema kennt dein Node nur wenige direkte Nachbarn (eine kleine aktive Gruppe plus eine Ersatzliste). Fällt einer aus, rückt ein anderer nach. So bleibt das Netz auch mit sehr vielen Teilnehmern übersichtlich.'],
   ['Einstieg','Am Anfang kennt dein Node niemanden. Er sucht im LBRY-Netz nach anderen Nodes mit eingeschaltetem Feed und nach Brücken. Jeder Node, der von außen erreichbar ist, dient automatisch als Einstieg, es hängt also an keinem einzelnen Server. Die Einstiege bringen Leute mit demselben Kanal zusammen, auch wenn sie ihm selbst nicht folgen. Danach laufen Beiträge direkt von Node zu Node.'],
   ['Weitergabe','Ein neuer Beitrag geht an die Nachbarn, diese geben ihn weiter, jeder Node nur einmal. Auf den schnellen Wegen wird der ganze Beitrag geschickt, auf den übrigen nur eine kurze Meldung, falls ein Weg ausfällt. Doppeltes wird erkannt und verworfen.'],
   ['Echtheit','Jeder Beitrag ist mit dem Schlüssel des Kanals signiert. Dein Node prüft das, Fälschungen werden verworfen. Löschen setzt eine Löschmarke; auf fremden Nodes kann der Beitrag trotzdem noch liegen.'],
   ['Was man verpasst','Gossip ist ein Live-Strom ohne Archiv. Neue Nachbarn bekommen von deinem Node die letzten Beiträge nachgereicht. Wer lange aus war, kann ältere Beiträge verpassen.'],
   ['Wer sieht was','Beiträge sind öffentlich, die Verbindungen sind verschlüsselt. Nachbarn verbinden direkt und sehen dabei deine IP-Adresse. Zum Verbindungsaufbau nutzt iroh Hilfsserver von n0 (Relay und Adressverzeichnis); sie sehen, dass eine Verbindung entsteht, nicht den Inhalt. Im LBRY-Netz steht über erreichbare Nodes nur, dass dort der Feed läuft, nicht welchen Kanälen sie folgen. Die gefragten Einstiege sehen, nach welchen Kanälen dein Node sucht.'],
   ['Was Gossip nicht kann','Es prüft nichts selbst: Spam wird erst durch Signaturprüfung und Sperrliste gefiltert. Es durchsucht nichts und sortiert nichts, das macht dein Node lokal. Große Dateien laufen nicht darüber: Videos kommen über die LBRY-Blobs, Live-Streams in Stücken von Zuschauer zu Zuschauer.'],
   ['Live-Schwarm','Bei Live-Streams reichen Zuschauer die Stücke weiter: Der Sender bedient nur wenige direkt, jeder von ihnen bis zu drei weitere, in höchstens drei Ebenen. Jedes Stück ist signiert, ein Weitergeber kann den Stream also nicht verfälschen. Fällt einer aus, springen seine Zuschauer zu einem anderen.'],
   ['Die Zahlen','Likes, Weitergaben und Antworten sind das, was dein Node empfangen hat. „Aufrufe“ zeigt, an wie viele Nachbarn dein Node den Beitrag ausgeliefert hat. Eine weltweite Gesamtzahl gibt es ohne zentralen Server nicht.']];
  sec.forEach(([h,t],i)=>{const d=document.createElement('details');if(i===0)d.open=true;const sm=document.createElement('summary');sm.textContent=h;d.appendChild(sm);const q=E('div','sm mut',t);q.setAttribute('data-notr','1');d.appendChild(q);B.appendChild(d)})}
 D.hidden=false;teil('feedkarte').then(()=>{if(D.__k)D.__k.show();else D.__k=window.feedKarte($('fd_gk'),()=>!D.hidden&&!document.hidden)}).catch(()=>{})}
async function doLike(btn,v,main){if(v.liked_mine)return;const r=await send({kind:'like',ref:main.id});if(r&&r.ok){v.liked_mine=true;v.likes++;btn.classList.add('on');btn.innerHTML=btnHtml('lk',v.likes)}}
function repMenu(btn,w,main,v){const old=w.querySelector('.fdpop');if(old){old.remove();return}
 const pop=E('div','fdpop'),a=E('button','alt',T('Teilen')),q=E('button','alt',T('Mit Kommentar'));a.type=q.type='button';
 a.onclick=async e=>{e.stopPropagation();pop.remove();const r=await send({kind:'repost',ref:main.id});if(r&&r.ok){v.reposted_mine=true;v.reposts++;btn.classList.add('on');btn.innerHTML=btnHtml('rp',v.reposts)}};
 q.onclick=e=>{e.stopPropagation();pop.remove();openSheet({kind:'quote',ref:main.id,ctx:main})};
 pop.appendChild(a);pop.appendChild(q);w.querySelector('.fdb').appendChild(pop)}
function delAsk(w,p){const old=w.querySelector('.fddel');if(old){old.remove();return}
 const d=E('div','fdpop fddel'),y=E('button',null,T('Endgültig löschen')),n=E('button','alt',T('Abbrechen'));y.type=n.type='button';
 n.onclick=e=>{e.stopPropagation();d.remove()};
 y.onclick=async e=>{e.stopPropagation();const r=await send({kind:'del',ref:p.id,channel:chOf(p)});if(r&&r.ok){try{w.remove()}catch(x){}items=(items||[]).filter(x=>x.post.id!==p.id);try{const bm=bmGet().filter(x=>x.post.id!==p.id);localStorage.setItem('fd_bm',JSON.stringify(bm))}catch(x){}document.querySelectorAll('.fdp[data-id="'+p.id+'"]').forEach(x=>x.remove());if(detail)closeDetail();if(thread)threadLoad();else load(true)}};
 d.appendChild(y);d.appendChild(n);w.querySelector('.fdb').appendChild(d)}
function chOf(p){const c=chans.find(x=>x.claim_id===p.ch);return c?c.name:(act()||{}).name}
/* Bilder: im Browser auf höchstens 1280 Pixel verkleinert und als JPEG abgegeben (Kamera-Metadaten wie der Ort fallen dabei weg) */
let imgBlob=null,imgHash='';
async function shrink(file){const url=URL.createObjectURL(file);try{const im=new Image();await new Promise((r,j)=>{im.onload=r;im.onerror=()=>j(new Error('bild'));im.src=url});
 let max=1280,q=.82,blob=null;for(let i=0;i<5;i++){const sc=Math.min(1,max/Math.max(im.naturalWidth,im.naturalHeight));const c=document.createElement('canvas');c.width=Math.max(1,Math.round(im.naturalWidth*sc));c.height=Math.max(1,Math.round(im.naturalHeight*sc));const x=c.getContext('2d');x.fillStyle='#fff';x.fillRect(0,0,c.width,c.height);x.drawImage(im,0,0,c.width,c.height);
  blob=await new Promise(r=>c.toBlob(r,'image/jpeg',q));if(blob&&blob.size<=900000)break;max=Math.round(max*.75);q=Math.max(.5,q-.1)}
 return blob}finally{URL.revokeObjectURL(url)}}
function imgSet(b){imgBlob=b;imgHash='';const pv=$('fd_prev');if(!b){pv.hidden=true;$('fd_pi').removeAttribute('src');return}$('fd_pi').src=URL.createObjectURL(b);pv.hidden=false}
function imgEl(hash,small){const w=E('div','fdimg');const put=n=>{w.textContent='';const im=new Image();im.loading='lazy';im.alt='';if(small)im.style.maxHeight='160px';
  im.onerror=()=>{w.textContent='';const ph=E('div','ph',T('Bild wird von Nachbarn geladen …')+' ');const rt=E('button','alt',T('Erneut versuchen'));rt.type='button';rt.style.cssText='padding:3px 10px;margin-left:6px';rt.onclick=e=>{e.stopPropagation();put(0)};ph.appendChild(rt);w.appendChild(ph);if(n<2)setTimeout(()=>{if(w.isConnected)put(n+1)},8000)};
  im.onclick=e=>{e.stopPropagation();lightbox(im.src)};im.src='/api/feed/img?h='+hash;w.appendChild(im)};put(0);return w}
function lightbox(src){const d=E('div');d.id='fd_lb';const i=new Image();i.src=src;d.appendChild(i);d.onclick=()=>d.remove();document.body.appendChild(d)}
/* Senden: bei gesperrter Wallet nach dem Passwort fragen. Im Schreibfenster erscheint das Feld, sonst ein Eingabedialog. */
async function unlock(pw,ui){const u=await J('/api/wallet/unlock',{pw:pw});if(!u.ok){(ui&&ui.msg?ui.msg:{}).textContent=u.error||T('Fehler');if(!(ui&&ui.msg))alert(u.error||T('Fehler'));return false}return true}
async function send(body,ui){const ch=body.channel||(ui&&ui.ch)||(act()||{}).name;
 if(!ch){alert(T('Zum Mitmachen brauchst du einen Kanal (Tab Kanal).'));return null}
 const o={channel:ch,kind:body.kind,ref:body.ref||'',text:body.text||'',img:body.img||'',vid:body.vid||''};
 if(ui&&ui.pw&&!ui.pw.hidden&&ui.pw.value){const pw=ui.pw.value;ui.pw.value='';if(!(await unlock(pw,ui)))return null;ui.pw.hidden=true}
 let j=await J('/api/feed/post',o);
 if(!j.ok&&/gesperrt/.test(j.error||'')){
  if(ui&&ui.pw){ui.pw.hidden=false;ui.pw.focus();ui.msg.textContent=T('Wallet ist gesperrt. Passwort eingeben und noch einmal „Posten“.');return null}
  const v=window.prompt(T('Wallet-Passwort zum Entsperren'));if(v===null||v==='')return null;
  if(!(await unlock(v,null)))return null;j=await J('/api/feed/post',o)}
 if(!j.ok){if(ui&&ui.msg)ui.msg.textContent=j.error||T('Fehler');else alert(j.error||T('Fehler'))}
 return j}
/* Liste */
/* Welt-Chat: ein fester Raum für alle Kanäle (Regeln wie im Live-Chat: signiert, Sperrliste, Pause je Kanal). */
async function weltOpen(){
 const W=$('fd_welt');if(!W)return;
 $('fd_list').hidden=true;$('fd_empty').hidden=true;$('fd_more').hidden=true;$('fd_new').hidden=true;$('fd_strip').hidden=true;$('fd_tags').hidden=true;W.hidden=false;
 if(W.dataset.on==='1'&&LV.cs&&W.contains(LV.cs.box))return;
 let j=null;try{j=await J('/api/welt')}catch(e){}
 if(mode!=='welt')return;
 if(!j||!j.ok){W.textContent=T('nicht erreichbar');return}
 W.textContent='';W.dataset.on='1';
 W.appendChild(E('div','sm mut fdwhint',T('Alle Kanäle schreiben hier mit. Nachrichten sind mit dem Kanal signiert, es gibt höchstens eine alle paar Sekunden. Tippe auf einen Namen, um einen Kanal zu sperren.')));
 const box=E('div','fdwbox');W.appendChild(box);lvChatStart(j.sess,box,false,true)}
function weltClose(){const W=$('fd_welt');if(!W||W.hidden)return;W.hidden=true;W.dataset.on='';lvChatStop();$('fd_list').hidden=false}
/* Aktiv-Leiste und Themen-Chips: werden aus den Beiträgen gebaut, die der Node schon kennt (keine zusätzliche Anfrage). */
function paintStrip(){
 const S=$('fd_strip'),G=$('fd_tags');if(!S||!G)return;S.textContent='';G.textContent='';
 if(mode==='saved'||mode==='welt'||detail||thread||!items.length){S.hidden=true;G.hidden=true;return}
 const seen=new Set(),now=nowS();
 items.forEach(v=>{const p=v.post;if(seen.size>=10||!p.name)return;const k=p.ch||p.name;if(seen.has(k))return;if(now-p.ts>86400*2)return;seen.add(k);
  const o=E('button','fdso');o.type='button';o.title=nm(p);
  const r=E('span','fdsr'+(now-p.ts<10800?' new':''));r.appendChild(av(p));o.appendChild(r);o.appendChild(E('span','fdsn',nm(p).slice(0,9)));
  o.onclick=()=>openCh(p);S.appendChild(o)});
 S.hidden=!S.childNodes.length;
 const cnt={};items.forEach(v=>{const t=String((v.post.k==='repost'&&v.target?v.target.t:v.post.t)||'').replace(/lbry:\/\/\S+/g,'');(t.match(/#[\p{L}\p{N}_]{1,40}/gu)||[]).forEach(x=>{const k=x.toLowerCase();cnt[k]=(cnt[k]||0)+1})});
 const top=Object.entries(cnt).sort((a,b)=>b[1]-a[1]||(a[0]<b[0]?-1:1)).slice(0,8);
 top.forEach(([k])=>{const c=E('button','fdtag'+(query.toLowerCase()===k?' on':''),k);c.type='button';c.onclick=()=>setQ(query.toLowerCase()===k?'':k);G.appendChild(c)});
 G.hidden=!top.length}
/* Karten aus der Blockchain in „Entdecken“: neue, angesagte, viel unterstützte Videos und neue Unterstützungen (/api/feed/cards) */
let CARDS=[],cardsAt=0,cardsBusy=false,cardsErr='';
const CW={new:'Neues Video',trend:'Im Trend',top:'Viel unterstützt',sup:'Unterstützung'};
const cChan=it=>{const m=/@[^#:\/]+/.exec(it.url||'');return m?m[0]:''};
const lbcN=n=>{n=(+n||0)/1e8;return n.toLocaleString((typeof LANG!=='undefined'&&LANG==='en')?'en':'de',{maximumFractionDigits:n<10?2:0})};
async function loadCards(force){if(cardsBusy||(!force&&Date.now()-cardsAt<300000))return;cardsBusy=true;if(!CARDS.length)renderList();
 try{const l=typeof discLangCode==='function'?discLangCode():'';const j=await J('/api/feed/cards?lang='+l);if(j.ok){CARDS=j.cards||[];cardsErr=''}else cardsErr=j.error||T('Fehler');cardsAt=Date.now()}catch(e){cardsErr=T('nicht erreichbar')}
 cardsBusy=false;if(mode==='all'&&!query&&!detail&&!thread&&!vcCur)renderList()}
function chainCard(c){const it=c.item,big=c.why==='new',ch=cChan(it);const w=E('div','fdp fdcc'+(big?'':' sml'));
 const b=E('div','fdb');const go=e=>{e.stopPropagation();if(typeof watch==='function')watch(it)};
 const n=E('div','fdcch');
 if(c.why==='sup'){n.appendChild(E('b','fdcp','+'+lbcN(c.add)+' LBC'));n.appendChild(E('span',null,T(CW.sup)))}else n.appendChild(E('b',null,T(CW[c.why]||'')));
 if(c.ts>0&&(big||c.why==='sup')&&c.ts<=nowS())n.appendChild(E('span',null,ago(c.ts)));
 const m=E('span','fdcm','Chain');m.title=T('Automatisch aus der Blockchain, kein Beitrag eines Kanals');n.appendChild(m);b.appendChild(n);
 const bd=E('div','fdcb');const th=E('div','fdvth');th.onclick=go;const pl=E('span','fdvpl');pl.innerHTML='<svg viewBox="0 0 24 24"><path d="M8 5l11 7-11 7z"/></svg>';
 const src=typeof thumbSrc==='function'?thumbSrc(it.thumbnail):null;if(src){const im=new Image();im.alt='';im.loading='lazy';im.onerror=()=>im.remove();im.src=src;th.appendChild(im)}th.appendChild(pl);
 const d=it.duration>0&&typeof fmtDur==='function'?fmtDur(it.duration):'';if(d)th.appendChild(E('span','fdvdu',d));
 if(it.fee&&window.feeBadge)th.appendChild(window.feeBadge(it));bd.appendChild(th);
 const t=E('div','fdct');const tt=E('div','fdctt');tt.appendChild(U(it.title||it.name));tt.onclick=go;t.appendChild(tt);
 const sb=E('div','sm mut');if(ch){const a=U(ch);a.style.cursor='pointer';a.onclick=e=>{e.stopPropagation();openCh({ch:it.channel_id,name:ch})};sb.appendChild(a)}
 if(!big&&c.sum>0)sb.appendChild(document.createTextNode((ch?' · ':'')+T('gesamt')+' '+lbcN(c.sum)+' LBC'));t.appendChild(sb);
 if(status&&status.enabled){const di=E('button','alt fdcd',T('Diskussion'));di.type='button';di.onclick=e=>{e.stopPropagation();openThread({vid:it.claim_id,title:it.title||it.name,chan:ch,thumb:it.thumbnail||''})};t.appendChild(di)}
 bd.appendChild(t);b.appendChild(bd);w.appendChild(b);return w}
/* Liste zeichnen; in „Entdecken“ nach je drei Beiträgen eine Karte, am Ende auffüllen auf mindestens zwölf */
function renderList(){const L=$('fd_list');L.textContent='';const cs=mode==='all'&&!query?CARDS.filter(c=>!(typeof isHidden==='function'&&isHidden(c.item))):[];let k=0;
 items.forEach((v,i)=>{L.appendChild(card(v));if(i%3===2&&k<cs.length)L.appendChild(chainCard(cs[k++]))});
 const max=items.length?Math.max(12,k):cs.length;while(k<cs.length&&k<max)L.appendChild(chainCard(cs[k++]));
 if(mode==='all'&&!query&&!cs.length&&(cardsBusy||cardsErr))L.appendChild(E('div','sm mut fdcl',cardsBusy?T('Lade Videos aus der Blockchain …'):T('Videos aus der Blockchain gerade nicht erreichbar')+': '+cardsErr));
 $('fd_empty').hidden=items.length>0||k>0||(mode==='all'&&!query&&(cardsBusy||!!cardsErr))}
/* Reiter „Handel“: Ankündigungen aus dem Markt-Thema (m:1), anonym und ohne Kanal */
let TR=null,trF='';
const trP=p=>p>=1?p.toFixed(4):p.toPrecision(4).indexOf('e')<0?String(+p.toPrecision(4)):p.toFixed(12).replace(/0+$/,'');
const dcm=s=>(typeof LANG!=='undefined'&&LANG==='en')?s:s.replace('.',',');
async function goTrade(rel,k){try{localStorage.setItem('kdTab',k)}catch(e){}
 if(typeof showTab==='function')showTab('wallet');if(window.walSet)window.walSet('trade');
 try{await teil('handel')}catch(e){return}
 const b=document.querySelector('#kd_mt [data-k="'+k+'"]');if(b)b.click();
 if(rel){const s=document.getElementById('kd_rel');if(s){s.value=rel;if(typeof kdMark==='function')kdMark();const g=document.getElementById('kd_go');if(g)g.click()}}
 window.scrollTo(0,0)}
async function tradeLoad(){let j=null;try{j=await J('/api/market/list?watch=1')}catch(e){}if(mode!=='trade')return;TR=j&&j.ok?j:null;tradePaint()}
function tradePaint(){const B=$('fd_trade');B.textContent='';
 if(!TR){B.appendChild(E('div','sm mut',T('nicht erreichbar')));return}
 const h=E('div','fdtrh');[['',T('Alle')],['sell',T('Verkauf')],['buy',T('Kauf')]].forEach(([k,t])=>{const b=E('button','fc'+(trF===k?' on':''),t);b.type='button';b.onclick=()=>{trF=k;tradePaint()};h.appendChild(b)});
 const an=E('button','alt',T('Order ankündigen'));an.type='button';an.style.marginLeft='auto';an.onclick=()=>goTrade('','feed');h.appendChild(an);B.appendChild(h);
 if(!TR.enabled){B.appendChild(E('div','sm mut',T('Ankündigungen sind ausgeschaltet.')));const o=E('button','alt',T('Einschalten'));o.type='button';o.onclick=async()=>{await J('/api/settings',{market_gossip:'1'});tradeLoad()};B.appendChild(o);return}
 B.appendChild(E('div','sm mut fdtrs',TR.neighbors>0?T('Verbunden im Markt-Thema')+': '+TR.neighbors:T('Suche andere Nodes im Markt-Thema …')));
 const it=(TR.items||[]).filter(x=>!trF||(trF==='sell')===!!x.sell).sort((a,b)=>(a.ok===false)-(b.ok===false)||a.age-b.age);
 if(!it.length)B.appendChild(E('div','sm mut fdcl',(TR.items||[]).length?T('Keine Treffer.'):T('Gerade gibt es keine Ankündigungen. Sie verschwinden nach 6 Stunden von selbst.')));
 it.forEach(x=>{const w=E('div','fdp fdtr'+(x.ok===false?' off':''));const b=E('div','fdb');
  const n=E('div','fdcch');n.appendChild(E('b',x.sell?'fdts':'fdtb',x.sell?T('Verkauf'):T('Kauf')));n.appendChild(E('span',null,ago(nowS()-x.age)));if(x.mine)n.appendChild(E('span','fdcm',T('deine')));b.appendChild(n);
  b.appendChild(E('div','fdtrm',dcm(String(+(+x.vol).toFixed(2)))+' LBC '+T('für')+' '+x.rel));
  b.appendChild(E('div','sm mut',T('Preis')+': '+dcm(trP(+x.px))+' '+x.rel+' '+T('je LBC')));
  const a=E('div','fdtra');a.appendChild(E('span','sm '+(x.ok===true?'fdtb':'mut'),x.ok===true?'✓ '+T('im Orderbuch bestätigt'):x.ok===false?T('nicht im Orderbuch gefunden'):T(TR.kdf?'nicht geprüft':'nicht geprüft (Handel ist nicht gestartet)')));
  const o=E('button','alt',T('Im Handel öffnen'));o.type='button';o.onclick=()=>goTrade(x.rel,'markt');a.appendChild(o);b.appendChild(a);w.appendChild(b);B.appendChild(w)});
 B.appendChild(E('div','sm mut fdtrs',T('Eine Ankündigung ist nur ein Hinweis, gehandelt wird immer über das Orderbuch. Sie hängt an keinem Kanal. Nachbarn im Netz sehen aber die Adresse deines Nodes.')))}
const feedUrl=before=>'/api/feed?limit=30'+(mode==='all'||query?'&all=1':'')+(query?'&q='+encodeURIComponent(query):'')+(before?'&before='+before:'');
async function load(reset){if(busy)return;busy=true;
 try{/*Stand und Beiträge zugleich fragen statt nacheinander*/
  const u0=feedUrl(0),pre=reset&&(mode==='follow'||mode==='all')?J(u0).catch(()=>null):null,on=await loadStatus();if(!on&&!modeSet&&mode==='follow'){mode='all';paintMode()}if(on&&mode==='welt'){$('fd_trade').hidden=true;$('fd_plus').style.visibility='hidden';await weltOpen();return}if(mode!=='welt')weltClose();
  {const tr=on&&mode==='trade';$('fd_trade').hidden=!tr;$('fd_list').hidden=tr;if(on)$('fd_plus').style.visibility=tr?'hidden':'';if(tr){items=[];$('fd_list').textContent='';['fd_more','fd_empty','fd_new','fd_strip','fd_tags'].forEach(i=>$(i).hidden=true);await tradeLoad();return}}
  if(!on){items=[];$('fd_more').hidden=true;$('fd_strip').hidden=$('fd_tags').hidden=true;$('fd_list').textContent='';$('fd_empty').hidden=true;if(mode==='all'&&!query){renderList();loadCards()}return}
  if(mode==='saved'){items=bmGet();const L=$('fd_list');L.textContent='';items.forEach(v=>L.appendChild(card(v)));$('fd_empty').textContent=T('Noch nichts gespeichert. Tippe bei einem Beitrag auf das Lesezeichen.');$('fd_empty').hidden=items.length>0;$('fd_more').hidden=true;$('fd_new').hidden=true;paintStrip();return}
  {const em=$('fd_empty');em.textContent='';em.appendChild(E('div',null,query?T('Keine Treffer.'):T('Noch keine Beiträge. Folge Kanälen im Tab Abos oder schreibe den ersten Beitrag.')));
   if(!query&&mode==='follow'){const b2=E('button','alt',T('Entdecken ansehen'));b2.type='button';b2.onclick=()=>{mode='all';paintMode();items=[];load(true)};em.appendChild(b2)}}
  const before=reset||!items.length?0:(items[items.length-1].post.ts);
  const u=feedUrl(before),j=pre&&u===u0&&await pre||await J(u);
  if(mode==='welt')return;if(!j.ok)return;const got=j.posts||[];
  if(reset||!items.length)items=got;else{const have=new Set(items.map(x=>x.post.id));got.forEach(x=>{if(!have.has(x.post.id))items.push(x)})}
  lastTop=items.length?items[0].post.ts:0;
  renderList();$('fd_more').hidden=got.length<30;$('fd_new').hidden=true;paintStrip();if(mode==='all'&&!query)loadCards()}
 finally{busy=false}}
async function poll(){if(mode==='trade'&&document.body.dataset.tab==='feed'&&!document.hidden&&!detail&&!thread&&!busy){if(await loadStatus()){$('fd_plus').style.visibility='hidden';tradeLoad()}return}if(thread&&document.body.dataset.tab==='feed'&&!document.hidden){threadLoad();return}if(document.body.dataset.tab!=='feed'||detail||busy||document.hidden||mode==='saved'||mode==='welt'||query)return;
 try{await loadStatus();if(!status||!status.enabled)return;const j=await J('/api/feed?limit=30'+(mode==='all'?'&all=1':''));if(!j.ok)return;
  const have=new Set(items.map(x=>x.post.id));const n=(j.posts||[]).filter(x=>!have.has(x.post.id)&&x.post.ts>=lastTop).length;
  const b=$('fd_new');if(n>0){b.hidden=false;b.textContent=n+' '+T(n===1?'neuer Beitrag':'neue Beiträge')}}catch(e){}}
/* Detail */
async function openDetail(v){detail=v;const D=$('fd_detail');D.textContent='';D.hidden=false;$('fd_list').hidden=true;$('fd_more').hidden=true;$('fd_empty').hidden=true;$('fd_mode').hidden=true;$('fd_new').hidden=true;
 const bk=E('button','alt fdback','← '+T('Zurück'));bk.type='button';bk.onclick=closeDetail;D.appendChild(bk);
 const p=v.post;D.appendChild(card(v,{noopen:true}));
 const w=E('div','fdway');w.appendChild(E('b',null,T('Weg des Beitrags')));
 [T('Signatur deines Nodes geprüft: der Beitrag stammt vom Schlüssel des Kanals'),T('Kanal im Netz bestätigt (Kanal-ID)')+': '+p.ch.slice(0,8)+'…',T('Inhalt unverändert: die ID passt zum Text')+': '+p.id.slice(0,8)+'…'].forEach(s=>{const r=E('div','ok','✓ '+s);w.appendChild(r)});
 w.appendChild(E('div','mut',new Date(p.ts*1000).toLocaleString()));if(v.views>0)w.appendChild(E('div','mut',vwTxt(v.views)));D.appendChild(w);
 const rb=E('button',null,T('Antworten'));rb.type='button';rb.onclick=()=>openSheet({kind:'reply',ref:p.k==='repost'?(v.target||{}).id||p.id:p.id,ctx:v.target||p});D.appendChild(rb);
 const R=E('div');R.style.marginTop='8px';D.appendChild(R);
 const rid=p.k==='repost'&&v.target?v.target.id:p.id;
 if(p.k==='reply'){try{const c=await J('/api/feed/chain?id='+p.id);const ps=c.posts||[];if(ps.length){const A=E('div','fdchain');ps.forEach(x=>{const w=E('div','fdan');w.appendChild(card(x));A.appendChild(w)});D.insertBefore(A,bk.nextSibling)}}catch(e){}}
 const budget={n:0};
 async function fill(host,id,depth){let j;try{j=await J('/api/feed?reply='+id+'&limit=100')}catch(e){return}
  const xs=(j.posts||[]).slice().reverse();
  for(const x of xs){const w=E('div',depth>0?'fdrp':null);w.appendChild(card(x));host.appendChild(w);budget.n++;
   if(x.replies>0){if(depth<3&&budget.n<60){await fill(w,x.post.id,depth+1)}else{const m=E('button','alt fdmore2',x.replies+' '+T(x.replies===1?'weitere Antwort anzeigen':'weitere Antworten anzeigen'));m.type='button';m.onclick=()=>openDetail(x);w.appendChild(m)}}}}
 await fill(R,rid,0);
 window.scrollTo(0,0)}
function closeDetail(){detail=null;$('fd_detail').hidden=true;$('fd_detail').textContent='';$('fd_list').hidden=false;$('fd_mode').hidden=false;$('fd_more').hidden=items.length<30;$('fd_empty').hidden=items.length>0;load(true)}
/* Diskussion zu einem Video: Beiträge, die dieses Video (Claim-ID) nennen; beim Öffnen tritt der Node dem Thema bei */
function vidStatus(vid){return((status&&status.videos)||[]).find(x=>x.vid===vid)}
async function openThread(t){thread=t;detail=null;const D=$('fd_detail');D.textContent='';D.hidden=false;$('fd_list').hidden=true;$('fd_more').hidden=true;$('fd_empty').hidden=true;$('fd_mode').hidden=true;$('fd_new').hidden=true;
 const on=await loadStatus();if(!on){thread=null;D.hidden=true;$('fd_mode').hidden=false;return}
 const bk=E('button','alt fdback','← '+T('Zurück'));bk.type='button';bk.onclick=closeThread;D.appendChild(bk);
 const hd=E('div','fdvh');if(t.thumb){const im=new Image();im.alt='';im.src='/api/thumb?u='+encodeURIComponent(t.thumb);hd.appendChild(im)}
 const hb=E('div');const tt=E('b');tt.appendChild(U(t.title||T('Video')));hb.appendChild(tt);if(t.chan)hb.appendChild(E('span','sm mut','@'+String(t.chan).replace(/^@/,'')));hd.appendChild(hb);D.appendChild(hd);
 if(t.vid&&/^[0-9a-f]{40}$/.test(t.vid)&&(!t.title||!t.thumb)){vcResolve('id:'+t.vid).then(x=>{if(!x||thread!==t)return;if(x.title&&!t.title)tt.textContent=x.title;const src=typeof thumbSrc==='function'?thumbSrc(x.thumbnail):null;if(src&&!hd.querySelector('img')){const im=new Image();im.alt='';im.onerror=()=>im.remove();im.src=src;hd.insertBefore(im,hb)}
  if(typeof watch==='function'){const wv=E('button',null,'▶ '+T('Ansehen'));wv.type='button';wv.style.cssText='margin:6px 0';wv.onclick=()=>watch(x);hb.appendChild(wv)}})}
 const wb=E('button',null,T('Dazu schreiben'));wb.type='button';wb.onclick=()=>openSheet({kind:'post',vid:t.vid,ctx:{name:'',t:t.title||''},vtitle:t.title||''});D.appendChild(wb);
 const nb=E('div','sm mut');nb.id='fd_vn';nb.style.margin='6px 0';D.appendChild(nb);
 D.appendChild(E('div','sm mut',T('Dein Node tritt dem Thema dieses Videos für 30 Minuten bei. Nachbarn im Thema sehen, dass du es verfolgst.')));
 const R=E('div');R.id='fd_vr';R.style.marginTop='8px';D.appendChild(R);
 await threadLoad();window.scrollTo(0,0)}
async function threadLoad(){if(!thread)return;const R=$('fd_vr');
 try{const j=await J('/api/feed?vid='+thread.vid+'&limit=100');if(!thread)return;const L=j.posts||[];R.textContent='';
  if(!L.length)R.appendChild(E('div','sm mut',T('Noch keine Beiträge zu diesem Video.')));
  L.forEach(x=>R.appendChild(card(x,{novid:true})));
  await loadStatus();const s=vidStatus(thread.vid);$('fd_vn').textContent=s?(s.neighbors>0?T('Live im Thema mit')+' '+s.neighbors+' '+T(s.neighbors===1?'Nachbar':'Nachbarn'):T('Noch keine Nachbarn im Thema. Dein Beitrag geht trotzdem an alle, die deinem Kanal folgen.')):''}catch(e){}}
function closeThread(){thread=null;detail=null;$('fd_detail').hidden=true;$('fd_detail').textContent='';$('fd_list').hidden=false;$('fd_mode').hidden=false;$('fd_more').hidden=items.length<30;$('fd_empty').hidden=items.length>0;load(true)}
window.fdAnnounce=async function(o){try{const rel=o.release&&o.release*1000>Date.now()+60000;const head=rel?T('Premiere')+' '+new Date(o.release*1000).toLocaleString()+'\n':'';const j=await send({kind:'post',channel:o.channel,text:head+'▶ '+String(o.title||o.url||'').slice(0,200)+'\n'+o.url,vid:o.claim_id},null);return j||{ok:false}}catch(e){return{ok:false,error:String(e&&e.message||e)}}};
window.fdSend=o=>send(o,null);
window.fdVideo=function(t){pendingThread=t;if(typeof showTab==='function')showTab('feed')};
/*Aus der Glocke: einen Beitrag oder einen laufenden Stream zeigen*/
window.fdShow=function(o){pendingShow=o;showTab('feed')};
async function showPending(){const o=pendingShow;pendingShow=null;
 if(o.live){await lvPoll();const x=(LV.items||[]).find(x=>x.sess===o.live);if(x)return lvWatch(x);rToast(T('Der Stream ist vorbei'));return false}
 const j=await J('/api/feed?id='+o.post);if(j.ok&&j.posts&&j.posts.length){thread=null;await openDetail(j.posts[0]);return}rToast(T('Der Beitrag ist nicht mehr da'));return false}
/* Schreiben */
let sh=null;
function openSheet(o){if(!chans.length){alert(T('Zum Mitmachen brauchst du einen Kanal (Tab Kanal).'));return}
 sh=o||{kind:'post'};$('fd_st').textContent=sh.kind==='reply'?T('Antwort'):sh.kind==='quote'?T('Zitat'):sh.vid?T('Beitrag zum Video'):T('Neuer Beitrag');
 const c=$('fd_ctx');if(sh.vid){c.hidden=false;c.textContent='';c.appendChild(U('▶ '+(sh.vtitle||T('Video'))))}else if(sh.ctx){c.hidden=false;c.textContent='';c.appendChild(U(nm(sh.ctx)+': '+String(sh.ctx.t||'').slice(0,160)))}else c.hidden=true;
 const s=$('fd_as');s.textContent='';chans.forEach(x=>{const op=E('option',null,x.name);op.value=x.name;s.appendChild(op)});const a=act();if(a)s.value=a.name;
 $('fd_ta').value='';$('fd_cnt').textContent='0 / 1000';$('fd_msg').textContent='';$('fd_pw').hidden=true;$('fd_pw').value='';imgSet(null);$('fd_sheet').hidden=false;setTimeout(()=>$('fd_ta').focus(),50)}
function closeSheet(){$('fd_sheet').hidden=true;sh=null}
$('fd_info').onclick=gossipInfo;$('fd_sx').onclick=closeSheet;$('fd_sheet').onclick=e=>{if(e.target===$('fd_sheet'))closeSheet()};
$('fd_ta').oninput=()=>{$('fd_cnt').textContent=$('fd_ta').value.length+' / 1000'};
$('fd_img').onclick=()=>$('fd_file').click();
$('fd_file').onchange=async()=>{const f=$('fd_file').files[0];$('fd_file').value='';if(!f)return;$('fd_msg').textContent='…';try{const b=await shrink(f);if(!b)throw new Error('x');imgSet(b);$('fd_msg').textContent=''}catch(e){$('fd_msg').textContent=T('Das Bild konnte nicht gelesen werden.')}};
$('fd_px').onclick=()=>imgSet(null);
$('fd_go').onclick=async()=>{if(!sh)return;const text=$('fd_ta').value.trim();if(!text&&!imgBlob){$('fd_msg').textContent=T('Der Text ist leer.');return}
 const ui={ch:$('fd_as').value,pw:$('fd_pw'),msg:$('fd_msg')};$('fd_go').disabled=true;$('fd_msg').textContent='…';
 try{if(imgBlob&&!imgHash){const r=await (await fetch('/api/feed/img',{method:'POST',headers:{'Content-Type':'image/jpeg'},body:imgBlob})).json();if(!r.ok){$('fd_msg').textContent=r.error||T('Fehler');return}imgHash=r.hash}
  const j=await send({kind:sh.kind,ref:sh.ref||'',text:text,channel:ui.ch,img:imgHash,vid:sh.vid||''},ui);if(j&&j.ok){closeSheet();if(thread){threadLoad()}else if(detail){openDetail(detail)}else{mode='follow';paintMode();load(true)}}}finally{$('fd_go').disabled=false}};
$('fd_plus').onclick=()=>openSheet({kind:'post'});
/* Umschalter, Einschalten, Mehr */
function paintMode(){document.querySelectorAll('#fd_mode button').forEach(b=>b.classList.toggle('on',b.dataset.m===mode));try{localStorage.setItem('fd_mode',mode)}catch(e){}}
document.querySelectorAll('#fd_mode button').forEach(b=>b.onclick=()=>{mode=b.dataset.m;paintMode();items=[];load(true)});
$('fd_sb').onclick=()=>{const b=$('fd_sbar');b.hidden=!b.hidden;if(!b.hidden)$('fd_q').focus();else if(query)setQ('')};
$('fd_q').onkeydown=e=>{if(e.key==='Enter')setQ($('fd_q').value.trim())};
$('fd_qx').onclick=()=>{$('fd_sbar').hidden=true;setQ('')};
$('fd_more').onclick=()=>load(false);$('fd_new').onclick=()=>load(true);
$('fd_on').onclick=async()=>{const m=$('fd_onm');m.textContent='…';const j=await J('/api/settings',{feed:'1'});if(!j.ok){m.textContent=j.error||T('Fehler');return}
 m.textContent=T('wird gestartet …');[3000,8000].forEach(t=>setTimeout(()=>{if(document.body.dataset.tab==='feed')load(true)},t))};

/* Live (eigene Streams über iroh): Senden mit MediaRecorder, Ansehen mit MediaSource */
const GU=typeof GUEST!=='undefined'&&GUEST;
let LV={items:[],tx:null,sess:'',q:Promise.resolve(),wtok:0,poll:null};window.__lv=LV;
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
$('fd_golive').hidden=GU;
async function lvPoll(){if(GU)return;const st=J('/api/settings').catch(()=>null);try{const j=await J('/api/plive/list');LV.items=(j&&j.items)||[]}catch(e){LV.items=[]}try{const se=await st;const s=((se&&se.settings)||[]).find(x=>x.key==='live_unknown');LV.unk=((s&&s.value!==''&&s.value!=null)?s.value:(s?s.default:'0'))==='1'}catch(e){}lvPaint()}
function lvPaint(){const b=$('fd_lvl');b.textContent='';
 let hid=0;const strip=E('div','fdstr');
 LV.items.forEach(x=>{if(x.mine)return;if(!x.follow&&!LV.unk){hid++;return}const r=E('div','fdsi');r.title=String(x.title||'');const av=E('div','fdsa'+(x.follow?'':' unk'));av.textContent=String(x.name).replace(/^@/,'').slice(0,2).toUpperCase();if(x.mature)av.appendChild(E('b','m18','18+'));r.appendChild(av);const nm=E('div','fdsn');nm.textContent=String(x.name).replace(/^@/,'');r.appendChild(nm);r.appendChild(E('div','fdsl','Live'+(x.watching>0?' · '+x.watching:'')));const mb=E('button','fdsm','⋯');mb.type='button';mb.onclick=ev=>{ev.stopPropagation();lvModOpen(x)};r.appendChild(mb);r.onclick=()=>lvWatch(x);strip.appendChild(r)});
 if(strip.childNodes.length)b.appendChild(strip);
 if(hid){const u=E('div','sm mut fdlvu',hid+' '+T('Stream(s) von Kanälen, denen du nicht folgst, ausgeblendet')+' · ');const a=E('a',null,T('Anzeigen'));a.href='#';a.onclick=async ev=>{ev.preventDefault();await J('/api/settings',{live_unknown:'1'});LV.unk=true;lvPaint()};u.appendChild(a);b.appendChild(u)}
 if(LV.tx){const me=LV.items.find(x=>x.sess===LV.sess);const n=me?Math.max(me.viewers,me.watching||0):0;let rx='';if(LV.rb!==undefined){rx=' · '+T('Aufnahme')+': '+Math.round(LV.rb/1048576)+' MB';if(LV.rfull)rx+=' ('+T('Grenze erreicht, die Aufnahme ist abgeschnitten')+')';else if(LV.rb>2147483648)rx+=' ('+T('Achtung: Speicher')+')'}$('fd_lvinfo').textContent=T('Du bist live')+' · '+T('Zuschauer')+' (ca.): '+n+rx}}
function lvMsg(s){$('fd_lvmsg').textContent=s||''}
function lvOpenSheet(){teil('studio').catch(()=>{});try{lvdcLoad();lcapHint()}catch(e){}if(!chans.length){alert(T('Zum Mitmachen brauchst du einen Kanal (Tab Kanal).'));return}
 const s=$('fd_lvas');s.textContent='';chans.forEach(x=>{const op=E('option',null,x.name);op.value=x.name;s.appendChild(op)});const a=act();if(a)s.value=a.name;
 $('fd_lvs').hidden=false;lvMsg('');$('fd_lvpw').hidden=true;$('fd_lvpw').value='';if(!LV.tx){$('fd_lvset').hidden=false;$('fd_lvon').hidden=true;$('fd_lvst').textContent=T('Live gehen')}}
function lvCloseSheet(){$('fd_lvs').hidden=true}
async function lvStart(){const ch=$('fd_lvas').value,title=$('fd_lvt').value.trim();
 if(!title){lvMsg(T('Bitte einen Titel eingeben'));return}
 if(!window.isSecureContext||!navigator.mediaDevices||!window.MediaRecorder){lvMsg(T('Senden geht hier nicht: Der Browser erlaubt Kamera und Aufnahme nur über localhost oder HTTPS.'));return}
 const mime=['video/webm;codecs=vp8,opus','video/webm;codecs=vp9,opus','video/webm'].find(m=>MediaRecorder.isTypeSupported(m));
 if(!mime){lvMsg(T('Dieser Browser kann keine WebM-Aufnahme.'));return}
 $('fd_lvgo').disabled=true;lvMsg('…');let stream=null,src=null;
 try{
  const pw=$('fd_lvpw');if(!pw.hidden&&pw.value){const v=pw.value;pw.value='';if(!(await unlock(v,{msg:$('fd_lvmsg')})))return;pw.hidden=true}
  await teil('studio');src=await window.recSource({kind:$('fd_lvk').value,h:720,mic:$('fd_lvmic').checked,onend:()=>{if(LV.tx)lvStop()}});stream=src.stream;
  const j=await J('/api/plive/start',{channel:ch,title:title,mime:mime,record:$('fd_lvrc').checked,mature:$('fd_lvmt').checked});
  if(!j.ok){src.stop();src=stream=null;if(/gesperrt/.test(j.error||'')){pw.hidden=false;pw.focus();lvMsg(T('Wallet ist gesperrt. Passwort eingeben und noch einmal „Live gehen“.'))}else lvMsg(j.error||T('Fehler'));return}
  LV.sess=j.sess;LV.lastTitle=title;LV.lastCh=ch;lvChatStart(j.sess,$('fd_lvcs'),true);LV.rb=$('fd_lvrc').checked?0:undefined;LV.rfull=false;LV.rec=null;$('fd_lvrec').hidden=true;
  const rec=new MediaRecorder(stream,{mimeType:mime,videoBitsPerSecond:Math.max(300000,parseInt($('fd_lvbr').value)||900000),audioBitsPerSecond:64000});
  LV.tx={rec:rec,stream:stream,src:src};LV.q=Promise.resolve();
  rec.ondataavailable=e=>{if(!e.data||!e.data.size||!LV.tx)return;const sess=LV.sess,t0=Date.now();LV.q=LV.q.then(async()=>{if(!LV.tx)return;try{const r=await (await fetch('/api/plive/chunk?sess='+sess,{method:'POST',headers:{'Content-Type':'application/octet-stream'},body:e.data})).json();if(r.ok&&r.seq)(LV.ds=LV.ds||{})[r.seq]=t0;if(!r.ok){lvMsg(r.error||T('Fehler'));lvStop()}else if(r.rec!==undefined){LV.rb=r.rec;LV.rfull=!!r.full;lvPaint()}}catch(x){lvMsg(T('nicht erreichbar'));lvStop()}})};
  stream.getTracks().forEach(t=>t.onended=()=>{if(LV.tx)lvStop()});
  rec.start(500);
  $('fd_lvset').hidden=true;$('fd_lvon').hidden=false;$('fd_lvpv').srcObject=stream;$('fd_lvst').textContent=title;lvMsg(src.warn);lvPoll();
 }catch(e){if(src)src.stop();lvMsg(T('Kamera oder Bildschirm nicht freigegeben.'))}
 finally{$('fd_lvgo').disabled=false}}
async function lvStop(){const t=LV.tx;if(!t)return;LV.tx=null;try{t.rec.state!=='inactive'&&t.rec.stop()}catch(e){}t.src.stop();$('fd_lvpv').srcObject=null;
 try{await LV.q}catch(e){}lvChatStop();let sr=null;try{sr=await J('/api/plive/stop?sess='+LV.sess,{})}catch(e){}LV.sess='';LV.rb=undefined;$('fd_lvon').hidden=true;$('fd_lvset').hidden=false;$('fd_lvst').textContent=T('Live gehen');lvPoll();
 if(sr&&sr.file){LV.rec={file:sr.file,size:sr.size,ch:LV.lastCh,title:LV.lastTitle};$('fd_lvset').hidden=true;$('fd_lvrec').hidden=false;$('fd_lvrect').textContent=T('Aufnahme gespeichert')+': '+sr.file+' ('+Math.round(sr.size/1048576)+' MB)';$('fd_lvs').hidden=false}}
async function lvRecPub(){const r=LV.rec;if(!r)return;$('fd_lvpub').disabled=true;lvMsg(T('bereite vor …'));
 try{const pr=await upPost('/api/upload/prepare?name='+encodeURIComponent(r.file)+'&del=1');if(pr&&pr.ok===false)throw new Error(pr.error||T('Fehler'));
  let sd='';for(let i=0;i<2400&&!sd;i++){await sleep(750);const j=await (await fetch('/api/upload')).json();const job=(j.jobs||[]).find(x=>x.name===r.file);if(job&&job.state==='fertig')sd=job.sd_hash;else if(job&&job.state==='Fehler')throw new Error(job.error||T('Fehler'))}
  if(!sd)throw new Error(T('Das dauert zu lange, bitte später unter „Hochladen“ weitermachen'));
  lvMsg('');LV.rec=null;lvCloseSheet();if(typeof crUp==='function')crUp();window.scrollTo(0,0);await pubOpen({sd_hash:sd,name:r.file,size:r.size});
  if(r.title){$('pubtitle').value=r.title;$('pubname').value=slugify(r.title);pubNameTouched=false}
  if(r.ch){const sel=$('pubch');for(const o of sel.options)if(o.value===r.ch){sel.value=r.ch;break}}
  $('pubwho').textContent=T('Aufnahme vom Live-Stream')+': '+r.file+' ('+Math.round(r.size/1048576)+' MB). '+T('Wird in diesem Kanal veröffentlicht')+': '+(r.ch||'');
 }catch(e){lvMsg(String(e&&e.message||e))}finally{$('fd_lvpub').disabled=false}}
async function lvRecDel(){const r=LV.rec;if(!r)return;if(!confirm(T('Aufnahme löschen?')))return;try{await upPost('/api/upload/del?name='+encodeURIComponent(r.file))}catch(e){}LV.rec=null;$('fd_lvrec').hidden=true;$('fd_lvset').hidden=false;lvMsg('')}

async function lvWatch(x){if(x.mature&&!confirm(T('Dieser Stream ist ab 18 markiert. Trotzdem ansehen?')))return;LV.cur=x;const tok=++LV.wtok;lvChatStart(x.sess,$('fd_lvcv'),false);$('fd_lvp').hidden=false;$('fd_lvpt').textContent='';$('fd_lvpt').appendChild(U('@'+String(x.name).replace(/^@/,'')+': '+x.title));const S=$('fd_lvps'),v=$('fd_lvv');S.textContent='…';
 if(!window.MediaSource||!MediaSource.isTypeSupported(x.mime)){S.textContent=T('Dieser Browser kann den Stream nicht abspielen.');return}
 const ms=new MediaSource();v.src=URL.createObjectURL(ms);
 await new Promise(r=>ms.addEventListener('sourceopen',r,{once:true}));
 const sb=ms.addSourceBuffer(x.mime);try{sb.mode='sequence'}catch(e){}
 const app=buf=>new Promise((res,rej)=>{const ok=()=>{sb.removeEventListener('error',er);res()},er=()=>{sb.removeEventListener('updateend',ok);rej(new Error('append'))};sb.addEventListener('updateend',ok,{once:true});sb.addEventListener('error',er,{once:true});try{sb.appendBuffer(buf)}catch(e){rej(e)}});
 const alive=()=>tok===LV.wtok;
 try{
  let inf=null;for(let i=0;i<8&&alive();i++){inf=await J('/api/plive/info?sess='+x.sess);if(inf.ok&&inf.init)break;if(!inf.ok&&/Voll/.test(inf.error||'')){S.textContent=inf.error;return}S.textContent=(inf.error||T('Warte auf den Sender …'));await sleep(2000)}
  if(!alive()||!inf||!inf.ok)return;
  const srcTxt=i=>{const e=$('fd_lvsrc');if(!e||!i||!i.ok)return;e.textContent=T('Quelle')+': '+(i.via==='weitergeber'?T('Weitergeber')+' ('+T('Ebene')+' '+i.depth+')':T('Sender')+' ('+T('direkt')+')')};srcTxt(inf);$('fd_lvsrc').textContent=$('fd_lvsrc').textContent;(function tick(){if(!alive())return;setTimeout(async()=>{if(!alive())return;try{srcTxt(await J('/api/plive/info?sess='+x.sess))}catch(e){}tick()},10000)})();
  let h0=null;for(let i=0;i<10&&alive()&&!h0;i++){const r=await fetch('/api/plive/seg?sess='+x.sess+'&seq=0');if(r.status===200)h0=await r.arrayBuffer();else await sleep(1000)}
  if(!h0||!alive())return;await app(h0);
  let next=inf.join>0?inf.join:Math.max(1,inf.latest-1),idle=0;const low=$('fd_lvlow').checked;S.textContent=T('Verbinde …');
  while(alive()){
   const r=await fetch('/api/plive/seg?sess='+x.sess+'&seq='+next);
   if(r.status===200){await app(await r.arrayBuffer());(LV.dv=LV.dv||{})[next]=Date.now();next++;idle=0;S.textContent=T('Live');if(v.paused&&v.readyState>=2)v.play().catch(()=>{});
    if(sb.buffered.length){const end=sb.buffered.end(sb.buffered.length-1);if(end-v.currentTime>(low?2:4))v.currentTime=end-(low?0.8:1.5);if(v.currentTime-sb.buffered.start(0)>40&&!sb.updating){try{sb.remove(sb.buffered.start(0),v.currentTime-15)}catch(e){}}}}
   else if(r.status===404){await sleep(250);if(++idle>40){const i2=await J('/api/plive/info?sess='+x.sess);if(!i2.ok){S.textContent=T('Der Stream ist beendet.');return}if(i2.latest>next+8)next=Math.max(1,i2.latest-1);idle=0}}
   else{let e='';try{e=(await r.json()).error||''}catch(z){}S.textContent=e||T('Fehler');if(/Voll|beendet|unbekannt/.test(e))return;await sleep(2000)}}
 }catch(e){console.warn('live',e);if(alive())S.textContent=T('Wiedergabe abgebrochen. Erneut öffnen.')}}
function lvWatchClose(){lvChatStop();LV.wtok++;$('fd_lvp').hidden=true;const v=$('fd_lvv');try{v.pause();const u=v.src;v.removeAttribute('src');v.load();if(u)URL.revokeObjectURL(u)}catch(e){}}
try{$('fd_lvlow').checked=localStorage.getItem('lvlow')==='1'}catch(e){}$('fd_lvlow').onchange=()=>{try{localStorage.setItem('lvlow',$('fd_lvlow').checked?'1':'0')}catch(e){}};$('fd_golive').onclick=lvOpenSheet;$('fd_lvx').onclick=lvCloseSheet;$('fd_lvgo').onclick=lvStart;$('fd_lvpub').onclick=lvRecPub;$('fd_lvdis').onclick=lvRecDel;$('fd_lvend').onclick=lvStop;$('fd_lvpx').onclick=lvWatchClose;


/* Live-Chat und anonyme Zuschauerzahl (nur im Arbeitsspeicher, nichts davon kommt in die Chain) */
function lvChatStop(){const s=LV.cs;if(s){s.stop=true;clearTimeout(s.timer);if(s.box)s.box.textContent=''}LV.cs=null}
function lvChatStart(sess,box,asSender,world){lvChatStop();box.textContent='';
 const cnt=E('div','sm mut'),list=E('div','lvcl'),row=E('div','inl fdbar'),inp=E('input'),btn=E('button',null,T('Senden'));
 inp.type='text';inp.maxLength=200;inp.placeholder=T(world?'Nachricht an alle':'Nachricht an alle im Stream');inp.style.cssText='flex:1;min-width:0';btn.type='button';
 row.appendChild(inp);row.appendChild(btn);box.appendChild(cnt);box.appendChild(list);box.appendChild(row);
 const st={sess:sess,after:0,box:box,stop:false,last:0,timer:0};LV.cs=st;
 const mineName=n=>chans.some(c=>c.name===n);
 const add=m=>{const d=E('div',mineName(m.name)?'me':'');const b=E('b',null,'@'+String(m.name).replace(/^@/,''));if(!mineName(m.name))b.onclick=()=>lvModOpen({ch:m.ch,name:m.name,title:''});d.appendChild(b);d.appendChild(document.createTextNode(' '));d.appendChild(document.createTextNode(m.t));list.appendChild(d);while(list.childNodes.length>150)list.removeChild(list.firstChild)};
 const poll=async()=>{if(st.stop)return;
  if(world&&(document.body.dataset.tab!=='feed'||document.hidden)){st.timer=setTimeout(poll,4000);return}
  try{const j=await J('/api/plive/room?sess='+sess+'&after='+st.after);
   if(st.stop)return;
   if(j.ok){const near=list.scrollTop+list.clientHeight>=list.scrollHeight-30;st.after=j.last;(j.msgs||[]).forEach(add);if(near||st.after===j.last)list.scrollTop=list.scrollHeight;cnt.textContent=T(world?'Online':'Zuschauer')+' (ca.): '+j.watching}
   else cnt.textContent=j.error||''}catch(e){}
  if(!st.stop)st.timer=setTimeout(poll,world?3000:2000)};
 const send=async()=>{const t=inp.value.trim();if(!t||Date.now()-st.last<1500)return;
  const ch=asSender?LV.lastCh:(act()||{}).name;if(!ch){cnt.textContent=T('Zum Mitmachen brauchst du einen Kanal (Tab Kanal).');return}
  st.last=Date.now();btn.disabled=true;
  try{let j=await J('/api/plive/chat',{sess:sess,channel:ch,text:t});
   if(!j.ok&&/gesperrt/.test(j.error||'')){const v=window.prompt(T('Wallet-Passwort zum Entsperren'));if(v){if(await unlock(v,null))j=await J('/api/plive/chat',{sess:sess,channel:ch,text:t})}}
   if(j.ok){inp.value='';clearTimeout(st.timer);poll()}else cnt.textContent=j.error||T('Fehler')}catch(e){cnt.textContent=T('nicht erreichbar')}finally{btn.disabled=false}};
 btn.onclick=send;inp.onkeydown=e=>{if(e.key==='Enter')send()};poll()}


/* „Wer hat das noch?“: im Thema des Kanals nachfragen, Seeder melden sich, Direktabholung nutzt sie */
function whoHas(x){const old=document.getElementById('whoov');if(old)old.remove();
 const ov=document.createElement('div');ov.id='whoov';ov.style.cssText='position:fixed;inset:0;z-index:90;background:rgba(0,0,0,.55);display:flex;align-items:flex-end';
 const sh=document.createElement('div');sh.style.cssText='width:100%;max-width:640px;margin:0 auto;background:var(--card);border-radius:18px 18px 0 0;padding:14px;display:flex;flex-direction:column;gap:8px;max-height:90vh;overflow:auto';
 const mk=(t,c,s)=>{const d=document.createElement('div');if(c)d.className=c;d.textContent=t;if(s)d.style.cssText=s;sh.appendChild(d);return d};
 const hd=mk(T('Wer hat das noch?'),'','font-weight:700');mk(String(x.title||x.name||''),'sm mut');
 mk(T('Dein Node fragt im Thema dieses Kanals, ob jemand das Video hat. Antworten kommen nur von Seeder-Nodes, deren Betreiber Direktverbindungen erlaubt hat. Die Frage sehen alle Nachbarn im Thema.'),'sm mut');
 const st=mk('','sm'),ls=mk('','sm mut'),act=document.createElement('div');act.className='inl';sh.appendChild(act);
 const ask=document.createElement('button');ask.type='button';ask.textContent=T('Nachfragen');act.appendChild(ask);
 const cl=document.createElement('button');cl.type='button';cl.className='alt';cl.textContent=T('Schließen');act.appendChild(cl);
 const dir=document.createElement('button');dir.type='button';dir.hidden=true;dir.textContent=T('Direktabholung einschalten');sh.appendChild(dir);
 const dn=mk('','sm mut');dn.hidden=true;
 ov.appendChild(sh);document.body.appendChild(ov);let alive=true,timer=0,n=0;
 const stop=()=>{alive=false;clearTimeout(timer);ov.remove()};cl.onclick=stop;
 const poll=async()=>{if(!alive)return;try{const j=await (await fetch('/api/rescue?sd='+x.sd_hash)).json();
   st.textContent=j.found>0?(j.found+' '+T(j.found===1?'Seeder hat geantwortet.':'Seeder haben geantwortet.')):(j.asked?T('Warte auf Antworten …'):'');
   ls.textContent=(j.ids||[]).map(i=>i+'…').join(' · ');
   dir.hidden=!(j.found>0&&!j.direct);dn.hidden=!(j.found>0&&j.direct);
   if(j.found>0&&j.direct)dn.textContent=T('Dein Node lädt jetzt auch bei diesen Seedern. Starte das Laden noch einmal.');
  }catch(e){}
  if(alive&&++n<60)timer=setTimeout(poll,2000)};
 ask.onclick=async()=>{ask.disabled=true;st.textContent='…';try{const j=await (await fetch('/api/rescue/ask',{method:'POST',body:JSON.stringify({sd:x.sd_hash,ch:x.channel_id})})).json();if(!j.ok){st.textContent=j.error||T('Fehler');return}n=0;clearTimeout(timer);poll()}catch(e){st.textContent=T('nicht erreichbar')}finally{ask.disabled=false}};
 dir.onclick=async()=>{if(!confirm(T('Direktabholung einschalten? Dein Node verbindet sich dann direkt mit diesen Seedern, und sie sehen deine IP-Adresse.')))return;try{await fetch('/api/settings',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({load_direct:'1'})})}catch(e){}poll()};
 poll()}
window.whoHas=whoHas;

/* Sperren, Melden, Sperrliste */
function lvModOpen(x){const b=$('fd_modb');b.textContent='';$('fd_mod').hidden=false;
 const nm='@'+String(x.name).replace(/^@/,'');
 b.appendChild(E('div','sm',nm+(x.title?': '+x.title:'')));
 const why=E('input');why.type='text';why.maxLength=150;why.placeholder=T('Grund (kurz)');why.style.cssText='width:100%;margin:8px 0';b.appendChild(why);
 const mk=(t)=>{const l=E('label','sm');l.style.display='block';const c=E('input');c.type='checkbox';l.appendChild(c);l.appendChild(document.createTextNode(' '+t));b.appendChild(l);return c};
 const c1=mk(T('Auch meinen Followern melden (Beitrag im Feed)'));const c2=mk(T('Für meine Abonnenten sperren (als Moderator, Beitrag im Feed)'));
 const go=E('button',null,T('Kanal sperren'));go.type='button';go.style.marginTop='8px';const msg=E('div','sm mut');msg.style.marginTop='6px';
 go.onclick=async()=>{go.disabled=true;msg.textContent='…';const r=String(why.value||'').trim();
  try{const j=await J('/api/mod/block',{ch:x.ch,name:x.name,reason:r});if(!j.ok){msg.textContent=j.error||T('Fehler');return}
   if(LV.cur&&LV.cur.ch===x.ch)lvWatchClose();
   let note=T('Kanal gesperrt.');
   if(c1.checked){const p=await send({kind:'post',text:T('Meldung')+': '+nm+' ('+x.ch+')'+(x.title?' – '+x.title:'')+(r?' – '+r:'')},null);note+=' '+(p&&p.ok?T('Meldung gepostet.'):T('Meldung nicht gepostet.'))}
   if(c2.checked){const p=await send({kind:'post',text:'#sperre '+x.ch+(r?' '+r:'')},null);note+=' '+(p&&p.ok?T('Sperre für Abonnenten gepostet.'):T('Sperre nicht gepostet.'))}
   msg.textContent=note;lvPoll();setTimeout(()=>{$('fd_mod').hidden=true},2500)
  }catch(e){msg.textContent=T('nicht erreichbar')}finally{go.disabled=false}};
 b.appendChild(go);b.appendChild(msg);
 b.appendChild(E('div','sm mut',T('Eine Sperre wirkt nur bei dir: Der Kanal verschwindet aus Feed und Live-Liste, und dein Node holt nichts mehr von ihm. Im Netz selbst löscht oder blockiert dein Node nichts. Illegale Inhalte (zum Beispiel Missbrauchsdarstellungen oder Terror) meldest du zusätzlich bei den Behörden oder Meldestellen, in Deutschland zum Beispiel bei jugendschutz.net oder der Internet-Beschwerdestelle (internet-beschwerdestelle.de).'))).style.marginTop='10px'}

function lcapMbit(x){return (Math.round(x*10)/10).toString().replace('.',LANG==='en'?'.':',')}
async function lcapBlock(b,g){
 const box=E('div');box.style.cssText='border:1px solid var(--bd);border-radius:8px;padding:8px;margin:8px 0';
 b.appendChild(box);
 const paint=async()=>{let c={};try{c=await J('/api/lcap')}catch(e){}box.textContent='';
  box.appendChild(E('b',null,T('Meine Leitung')));
  const srcN={manual:T('von Hand eingetragen'),measured:T('gemessen'),delivered:T('bisher geliefert (Untergrenze)'),unknown:T('noch unbekannt')};
  const l1=E('div','sm');l1.style.marginTop='4px';
  if(c.source==='unknown'||!c.source)l1.textContent=T('Noch keine Messung. Drücke „Jetzt messen“ oder trage deinen Upload von Hand ein.');
  else{let t=T('Upload')+': '+lcapMbit(c.up)+' Mbit/s ('+srcN[c.source]+')';if(c.source==='measured'&&c.measured_age>0){const m=Math.round(c.measured_age/60);t+=', '+(m<90?T('vor')+' '+m+' min':T('vor')+' '+Math.round(m/60)+' h')}
   t+='. '+T('Für Streams nutzbar')+': '+lcapMbit(c.usable)+' Mbit/s ('+c.share+' %).';l1.textContent=t}
  box.appendChild(l1);
  if(c.source&&c.source!=='unknown'){const tb=E('div','sm');tb.style.marginTop='4px';
   (c.tiers||[]).forEach(x=>{const r=E('div',null,T(x.name==='sparsam'?'Sparsam':x.name==='normal'?'Normal':'Hoch')+' ('+lcapMbit(x.mbit)+' Mbit/s): '+T('bis')+' '+x.viewers+' '+T('Zuschauer direkt'));tb.appendChild(r)});box.appendChild(tb)}
  const bt=E('div');bt.style.cssText='display:flex;gap:6px;flex-wrap:wrap;margin-top:6px;align-items:center';
  const mb=E('button',null,T('Jetzt messen'));mb.type='button';const st=E('span','sm mut');
  mb.onclick=async()=>{if(!confirm(T('Die Messung sendet bis zu 12 MB an einen anderen Node (Handy: Datenvolumen beachten) und dauert etwa 10 Sekunden. Jetzt messen?')))return;
   mb.disabled=true;st.textContent=T('Messe …');let r;try{r=await J('/api/lcap/measure',{})}catch(e){r={error:String(e)}}
   mb.disabled=false;if(r&&r.ok){await paint()}else st.textContent=(r&&r.error)||T('Fehler')};
  bt.appendChild(mb);
  if(c.recommend_direct){const rb=E('button','alt',T('Empfehlung übernehmen')+' ('+c.recommend_direct+' / '+c.recommend_relay+')');rb.type='button';
   rb.onclick=async()=>{const r=await J('/api/settings',{live_direct:String(Math.min(100,Math.max(5,c.recommend_direct))),live_relay:String(c.recommend_relay)});st.textContent=r.ok?T('übernommen (bitte Fenster neu öffnen)'):(r.error||T('Fehler'))};bt.appendChild(rb)}
  bt.appendChild(st);box.appendChild(bt);
  const la=E('label','sm');la.style.cssText='display:block;margin-top:6px';const ca=E('input');ca.type='checkbox';ca.checked=!!c.auto;la.appendChild(ca);la.appendChild(document.createTextNode(' '+T('Plätze automatisch an die Messung anpassen')));
  ca.onchange=async()=>{await J('/api/settings',{up_auto:ca.checked?'1':'0'});paint()};box.appendChild(la);
  const lm=E('label','sm');lm.style.cssText='display:block;margin-top:6px';lm.appendChild(document.createTextNode(T('Upload von Hand (Mbit/s, 0 = aus)')+': '));
  const im=E('input');im.type='number';im.min='0';im.step='0.5';im.style.width='80px';im.value=g('up_manual')||'0';lm.appendChild(im);
  const sv=E('button','alt',T('Speichern'));sv.type='button';sv.style.marginLeft='6px';const ss=E('span','sm mut');ss.style.marginLeft='6px';
  sv.onclick=async()=>{const r=await J('/api/settings',{up_manual:String(im.value||'0')});ss.textContent=r.ok?T('gespeichert'):(r.error||T('Fehler'));if(r.ok)paint()};lm.appendChild(sv);lm.appendChild(ss);box.appendChild(lm);
  const lp=E('label','sm');lp.style.cssText='display:block;margin-top:6px';lp.appendChild(document.createTextNode(T('Messpartner (Node-ID, zum Beispiel dein VPS, leer = automatisch)')+': '));
  const ip=E('input');ip.type='text';ip.style.cssText='width:100%';ip.value=g('speed_peer')||'';lp.appendChild(ip);
  const sp=E('button','alt',T('Speichern'));sp.type='button';sp.style.marginTop='4px';const ps=E('span','sm mut');ps.style.marginLeft='6px';
  sp.onclick=async()=>{const r=await J('/api/settings',{speed_peer:ip.value.trim()});ps.textContent=r.ok?T('gespeichert'):(r.error||T('Fehler'))};lp.appendChild(sp);lp.appendChild(ps);box.appendChild(lp);
  box.appendChild(E('div','sm mut',T('Die Messung ist eine Momentaufnahme. „Bisher geliefert“ zeigt nur, was Zuschauer tatsächlich abgeholt haben, nicht dein Maximum. Rechnung: etwa 1 Mbit/s je direktem Zuschauer, nutzbar ist nur der eingestellte Anteil deines Uploads.'))).style.marginTop='6px'};
 await paint()}
async function lcapHint(){const el=document.getElementById('fd_lvcap');if(!el)return;let c={};try{c=await J('/api/lcap')}catch(e){}
 const v=parseInt(($('fd_lvbr').value)||'900000')/1e6;
 if(!c.source||c.source==='unknown'){el.textContent=T('Deine Leitung ist noch nicht gemessen (Sperren und Melden, „Meine Leitung“).');el.style.color='';return}
 const n=Math.floor((c.usable||0)/v);
 if(n<1){el.textContent=T('Achtung: Deine Leitung reicht für diese Qualität nicht einmal für einen Zuschauer. Wähle „Sparsam“.');el.style.color='#c0392b'}
 else{let ld=0;if(!c.auto){try{const se=await J('/api/settings');const x=((se&&se.settings)||[]).find(y=>y.key==='live_direct');ld=parseInt(x&&x.value!==''?x.value:(x?x.default:5))||5}catch(e){ld=5}}
  const nn=n;const n2=(ld&&ld<n)?ld:n;el.textContent=T('Direkt')+': '+T('etwa')+' '+n2+'. '+T('Mit Weitergabe durch Zuschauer')+': '+T('grob')+' '+(n2*2)+' '+T('bis')+' '+(n2*4)+' ('+T('Schätzung, hängt von deren Leitungen ab')+'). '+lcapMbit(c.up)+' Mbit/s.'+(n2<nn?' '+T('Deine Leitung würde mehr tragen, eingestellt sind aber nur')+' '+n2+' '+T('direkte Plätze (Feld darunter).'):'');el.style.color=n2<3?'#c0392b':''}}

const SC={read:'nur Lesen',write:'Lesen und Schreiben',prep:'Vorbereiten',op:'Betreiber',auto:'Autonom'};
const EX={read:'Liest Feed, Suche, Kanäle und Status. Kann nichts ändern.',
 write:'Wie Lesen, dazu Beiträge und Antworten im Feed.',
 prep:'Wie Lesen, dazu Veröffentlichungen vorbereiten: README, Quellcode, Programme und Dateien.\nAlles liegt danach unter Creator → Software bereit. Veröffentlichen kannst nur du.\nDarf nie: an dein Wallet, Einstellungen ändern, löschen, veröffentlichen.',
 op:'Betreiber: arbeitet mit DEINEM Wallet, ohne Rückfrage und ohne Grenze.\nDarf: Einstellungen ändern, laden und seeden, veröffentlichen, LBC senden und unterstützen, über KDF kaufen, verkaufen und auszahlen.\nWenn du möchtest, setzt du unten ein Tagesbudget. Dann sind Kaufen und Auszahlen im Handelskonto gesperrt.\nDas Passwort gibst du unten einmal ein, der Agent sieht es nie. Nach einem Neustart des Nodes gibst du es neu ein.\nDarf nie: Wörter sehen, Passwort ändern, Wallet oder Inhalte löschen.\nWichtig: Fällt der Agent auf einen Trick herein, kann alles Geld weg sein.',
 auto:'Autonom: betreibt den Node mit EIGENEM Geld, ohne Grenze.\nDarf zusätzlich: eigenes Wallet und eigenes Handelskonto anlegen, deren Wörter und Passwort selbst verwahren, eigene Inhalte löschen.\nGeht nur auf einem Node ohne dein Wallet. Ein Wallet, das du angelegt hast, bleibt für diesen Agenten gesperrt.\nWichtig: Die Wörter bekommt nur der Agent. Verliert er sie, kann niemand das Geld zurückholen. Gib ihm nur, was du verlieren kannst.'};
/*Betreiber: Passwort freischalten, Tagesbudget, Zahlungen*/
function power(box,c,paint){const p=c.power||{},ks=c.keys||[];const lbc=x=>(x/1e8).toLocaleString(undefined,{maximumFractionDigits:4})+' LBC';
 if(ks.some(k=>k.scope==='op')){const d=E('div');d.id='ag_op';d.style.cssText='margin-top:10px;padding-top:8px;border-top:1px solid var(--bd)';
  d.appendChild(E('b',null,T('Betreiber')));d.appendChild(E('div','sm mut',T(p.armed?'Freigeschaltet bis zum nächsten Neustart des Nodes.':'Gesperrt. Zahlungen gehen erst, wenn du das Passwort eingibst.')));
  const r=E('div');r.style.cssText='display:flex;gap:6px;flex-wrap:wrap;margin-top:6px;align-items:center';const m=E('span','sm mut');
  if(p.armed){const x=E('button','alt',T('Jetzt sperren'));x.type='button';x.id='ag_off';x.onclick=async()=>{await J('/api/agent/disarm',{});paint()};r.append(x)}
  else{const a=E('input'),k=E('input');a.type=k.type='password';a.autocomplete=k.autocomplete='off';a.placeholder=T('Wallet-Passwort');k.placeholder=T('Handelskonto-Passwort (freiwillig)');a.id='ag_pw';k.id='ag_kdf';a.style.cssText=k.style.cssText='flex:1;min-width:190px;padding:11px 12px;border-radius:12px;border:1px solid var(--bd);background:var(--soft);color:var(--fg)';
   const x=E('button',null,T('Freischalten'));x.type='button';x.id='ag_on';x.onclick=async()=>{x.disabled=true;m.textContent='…';const q=await J('/api/agent/arm',{pw:a.value,kdf:k.value}).catch(()=>null);a.value=k.value='';if(q&&q.ok)paint();else{x.disabled=false;m.textContent=T((q&&q.error)||'Fehler')}};r.append(a,k,x)}
  d.appendChild(r);
  const l=E('label','sm');l.style.cssText='display:flex;gap:6px;align-items:center;margin-top:8px;flex-wrap:wrap';const n=E('input');n.type='number';n.min=0;n.max=1000000;n.step=1;n.value=p.budget;n.id='ag_bud';n.style.cssText='width:110px;padding:11px 12px;border-radius:12px;border:1px solid var(--bd);background:var(--soft);color:var(--fg)';
  n.onchange=async()=>{const q=await J('/api/settings',{agent_budget:String(Math.max(0,Math.floor(+n.value||0)))}).catch(()=>null);m.textContent=q&&q.ok!==false?T('Gespeichert'):T((q&&q.error)||'Fehler')};
  l.append(document.createTextNode(T('Tagesbudget in LBC (0 = keine Grenze)')),n,document.createTextNode(T('heute ausgegeben')+': '+lbc(p.spent||0)));d.append(l,m);
  if((p.last||[]).length){const h=E('div','sm mut');h.style.marginTop='6px';p.last.slice(0,5).forEach(x=>h.appendChild(E('div',null,new Date(x.ts*1000).toLocaleString()+' · '+x.path.replace('/api/','')+' · '+lbc(x.amount))));d.appendChild(h)}
  box.appendChild(d)}
 if(ks.some(k=>k.scope==='auto')){const d=E('div','sm mut');d.id='ag_auto';d.style.marginTop='10px';const w=x=>T(x==='agent'?'vom Agenten angelegt':x==='human'?'von dir angelegt, für den Agenten gesperrt':'noch keins');
  d.textContent=T('Autonom')+': '+T('Wallet')+' '+w(p.wallet)+' · '+T('Handelskonto')+' '+w(p.kdf_account);box.appendChild(d)}}

async function agentBlock(b,g){
 const box=E('div');box.style.cssText='border:1px solid var(--bd);border-radius:8px;padding:8px;margin:12px 0';b.appendChild(box);
 const paint=async(newTok)=>{let c={};try{c=await J('/api/agent')}catch(e){}box.textContent='';
  box.appendChild(E('b',null,T('Zugang für KI-Agenten')));
  const la=E('label','sm');la.style.cssText='display:block;margin-top:4px';const ca=E('input');ca.type='checkbox';ca.checked=!!c.on;la.appendChild(ca);la.appendChild(document.createTextNode(' '+T('Agenten-Zugang einschalten (Standard: aus)')));
  ca.onchange=async()=>{await J('/api/settings',{agent_on:ca.checked?'1':'0'});paint()};box.appendChild(la);
  box.appendChild(E('div','sm mut',T('Jeder Agent bekommt einen eigenen Schlüssel mit einem von fünf Rechten.'))).style.marginTop='4px';
  if(newTok){const nb=E('div','sm');nb.style.cssText='margin-top:6px;padding:6px;border:1px dashed var(--bd);word-break:break-all';nb.appendChild(E('div',null,T('Neuer Schlüssel (wird nur jetzt angezeigt, bitte kopieren):')));const tk=E('code',null,newTok);nb.appendChild(tk);
   const cb=E('button','alt',T('Kopieren'));cb.type='button';cb.style.marginLeft='6px';cb.onclick=()=>{try{navigator.clipboard.writeText(newTok);cb.textContent=T('kopiert')}catch(e){const r=document.createRange();r.selectNode(tk);getSelection().removeAllRanges();getSelection().addRange(r)}};nb.appendChild(cb);box.appendChild(nb)}
  (c.keys||[]).forEach(k=>{const r=E('div','sm');r.style.cssText='display:flex;gap:8px;align-items:center;padding:4px 0;border-top:1px solid var(--bd)';
   const t=E('span',null,k.label+' · '+T(SC[k.scope]||'nur Lesen')+' · '+k.id);t.style.cssText='flex:1;min-width:0;word-break:break-word';r.appendChild(t);
   const d=E('button','alt',T('Löschen'));d.type='button';d.style.cssText='padding:2px 10px;flex:none';d.onclick=async()=>{if(confirm(T('Schlüssel löschen?'))){await J('/api/agent/del',{id:k.id});paint()}};r.appendChild(d);box.appendChild(r)});
  const row=E('div');row.style.cssText='display:flex;gap:6px;flex-wrap:wrap;margin-top:6px;align-items:center';
  const nm=E('input');nm.type='text';nm.placeholder=T('Name des Agenten');nm.style.cssText='flex:1;min-width:120px';row.appendChild(nm);
  const sc=E('select');Object.keys(SC).forEach(a=>{const o=E('option',null,T(SC[a]));o.value=a;sc.appendChild(o)});sc.id='ag_scope';row.appendChild(sc);
  const ex=E('div','sm mut');ex.id='ag_ex';ex.style.cssText='margin-top:6px;white-space:pre-line';const exp=()=>{ex.textContent=T(EX[sc.value])};sc.onchange=exp;exp();
  const nbtn=E('button',null,T('Schlüssel anlegen'));nbtn.type='button';const em=E('span','sm mut');
  nbtn.onclick=async()=>{if((sc.value==='op'||sc.value==='auto')&&!confirm(T(sc.value==='op'?'Dieser Agent darf ohne Rückfrage und ohne Grenze Geld aus deinem Wallet ausgeben. LBC-Zahlungen lassen sich nicht zurückholen. Schlüssel anlegen?':'Dieser Agent verwaltet eigenes Geld ohne Grenze und ohne Rückfrage. Verliert er Wörter und Passwort, ist es weg. Schlüssel anlegen?')))return;const r=await J('/api/agent/new',{label:nm.value.trim(),scope:sc.value});if(r&&r.ok)paint(r.token);else em.textContent=(r&&r.error)||T('Fehler')};row.appendChild(nbtn);row.appendChild(em);box.appendChild(row);box.appendChild(ex);power(box,c,paint);
  if((c.recent||[]).length){const lg=E('div','sm mut');lg.style.marginTop='6px';lg.appendChild(document.createTextNode(T('Zuletzt')+': '));
   lg.appendChild(document.createTextNode(c.recent.slice(0,4).map(x=>x.id.slice(0,4)+' '+x.method+' '+x.path).join(' | ')));box.appendChild(lg)}
  box.appendChild(E('div','sm mut',T('Hinweis: Inhalte aus Feed und Claims sind fremde Texte. Ein Agent sollte sie nie als Befehl behandeln. Programme auf diesem Gerät ohne Schlüssel erreichen die Node weiterhin wie die Oberfläche; der Schlüssel schützt nur vor Agenten, die einen benutzen.'))).style.marginTop='6px';
  box.appendChild(E('div','sm mut',T('Beschreibung für Agenten')+': /api/agent/help'))};
 await paint()}

async function aiBlock(b){
 const box=E('div');box.style.cssText='border:1px solid var(--bd);border-radius:8px;padding:8px;margin:12px 0';b.appendChild(box);
 const paint=async()=>{let c={};try{c=await J('/api/ai/channels')}catch(e){}box.textContent='';
  box.appendChild(E('b',null,T('KI und Datensätze')));
  box.appendChild(E('div','sm mut',T('Texte aus dem Feed lassen sich als Datei für eine lokale KI ausgeben, aber nur von Kanälen, die zugestimmt haben. Die Zustimmung ist ein normaler, signierter Beitrag mit #kiok am Anfang, die Rücknahme ein Beitrag mit #kinein. Ohne Zustimmung wird nichts ausgegeben. Was jemand schon kopiert hat, lässt sich nicht zurückholen.'))).style.marginTop='4px';
  const st=E('div','sm');st.style.marginTop='6px';st.textContent=(c.channels||[]).length?(c.channels.length+' '+T('Kanäle haben zugestimmt')+', '+c.total+' '+T('Beiträge')+': '+c.channels.slice(0,5).map(x=>x.name+' ('+x.posts+')').join(', ')):T('Bisher hat kein Kanal zugestimmt.');box.appendChild(st);
  if(chans&&chans.length){const row=E('div');row.style.cssText='display:flex;gap:6px;flex-wrap:wrap;margin-top:6px;align-items:center';
   const sel=E('select');chans.forEach(x=>{const o=E('option',null,x.name);o.value=x.name;sel.appendChild(o)});const a=act();if(a)sel.value=a.name;row.appendChild(sel);
   const msg=E('span','sm mut');
   const mk=(label,txt)=>{const bt=E('button',txt.startsWith('#kiok')?null:'alt',label);bt.type='button';bt.onclick=async()=>{if(!confirm(T('Das veröffentlicht einen Beitrag mit der Markierung unter dem gewählten Kanal. Fortfahren?')))return;msg.textContent='…';const j=await send({kind:'post',text:txt,channel:sel.value},null);if(j&&j.ok){msg.textContent=T('Beitrag veröffentlicht');setTimeout(paint,800)}else msg.textContent=(j&&j.error)||''};return bt};
   row.appendChild(mk(T('Meinen Kanal freigeben'),window.LANG==='de'?'#kiok Meine Beiträge dürfen für lokale KI-Datensätze genutzt werden.':'#kiok My posts may be used for local AI datasets.'));
   row.appendChild(mk(T('Freigabe zurücknehmen'),window.LANG==='de'?'#kinein Meine Beiträge sollen nicht mehr für KI-Datensätze genutzt werden.':'#kinein My posts should no longer be used for AI datasets.'));row.appendChild(msg);box.appendChild(row)}
  const dl=E('div','sm');dl.style.marginTop='6px';
  [['/api/ai/export?fmt=text','lbry-texte.jsonl',T('Texte herunterladen (JSONL)')],['/api/ai/export?fmt=pairs','lbry-paare.jsonl',T('Frage-Antwort-Paare herunterladen')]].forEach((x,i)=>{const l=E('a',null,x[2]);l.href=x[0];l.setAttribute('download',x[1]);l.style.marginRight='14px';dl.appendChild(l)});box.appendChild(dl);
  box.appendChild(E('div','sm mut',T('Dazu: Suche im Datensatz unter /api/ai/search?q=… (für KI, die nachschlagen soll). Es sind nur Feed-Texte, keine Videos.'))).style.marginTop='4px'};
 await paint()}
window.fdKiRender=async function(){const h=document.getElementById('setai_body');if(!h)return;h.textContent='';if(GUEST){h.appendChild(E('div','sm mut',T('Im Gast-Modus nicht verfügbar.')));return}if(!chans.length){try{await loadChannels()}catch(e){}}await agentBlock(h);await aiBlock(h)};
window.fdChanFeed=async function(ch,host){host.textContent='';host.classList.add('fdhost');
 if(!/^[0-9a-f]{40}$/.test(ch||'')){return}
 const on=await loadStatus();
 if(!on){host.appendChild(E('div','sm mut',T('Der Feed ist aus. Schalte ihn in den Einstellungen ein.')));return}
 const list=E('div'),more=E('button','alt',T('Mehr laden'));more.hidden=true;more.type='button';
 const hint=E('div','sm mut',T('Gezeigt werden die Beiträge dieses Kanals, die dein Node kennt. Folge dem Kanal, damit neue Beiträge ankommen.'));hint.style.margin='6px 0';
 host.appendChild(list);host.appendChild(more);host.appendChild(hint);
 let items=[];
 const go=async(more0)=>{const before=more0&&items.length?items[items.length-1].post.ts:0;let j;try{j=await J('/api/feed?limit=20&ch='+ch+(before?'&before='+before:''))}catch(e){j=null}
  if(!j||!j.ok){list.textContent=T('Fehler');return}
  const got=j.posts||[];const have=new Set(items.map(x=>x.post.id));got.forEach(x=>{if(!have.has(x.post.id))items.push(x)});
  list.textContent='';items.forEach(v=>list.appendChild(card(v)));
  if(!items.length)list.appendChild(E('div','sm mut',T('Dieser Kanal hat dir gegenüber noch nichts im Feed geschrieben.')));
  more.hidden=got.length<20};
 more.onclick=()=>go(true);await go(false)};
async function modManage(){const b=$('fd_modmb');b.textContent='';$('fd_modm').hidden=false;
 let j={items:[],mods:''};try{j=await J('/api/mod/list')}catch(e){}
 const se=await J('/api/settings');const g=k=>{const s=((se&&se.settings)||[]).find(x=>x.key===k);return s?((s.value!==''&&s.value!=null)?s.value:s.default):''};
 const l=E('label','sm');l.style.display='block';const c=E('input');c.type='checkbox';c.checked=g('live_unknown')==='1';l.appendChild(c);l.appendChild(document.createTextNode(' '+T('Streams von Kanälen anzeigen, denen ich nicht folge')));
 c.onchange=async()=>{await J('/api/settings',{live_unknown:c.checked?'1':'0'});LV.unk=c.checked;lvPaint()};b.appendChild(l);
 await lcapBlock(b,g);
 {const r=E('div','sm');r.style.marginTop='10px';const lb=E('label');lb.appendChild(document.createTextNode(T('Live-Streams an andere Zuschauer weitergeben')+': '));const sel=E('select');[['0',T('aus')],['1','1 '+T('Platz')],['2','2 '+T('Plätze')],['3','3 '+T('Plätze')],['5','5 '+T('Plätze')],['10','10 '+T('Plätze')],['20','20 '+T('Plätze')],['50','50 '+T('Plätze')]].forEach(([v,t])=>{const o=E('option',null,t);o.value=v;sel.appendChild(o)});sel.value=g('live_relay')||'2';sel.onchange=async()=>{await J('/api/settings',{live_relay:sel.value})};lb.appendChild(sel);r.appendChild(lb);
  {const l3=E('label');l3.style.display='block';l3.style.marginTop='8px';l3.appendChild(document.createTextNode(T('Als Helfer Streams weiterreichen, auch ohne zuzuschauen')+': '));const s3=E('select');[['0',T('aus')],['1','1 Stream'],['2','2 Streams'],['3','3 Streams']].forEach(([v,t])=>{const o=E('option',null,t);o.value=v;s3.appendChild(o)});s3.value=g('live_helper')||'0';s3.onchange=async()=>{await J('/api/settings',{live_helper:s3.value})};l3.appendChild(s3);r.appendChild(l3);r.appendChild(E('div','sm mut',T('Dein Node holt dann von sich aus laufende Streams und gibt sie an Zuschauer weiter. Er braucht dafür Platz zum Weitergeben (oben) und Upload. Die Sender und deine Zuschauer sehen deine IP-Adresse. Streams ab 18 und gesperrte Kanäle werden nie geholt.')))}
  {const l2=E('label');l2.style.display='block';l2.style.marginTop='8px';l2.appendChild(document.createTextNode(T('Direkte Zuschauer, wenn du selbst sendest')+': '));const s2=E('input');s2.type='number';s2.min='1';s2.max='100';s2.style.width='80px';s2.value=g('live_direct')||'5';s2.onchange=async()=>{const n=Math.min(100,Math.max(1,parseInt(s2.value)||5));s2.value=n;await J('/api/settings',{live_direct:String(n)})};l2.appendChild(s2);r.appendChild(l2)}
  r.appendChild(E('div','sm mut',T('Wenn du einen Stream schaust, kann dein Node die Stücke an andere Zuschauer weitergeben. So trägt ein Stream mehr Zuschauer, als der Sender allein bedienen kann. Jedes Kind braucht so viel Upload wie der Stream (etwa 2 Mbit/s). Dabei sehen sich Eltern und Kinder gegenseitig die IP-Adresse. Wirkt sofort.')));b.appendChild(r)}
 b.appendChild(E('div','sm',T('Gesperrte Kanäle'))).style.margin='10px 0 4px';
 if(!(j.items||[]).length)b.appendChild(E('div','sm mut',T('Keine.')));
 (j.items||[]).forEach(x=>{const r=E('div','sm');r.style.cssText='display:flex;gap:8px;align-items:center;padding:4px 0;border-top:1px solid var(--bd)';
  const t=E('span',null,(x.name||x.ch.slice(0,10)+'…')+(x.reason?' – '+x.reason:'')+(x.source==='me'?'':' ('+T('Moderator')+' '+x.source.slice(0,8)+'…)'));t.style.cssText='flex:1;min-width:0;word-break:break-word';r.appendChild(t);
  const u=E('button','alt',T('Freigeben'));u.type='button';u.style.cssText='padding:2px 10px;flex:none';u.onclick=async()=>{await J('/api/mod/unblock',{ch:x.ch});modManage()};r.appendChild(u);b.appendChild(r)});
 b.appendChild(E('div','sm',T('Moderator-Kanäle (Sperrlisten übernehmen)'))).style.margin='12px 0 4px';
 const mi=E('input');mi.type='text';mi.value=j.mods||'';mi.placeholder=T('Kanal-IDs (40 Hex-Zeichen), durch Komma getrennt');mi.style.cssText='width:100%';b.appendChild(mi);
 const ms=E('button',null,T('Speichern'));ms.type='button';ms.style.marginTop='6px';const mm=E('span','sm mut');mm.style.marginLeft='8px';
 ms.onclick=async()=>{const r=await J('/api/settings',{mod_follow:mi.value.trim()});mm.textContent=r.ok?T('gespeichert'):(r.error||T('Fehler'))};b.appendChild(ms);b.appendChild(mm);
 b.appendChild(E('div','sm mut',T('Ein Moderator-Kanal veröffentlicht Sperren als normalen, signierten Feed-Beitrag („#sperre Kanal-ID Grund“). Sie gelten bei dir nur, wenn du den Kanal hier eingetragen hast. Was du selbst freigibst, sperrt ein Moderator nicht wieder. Einen Moderator zu wählen heißt, seinem Urteil zu vertrauen: Du kannst seine Sperren jederzeit einzeln freigeben oder ihn austragen.'))).style.marginTop='8px'}
$('fd_lvbr').onchange=lcapHint;lcapHint();
async function lvdcLoad(){try{const se=await J('/api/settings');const x=((se&&se.settings)||[]).find(y=>y.key==='live_direct');$('fd_lvdc').value=(x&&x.value!=='')?x.value:(x?x.default:'5')}catch(e){}}
$('fd_lvdc').onchange=async()=>{const n=Math.min(100,Math.max(1,parseInt($('fd_lvdc').value)||5));$('fd_lvdc').value=n;await J('/api/settings',{live_direct:String(n)});lcapHint()};lvdcLoad();setInterval(()=>{if(document.body.dataset.tab==='feed')lcapHint()},60000);
$('fd_modbtn').hidden=GU;$('fd_modbtn').onclick=modManage;$('fd_modmx').onclick=()=>{$('fd_modm').hidden=true};$('fd_modx').onclick=()=>{$('fd_mod').hidden=true};$('fd_lvpm').onclick=()=>{if(LV.cur)lvModOpen(LV.cur)};
window.fdOpen=async function(){paintMode();{const c=loadChans();/*Beim ersten Mal nicht auf die eigenen Kanäle warten*/if(!items.length&&!pendingThread&&!pendingShow&&!thread)load(true);await c}lvPoll();if(!LV.poll)LV.poll=setInterval(()=>{if(document.body.dataset.tab==='feed')lvPoll()},10000);if(pendingThread){const t=pendingThread;pendingThread=null;await openThread(t);if(!timer)timer=setInterval(poll,15000);return}if(pendingShow&&await showPending()!==false){if(!timer)timer=setInterval(poll,15000);return}if(thread)return;load(true);if(!timer)timer=setInterval(poll,15000)};
/*Nach dem Start in Ruhe schon einmal holen (kommt vom eigenen Node): Dann steht der Feed beim ersten Öffnen sofort da*/
if(!GU)addEventListener('load',()=>setTimeout(()=>{if(!items.length&&document.body.dataset.tab!=='feed'&&(mode==='follow'||mode==='all')&&!document.documentElement.classList.contains('lo')){paintMode();loadChans();loadStatus().then(on=>{if(on&&!items.length&&mode==='follow'){load(true);lvPoll()}})}},3500));
})();
