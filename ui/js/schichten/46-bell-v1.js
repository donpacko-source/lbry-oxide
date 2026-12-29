/*Benachrichtigungen. Gesammelt wird im Node (src/social/notes.rs), alle Browser zeigen dieselbe Liste. Die rote Zahl kommt mit /api/status*/
(function(){
if(GUEST)return;
const b=$('bell');if(!b)return;
/*W: kurze Wörter, die allein stehen und deshalb nicht ins allgemeine Wörterbuch gehören*/
const T=T0,W=(de,en)=>LANG==='de'?de:en,badge=b.querySelector('.bb'),sn=(t,c,k)=>{const e=el(t,c);if(k)e.append(...[].concat(k).filter(x=>x!=null&&x!==''));return e};
const ic=(d,g)=>{const s=el('span','bnic');s.innerHTML='<svg viewBox="0 0 24 24" width="'+(g||20)+'" height="'+(g||20)+'" aria-hidden="true">'+d+'</svg>';return s};
const I={rad:'<path d="M12 5.3L10.4 2.700 9 3.200 9.300 6.100 7.300 7.300 4.600 6.100 3.700 7.300 5.500 9.700 5.100 12 2.700 13.300 3.200 14.900 6.100 14.700 7.300 16.700 6.100 19.400 7.300 20.300 9.700 18.500 12 18.900 13.300 21.300 14.800 20.800 14.700 17.900 16.700 16.700 19.400 17.900 20.300 16.700 18.500 14.300 18.900 12 21.300 10.700 20.800 9.200 17.900 9.300 16.700 7.300 17.900 4.600 16.700 3.700 14.300 5.500z"/><circle cx="12" cy="12" r="2.700"/>',
 zu:'<path d="M6 6l12 12M18 6L6 18"/>',zurueck:'<path d="M12.500 5.500L6 12l6.500 6.500M6.500 12H19"/>',alle:'<path d="M3 12.500l4.500 4.500L17 7M12 16.500l.5.500L21.500 8"/>',ab:'<path d="M7 10l5 5 5-5"/>',
 lbc:'<circle cx="12" cy="12" r="8"/><path d="M12 8v8M8.500 12.500L12 16l3.500-3.500"/>',swap:'<path d="M7.500 20V4.500M4 8l3.500-3.500L11 8M16.500 4v15.500M13 16l3.500 3.500L20 16"/>',alarm:'<path d="M6 16.500V11a6 6 0 0112 0v5.500l1.500 2h-15zM10 21h4"/>',update:'<path d="M12 4v11M7.500 10.500L12 15l4.500-4.500M4 16.500V20h16v-3.500"/>'};
/*Bereiche in der Liste und in der Auswahl: Schlüssel, Name, Arten mit Beschreibung*/
const AREA=[['v','Deine Videos',[['comment','Kommentare und Antworten'],['lbc','LBC bekommen','Trinkgeld, Unterstützung, Verkäufe und Überweisungen']]],
 ['f','Feed',[['reply','Antworten und Erwähnungen'],['like','Likes, Zitate und Weitergaben']]],
 ['a','Abos',[['video','Neue Videos'],['live','Live-Streams']]],
 ['h','Handel',[['swap','Fertige Swaps und Preisalarme']]],
 ['n','Node',[['update','Neue Version']]]];
let J=null,rev=-1,setv=false,more={},busy=false;
const post=(p,o)=>fetch('/api/notes/'+p,{method:'POST',body:JSON.stringify(o)}).then(r=>r.json());
const box=()=>$('bellp');
function paint(n){badge.hidden=!n;badge.textContent=n>99?'99+':String(n)}
/*Stand aus /api/status: [Zahl, Zähler]. Bei offener Liste kommt Neues gleich dazu*/
window.bellStat=s=>{if(!s)return;paint(box()?0:s[0]);if(s[1]!==rev&&box()&&!setv&&rev>=0)load();rev=s[1]};
async function load(look){if(busy)return;busy=true;try{const j=await (await fetch('/api/notes'+(look?'?look=1':''))).json();if(!j.ok)return;J=j;if(!box())return;draw();if(j.new){const k=await post('seen',{n:j.n});if(k.ok){rev=k.rev;paint(0)}}}catch(e){if(box()&&!J)draw()}finally{busy=false}}
/*Zeit: bis zu einer Stunde wie lange her, heute die Uhrzeit, davor das Datum*/
function when(t){const d=new Date(t*1000),n=new Date(),s=(n-d)/1000,en=LANG!=='de',uhr=d.toLocaleTimeString(LOC,{hour:'2-digit',minute:'2-digit'});
 if(s<60)return T('gerade eben');if(s<3600){const m=Math.floor(s/60);return en?m+' min ago':'vor '+m+' min'}
 if(d.toDateString()===n.toDateString())return uhr;const g=new Date(n);g.setDate(n.getDate()-1);if(d.toDateString()===g.toDateString())return (en?'yesterday ':'gestern ')+uhr;
 return d.toLocaleDateString(LOC,Object.assign({day:en?'numeric':'2-digit',month:en?'short':'2-digit'},d.getFullYear()!==n.getFullYear()?{year:'numeric'}:{}))+(d.getFullYear()===n.getFullYear()?' '+uhr:'')}
/*Livestream: „live seit 40 min“ oder „live seit 13:18“, danach „war live, gestern 18:20“*/
function since(x){const s=Date.now()/1000-x.t,m=Math.max(1,Math.floor(s/60));return !x.on?T('war live')+', '+when(x.t):s<3600?(LANG==='de'?'live seit '+m+' min':'live for '+m+' min'):T('live seit')+' '+when(x.t)}
const name=x=>rawEl(cleanName(x.name)||T('anonym'));
const num=v=>(+v||0).toLocaleString(LOC,{maximumFractionDigits:8});
const sum=s=>{const p=String(s).split(' ');return (isNaN(+p[0])?p[0]:num(p[0]))+' '+(p[1]||'')};
const quote=s=>s?W('„','“')+s+W('“','”'):'';
/*Eine Zeile: Bild, Text, Zeit*/
function row(x,pic,l1,l2,l3){const r=sn('button','bnz'+(x.read?'':' neu'));r.type='button';const t=el('time','bnt',when(x.t));t.dateTime=new Date(x.t*1000).toISOString();
 r.append(pic,sn('span','bnm',[sn('span','bn1',l1),l2?sn('span','bn2',[typeof l2==='string'?rawEl(l2):l2]):null,l3?sn('span','bn3',[typeof l3==='string'?rawEl(l3):l3]):null]),t);r.onclick=()=>go(x);return r}
const face=x=>avatar(x.name||'?','bnav',x.ch),sign=k=>{const e=sn('span','bnav rund',[ic(I[k],19)]);return e},mu=s=>el('em',null,' '+s);
const BD={comment:x=>row(x,face(x),[sn('b',null,[name(x)]),mu(x.num?T('antwortet unter'):W('zu','on')),' ',sn('em',null,[rawEl(x.about)])],x.text),
 reply:x=>row(x,face(x),[sn('b',null,[name(x)]),mu(T('hat dir geantwortet'))],x.text),
 mention:x=>row(x,face(x),[sn('b',null,[name(x)]),mu(T('hat dich erwähnt'))],x.text),
 quote:x=>row(x,face(x),[sn('b',null,[name(x)]),mu(T('hat dich zitiert'))],x.text),
 like:many,repost:many,
 lbc:x=>{const n=lbcS(x.num);return x.text==='boost'?row(x,sign('lbc'),[el('b',null,n+' '+W('Unterstützung','support'))],null,x.about):row(x,sign('lbc'),[el('b',null,n+' '+W('bekommen','received'))],null,x.text==='tip'?T('Trinkgeld für')+' '+x.about:x.text==='sale'?T('Verkauf von')+' '+x.about:x.text==='mining'?'Mining':W('Überweisung','Transfer'))},
 swap:x=>row(x,sign('swap'),[el('b',null,T(['Swap fertig','Swap gescheitert','Deine Order wurde angenommen'][x.num]||''))],x.num===2?T('Der Swap läuft, lass Node und KDF an.'):null,sum(x.text)+' '+W('gegen','for')+' '+sum(x.about)),
 alarm:x=>row(x,sign('alarm'),[el('b',null,T('Preisalarm')+' LBC/'+x.name)],null,x.text+', '+W('jetzt','now')+' '+(+x.about).toPrecision(4)),
 update:x=>row(x,sign('update'),[el('b',null,T('Neue Version')+' '+x.name)],null,T('Du hast')+' '+x.text),
 video:film,live:film};
/*Reaktionen auf denselben Beitrag stehen zusammen*/
function many(x){const l=x.all,two=sn('span','bnst',l.slice(0,2).map(face)),n=l.length;
 return row(x,n>1?two:face(x),[sn('b',null,[name(x)]),n>1?mu(W('und ','and ')+(n-1)+' '+(n===2?W('weiterer','other'):W('weitere','others'))):null],(x.k==='like'?(n>1?W('mögen','like'):W('mag','likes')):n>1?W('teilen','shared'):W('teilt','shared'))+' '+quote(x.about))}
function film(x){const r=sn('button','bnv'+(x.read?'':' neu')),p=el('span','bnb'),u=thumbSrc(x.thumb);r.type='button';
 if(u&&localStorage.getItem('thumbs')!=='0'){const i=new Image();i.alt='';i.loading='lazy';i.src=u;i.onerror=()=>i.remove();p.append(i)}else p.append(avatar(x.name||'?','bnav',x.ch));
 if(x.on)p.append(el('s','live','Live'));else if(x.num)p.append(el('s',null,fmtDur(x.num)));
 r.append(p,sn('span','bnm',[sn('span','bn1',[rawEl(x.text||T('Live'))]),sn('span','bn3',[name(x)]),el('time','bn3',x.k==='live'?since(x):when(x.t))]));r.onclick=()=>go(x);return r}
function list(){const out=[],by={};(J.items||[]).forEach(x=>{if(x.k==='like'||x.k==='repost'){const k=x.k+x.to,o=by[k];if(o){o.all.push(x);o.read=o.read&&x.read;return}x=by[k]=Object.assign({},x,{all:[x]})}out.push(x)});return out}
const btn=(i,t,f)=>{const e=sn('button',null,[ic(I[i],22)]);e.type='button';e.title=T(t);e.setAttribute('aria-label',T(t));e.onclick=f;return e};
function draw(){const p=box();if(!p)return;const y=p.scrollTop;p.textContent='';
 const h=sn('div','bnk',setv?[btn('zurueck','Zurück',()=>{setv=false;draw();load()}),el('b',null,T('Was soll erscheinen?'))]:[el('b',null,T('Benachrichtigungen')),btn('alle','Alle gelesen',async()=>{if(!J)return;const j=await post('read',{n:J.n});if(j.ok){J=j;rev=j.rev;draw()}}),btn('rad','Auswählen, was hier erscheint',()=>{setv=true;draw();p.scrollTop=0})]);
 h.append(btn('zu','Schließen',shut));p.append(h);
 if(setv){p.append(choice());return}
 if(!J){p.append(el('div','bnl',T('lade …')));return}
 const all=list();let any=false;
 AREA.forEach(([k,n,arten])=>{const g=arten.map(a=>a[0]),l=all.filter(x=>g.includes(x.g)&&BD[x.k]);if(!l.length)return;any=true;
  const neu=l.filter(x=>!x.read).length,show=more[k]?l.length:Math.max(3,Math.min(neu,6)),rest=l.length-show;
  const s=sn('section','bns',[sn('div','bnh',[el('span',null,T(n)),neu?el('small',null,neu+' '+W('neu','new')):null])]);
  l.slice(0,show).forEach(x=>s.append(BD[x.k](x)));
  if(rest>0){const m=sn('button','bnx',[el('span',null,rest+' '+(k==='a'?rest===1?W('weiteres','more'):W('weitere','more'):W('ältere','older'))),ic(I.ab,16)]);m.type='button';m.onclick=()=>{more[k]=1;draw()};s.append(m)}
  p.append(s)});
 if(!any)p.append(el('div','bnl',T('Noch nichts da. Hier erscheinen Kommentare, Antworten, neue Videos deiner Abos und alles andere, was du über das Zahnrad auswählst.')));
 p.scrollTop=y}
/*Auswahl, was erscheint. Dieselben Schalter stehen unter Einstellungen → Benachrichtigungen*/
function choice(){const w=sn('div','bnw',[el('p',null,T('Abgewähltes erscheint nicht in der Glocke.'))]),off=new Set(J?J.off:[]);
 AREA.forEach(([k,n,arten])=>{if(k==='n'&&!(J&&J.version))return;const s=sn('div','bng',[el('b',null,T(n))]);
  arten.forEach(([a,t,d])=>{const l=el('label'),c=el('input');c.type='checkbox';c.checked=!off.has(a);c.onchange=()=>set(a,c);l.append(c,sn('span',null,[el('span',null,T(t)),d?el('small',null,T(d)):null]));s.append(l)});w.append(s)});return w}
async function set(k,c){const on=c.checked,o={};
 if(k==='update')o.update_hint=on?'1':'0';else{const s=new Set(((J&&J.off)||[]).filter(x=>x!=='update'));on?s.delete(k):s.add(k);o.notes_off=[...s].join(',')}
 try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify(o)})).json();if(!j.ok)throw 0;J=await (await fetch('/api/notes')).json();rev=J.rev}catch(e){c.checked=!on}
 rows();if(k==='update'&&window.newVer)newVer()}
