/*ZENSUS: wie viele LBRY Oxide es gibt, wer in den letzten 24 Stunden wann da war und was sie zusammen halten. Gezählt wird im Node (census.rs), der Verlauf liegt in census_days.rs*/
(function(){
const s=document.querySelector('section[data-tab=netz]');if(!s||GUEST)return;
const T=T0,L=(de,en)=>LANG==='en'?en:de,DAY=86400,HOUR=3600;
{const e=document.createElement('style');e.textContent=`
#cz_card{border-bottom:0;font-variant-numeric:tabular-nums}.czh{display:flex;justify-content:space-between;align-items:flex-start;gap:14px}.czh h3{font-size:20px;line-height:1.25;font-weight:600;margin:0;letter-spacing:-.01em}.czh .sm{margin-top:4px}
#cz_run{flex:none;display:flex;align-items:center;gap:7px;border:0;background:none;padding:6px 0;color:var(--mut);font-size:13.5px;font-weight:500;white-space:nowrap;box-shadow:none}#cz_run:hover{color:var(--fg)}#cz_run svg{width:14px;height:14px;stroke:currentColor;fill:none;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}#cz_run.run svg{animation:czd 1.1s linear infinite}@keyframes czd{to{transform:rotate(360deg)}}@media(prefers-reduced-motion:reduce){#cz_run.run svg{animation:none}}
.czz{display:flex;gap:18px;margin:14px 0 0}.czz[hidden]{display:none}.czz button{border:0;background:none;box-shadow:none;color:var(--mut);padding:5px 0;font-size:13.5px;font-weight:450}.czz button.on{color:var(--fg)}
#cz_c svg{display:block;width:100%;touch-action:pan-y;overflow:visible}#cz_c text{font-family:inherit;font-size:11px;fill:var(--mut)}
.czl{display:flex;flex-wrap:wrap;gap:4px 18px;color:var(--mut);font-size:13px;margin:9px 0 0}.czl span{display:flex;align-items:center}.czl b{color:var(--fg);font-weight:600;margin-left:6px}.czl i{width:14px;margin-right:7px;border-top:1.5px solid var(--ac)}.czl i.q{border-top:1.5px dotted var(--mut)}
.czt{display:flex;justify-content:space-between;align-items:baseline;gap:12px;margin:30px 0 4px;font-size:15px;font-weight:600}.czt span{font-size:12.5px;font-weight:400;color:var(--mut);text-align:right}
.czo{display:grid;grid-template-columns:52px 1fr 66px;column-gap:10px;align-items:center;min-height:27px;font-size:13px}.czo>:first-child{color:var(--mut)}.czo>:last-child{text-align:right;font-weight:500;white-space:nowrap}.czo.me>:first-child{color:var(--fg);font-weight:600}.czo .w{display:none;color:var(--mut);text-align:right;white-space:nowrap}
.czs{display:flex;justify-content:space-between;align-items:center;height:13px}.czs i{flex:none;width:min(calc((100% - 69px)/24),9px);height:2px;border-radius:1px;background:var(--fg);opacity:.14}.czs i.on{height:13px;background:var(--ac);opacity:.5}.me .czs i.on{opacity:.82}.czs.all{height:26px;align-items:flex-end}.czs.all i{background:var(--ac);opacity:.3}.czs.all i:last-child{opacity:.85}
.czx{position:relative;height:17px;font-size:11px;color:var(--mut)}.czx span{position:absolute;top:1px;transform:translateX(-50%);white-space:nowrap}.czx span:first-child{transform:none}.czx span:last-child{transform:none;right:0}
.czn{color:var(--mut);font-size:12.5px;line-height:1.55;margin:10px 0 0}#cz_more{border:0;background:none;box-shadow:none;padding:8px 0 0;color:var(--ac);font-size:13px}
.czk{display:grid;grid-template-columns:40px 1fr auto;column-gap:10px;align-items:center;height:37px;font-size:13.5px;position:relative;border-bottom:1px solid var(--bd)}.czk.s{grid-template-columns:1fr auto}.czk>.m{color:var(--mut);font-size:13px}.czk>:last-child{font-weight:550}.czk::after{content:"";position:absolute;left:0;bottom:-1px;height:1.5px;width:var(--w,0);background:var(--ac);opacity:.85}
.czf{margin-top:26px}.czf .sr{border-top:1px solid var(--bd)}
@media(min-width:900px){.czo{grid-template-columns:64px 1fr 92px 124px 72px;column-gap:16px}.czo .w{display:block}}`;document.head.appendChild(e)}
const c=el('div','card');c.id='cz_card';c.dataset.ngc='cz';s.appendChild(c);
const h=el('div','czh'),ht=el('div'),h3=el('h3'),hs=el('div','sm mut'),run=el('button'),msg=el('div','sm mut'),zz=el('div','czz'),box=el('div'),leg=el('div','czl'),rows=el('div');
run.id='cz_run';run.type='button';box.id='cz_c';msg.style.marginTop='10px';msg.setAttribute('role','status');ht.style.minWidth='0';ht.append(h3,hs);h.append(ht,run);c.append(h,msg,zz,box,leg,rows);
const RI='<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 12a8 8 0 1 1-2.6-5.9M20 4v4.4h-4.4"/></svg>';
let J=null,H={week:[],days:[]},R='30',timer=0,sg='',full=false;try{R=localStorage.getItem('czr')||'30'}catch(e){}
const svg=(t,a,p,x)=>{const e=document.createElementNS('http://www.w3.org/2000/svg',t);for(const k in a)e.setAttribute(k,a[k]);if(x!==undefined)e.textContent=x;if(p)p.appendChild(e);return e};
const day=(t,o)=>new Date(t*1000).toLocaleDateString(LOC,o||{day:'numeric',month:'short'});
const pct=v=>v.toLocaleString(LOC,v>=10?{maximumFractionDigits:0}:{maximumSignificantDigits:2})+' %';
/*Hochgerechnete Zahlen: „rund“ und zwei Stellen, die zählen*/
const about=n=>J.about&&n>0?L('rund ','around ')+Number(n.toPrecision(2)).toLocaleString(LOC):nf(n);
const ago=t=>{const m=Math.max(0,Math.round((Date.now()/1000-t)/60));if(m<2)return L('Gerade gezählt','Counted just now');const n=m<90?m:m<2880?Math.round(m/60):Math.round(m/1440),u=m<90?['Minuten','minutes']:m<2880?['Stunden','hours']:['Tagen','days'];return L('Vor '+n+' '+u[0]+' gezählt','Counted '+n+' '+u[1]+' ago')};

/*Überschrift: verglichen wird mit der Zählung vor einer Woche, sonst mit der ältesten, die wenigstens zwei Tage her ist*/
function head(){if(!J||!J.v)return[T('Noch nicht gezählt'),T(DROID?'Tippe auf „Neu zählen“, dann fragt die App im LBRY-Netz nach.':'Dein Node zählt alle sechs Stunden von selbst, zum ersten Mal kurz nach dem Start. Mit „Neu zählen“ geht es sofort.')];
 const n=J.seen,b=p=>J.at-p[0],near=H.days.filter(p=>b(p)>=6*DAY&&b(p)<=9*DAY).sort((x,y)=>Math.abs(b(x)-7*DAY)-Math.abs(b(y)-7*DAY))[0],old=near||H.days.find(p=>b(p)>=2*DAY&&b(p)<6*DAY);
 if(!old)return[L(nf(n)+' LBRY Oxide im Netz',nf(n)+' LBRY Oxide in the network'),J.on===n?L('Alle sind gerade an','All of them are on right now'):!J.on?L('Davon ist gerade keiner an','None of them is on right now'):L(nf(J.on)+' davon '+(J.on===1?'ist':'sind')+' gerade an',nf(J.on)+' of them '+(J.on===1?'is':'are')+' on right now')];
 const m=old[1],d=Math.round(b(old)/DAY),w=near?L('vor einer Woche','a week ago'):L('vor '+d+' Tagen',d+' days ago');
 return[T(n>m?'Das Netz wächst':n<m?'Das Netz ist kleiner geworden':'Das Netz ist stabil'),n===m?L(nf(n)+' LBRY Oxide, so viele wie '+w,nf(n)+' LBRY Oxide, as many as '+w):L(nf(n)+' LBRY Oxide, '+w+' '+(m===1?'war es ':'waren es ')+nf(m),nf(n)+' LBRY Oxide, '+w+' there '+(m===1?'was ':'were ')+nf(m))]}

/*Die Kurve: durchgezogen, wer in 24 Stunden da war, gepunktet, wer gerade an ist*/
function legend(p,when){leg.textContent='';if(!p)return;const one=(q,t,v)=>{const x=el('span');x.append(el('i',q),t);if(when!==undefined)x.appendChild(el('b',null,nf(v)));leg.appendChild(x)};one('',T('in 24 Stunden gesehen'),p[1]);one('q',T('gerade an'),p[2]);if(when){const x=el('span',null,when);x.style.marginLeft='auto';leg.appendChild(x)}}
function curve(){box.textContent='';const now=Date.now()/1000,P=R==='7'?H.week:R==='30'?H.days.filter(p=>p[0]>now-30*DAY):H.days;zz.hidden=Math.max(H.days.length,H.week.length)<2;
 if(P.length<2)return legend(P[0]||J&&J.v&&[J.at,J.seen,J.on],'');
 const W=Math.max(280,box.clientWidth||340),Hh=W>620?168:132,o=12,u=22,t0=P[0][0],t1=P[P.length-1][0],e=P[P.length-1],mx=Math.max(...P.map(p=>p[1]),1),r=12+7.5*nf(Math.max(e[1],e[2])).length,X=t=>1+(W-1-r)*(t-t0)/Math.max(1,t1-t0),Y=v=>Hh-u-(Hh-u-o)*v/mx;
 const line=k=>{let d='M'+X(t0).toFixed(1)+' '+Y(P[0][k]).toFixed(1);for(let i=1;i<P.length;i++){const a=X(P[i-1][0]),b=X(P[i][0]),m=((a+b)/2).toFixed(1);d+='C'+m+' '+Y(P[i-1][k]).toFixed(1)+' '+m+' '+Y(P[i][k]).toFixed(1)+' '+b.toFixed(1)+' '+Y(P[i][k]).toFixed(1)}return d};
 const g=svg('svg',{viewBox:`0 0 ${W} ${Hh}`,height:Hh,role:'img','aria-label':T('Verlauf')+': '+P[0][1]+' → '+e[1]},box);g.style.marginTop='8px';
 svg('line',{x1:0,x2:X(t1),y1:Y(0),y2:Y(0),stroke:'var(--fg)','stroke-opacity':.12},g);svg('path',{d:line(2),fill:'none',stroke:'var(--mut)','stroke-width':1.3,'stroke-dasharray':'.1 4','stroke-linecap':'round'},g);svg('path',{d:line(1),fill:'none',stroke:'var(--ac)','stroke-width':1.6,'stroke-linecap':'round'},g);
 /*Am Ende stehen beide Werte, außer sie sind gleich*/
 const ya=Y(e[1])+4,yb=Math.max(Y(e[2])+4,ya+13);svg('text',{x:X(t1)+7,y:ya,style:'fill:var(--fg);font-size:12px;font-weight:600'},g,nf(e[1]));if(e[2]!==e[1])svg('text',{x:X(t1)+7,y:yb,style:'font-size:12px'},g,nf(e[2]));
 const lab=R==='all'&&t1-t0>300*DAY?{month:'short',year:'numeric'}:undefined,today=new Date(t1*1000).toDateString()===new Date().toDateString(),n=W>620?5:3;
 for(let i=0;i<=n;i++){const t=t0+(t1-t0)*i/n;svg('text',{x:i===n?W:X(t),y:Hh-5,'text-anchor':i===0?'start':i===n?'end':'middle'},g,i===n&&today?T('heute'):day(t,lab))}
 const ln=svg('line',{y1:o-4,y2:Hh-u,stroke:'var(--fg)','stroke-opacity':0},g),d1=svg('circle',{r:2.9,fill:'var(--ac)'},g),d2=svg('circle',{r:2.2,fill:'var(--mut)'},g);
 const at=(i,user)=>{const p=P[i],x=X(p[0]);d1.setAttribute('cx',x);d1.setAttribute('cy',Y(p[1]));d2.setAttribute('cx',x);d2.setAttribute('cy',Y(p[2]));ln.setAttribute('x1',x);ln.setAttribute('x2',x);ln.setAttribute('stroke-opacity',user?.22:0);legend(p,user?R==='7'?new Date(p[0]*1000).toLocaleString(LOC,{weekday:'short',hour:'2-digit',minute:'2-digit'}):day(p[0],{day:'numeric',month:'long'}):undefined)};
 at(P.length-1);const mv=ev=>{const q=g.getBoundingClientRect(),x=(ev.clientX-q.left)/q.width*W;let b=0;P.forEach((p,i)=>{if(Math.abs(X(p[0])-x)<Math.abs(X(P[b][0])-x))b=i});at(b,1)};
 g.addEventListener('pointerdown',mv);g.addEventListener('pointermove',mv);g.addEventListener('pointerleave',()=>at(P.length-1))}

const title=(t,sub)=>{const h=el('div','czt',T(t));h.appendChild(el('span',null,sub));rows.appendChild(h)};
const note=t=>rows.appendChild(el('p','czn',t));
const HOW={o:'Offen',d:'Direkt',s:'Still'},ALLOFF='0'.repeat(24);
const up=x=>{const d=Math.floor(x/DAY),o=Math.round(x/HOUR);return d>=2?L('seit '+d+' Tagen','for '+d+' days'):o>=2?L('seit '+o+' Stunden','for '+o+' hours'):L('seit '+Math.max(1,Math.round(x/60))+' Minuten','for '+Math.max(1,Math.round(x/60))+' minutes')};
/*Beginn der Stunde Nummer i von 24, die letzte ist die laufende*/
const hourAt=i=>new Date((Math.floor(J.at/HOUR)-23+i)*HOUR*1000),clock=i=>LANG==='en'?hourAt(i).toLocaleTimeString(LOC,{hour:'numeric'}).replace(/^\d+$/,'$&:00'):hourAt(i).getHours()+' Uhr';

/*Wer war wann da: je Node ein Strich für jede der letzten 24 Stunden*/
/*Wer sich nur gemeldet hat, steht nicht einzeln da*/
const quiet=more=>{const n=J.mute;if(n)note(L((n===1?more?'1 weiterer hat':'1 Node hat':nf(n)+(more?' weitere haben':' Nodes haben'))+' sich gemeldet, '+(n===1?'antwortet':'antworten')+' aber nicht. Ältere Versionen nennen ihre Stunden nicht.',(n===1?more?'1 more has announced itself but does':'1 node has announced itself but does':nf(n)+(more?' more':' nodes')+' have announced themselves but do')+' not answer. Older versions do not report their hours.'))};
function nodes(){const A=J.hours,mx=Math.max(1,...A),known=J.seen-(J.mute||0),l=full?J.list:J.list.slice(0,24);title('Nodes',T('die letzten 24 Stunden'));if(!l.length)return quiet();
 {const r=el('div','czo'),s=el('div','czs all');s.setAttribute('role','img');s.setAttribute('aria-label',A.map((v,i)=>clock(i)+': '+v).join(', '));A.forEach(v=>{const i=el('i');i.style.height=Math.max(1.5,26*v/mx)+'px';s.appendChild(i)});r.append(el('span',null,T('Alle')),s,el('span','w'),el('span','w'),el('span',null,nf(J.on)+' '+T('an')));rows.appendChild(r);
  const x=el('div','czo'),t=el('div','czx');[0,6,12,18].forEach(i=>{const q=el('span',null,LANG==='en'||!i?clock(i):String(hourAt(i).getHours()));q.style.left=(100*i/24)+'%';t.appendChild(q)});t.appendChild(el('span',null,Date.now()/1000-J.at<HOUR?T('jetzt'):LANG==='en'?clock(23):String(hourAt(23).getHours())));x.append(el('span'),t,el('span','w'),el('span','w'),el('span'));x.style.minHeight='20px';rows.appendChild(x)}
 l.forEach(x=>{const r=el('div','czo'+(x.me?' me':'')),s=el('div','czs'),h=x.h||ALLOFF,n=h.split('1').length-1;for(const q of h)s.appendChild(el('i',q==='1'?'on':''));s.setAttribute('role','img');s.setAttribute('aria-label',L(n+' von 24 Stunden an','on for '+n+' of 24 hours'));
  r.append(el('span',null,T(x.me?'Du':HOW[x.how])),s,el('span','w',x.up===undefined?'':nf(x.videos)+' '+T(x.videos===1?'Video':'Videos')),el('span','w',x.up===undefined?'':up(x.up)),el('span',null,x.up===undefined?'–':npSz(x.bytes)));rows.appendChild(r)});
 if(J.list.length>l.length){const b=el('button',null,known>J.list.length?L('Die '+nf(J.list.length)+' größten zeigen','Show the '+nf(J.list.length)+' largest'):L('Alle '+nf(J.list.length)+' zeigen','Show all '+nf(J.list.length)));b.type='button';b.id='cz_more';b.onclick=()=>{full=true;body()};rows.appendChild(b)}
 else if(known>J.list.length)note(L('Gezeigt sind die '+nf(J.list.length)+' größten von '+nf(known)+'.','These are the '+nf(J.list.length)+' largest of '+nf(known)+'.'));
 quiet(1);
 const lo=Math.min(...A),av=Math.round(A.reduce((a,b)=>a+b,0)/24);
 note(T('Ein Strich ist eine Stunde.')+' '+(lo===Math.max(...A)?L('Es '+(lo===1?'war':'waren')+' durchgehend '+nf(lo)+' an.',nf(lo)+(lo===1?' was':' were')+' on all the time.'):av===lo?L('Meist '+(av===1?'war 1':'waren '+nf(av)+' zugleich')+' an.','Mostly '+nf(av)+(av===1?' was':' were')+' on.'):L('Im Schnitt waren '+nf(av)+' zugleich an, am wenigsten '+nf(lo)+' gegen '+clock(A.indexOf(lo))+'.','On average '+nf(av)+' were on at the same time, the fewest '+nf(lo)+' around '+clock(A.indexOf(lo))+'.')));
 note(T('Offen: von außen erreichbar. Direkt: Der Router ist zu, andere LBRY Oxide kommen trotzdem durch. Still: hat sich gemeldet, antwortet aber nicht.'))}

function body(){rows.textContent='';if(!J||!J.v)return own();nodes();const C=J.copies,n=C.one+C.two+C.three+C.more;
 /*Mit nur einem Node gibt es nichts zu vergleichen*/
 if(n&&C.nodes>1){title('Kopien',T('wie viele Nodes ein Video haben'));const top=Math.max(C.one,C.two,C.three,C.more);[[C.one,'1×'],[C.two,'2×'],[C.three,'3×'],[C.more,'4× +']].forEach(([v,t])=>{const k=el('div','czk'),q=J.about?Math.round(J.videos*v/n):v;k.style.setProperty('--w',100*v/top+'%');k.append(el('span',null,t),el('span','m',about(q)+' '+T(q===1?'Video':'Videos')),el('span',null,pct(100*v/n)));rows.appendChild(k)});
  if(!J.sure)note(T('Ältere LBRY Oxide fehlen hier, sie nennen ihre Videos nicht.'))}
 const twice=J.sure&&J.videos<J.copies_all,sum=(t,v)=>{const k=el('div','czk s');k.append(el('span','m',T(t)),el('span',null,npSz(v)));rows.appendChild(k)};
 title('Zusammen',about(J.videos)+' '+T(J.videos===1?'Video':twice?'verschiedene Videos':'Videos'));if(twice){sum('ohne doppelte',J.bytes_once);sum('mit allen Kopien',J.bytes)}else sum('alles zusammen',J.bytes);
 own()}
/*Ganz unten: von wann die Zahlen sind, und der Schalter zum Mitmachen. Das Handy meldet sich nicht*/
function own(){const f=el('div','czf');
 if(J&&J.v)f.appendChild(el('p','czn',ago(J.at)+(DROID?'. ':L(', danach alle sechs Stunden von selbst. ',', then every six hours by itself. '))+T('Die Zahlen nennt jeder Node selbst, geprüft sind sie nicht.')+(H.days.some(p=>!p[3])?' '+T('Ältere Werte der Kurve haben andere Nodes gezählt.'):'')));
 if(!DROID){const r=el('div','sr'),l=el('label','srl',T('Beim Zensus mitmachen')),w=el('input','sw'),m=el('div','sm mut');w.type='checkbox';w.id='cz_on';l.htmlFor='cz_on';r.append(l,w);if(f.firstChild)r.style.marginTop='16px';
  const p=el('p','czn',T('Dein Node meldet stündlich, dass er an ist. Auf Nachfrage nennt er Zahl und Größe seiner Videos, Laufzeit, Version und Prüfwerte von bis zu 512 Videos, die er ohnehin anbietet. Keine Titel, keine Namen, nichts zum Wallet.'));f.append(r,p,m);
  fetch('/api/settings').then(x=>x.json()).then(j=>{const x=(j.settings||[]).find(y=>y.key==='census_public');w.checked=!x||String(x.value!==''&&x.value!=null?x.value:x.default)!=='0'}).catch(()=>{});
  w.onchange=async()=>{m.textContent='';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({census_public:w.checked?'1':'0'})})).json();if(!j.ok)throw new Error(j.error)}catch(e){w.checked=!w.checked;m.textContent=T(e.message||'Der Node antwortet nicht.')}}}
 rows.appendChild(f)}

