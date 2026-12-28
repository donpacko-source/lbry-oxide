/*ZENSUS: wie viele LBRY Oxide es gibt und was sie zusammen halten. Gezählt wird im Node (census.rs), der Verlauf liegt in census_days.rs*/
(function(){
const s=document.querySelector('section[data-tab=netz]');if(!s||GUEST)return;
const T=T0,L=(de,en)=>LANG==='en'?en:de,DAY=86400,ALL=9.4e15;
{const e=document.createElement('style');e.textContent=`
#cz_card{border-bottom:0}.czh{display:flex;justify-content:space-between;align-items:flex-start;gap:14px}.czh h3{font-size:22px;line-height:1.2;font-weight:650;margin:0;letter-spacing:-.012em}.czh .sm{margin-top:5px}
#cz_run{flex:none;display:flex;align-items:center;gap:8px;border:1px solid var(--bd);border-radius:99px;padding:9px 15px;background:none;color:var(--fg);font-weight:550;white-space:nowrap}#cz_run svg{width:14px;height:14px;stroke:var(--ac);fill:none;stroke-width:1.9;stroke-linecap:round;stroke-linejoin:round}#cz_run.run svg{animation:czd 1.1s linear infinite}@keyframes czd{to{transform:rotate(360deg)}}@media(prefers-reduced-motion:reduce){#cz_run.run svg{animation:none}}
.czz{display:flex;gap:4px;margin:18px 0 6px}.czz[hidden]{display:none}.czz button{border:0;background:none;color:var(--mut);border-radius:99px;padding:7px 14px;font-size:13.5px;font-weight:500}.czz button.on{background:var(--soft);color:var(--fg)}
#cz_c svg{display:block;width:100%;touch-action:pan-y;overflow:visible}#cz_c text,.czm text{font-family:inherit;font-size:11.5px;fill:var(--mut)}
.czl{display:flex;flex-wrap:wrap;gap:4px 18px;color:var(--mut);font-size:13.5px;margin:8px 0 6px}.czl span{display:flex;gap:7px;align-items:center}.czl b{color:var(--fg);font-weight:600;font-variant-numeric:tabular-nums}.czl em{width:10px;height:10px;border-radius:50%;background:var(--ac)}.czl em.q{width:16px;height:0;border-radius:0;background:none;border-top:2px dotted var(--mut)}.czl em.r{background:none;border:1.8px solid var(--ac)}.czl em.t{background:none;border:1.5px dashed var(--mut)}
.czr{border-top:1px solid var(--bd)}.czr>summary{display:flex;align-items:center;gap:14px;padding:14px 0;cursor:pointer;list-style:none}.czr>summary::-webkit-details-marker{display:none}.czr>summary>div{flex:1;min-width:0}.czr>summary b{display:block;font-size:15.5px;font-weight:600}.czr>summary small{display:block;color:var(--mut);font-size:13.5px;margin-top:2px}.czr>summary>span{font-size:15px;font-weight:550;white-space:nowrap}.czr>summary::after{content:"";width:8px;height:8px;border-right:1.6px solid var(--mut);border-bottom:1.6px solid var(--mut);transform:rotate(45deg) translate(-2px,-2px);flex:none;margin-right:3px}.czr[open]>summary::after{transform:rotate(-135deg) translate(-2px,-2px)}.czr>div{padding:0 0 18px}.czr p{margin:0 0 8px;color:var(--mut);font-size:13.5px;line-height:1.55}
.czm svg{display:block;width:100%;max-width:560px;margin:0 auto}.czm g{cursor:pointer;outline:0}.czm g:focus-visible circle.k{stroke:var(--fg)}.czi{display:flex;justify-content:space-between;gap:12px;border:1px solid var(--bd);border-radius:14px;padding:12px 15px;margin-top:10px;min-height:62px;align-items:center}.czi b{display:block;font-size:14.5px;font-weight:600}.czi small{display:block;color:var(--mut);font-size:13px;margin-top:2px}.czi>div:last-child{text-align:right;white-space:nowrap}
.czb{display:flex;gap:3px;height:9px;margin:2px 0 10px}.czb i{border-radius:3px;background:var(--ac);min-width:3px}.czg{display:grid;grid-template-columns:repeat(auto-fill,minmax(9px,1fr));gap:2px;margin:12px 0 10px}.czg i{aspect-ratio:1;border-radius:2px;background:var(--ac)}
.czv{display:grid;grid-template-columns:auto 1fr auto;gap:9px 12px;align-items:center;font-size:13.5px}.czv i{height:7px;border-radius:4px;background:var(--soft);overflow:hidden}.czv i::before{content:"";display:block;height:100%;width:var(--w);background:var(--ac);border-radius:4px;opacity:var(--o)}
.czt{display:flex;justify-content:space-between;align-items:center;gap:12px;width:100%;text-align:left;border:1px solid color-mix(in srgb,var(--ac) 45%,transparent);background:color-mix(in srgb,var(--ac) 7%,transparent);border-radius:14px;padding:12px 15px;margin-top:4px;color:var(--fg)}.czt b{display:block;font-weight:600;font-size:14.5px}.czt small{color:var(--mut);font-size:13px;font-weight:400}`;document.head.appendChild(e)}
const c=el('div','card');c.id='cz_card';c.dataset.ngc='cz';s.appendChild(c);
const h=el('div','czh'),ht=el('div'),h3=el('h3'),hs=el('div','sm mut'),run=el('button'),msg=el('div','sm mut'),zz=el('div','czz'),box=el('div'),leg=el('div','czl'),foot=el('div','sm mut'),rows=el('div');
run.id='cz_run';run.type='button';box.id='cz_c';rows.style.marginTop='16px';msg.style.marginTop='10px';msg.setAttribute('role','status');ht.style.minWidth='0';ht.append(h3,hs);h.append(ht,run);c.append(h,msg,zz,box,leg,foot,rows);
const RI='<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 12a8 8 0 1 1-2.6-5.9M20 4v4.4h-4.4"/></svg>';
let J=null,H={week:[],days:[]},R='30',timer=0,sg='',open={},pick=null;try{R=localStorage.getItem('czr')||'30'}catch(e){}
const svg=(t,a,p,x)=>{const e=document.createElementNS('http://www.w3.org/2000/svg',t);for(const k in a)e.setAttribute(k,a[k]);if(x!==undefined)e.textContent=x;if(p)p.appendChild(e);return e};
const day=(t,o)=>new Date(t*1000).toLocaleDateString(LOC,o||{day:'numeric',month:'short'});
const pct=v=>v.toLocaleString(LOC,v>=10?{maximumFractionDigits:0}:{maximumSignificantDigits:2})+' %';
const ago=t=>{const m=Math.max(0,Math.round((Date.now()/1000-t)/60));if(m<2)return L('Gerade gezählt','Counted just now');const n=m<90?m:m<2880?Math.round(m/60):Math.round(m/1440),u=m<90?['Minuten','minutes']:m<2880?['Stunden','hours']:['Tagen','days'];return L('Vor '+n+' '+u[0]+' gezählt','Counted '+n+' '+u[1]+' ago')};

/*Überschrift: verglichen wird mit der Zählung vor einer Woche, sonst mit der ältesten, die wenigstens zwei Tage her ist*/
function head(){if(!J||!J.v)return[T('Noch nicht gezählt'),T(DROID?'Tippe auf „Neu zählen“, dann fragt die App im LBRY-Netz nach.':'Dein Node zählt alle sechs Stunden von selbst, zum ersten Mal kurz nach dem Start. Mit „Neu zählen“ geht es sofort.')];
 const n=J.seen,b=p=>J.at-p[0],near=H.days.filter(p=>b(p)>=6*DAY&&b(p)<=9*DAY).sort((x,y)=>Math.abs(b(x)-7*DAY)-Math.abs(b(y)-7*DAY))[0],old=near||H.days.find(p=>b(p)>=2*DAY&&b(p)<6*DAY);
 if(!old)return[L(nf(n)+' LBRY Oxide im Netz',nf(n)+' LBRY Oxide in the network'),J.on===n?L('Alle sind gerade an','All of them are on right now'):L(nf(J.on)+' davon '+(J.on===1?'ist':'sind')+' gerade an',nf(J.on)+' of them '+(J.on===1?'is':'are')+' on right now')];
 const m=old[1],d=Math.round(b(old)/DAY),w=near?L('vor einer Woche','a week ago'):L('vor '+d+' Tagen',d+' days ago');
 return[T(n>m?'Das Netz wächst':n<m?'Das Netz ist kleiner geworden':'Das Netz ist stabil'),n===m?L(nf(n)+' LBRY Oxide, so viele wie '+w,nf(n)+' LBRY Oxide, as many as '+w):L(nf(n)+' LBRY Oxide, '+w+' '+(m===1?'war es ':'waren es ')+nf(m),nf(n)+' LBRY Oxide, '+w+' there '+(m===1?'was ':'were ')+nf(m))]}

/*Die Kurve: durchgezogen, wer in 24 Stunden da war, gepunktet, wer gerade an ist*/
function legend(p,when){leg.textContent='';if(!p)return;const one=(q,t,v)=>{const x=el('span'),e=el('em',q);x.append(e,t+' ',el('b',null,nf(v)));leg.appendChild(x)};one('',T('in 24 Stunden gesehen'),p[1]);one('q',T('gerade an'),p[2]);if(when){const x=el('span',null,when);x.style.marginLeft='auto';leg.appendChild(x)}}
function curve(){box.textContent='';foot.textContent='';const now=Date.now()/1000,P=R==='7'?H.week:R==='30'?H.days.filter(p=>p[0]>now-30*DAY):H.days;zz.hidden=Math.max(H.days.length,H.week.length)<2;legend(P[P.length-1]);if(!P.length)return;
 const notes=[];if(J&&J.v)notes.push(ago(J.at)+(DROID?'.':L(', danach alle sechs Stunden von selbst.',', then every six hours by itself.')));
 if(P.some(p=>!p[3]))notes.push(T('Ältere Werte haben andere Nodes gezählt.'));foot.textContent=notes.join(' ');
 if(P.length<2)return;
 const W=Math.max(280,box.clientWidth||340),Hh=W>620?230:190,l=2,r=14,o=18,u=26,t0=P[0][0],t1=P[P.length-1][0],mx=Math.max(...P.map(p=>p[1]),1);
 let st=1;for(const f of [1,2,5,10,20,50,100,200,500,1e3,2e3,5e3,1e4,2e4,5e4,1e5])if(f*3>=mx){st=f;break}
 const top=Math.max(st*2,Math.ceil(mx/st)*st),X=t=>l+(W-l-r)*(t-t0)/Math.max(1,t1-t0),Y=v=>Hh-u-(Hh-u-o)*v/top;
 const line=k=>{let d='M'+X(t0).toFixed(1)+' '+Y(P[0][k]).toFixed(1);for(let i=1;i<P.length;i++){const a=X(P[i-1][0]),b=X(P[i][0]),m=((a+b)/2).toFixed(1);d+='C'+m+' '+Y(P[i-1][k]).toFixed(1)+' '+m+' '+Y(P[i][k]).toFixed(1)+' '+b.toFixed(1)+' '+Y(P[i][k]).toFixed(1)}return d};
 const g=svg('svg',{viewBox:`0 0 ${W} ${Hh}`,height:Hh,role:'img','aria-label':T('Verlauf')+': '+P[0][1]+' → '+P[P.length-1][1]},box),df=svg('defs',{},g),gr=svg('linearGradient',{id:'czf',x1:0,y1:0,x2:0,y2:1},df);
 svg('stop',{offset:0,'stop-color':'var(--ac)','stop-opacity':.3},gr);svg('stop',{offset:1,'stop-color':'var(--ac)','stop-opacity':0},gr);
 for(let v=st;v<=top;v+=st){svg('line',{x1:l,x2:W-r,y1:Y(v),y2:Y(v),stroke:'var(--fg)','stroke-opacity':.07},g);svg('text',{x:l,y:Y(v)-5},g,nf(v))}
 svg('path',{d:line(1)+`L${X(t1)} ${Hh-u}L${X(t0)} ${Hh-u}Z`,fill:'url(#czf)'},g);svg('path',{d:line(1),fill:'none',stroke:'var(--ac)','stroke-width':2.3,'stroke-linecap':'round'},g);svg('path',{d:line(2),fill:'none',stroke:'var(--fg)','stroke-opacity':.45,'stroke-width':1.6,'stroke-dasharray':'.1 5','stroke-linecap':'round'},g);
 const lab=R==='all'&&t1-t0>300*DAY?{month:'short',year:'numeric'}:undefined,today=new Date(t1*1000).toDateString()===new Date().toDateString(),n=W>620?5:3;
 for(let i=0;i<=n;i++){const t=t0+(t1-t0)*i/n;svg('text',{x:i===n?W-r+8:X(t),y:Hh-6,'text-anchor':i===0?'start':i===n?'end':'middle'},g,i===n&&today?T('heute'):day(t,lab))}
 const ln=svg('line',{y1:o,y2:Hh-u,stroke:'var(--fg)','stroke-opacity':0},g),ha=svg('circle',{r:9,fill:'var(--ac)',opacity:.2},g),d1=svg('circle',{r:4.3,fill:'var(--ac)'},g),d2=svg('circle',{r:3,fill:'var(--fg)',opacity:.75},g);
 const at=(i,user)=>{const p=P[i],x=X(p[0]);[ha,d1].forEach(e=>{e.setAttribute('cx',x);e.setAttribute('cy',Y(p[1]))});d2.setAttribute('cx',x);d2.setAttribute('cy',Y(p[2]));ln.setAttribute('x1',x);ln.setAttribute('x2',x);ln.setAttribute('stroke-opacity',user?.22:0);legend(p,user?R==='7'?new Date(p[0]*1000).toLocaleString(LOC,{weekday:'short',hour:'2-digit',minute:'2-digit'}):day(p[0],{day:'numeric',month:'long'}):'')};
 at(P.length-1);const mv=e=>{const q=g.getBoundingClientRect(),x=(e.clientX-q.left)/q.width*W;let b=0;P.forEach((p,i)=>{if(Math.abs(X(p[0])-x)<Math.abs(X(P[b][0])-x))b=i});at(b,1)};
 g.addEventListener('pointerdown',mv);g.addEventListener('pointermove',mv);g.addEventListener('pointerleave',()=>at(P.length-1))}

/*Die Nodes als Karte: du in der Mitte, die Größe zeigt, wie viel ein Node hält*/
const HOW={o:['offen','Von außen erreichbar'],d:['direkt','Direkt erreichbar, ohne offenen Port'],s:['still','Hat nicht geantwortet']};
function map(b){const W=366,Hh=286,cx=183,cy=140,L_=J.list.filter(x=>!x.me).slice(0,60),me=J.list.find(x=>x.me),mx=Math.max(1,...J.list.map(x=>x.bytes||0)),rad=x=>x.how==='s'&&!x.bytes?4.5:4.5+12*Math.sqrt((x.bytes||0)/mx);
 const w=el('div','czm'),g=svg('svg',{viewBox:`0 0 ${W} ${Hh}`},w),df=svg('defs',{},g),gr=svg('radialGradient',{id:'czk'},df);svg('stop',{offset:0,'stop-color':'var(--ac)','stop-opacity':.34},gr);svg('stop',{offset:1,'stop-color':'var(--ac)','stop-opacity':0},gr);
 [62,112,158].forEach(r=>svg('ellipse',{cx,cy,rx:r,ry:r*.8,fill:'none',stroke:'var(--fg)','stroke-opacity':.06,'stroke-dasharray':'1.5 5'},g));
 const N=L_.length,pos=L_.map((x,i)=>{const a=-2.2+i*2.39996,q=N===1?.55:.42+.58*Math.sqrt((i+.5)/N);return[cx+148*q*Math.cos(a),cy+104*q*Math.sin(a)]});
 L_.forEach((x,i)=>svg('line',Object.assign({x1:cx,y1:cy,x2:pos[i][0],y2:pos[i][1]},x.how==='s'?{stroke:'var(--mut)','stroke-opacity':.28,'stroke-dasharray':'3 5'}:{stroke:'var(--ac)','stroke-opacity':x.how==='o'?.5:.34,'stroke-width':x.how==='o'?1.5:1.1}),g));
 svg('circle',{cx,cy,r:46,fill:'url(#czk)'},g);const info=el('div','czi'),ring=svg('circle',{r:0,fill:'none',stroke:'var(--fg)','stroke-opacity':.85,'stroke-width':1.3},g);
 const show=(x,p,r)=>{info.textContent='';ring.setAttribute('r',x?r+5:0);if(!x){info.appendChild(el('small',null,T('Tippe auf einen Kreis.')));return}ring.setAttribute('cx',p[0]);ring.setAttribute('cy',p[1]);
  const a=el('div'),z=el('div');a.append(el('b',null,x.me?T('Dein Node'):T(HOW[x.how][1])),el('small',null,x.ver?T('Version')+' '+x.ver+' · '+L('läuft seit ','running for ')+up(x.up):x.on?T('Gerade an, aber nicht zu erreichen'):T('In den letzten 24 Stunden gesehen')));info.appendChild(a);if(x.ver){z.append(el('b',null,npSz(x.bytes)),el('small',null,nf(x.videos)+' '+T(x.videos===1?'Video':'Videos')));info.appendChild(z)}};
 const dot=(x,p,r,lab)=>{const k=svg('g',{role:'button',tabindex:0,'aria-label':x.me?T('Dein Node'):T(HOW[x.how][1])},g);svg('circle',{cx:p[0],cy:p[1],r:Math.max(16,r+6),fill:'transparent'},k);
  svg('circle',Object.assign({class:'k',cx:p[0],cy:p[1],r},x.how==='o'||x.me?{fill:'var(--ac)'}:x.how==='d'?{fill:'var(--bg)',stroke:'var(--ac)','stroke-width':1.9}:{fill:'var(--bg)',stroke:'var(--mut)','stroke-dasharray':'2 2.4','stroke-width':1.3}),k);
  if(lab)svg('text',{x:p[0],y:p[1]+r+14,'text-anchor':'middle',style:x.me?'fill:var(--fg);font-weight:600':''},k,lab);const f=()=>show(x,p,r);k.onclick=f;k.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();f()}}};
 L_.forEach((x,i)=>dot(x,pos[i],rad(x),i<5&&x.bytes>mx/200?npSz(x.bytes):''));
 if(me)dot(me,[cx,cy],Math.max(9,rad(me)),T('Du')+' · '+npSz(me.bytes));else{svg('circle',{cx,cy,r:8,fill:'var(--bg)',stroke:'var(--fg)','stroke-opacity':.6,'stroke-width':1.6},g);svg('text',{x:cx,y:cy+23,'text-anchor':'middle'},g,T('Du'))}
 b.appendChild(w);const l=el('div','czl');[['','offen',J.open],['r','direkt',J.direct],['t','still',J.silent]].forEach(([k,t,n])=>{const x=el('span');x.append(el('em',k),T(t)+' ',el('b',null,nf(n)));l.appendChild(x)});l.style.justifyContent='center';b.append(l,info);show(null);
 const p=el('p',null,T('„Direkt“ heißt: Der Router lässt von außen niemanden herein, andere LBRY Oxide kommen trotzdem durch. „Still“ ist, wer sich gemeldet hat, aber nicht antwortet, weil er aus ist oder nicht zu erreichen.'));p.style.margin='12px 0 0';if(J.seen>61)p.textContent+=' '+T('Gezeigt sind die 60 größten.');b.appendChild(p)}
