/*KLASSISCH-V1: zweiter Look (Einstellungen → Aussehen → Look), angelehnt an die alte LBRY-App. Diese Datei kommt nur, wenn er gewählt ist.
  Die Seiten selbst bleiben, wie sie sind: Baum und Auswahlfelder bedienen die vorhandenen Knöpfe, die Leisten darunter sind nur ausgeblendet.
  klBau() baut Kopfleiste, Baum und Statuszeile, bevor die Seite erscheint (start/08-bild.js), klStart() verbindet alles, sobald die Skripte da sind*/
(function(){
const D=document,R=D.documentElement,id=i=>D.getElementById(i),q=(s,e)=>(e||D).querySelector(s),qa=(s,e)=>[...(e||D).querySelectorAll(s)],T=t=>window.tr?window.tr(t):t;
const Z={start:'<path d="M4 11l8-7 8 7M6.5 9.500V20h11V9.500"/>',shorts:'<rect x="6.500" y="3" width="11" height="18" rx="2.500"/><path d="M10.500 9.300l4.300 2.700-4.300 2.700z"/>',bib:'<path d="M12 4v11M7.500 10.500L12 15l4.500-4.500M4 16.500V20h16v-3.500"/>',medien:'<rect x="3.500" y="5" width="17" height="14" rx="2"/><circle cx="8.700" cy="10" r="1.600"/><path d="M4.500 18l5.500-5 3 2.700 2.700-2.400 4.300 4"/>',
 feed:'<path d="M4 5h16v11.500H9.500L4 20.500zM8 9.200h8M8 12.400h5"/>',abos:'<path d="M5 12a7 7 0 017 7M5 5.500A13.500 13.500 0 0118.500 19M5.800 18.200h.01"/>',listen:'<path d="M4 6h15M4 12h8M4 18h8M15.500 12.500l4.500 3-4.500 3z"/>',mit:'<circle cx="9" cy="8.500" r="3"/><path d="M3.500 19c.2-3.400 2.200-5 5.500-5s5.300 1.600 5.500 5M15.500 5.800a3 3 0 010 5.400M17 14.300c2.300.5 3.400 2.100 3.500 4.700"/>',
 kanal:'<circle cx="12" cy="8" r="3.600"/><path d="M5 20c.3-4 3-6 7-6s6.700 2 7 6"/>',creator:'<path d="M12 15.500v-11M7.500 9L12 4.500 16.500 9M4 16.500V20h16v-3.500"/>',wallet:'<rect x="3.500" y="6" width="17" height="13" rx="2"/><path d="M15 12.500h5.500M3.500 9.500h17"/>',handel:'<path d="M7.500 20V4.500M4 8l3.500-3.500L11 8M16.500 4v15.500M13 16l3.500 3.500L20 16"/>',
 node:'<rect x="4" y="4.500" width="16" height="6" rx="1.500"/><rect x="4" y="13.500" width="16" height="6" rx="1.500"/><path d="M7.500 7.500h.01M7.500 16.500h.01"/>',netz:'<circle cx="12" cy="5.500" r="2"/><circle cx="5.500" cy="18" r="2"/><circle cx="18.500" cy="18" r="2"/><path d="M11 7.300L6.500 16.200M13 7.300l4.500 8.900M7.500 18h9"/>',
 rad:'<path d="M12 5.300L10.400 2.700 9 3.200 9.300 6.100 7.300 7.300 4.600 6.100 3.700 7.300 5.500 9.700 5.100 12 2.700 13.300 2.700 13.300 3.200 14.900 6.100 14.700 7.300 16.700 6.100 19.400 7.300 20.300 9.700 18.500 12 18.900 13.300 21.300 14.800 20.800 14.700 17.900 16.700 16.700 19.400 17.900 20.300 16.700 18.500 14.300 18.900 12 21.300 10.700 20.800 9.200 17.900 9.300 16.700 7.300 17.900 4.600 16.700 3.700 14.300 5.500z"/><circle cx="12" cy="12" r="2.700"/>',
 lupe:'<circle cx="10.500" cy="10.500" r="6"/><path d="M15 15l5 5"/>',ordner:'<path d="M3.500 6.500h6l2 2.500h9v9.500h-17z"/>',zurueck:'<path d="M12.500 5.500L6 12l6.500 6.500M6.500 12H19"/>',vor:'<path d="M11.500 5.500L18 12l-6.500 6.500M17.500 12H5"/>',menue:'<path d="M4 7h16M4 12h16M4 17h16"/>',filter:'<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>'};
const ic=(n,g)=>'<svg class="kli" viewBox="0 0 24 24" width="'+(g||20)+'" height="'+(g||20)+'" aria-hidden="true">'+Z[n]+'</svg>';
const mk=(t,c,h)=>{const e=D.createElement(t);if(c)e.className=c;if(h!==undefined)e.innerHTML=h;if(t==='button')e.type='button';return e};
/*Schlüssel, Name, Zeichen. „unten“: steht in schmalen Fenstern schon in der unteren Leiste*/
const B=[['abos','Start','start',1],['shorts','Shorts','shorts',1],['videos','Bibliothek','bib',1],['medien','Medien','medien',1],['feed','Feed','feed',1],['subs','Abos','abos'],['lists','Listen','listen'],['mitmachen','Mitmachen','mit'],0,
 ['kanal','Mein Kanal','kanal'],['upload','Creator','creator'],['wallet','Wallet','wallet'],['handel','Handel','handel'],0,['node','Node','node'],['netz','Netzwerk','netz'],['settings','Einstellungen','rad']];
const seite=()=>D.body.dataset.tab,sek=t=>q('section[data-tab="'+t+'"]'),breit=()=>R.classList.contains('docked');
const bereich=()=>{const t=seite();return t==='wallet'&&sek('wallet').dataset.wg==='trade'?'handel':{pc:'medien',speicher:'node',traffic:'node',blobs:'node'}[t]||t};
/*Knöpfe einer Leiste als Liste. Zahlen stehen in <small>*/
const an=b=>b.classList.contains('on')||b.dataset.on==='1',sicht=b=>!b.hidden&&b.style.display!=='none';
const name=b=>{const k=b.cloneNode(true);k.querySelectorAll('small,svg').forEach(x=>x.remove());return k.textContent.trim()};
function knoepfe(l){if(typeof l==='string')l=q(l);return l?[...l.children].filter(b=>(b.tagName==='BUTTON'||b.classList.contains('tc'))&&sicht(b)&&name(b)).map(b=>({t:name(b),z:(q('small',b)||{}).textContent||'',an:an(b),tun:()=>b.click()})):[]}
/*Startseite: Sortierung, Abos und Weiterschauen in einer Liste*/
function startListe(){const m=knoepfe('#feedmode'),o=knoepfe('#discord'),disc=m.length>1&&m.some(x=>x.an)?an(q('#feedmode [data-m=disc]')):true;
 return o.map(x=>({t:x.t,an:disc&&x.an,tun:()=>{if(!disc)q('#feedmode [data-m=disc]').click();x.tun()}})).concat(qa('#feedmode .fc').filter(b=>b.dataset.m!=='disc'&&sicht(b)).map(b=>({t:name(b),an:an(b),tun:()=>b.click()})))}
const UNTER={abos:startListe,shorts:()=>knoepfe('#shtop'),videos:()=>knoepfe('#libtabs'),medien:()=>knoepfe(seite()==='pc'?'#ak_pc':'#ak_md'),feed:()=>knoepfe('#fd_mode'),wallet:()=>q('#ntb_wal')&&!id('ntb_wal').hidden?knoepfe('#ntb_wal').filter(x=>x.t!==T('Handel')&&x.t!=='Handel'):[],handel:()=>knoepfe('#kd_mt'),node:()=>knoepfe('#ntb_'+seite()),netz:()=>knoepfe('#ntb_netz')};
/*Leisten, deren Auswahl in die Zeile mit der Überschrift kommt. Alle anderen aus DORT bleiben an ihrer Stelle*/
const KOPF={medien:['#mdmode','#mdord'],pc:['#pcmode','#pcflt','#pcord'],blobs:['#bltabs'],netz:['#br_tabs'],suchen:['#cmode']},DORT=['#ci_t','.fchips.pv','#ptabs'];
const WEG=['#feedmode','#discord','#shtop','#libtabs','#ak_md','#ak_pc','#fd_mode','#ntb_wal','#kd_mt','#ntb_node','#ntb_speicher','#ntb_traffic','#ntb_blobs','#ntb_netz'];
/*Auswahlfeld für eine Leiste*/
const FELD=new WeakMap();
function feld(schl,liste,titel){let w=FELD.get(schl);if(!w){w=mk('label','klsel');const s=mk('select');s.setAttribute('aria-label',titel||T('Auswahl'));w.append(s);w.klL=[];s.onchange=()=>{const x=w.klL[s.selectedIndex];if(x)x.tun()};FELD.set(schl,w)}
 const s=w.firstChild,k=liste.map(x=>x.t+(x.z?' ('+x.z+')':'')).join('\n');w.klL=liste;
 if(w.klK!==k){w.klK=k;s.textContent='';liste.forEach(x=>{const o=mk('option');o.textContent=x.t+(x.z?' ('+x.z+')':'');s.append(o)})}
 const i=liste.findIndex(x=>x.an);if(s.selectedIndex!==i)s.selectedIndex=i;w.hidden=liste.length<2||i<0;return w}
/*---- Kopfleiste ----*/
function zu(){if(!breit()&&window.sideClose)sideClose()}
function geh(k){if(k==='handel'){showTab('wallet');if(window.walSet)walSet('trade')}else{const o=q('#side .sl [data-go="'+k+'"]');if(o)o.click();else showTab(k)}scrollTo(0,0);zu();gleich()}
function kopf(){const h=mk('header');h.id='klb';
 h.innerHTML='<div class="klm0"><button type="button" class="kllg" title="'+T('LBC-Preis')+'" aria-label="'+T('LBC-Preis anzeigen')+'"><img src="/logo.png" alt="" width="34" height="34"></button></div><button type="button" class="klt klh1" data-a="zurueck" aria-label="'+T('Zurück')+'">'+ic('zurueck',22)+'</button><button type="button" class="klt klh1" data-a="vor" aria-label="'+T('Vor')+'">'+ic('vor',22)+'</button>'
 +'<form id="klf" role="search"><span>'+ic('lupe')+'</span><input id="klq" type="text" enterkeyhint="search" autocomplete="off" autocapitalize="none" spellcheck="false" aria-label="'+T('Suchen')+'" placeholder="'+T(innerWidth<760?'Suchen oder lbry://':'Suchen oder lbry://-Adresse eingeben')+'"></form>'
 +'<button type="button" id="klw" class="klh1" translate="no" title="'+T('Wallet')+'" hidden></button><button type="button" id="klp" class="klh1">'+ic('creator',18)+'<span>'+T('Veröffentlichen')+'</span></button><div class="klx"></div>'
 +'<button type="button" class="klt klh1" data-g="videos" title="'+T('Bibliothek')+'" aria-label="'+T('Bibliothek')+'">'+ic('ordner',22)+'</button><button type="button" class="klt klh1" data-g="settings" title="'+T('Einstellungen')+'" aria-label="'+T('Einstellungen')+'">'+ic('rad',22)+'</button><button type="button" class="klt klm" aria-label="'+T('Alle Bereiche')+'" aria-expanded="false">'+ic('menue',25)+'</button>';
 {const e=id('who');if(e)q('.klm0',h).append(e)}['bell','top_lg'].forEach(i=>{const e=id(i);if(e)q('.klx',h).append(e)});
 h.addEventListener('click',e=>{const b=e.target.closest('button');if(!b||!h.contains(b))return;
  if(b.dataset.a)b.dataset.a==='vor'?history.forward():history.back();else if(b.dataset.g)geh(b.dataset.g);else if(b.classList.contains('kllg'))priceToast();else if(b.id==='klw')geh('wallet');else if(b.id==='klp'){if(window.crUp)crUp();else showTab('upload');scrollTo(0,0);zu()}
  else if(b.classList.contains('klm'))id('side').classList.contains('on')?sideClose():sideOpen()});
 q('#klf',h).onsubmit=e=>{e.preventDefault();const v=id('klq').value.trim();if(!v)return;id('klq').blur();doSearch(v);zu()};
 D.body.append(h)}
/*---- Baum in der Seitenleiste, in schmalen Fenstern die Seite „Alle Bereiche“ ----*/
function baum(){const s=id('side'),n=mk('nav');n.id='klbaum';n.setAttribute('aria-label',T('Bereiche'));n.append(mk('h1',null,T('Alle Bereiche')));
 /*In schmalen Fenstern ist oben kein Platz für den Namen: Kanal, Wallet und Abmelden gibt es hier*/{const b=mk('button','klich','<span></span>');b.setAttribute('aria-label',T('Kanal wechseln'));b.onclick=e=>{e.stopPropagation();chMenu()};n.append(b)}
 B.forEach(b=>{if(!b){n.append(mk('hr'));return}const e=mk('button',b[3]?'unten':'',ic(b[2])+'<span></span><small></small>');q('span',e).textContent=T(b[1]);e.dataset.k=b[0];e.onclick=()=>geh(b[0]);n.append(e)});
 s.insertBefore(n,q('.sl',s));const f=q('.sf',s),sw=id('top_sw');if(f&&sw)f.prepend(sw)}
function status(){const f=mk('footer');f.id='kls';f.innerHTML='<span class="klnd"><i></i><b></b></span><span id="kls_k"></span><span id="kls_m"></span><span id="kls_s"></span><span id="kls_l"></span>';D.body.append(f)}
/*---- Zeile mit Überschrift und Auswahlfeldern je Seite ----*/
const ZEILE={};
function zeile(t){let z=ZEILE[t];if(!z){z=ZEILE[t]=mk('div','klz','<h1></h1><span class="kld"></span><div class="klr"></div>');delete z.dataset.cpc}if(sek(t).firstElementChild!==z){sek(t).prepend(z);delete z.dataset.cpc}return z}
const TITEL={videos:'Bibliothek',wallet:'Wallet',upload:'Creator',settings:'Einstellungen',suchen:''},OHNE=['node','kanal','shorts','subs','mitmachen','tab'];
function kopfzeile(t,u){const ber=bereich(),akt=u.find(x=>x.an);if(OHNE.includes(t)&&!u.length)return;const z=zeile(t),r=q('.klr',z),h=q('h1',z);
 let ti=ber==='handel'||!(t in TITEL)?(akt?akt.t:''):T(TITEL[t]);if(t==='wallet'&&ber!=='handel'&&akt&&u.indexOf(akt)>0)ti=akt.t;if(OHNE.includes(t))ti='';if(t==='suchen')ti=(id('chead')||{}).textContent||'';if(t==='settings'&&sek(t).dataset.set)ti='';
 if(h.textContent!==ti)h.textContent=ti;h.hidden=!ti;const w=[];
 if(u.length>1){const f=feld(ZEILE[t],u,T('Bereich'));f.classList.add('haupt');w.push(f)}
 (KOPF[t]||[]).forEach(s=>{const l=q(s);if(!l)return;l.classList.add('klweg');schau(l);const k=knoepfe(l);if(k.length>1&&sicht(l))w.push(feld(l,k))});
 if(t==='abos'){const disc=!akt||u.indexOf(akt)<4,th=qa('#trk .tc');
  if(disc){const on=th.filter(an);w.push(feld(id('trk'),[{t:T('Alle Themen'),an:!on.length,tun:()=>th.filter(an).forEach(x=>x.click())}].concat(th.map(x=>({t:x.textContent,an:on[0]===x,tun:()=>{th.filter(y=>an(y)&&y!==x).forEach(y=>y.click());if(!an(x))x.click()}}))),T('Thema')));schau(id('trk'));
   let b=z.klF;if(!b){b=z.klF=mk('button','klfi',ic('filter',18)+'<span></span>');b.onclick=()=>id('fbtn').click();schau(id('fbtn'))}const c=(id('fcnt')||{}).textContent||'';q('span',b).textContent=T('Filter')+(c?' '+c:'');w.push(b)}
  const v=q('#discord .vsw')||z.klV;if(v){z.klV=v;w.push(v)}}
 if(t==='feed'){const f=q('.fdtop');if(f)w.push(f)}
 const d=q('.kld',z);if(t==='videos'){const x=qa('#libst span').slice(0,2).map(e=>e.textContent.trim()).join(', ');if(d.textContent!==x)d.textContent=x}
 if(w.length!==r.children.length||w.some((x,i)=>r.children[i]!==x))r.replaceChildren(...w);
 z.classList.toggle('mitwahl',w.length>0);z.classList.toggle('leer',!ti&&!w.some(x=>!x.classList.contains('haupt')))}
/*Wallet am PC in zwei Spalten: links Guthaben und Verlauf, rechts Senden und Empfangen. In schmalen Fenstern gelten die Spalten nicht (display:contents)*/
function spalten(){const l=mk('div','kls1'),r=mk('div','kls2'),w=mk('div','klsp'),a=id('whave');if(!a||q('.klsp'))return;a.before(w);w.append(l,r);[['whave','whist','wsup'],['wsend','wrecv','wadr']].forEach((x,i)=>x.forEach(k=>{const e=id(k);if(e)(i?r:l).append(e)}))}
/*Feed: Zeile „Was gibt es Neues?“ über der Liste, sie öffnet das vorhandene Fenster zum Schreiben*/
function schreiben(){const p=id('fd_plus'),l=id('fd_list');if(!p||!l||q('.klneu'))return;const b=mk('button','klneu','<span></span><i></i><b></b>');q('i',b).textContent=T('Was gibt es Neues?');q('b',b).textContent=T('Posten');b.onclick=()=>p.click();id('fd_new').before(b);
 const m=()=>{b.hidden=p.style.visibility==='hidden'};m();new MutationObserver(m).observe(p,{attributes:true,attributeFilter:['style']})}
/*---- Alles auf den Stand der Seite bringen ----*/
const LB=new MutationObserver(()=>gleich()),GES=new WeakSet();
function schau(l){if(l&&!GES.has(l)){GES.add(l);LB.observe(l,{subtree:true,childList:true,characterData:true,attributes:true,attributeFilter:['class','hidden','data-on']})}}
let an1=0;function gleich(){if(!an1)an1=setTimeout(()=>{an1=0;stand()},0)}
let an2=0;function spaeter(){if(!an2)an2=setTimeout(()=>{an2=0;stand()},150)}
function stand(){const t=seite(),ber=bereich(),n=id('klbaum');if(!n||!t||!sek(t))return;
 WEG.concat(DORT).forEach(s=>qa(s).forEach(l=>{schau(l);if(!l.classList.contains('klweg'))l.classList.add('klweg')}));
 const u=(UNTER[ber]?UNTER[ber]():[]);
 {const b=q('.klich',n),name=id('whoami')?id('whoami').textContent:'';if(b&&b._n!==name){b._n=name;b.textContent='';const c=window.activeCh&&activeCh();b.append(avatar(name,'av',c&&c.claim_id),mk('span',null,''),mk('i',null,'▾'));q('span',b).textContent=name}}
 qa('button[data-k]',n).forEach(b=>{const on=b.dataset.k===ber;if(b.classList.contains('on')!==on)b.classList.toggle('on',on)});
 const k=ber+'|'+u.map(x=>x.t+':'+x.z+':'+(x.an?1:0)).join('|');
 if(n.klK!==k){n.klK=k;const a=q('.klu',n);if(a)a.remove();const o=q('button.on',n);if(o&&u.length>1){const d=mk('div','klu');u.forEach((x,i)=>{const b=mk('button',x.an?'an':'');b.append(x.t.replace(/^blobs$/,'Blobs'));if(x.z){const z=mk('small');z.textContent=x.z;b.append(z)}b.onclick=()=>{const y=(UNTER[bereich()]||(()=>[]))()[i];if(y)y.tun();zu();gleich()};d.append(b)});o.after(d)}}
 kopfzeile(t,u);
 if(t==='feed'){const e=q('.klneu span'),v=(id('whoami').textContent.trim()[0]||'?').toUpperCase();if(e&&e.textContent!==v)e.textContent=v}
 DORT.forEach(s=>qa(s).forEach(l=>{const L=knoepfe(l);if(!L.length)return;const f=feld(l,L);f.classList.add('dort');if(f.nextElementSibling!==l)l.before(f);f.hidden=!sicht(l)||L.length<2}));
 const kq=id('klq');if(t==='suchen'&&id('rq')&&D.activeElement!==kq&&kq.value!==id('rq').value)kq.value=id('rq').value}
/*---- Statuszeile, Zahlen im Baum und Guthaben ----*/
const gr=b=>{const u=['B','KB','MB','GB','TB'];let i=0;while(b>=1000&&i<4){b/=1024;i++}return[(!i||b>=100?String(Math.round(b)):b.toFixed(1).replace(/\.0$/,'')).replace('.',DEC),u[i]]};
const kz=(e,v)=>{e=id(e);if(e&&e.textContent!==v)e.textContent=v};
function zahlen(s){if(!s)return;const f=id('kls'),l=q('.klnd',f),on=window.NODEON!==false;l.className='klnd'+(on?s.dht_running&&s.dht_contacts?' ok':' wa':'');const nt=T(on?'Node läuft':'Node ist aus');if(q('b',l).textContent!==nt)q('b',l).textContent=nt;
 kz('kls_k',s.dht_contacts!=null?nf(s.dht_contacts)+' '+T('Kontakte'):'');{const a=gr(s.used_bytes||0),l=gr(s.limit_bytes||0);kz('kls_s',s.used_bytes==null?'':T('{x} belegt').replace('{x}',(s.limit_bytes?(a[1]===l[1]?a[0]:a.join(' '))+' '+T('von')+' '+l.join(' '):a.join(' '))))}
 const j=(s.jobs||[]).filter(x=>x.running);kz('kls_l',j.length?j.length+' '+T(j.length===1?'Download':'Downloads'):'')}
async function speicher(){if(D.hidden||!breit())return;try{const j=await (await fetch('/api/resources')).json();if(j.ok&&j.rss)kz('kls_m',fmt(j.rss).replace(/[.,]\d+(?= )/,'')+' '+T('Arbeitsspeicher').replace('Memory','memory'))}catch(e){}}
function zahl(k,v){const e=q('#klbaum [data-k="'+k+'"] small');if(e&&e.textContent!==String(v||''))e.textContent=v||''}
function guthaben(v){const b=id('klw');if(b){b.hidden=!v;b.textContent=v||''}zahl('wallet',breit()?'':v||'')}
/*vor dem ersten Bild*/
window.klBau=()=>{kopf();baum();status();try{guthaben(localStorage.getItem('kl_g')||'')}catch(e){}stand()};
/*wenn alle Skripte da sind*/
D.addEventListener('DOMContentLoaded',()=>{if(!id('klb'))klBau();
 const m=q('main');new MutationObserver(spaeter).observe(m,{childList:true,subtree:true});
 new MutationObserver(()=>{stand();const s=id('side').classList.contains('on')&&!breit();q('#klb .klm').setAttribute('aria-expanded',s)}).observe(D.body,{attributes:true,attributeFilter:['data-tab']});
 ['wallet','settings'].forEach(t=>new MutationObserver(gleich).observe(sek(t),{attributes:true,attributeFilter:['data-wg','data-wb','data-set']}));
 new MutationObserver(gleich).observe(R,{attributes:true,attributeFilter:['class']});
 /*Das Menü schließt sich nicht von selbst, und am PC bleibt es stehen*/
 window.sideArm=()=>{};['pointerdown','pointermove','keydown','scroll','touchstart'].forEach(ev=>id('side').addEventListener(ev,()=>{try{clearTimeout(sideT)}catch(e){}},{passive:true}));
 try{if(PC){sidePin=true;if(sideWide())sideOpen();else sideAuto=true}}catch(e){}
 const np=window.numPaint;window.numPaint=function(s){const r=np.apply(this,arguments);try{zahlen(s)}catch(e){}return r};
 const farbe=()=>{const c=q('meta[name=theme-color]');if(c&&c.content!=='#155B4A')c.content='#155B4A'};farbe();new MutationObserver(farbe).observe(R,{attributes:true,attributeFilter:['data-theme']});
 /*Guthaben: Die Wallet-Seite zeigt es, die Leiste merkt es sich. Eine eigene Abfrage gibt es dafür nicht*/
 const w=id('wbal');if(w)new MutationObserver(()=>{const e=q('.tile b',w);if(!e)return;const v=parseFloat(e.textContent.replace(/\s/g,''));if(isNaN(v))return;const t=v.toLocaleString(typeof LOC==='string'?LOC:undefined,{maximumFractionDigits:v<10?2:1})+' LBC';guthaben(t);try{localStorage.setItem('kl_g',t)}catch(e){}}).observe(w,{childList:true,subtree:true});
 spalten();schreiben();[['fd_lvl','Gerade live'],['fd_tags','Themen']].forEach(([i,t])=>{const e=id(i);if(e)e.dataset.kl=T(t)});
 {const f=id('set_ff');if(f&&f.options[0])f.options[0].textContent=T('Standard')}
 setTimeout(speicher,2500);setInterval(speicher,20000);stand();setTimeout(stand,600)});
})();