/*Einstellungen*/
function rows(){if(!J)return;AREA.forEach(a=>a[2].forEach(([k])=>{const c=$(k==='update'?'set_new':'nt_'+k);if(c)c.checked=!J.off.includes(k)}))}
AREA.forEach(a=>a[2].forEach(([k])=>{const c=$(k==='update'?'set_new':'nt_'+k);if(c)c.onchange=()=>set(k,c)}));
window.bellRows=async()=>{try{J=await (await fetch('/api/notes')).json();rows()}catch(e){}};
window.bellOff=()=>J?J.off.length:0;
/*Wohin ein Tipp führt*/
async function film1(id){try{const j=await (await fetch('/api/claims?ids='+id)).json();if(j&&j.ok&&j.items&&j.items[0])return window.watch(j.items[0])}catch(e){}rToast(T('Das Video lässt sich gerade nicht öffnen'))}
function go(x){if(!x.read)post('read',{id:x.id}).then(j=>{if(j.ok){J=j;rev=j.rev}}).catch(()=>{});
 const bleibt=['comment','video','update'].includes(x.k);shut(!bleibt);
 if(x.k==='comment'||x.k==='video')film1(x.to);else if(x.k==='lbc'){showTab('wallet');walSet('hist');if(window.loadHist)loadHist()}
 else if(x.k==='swap'||x.k==='alarm'){showTab('wallet');walSet('trade')}else if(x.k==='update')newVerGo();else if(x.k==='live')fdShow({live:x.to});else fdShow({post:x.to})}