function tabs(){zz.textContent='';[['7',T('7 Tage')],['30',T('30 Tage')],['all',T('Alles')]].forEach(([k,t])=>{const b=el('button',R===k?'on':'',t);b.type='button';b.setAttribute('aria-pressed',R===k);b.onclick=()=>{R=k;try{localStorage.setItem('czr',k)}catch(e){}tabs();curve()};zz.appendChild(b)})}
function state(){const r=J&&J.running;run.disabled=!!r;run.classList.toggle('run',!!r);run.innerHTML=RI;run.appendChild(el('span',null,T(r?'Zählt …':'Neu zählen')));
 msg.textContent=!J?'':r?J.phase===2&&J.total?L(nf(J.done)+' von '+nf(J.total)+' Nodes gefragt',nf(J.done)+' of '+nf(J.total)+' nodes asked'):T('Sucht im LBRY-Netz …'):J.error?T(J.error):'';msg.hidden=!msg.textContent}
function paint(){const[a,b]=head();h3.textContent=a;hs.textContent=b;tabs();curve();body()}
const seen=()=>!document.hidden&&!s.hidden&&s.dataset.ng==='cz'&&!!c.offsetParent;
async function load(){clearTimeout(timer);if(!seen())return;let j=null;try{j=await (await fetch('/api/census')).json()}catch(e){}
 if(j&&j.ok){const n=JSON.stringify([j.at,j.v,LANG,document.documentElement.dataset.theme]);J=j;state();if(n!==sg&&!j.running||!sg){try{H=await (await fetch('/api/census/days')).json()}catch(e){}if(!j.running)sg=n;paint()}}
 timer=setTimeout(load,j&&j.running?1500:60000)}
run.onclick=async()=>{run.disabled=true;let e='';try{const j=await (await fetch('/api/census/run',{method:'POST'})).json();if(!j.ok)e=j.error||'Fehler'}catch(x){e='Der Node antwortet nicht.'}if(e){run.disabled=false;msg.hidden=false;msg.textContent=T(e);return}sg='x';setTimeout(load,300)};
{const w=window.showTab;window.showTab=function(){const r=w.apply(this,arguments);load();return r}}
{const b=$('ntb_netz');if(b)b.addEventListener('click',()=>setTimeout(load,0))}
document.addEventListener('visibilitychange',load);
{let w=0,t=0;new ResizeObserver(()=>{if(box.clientWidth!==w){w=box.clientWidth;clearTimeout(t);t=setTimeout(()=>{if(seen())curve()},120)}}).observe(box)}
state();h3.textContent=T('Zensus');load();
})();
