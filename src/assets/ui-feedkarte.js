/*FEED-KARTE-V1: Schaubild in „So funktioniert der Feed“. Reiter „Beispiel“ (Nodes antippen, Beitrag senden, neuer Node) und „Dein Node“ (echte Nachbarn)*/
(function(){
const T=x=>window.tr?window.tr(x):x,NS='http://www.w3.org/2000/svg';
const mk=(t,c,x)=>{const e=document.createElement(t);if(c)e.className=c;if(x)e.textContent=x;return e};
const sv=(t,a,x)=>{const e=document.createElementNS(NS,t);for(const k in a)e.setAttribute(k,a[k]);if(x)e.textContent=x;return e};
const st=mk('style');st.textContent='.fk svg{width:100%;max-width:440px;display:block;margin:4px auto 0;color:var(--mut)}.fk line{stroke:var(--mut);stroke-width:1.4;opacity:.5}.fk line.fl{stroke:var(--ac);stroke-width:3;opacity:1}.fk circle.b{fill:var(--card);stroke:currentColor;stroke-width:1.6;transition:fill .25s}.fk .n{cursor:pointer;outline:none}.fk .n:focus-visible circle.b{stroke:var(--fg);stroke-width:3}.fk .got circle.b,.fk .me circle.b{fill:var(--ac);stroke:var(--ac)}.fk .off{opacity:.35}.fk .off circle.b{stroke-dasharray:3 3}.fk text{fill:var(--fg);font-size:12px;text-anchor:middle}.fk text.id{font-size:11px;fill:var(--mut)}.fk-m{min-height:66px;line-height:1.5;margin-top:4px}.fk-b{display:flex;flex-wrap:wrap;gap:8px;margin-top:8px}.fk-b button{min-height:42px;border:1px solid var(--bd)}.fk .fchips{padding:0 0 4px}';document.head.appendChild(st);
const calm=()=>{try{return matchMedia('(prefers-reduced-motion: reduce)').matches}catch(e){return false}};
window.feedKarte=function(host,openPane){
 host.textContent='';host.className='fk';host.translate=false;/*hier ist alles schon übersetzt*/const tabs=mk('div','fchips'),box=mk('div');host.append(tabs,box);let mode='bsp',timers=[],poll=0;
 const stop=()=>{timers.forEach(clearTimeout);timers=[];clearTimeout(poll)},later=(f,ms)=>timers.push(setTimeout(f,calm()?0:ms));
 const bs=[['bsp','Beispiel'],['ich','Dein Node']].map(([k,t])=>{const b=mk('button','fc',T(t));b.type='button';b.dataset.k=k;b.onclick=()=>set(k);tabs.appendChild(b);return b});
 function set(k){stop();mode=k;bs.forEach(b=>{b.classList.toggle('on',b.dataset.k===k);b.setAttribute('aria-pressed',b.dataset.k===k)});box.textContent='';(k==='ich'?mine:demo)()}
 const btn=(id,t,f)=>{const b=mk('button','alt',T(t));b.type='button';b.id=id;b.onclick=f;return b};

 /* ---- Beispiel ---- */
 function demo(){const s=sv('svg',{viewBox:'0 0 380 240',role:'group','aria-label':T('Netz aus Nodes')}),L=sv('g',{}),N=sv('g',{});s.append(L,N);const m=mk('div','sm fk-m');m.id='fk_m';m.setAttribute('aria-live','polite');const r=mk('div','fk-b');box.append(s,m,r);
  let P,E;const say=(t,v)=>{m.textContent=v?T(t).replace('{n}',v):T(t)};
  const live=l=>P[l[0]].on&&P[l[1]].on,nb=k=>E.filter(l=>live(l)&&l.includes(k)).map(l=>l[0]===k?l[1]:l[0]),wipe=()=>{stop();Object.values(P).forEach(p=>p.got=false)};
  const link=(a,b)=>{if(!E.some(l=>l.includes(a)&&l.includes(b)))E.push([a,b])};
  function draw(fl){L.textContent='';E.filter(live).forEach(l=>L.appendChild(sv('line',{x1:P[l[0]].x,y1:P[l[0]].y,x2:P[l[1]].x,y2:P[l[1]].y,class:(fl||[]).includes(l)?'fl':''})));
   Object.keys(P).forEach(k=>{const p=P[k];let g=p.g;if(!g){g=p.g=sv('g',{});g.appendChild(sv('circle',{r:23,fill:'transparent'}));g.appendChild(sv('circle',{r:k==='du'?14:11,class:'b'}));if(p.t)g.appendChild(sv('text',{y:k==='ein'?-20:32},T(p.t)));if(k!=='du'){g.setAttribute('role','button');g.setAttribute('tabindex','0');g.dataset.k=k;g.onclick=()=>flip(k);g.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();flip(k)}}}g.setAttribute('transform','translate('+p.x+' '+p.y+')');N.appendChild(g)}
    g.setAttribute('class','n'+(p.on?'':' off')+(p.got?' got':''));if(k!=='du')g.setAttribute('aria-label',(p.t?T(p.t):'Node')+': '+T(p.on?'an':'aus'))});
   eb.textContent=T(P.ein.on?'Einstieg ausschalten':'Einstieg einschalten')}
  function flip(k){wipe();const p=P[k],old=nb(k);p.on=!p.on;if(!p.on){for(let i=1;i<old.length;i++)link(old[i-1],old[i]);say(k==='ein'?'Der Einstieg ist aus. Wer schon verbunden ist, bleibt verbunden. Sende jetzt einen Beitrag oder lass einen neuen Node dazukommen.':'Ein Node ist weg. Seine Nachbarn verbinden sich neu, das Netz bleibt zusammen.')}else say(k==='ein'?'Der Einstieg ist wieder da.':'Der Node ist wieder da.');draw()}
  function send(){wipe();P.du.got=true;let w=['du'],n=0;draw();say('Du sendest an deine Nachbarn …');(function step(){later(()=>{const fl=[],nx=[];w.forEach(k=>nb(k).forEach(q=>{if(P[q].got)return;P[q].got=true;nx.push(q);E.forEach(l=>{if(l.includes(k)&&l.includes(q))fl.push(l)})}));
    if(!nx.length){const miss=Object.values(P).some(p=>p.on&&!p.got);draw();say(miss?'Fertig nach {n} Schritten. Ein Node hat nichts bekommen, weil er keinen Nachbarn hat.':P.ein.on?'Fertig nach {n} Schritten: Alle Nodes haben den Beitrag.':'Fertig nach {n} Schritten: Alle Nodes haben den Beitrag, auch ohne den Einstieg.',String(n));return}
    n++;w=nx;draw(fl);step()},700)})()}
  function join(){wipe();if(!P.neu)P.neu={x:345,y:135,t:'Neu',on:true};P.neu.on=true;if(nb('neu').length){draw();say('Der neue Node ist schon verbunden.');return}
   if(!P.ein.on){draw();say('Der neue Node kennt niemanden und bleibt allein. Er braucht jetzt einen Einstieg, egal von wem.');return}
   link('ein','neu');draw();say('Der neue Node fragt den Einstieg …');later(()=>{const q=['d','c','f'].find(k=>P[k].on);if(q)link(q,'neu');draw();say('Über den Einstieg lernt er weitere Nachbarn kennen. Ab jetzt kommt er auch ohne den Einstieg aus.')},1000)}
  function reset(){stop();N.textContent='';P={du:[40,120,'Du'],a:[118,48,''],b:[118,190,''],ein:[195,58,'Einstieg'],c:[195,140,''],d:[270,72,''],f:[270,195,'']};Object.keys(P).forEach(k=>P[k]={x:P[k][0],y:P[k][1],t:P[k][2],on:true});E=[['du','a'],['du','b'],['a','ein'],['a','c'],['b','c'],['ein','d'],['c','d'],['c','f'],['b','f']];draw();say('Tippe auf „Beitrag senden“. Oder tippe einen Node an, um ihn auszuschalten.')}
  const eb=btn('fk_e','Einstieg ausschalten',()=>flip('ein'));r.append(btn('fk_s','Beitrag senden',send),eb,btn('fk_j','Neuer Node kommt dazu',join),btn('fk_r','Zurücksetzen',reset));reset()}

 /* ---- Dein Node: nur, was der Node wirklich meldet ---- */
 function mine(){const s=sv('svg',{viewBox:'0 0 380 240',role:'img'}),m=mk('div','sm fk-m');m.id='fk_i';m.setAttribute('aria-live','polite');box.append(s,m);let sig='';
  (async function load(){if(mode!=='ich'||!openPane())return;let j=null;try{j=await (await fetch('/api/feed/status')).json()}catch(e){}
   if(mode!=='ich')return;const nb=(j&&j.nb)||[],k=JSON.stringify([j&&j.running,nb,j&&j.me,j&&j.entries,j&&j.listed,(j&&j.topics||[]).length]);
   if(k!==sig){sig=k;s.textContent='';const n=Math.min(nb.length,12),cx=190,cy=112;
    for(let i=0;i<n;i++){const a=-Math.PI/2+2*Math.PI*i/n,x=cx+138*Math.cos(a),y=cy+(n<3?70:84)*Math.sin(a);s.appendChild(sv('line',{x1:cx,y1:cy,x2:x,y2:y}));const g=sv('g',{transform:'translate('+x+' '+y+')'});g.append(sv('circle',{r:11,class:'b'}),sv('text',{y:y<cy-5?-18:26,class:'id'},nb[i]));s.appendChild(g)}
    const g=sv('g',{class:'me',transform:'translate('+cx+' '+cy+')'});g.append(sv('circle',{r:15,class:'b'}),sv('text',{y:33},T('Du')));s.appendChild(g);s.setAttribute('aria-label',T('Nachbarn')+': '+nb.length);
    if(!j||!j.ok)m.textContent=T('Der Node ist nicht erreichbar');else if(!j.enabled||!j.running)m.textContent=T('Der Feed ist aus. Schalte ihn ein, dann sucht dein Node Nachbarn.');
    else{const t=(j.topics||[]).length+(j.videos||[]).length;m.textContent=T('Nachbarn').replace(/^./,c=>c.toUpperCase())+': '+(j.nb_total||0)+' · '+T('Themen')+': '+t+'. '+T(nb.length?'Mit diesen Nodes bist du gerade direkt verbunden. Gezeigt wird der Anfang ihrer ID.':t?'Noch keine Nachbarn. Dein Node sucht von selbst weiter.':'Folge einem Kanal, dann tritt dein Node dessen Thema bei und sucht Nachbarn.')+(nb.length>12?' (+'+(nb.length-12)+')':'')+' '+T('Gefundene Einstiege')+': '+(j.entries||0)+'. '+T(j.listed?'Dein Node hilft selbst als Einstieg.':'Dein Node ist selbst kein Einstieg, dafür muss er von außen erreichbar sein.')}}
   poll=setTimeout(load,5000)})()}
 set('bsp');return{stop:()=>{stop()},show:()=>{if(mode==='ich')set('ich')}}};
})();