/*still: Gleich danach wechselt der Tab, und der trägt sich selbst in den Verlauf ein*/
function shut(still){const p=box();if(p)p.remove();setv=false;more={};b.setAttribute('aria-expanded','false');if(still!==true)navSync()}
window.bellClose=shut;
function open(){const p=el('div');p.id='bellp';p.setAttribute('role','dialog');p.setAttribute('aria-label',T('Benachrichtigungen'));p.onclick=e=>e.stopPropagation();document.body.append(p);b.setAttribute('aria-expanded','true');draw();load(true);navSync()}
b.onclick=e=>{e.stopPropagation();box()?shut():open()};
document.addEventListener('click',()=>{if(box())shut()});document.addEventListener('keydown',e=>{if(e.key==='Escape'&&box())shut()});
/*Bis 0.8.1 führte jeder Browser seine eigene Liste. Übernommen wird, was dort abgewählt war*/
try{const o=JSON.parse(localStorage.getItem('bell:off')||'null');['items','seen','base','off'].forEach(k=>localStorage.removeItem('bell:'+k));
 if(o){const m={comment:'comment',reply:'reply',live:'live',video:'video',like:'like',swap:'swap'},l=Object.keys(m).filter(k=>o[k]);if(l.length)fetch('/api/settings',{method:'POST',body:JSON.stringify({notes_off:l.join(',')})}).catch(()=>{})}}catch(e){}
})();