const up=x=>{const d=Math.floor(x/DAY),o=Math.floor(x/3600);return d>=2?L(d+' Tagen',d+' days'):o>=2?L(o+' Stunden',o+' hours'):L(Math.max(1,Math.round(x/60))+' Minuten',Math.max(1,Math.round(x/60))+' minutes')};

function row(k,t,sub,v,fill){const d=el('details','czr'),u=el('summary'),x=el('div'),b=el('div');x.append(el('b',null,T(t)),el('small',null,sub));u.append(x,el('span',null,v));d.append(u,b);d.open=!!open[k];if(d.open)fill(b);d.addEventListener('toggle',()=>{open[k]=d.open;b.textContent='';if(d.open)fill(b)});rows.appendChild(d)}
const para=(b,t)=>b.appendChild(el('p',null,t));
function body(){rows.textContent='';if(!J||!J.v)return own();const C=J.copies,n=C.one+C.two+C.more,me=J.list.find(x=>x.me);
 row('n','Nodes',[[J.open,'offen'],[J.direct,'direkt'],[J.silent,'still']].filter(x=>x[0]).map(x=>nf(x[0])+' '+T(x[1])).join(', '),nf(J.seen),map);
 row('g','Zusammen gesichert',J.sure?nf(J.videos)+' '+T(J.videos===1?'Video':J.videos<J.copies_all?'verschiedene Videos':'Videos'):nf(J.videos)+' '+T('Videos, einige davon vielleicht mehrfach'),npSz(J.bytes_once),b=>{
  if(J.sure&&J.videos<J.copies_all)para(b,L('Mit allen Kopien sind es '+nf(J.copies_all)+' Videos und '+npSz(J.bytes)+'.','Including all copies, that is '+nf(J.copies_all)+' videos and '+npSz(J.bytes)+'.'));
  para(b,L('Im ganzen LBRY-Netz liegen rund 9,4 PB, hochgerechnet aus unserer Messung vom 28. November 2026. Davon halten die LBRY Oxide '+pct(100*J.bytes_once/ALL)+'.','The whole LBRY network holds around 9.4 PB, extrapolated from our measurement of 28 November 2026. The LBRY Oxide nodes hold '+pct(100*J.bytes_once/ALL)+' of it.'));para(b,T('Die Zahlen nennt jeder Node selbst, geprüft sind sie nicht.'))});
 if(n)row('k','Kopien',T('der Videos liegen nur bei einem einzigen Node'),pct(100*C.one/n),b=>{const f=el('div','czb'),l=el('div','czl');[[C.one,.32,'1 Kopie'],[C.two,.66,'2 Kopien'],[C.more,1,'3 und mehr']].forEach(([v,o,t])=>{if(v){const i=el('i');i.style.cssText='flex:'+v+';opacity:'+o;f.appendChild(i)}const x=el('span'),e=el('em');e.style.opacity=o;x.append(e,T(t)+' ',el('b',null,pct(100*v/n)));l.appendChild(x)});b.append(f,l);
  const g=el('div','czg');[...C.each].forEach(x=>{const i=el('i');i.style.opacity=x==='1'?.28:x==='2'?.62:1;g.appendChild(i)});b.appendChild(g);
  para(b,T(C.each.length<512?'Jedes Kästchen ist ein Video. Je kräftiger, desto mehr LBRY Oxide haben es.':'Jedes Kästchen ist ein Video aus einer Stichprobe von 512. Je kräftiger, desto mehr LBRY Oxide haben es.')+(J.sure?'':' '+T('Nodes vor Version 0.8.1 fehlen hier, sie nennen keine Stichprobe.')));
  if(!DROID){const q=el('button','czt'),x=el('span');q.type='button';x.append(el('b',null,T('Seltenes sichern')),el('small',null,T('Dein Node holt sich, was im LBRY-Netz kaum jemand hat')));q.append(x,el('span','go','›'));q.onclick=()=>{showTab('speicher');const k=$('kp_body');if(k)k.closest('.card').scrollIntoView({block:'start'})};b.appendChild(q)}});
 if(J.vers.length){const a=J.vers.reduce((x,v)=>x+v[1],0),m=Math.max(...J.vers.map(v=>v[1]));row('v','Versionen',L(nf(J.vers[0][1])+' von '+nf(a)+' auf dem neuesten Stand',nf(J.vers[0][1])+' of '+nf(a)+' up to date'),J.vers[0][0],b=>{const g=el('div','czv');J.vers.slice(0,12).forEach(([v,k],i)=>{const e=el('i');e.style.setProperty('--w',100*k/m+'%');e.style.setProperty('--o',i?.42:1);const t=el('span',i?'mut':null,v);t.translate=false;g.append(t,e,el('span',null,nf(k)))});b.appendChild(g)})}
 own(me)}
/*Der eigene Anteil und der Schalter dazu. Das Handy meldet sich nicht*/
function own(me){if(DROID)return;row('d','Dein Anteil',me?nf(me.videos)+' '+T(me.videos===1?'Video':'Videos'):T(J&&J.v?'Dein Node ist nicht dabei':'Was dein Node beiträgt'),me?npSz(me.bytes):'',b=>{
 if(me&&J.bytes>me.bytes)para(b,L('Das sind '+pct(100*me.bytes/J.bytes)+' von allem, was die LBRY Oxide halten.','That is '+pct(100*me.bytes/J.bytes)+' of everything the LBRY Oxide nodes hold.'));
 const r=el('div','sr'),l=el('label','srl',T('Beim Zensus mitmachen')),w=el('input','sw'),m=el('div','sm mut');w.type='checkbox';w.id='cz_on';l.htmlFor='cz_on';r.append(l,w);b.append(r);
 const p=el('p',null,T('Dein Node sagt anderen LBRY Oxide stündlich, dass er an ist. Auf Nachfrage nennt er Zahlen: Videos, belegter Platz, Laufzeit, Version und Prüfwerte von bis zu 512 seiner Videos. Daran sieht man, wie viele Kopien es gibt. Titel, Namen und alles zu deinem Wallet bleiben hier. Welche Videos dein Node anbietet, ist im LBRY-Netz ohnehin zu sehen.'));p.style.margin='10px 0 0';b.append(p,m);
 fetch('/api/settings').then(x=>x.json()).then(j=>{const x=(j.settings||[]).find(y=>y.key==='census_public');w.checked=!x||String(x.value!==''&&x.value!=null?x.value:x.default)!=='0'}).catch(()=>{});
 w.onchange=async()=>{m.textContent='';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({census_public:w.checked?'1':'0'})})).json();if(!j.ok)throw new Error(j.error)}catch(e){w.checked=!w.checked;m.textContent=T(e.message||'Der Node antwortet nicht.')}}})}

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
