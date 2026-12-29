function lbcS(n){const v=n/1e8;return (v>=1000?Math.round(v).toLocaleString(LOC):v.toLocaleString(LOC,{maximumFractionDigits:8}))+' LBC'}
function lbc(n){const s=n<0?'-':'';n=Math.abs(n);return s+Math.floor(n/1e8)+'.'+String(n%1e8).padStart(8,'0')+' LBC'}

// ---- Explorer-Links und Adress-Ansicht
let wExplorer='https://explorer.lbry.com';
function txLink(txid,short){const a=el('a',null,short?txid.slice(0,10)+'…'+txid.slice(-6):txid);a.href=wExplorer+'/tx/'+encodeURIComponent(txid);a.target='_blank';a.rel='noopener noreferrer';a.title='Im Explorer öffnen';return a}
/*Art einer Zahlung, der Node nennt sie auf Deutsch*/
const payKind=k=>LANG==='de'?k:({Empfangen:'Received',Gesendet:'Sent',Verkauf:'Sale',Kauf:'Purchase',Trinkgeld:'Tip','Zurückgeholt':'Taken back',Intern:'Internal','Claim-Update':'Claim update'}[k]||k);
function histRows(items,b){
 if(!items.length){b.appendChild(el('div','mut sm','Noch keine Zahlungen.'));return}
 items.forEach(x=>{const d=el('div','stream');
  /*Trinkgeld gehört dir schon, ist aber noch am Eintrag gebunden. Zum freien Guthaben zählt es erst, wenn du es zurückholst*/
  const top=el('div','sm');top.appendChild(el('b',null,payKind(x.kind)));top.appendChild(el('span',null,' '+(x.tip?'+'+lbc(x.tip):(x.net>0?'+':'')+lbc(x.net))));
  if(x.fee!==null&&x.net<0)top.appendChild(el('span','mut',' · Gebühr '+lbc(x.fee)));if(x.tip)top.appendChild(el('span','mut',' · '+T0('noch am Eintrag gebunden')));d.appendChild(top);
  if(x.name){const n=el('div','sm mut');n.appendChild(rawEl(x.name));d.appendChild(n)}
  const when=x.height<=0?'unbestätigt':(x.time?new Date(x.time*1000).toLocaleString()+' · ':'')+'Block '+x.height;
  d.appendChild(el('div','sm mut',when));
  if(x.height>0){const pr={ok:['✓ Beweis geprüft, '+x.conf+' Bestätigungen',''],fail:['⚠ Beweis passt NICHT zum Block – dieser Eintrag ist nicht vertrauenswürdig','color:#c0392b;font-weight:600'],nohdr:['Header werden noch geladen, noch nicht geprüft','opacity:.7'],none:['kein Beweis vom Server, ungeprüft','opacity:.7']}[x.proof]||['',''];
   if(pr[0]){const e=el('div','sm',pr[0]);e.style.cssText=pr[1];d.appendChild(e)}}
  const q=el('div','sm');q.style.cssText='word-break:break-all;font-size:11px';q.appendChild(txLink(x.txid));d.appendChild(q);b.appendChild(d)});
}
async function addrGo(a){
 const box=$('wres'),wm=$('wmsg');box.textContent='';wm.textContent='frage Server …';$('wgo').disabled=true;
 try{const j=await (await fetch('/api/wallet/address?addr='+encodeURIComponent(a))).json();
  if(!j.ok){wm.textContent=j.error||'Fehler';return}
  wm.textContent='';
  const t=el('div','tile');t.appendChild(el('b',null,lbc(j.confirmed)));t.appendChild(el('span',null,'Guthaben'+(j.unconfirmed?' (unbestätigt '+lbc(j.unconfirmed)+')':'')));box.appendChild(t);
  const r=el('div','sm');r.style.cssText='margin-top:8px;font-family:ui-monospace,monospace;word-break:break-all';const al=el('a',null,j.address);al.href=wExplorer+'/address/'+encodeURIComponent(j.address);al.target='_blank';al.rel='noopener noreferrer';r.appendChild(al);box.appendChild(r);
  const h=el('div');h.style.marginTop='8px';histRows(j.items,h);box.appendChild(h);
  box.appendChild(el('div','sm mut','Claims auf dieser Adresse und deren LBC werden hier nicht gezählt.'));
 }catch(e){wm.textContent='nicht erreichbar'}finally{$('wgo').disabled=false}
}
/*Das eigene Guthaben sieht der Node von selbst wieder nach, solange die Seite offen ist: Eine Einzahlung muss erscheinen, ohne dass man neu lädt.
Jede Abfrage geht an einen öffentlichen Server, bei vielen Adressen deshalb seltener*/
let wNext=Infinity,wSeen='',wNews=false;
/*Der klassische Look zeigt das Guthaben auf jeder Seite, dort reicht es seltener*/
function walTick(){if(document.hidden||Date.now()<PQ||!wXpub||wXpub!==wShownXpub)return;if(Date.now()>=wNext+(tabNow==='wallet'||wNews?0:document.documentElement.classList.contains('kl')?27e4:Infinity))walletGo(wXpub,'wbal','whmsg',true)}
setInterval(walTick,3000);
async function walletGo(xin,boxid,msgid,still){
 const x=(xin||$('wx').value).trim(),own=boxid==='wbal';const box=$(boxid||'wres');if(!still)box.textContent='';const wm=$(msgid||'wmsg');
 if(!xin&&x&&!/^xpub/i.test(x)){try{localStorage.removeItem('xpub')}catch(e){}return addrGo(x)}
 if(!/^xpub[1-9A-HJ-NP-Za-km-z]{100,120}$/.test(x)){wm.textContent='Das sieht weder nach Adresse noch nach xpub aus (xpub beginnt mit „xpub“).';return}
 if(!still){wm.textContent='frage Server … (kann eine halbe Minute dauern)';$('wgo').disabled=true}
 let warte=30;if(own){wNext=Infinity;wNews=false}
 try{const j=await (await fetch('/api/wallet/view?xpub='+encodeURIComponent(x))).json();
  if(own&&x!==wXpub)return;/*inzwischen auf ein anderes Wallet umgeschaltet*/
  if(!j.ok){wm.textContent=j.error||'Fehler';return}
  wm.textContent='';
  if(own){warte=Math.min(600,Math.max(30,j.scanned/4));const s=JSON.stringify([x,j.confirmed,j.unconfirmed,j.next_receive,j.addresses]);if(still&&s===wSeen)return;wSeen=s;if(still)loadHist('still')}
  box.textContent='';
  if(!xin)try{localStorage.setItem('xpub',x)}catch(e){}
  const t=el('div','tile');t.appendChild(el('b',null,lbc(j.confirmed)));t.appendChild(el('span',null,'Guthaben'+(j.unconfirmed?' (unbestätigt '+lbc(j.unconfirmed)+')':'')));box.appendChild(t);
  const r=el('div','sm');r.style.marginTop='8px';r.appendChild(el('div','mut','Nächste freie Empfangsadresse'));const a=el('div',null,j.next_receive);if(boxid==='wbal')recvPaint(j.next_receive);a.style.cssText='font-family:ui-monospace,monospace;word-break:break-all';r.appendChild(a);{const qh=el('div');r.appendChild(qh);qrPut(qh,j.next_receive)}const cb=el('button','alt','Adresse kopieren');cb.style.marginTop='6px';cb.onclick=async()=>{try{await navigator.clipboard.writeText(j.next_receive);cb.textContent='kopiert'}catch(e){cb.textContent='bitte von Hand markieren'}};r.appendChild(cb);box.appendChild(r);
  const h=el('div','sm mut',j.addresses.length+' benutzte Adressen, '+j.scanned+' geprüft, Server '+j.server);h.style.marginTop='8px';box.appendChild(h);
  const l=el('div','slist');j.addresses.forEach(x=>{const d=el('div','stream');d.appendChild(el('div','sm',(x.chain?'Wechselgeld ':'Empfang ')+x.index+' · '+lbc(x.confirmed)));const q=el('div','sm mut',x.address);q.style.wordBreak='break-all';d.appendChild(q);l.appendChild(d)});box.appendChild(l);
 }catch(e){wm.textContent='nicht erreichbar'}finally{if(own&&x===wXpub)wNext=Date.now()+warte*1000;if(!still)$('wgo').disabled=false}
}
$('wgo').onclick=()=>walletGo();
$('wforget').onclick=()=>{$('wx').value='';$('wres').textContent='';$('wmsg').textContent='';try{localStorage.removeItem('xpub')}catch(e){}};
try{const sx=localStorage.getItem('xpub');if(sx)$('wx').value=sx}catch(e){}

async function wpost(path,pw){const r=await fetch('/api/wallet/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(pw===undefined?{}:{pw:pw})});return r.json()}
let wShownXpub='';
function showWords(phrase,box){box.textContent='';phrase.split(' ').forEach((w,i)=>{const d=el('div',null,(i+1)+'. '+w);d.style.cssText='padding:6px 8px;background:var(--soft);border-radius:8px';box.appendChild(d)})}
/*Weiteres Wallet: dieselben Formulare wie beim ersten, das bisherige bleibt unberührt*/
let wMore=false;
function walMore(on){wMore=on;showTab('wallet');window.scrollTo(0,0);wstate()}
$('wmoreno').onclick=()=>{$('wrcancel').onclick();['wpw1','wpw2'].forEach(i=>{$(i).value=''});$('wcmsg').textContent='';walMore(false)};
async function wstate(){
 let j;try{j=await (await fetch('/api/wallet/state')).json()}catch(e){return}
 if(!j.ok)return;
 wiz.w=!!j.exists;renderWiz();
 const creating=$('wwords').style.display!=='none';
 const on=j.exists&&!creating&&!wMore;$('wnone').parentNode.classList.toggle('wadd',wMore);
 $('wnone').style.display=(!j.exists||wMore)&&!creating?'':'none';$('wmoreinfo').hidden=!(wMore&&j.exists&&!creating);$('wrshow').parentNode.style.display=on||creating||$('wrest').style.display!=='none'?'none':'';
 ['whave','wsec','wrecv','wsup','wsend','wrm','whist','wlist2'].forEach(i=>{$(i).style.display=on?'':'none'});{const a=$('wadr');if(a)a.hidden=!on||!$('wadrbox').childElementCount}
 if(!on)return;
 const st=$('wstate');st.textContent=j.unlocked?'entsperrt':'gesperrt';st.className='tag'+(j.unlocked?' p':'');
 $('wexp').textContent=j.unlocked?(j.expires>86400*365?'bleibt offen bis zum Neustart oder Sperren':'sperrt automatisch in '+Math.ceil(j.expires/60)+' Min.'):'';
 $('wunlock').style.display=j.unlocked?'none':'';$('wlock').style.display=j.unlocked?'':'none';$('wpw').style.display=j.unlocked?'none':'';
 if(!j.unlocked)$('wrevbox').style.display=$('wrevbox').style.display;
 if(j.explorer)wExplorer=j.explorer;
 walList();
 loadSpv();
 if(j.xpub&&j.xpub!==wShownXpub){wShownXpub=j.xpub;wXpub=j.xpub;walletGo(j.xpub,'wbal','whmsg');loadHist()}
}
$('wcreate').onclick=async()=>{
 const a=$('wpw1').value,b=$('wpw2').value,m=$('wcmsg');
 if(a.length<12){m.textContent='Mindestens 12 Zeichen';return}
 if(a!==b){m.textContent='Die Passwörter sind nicht gleich';return}
 m.textContent='erzeuge … (dauert einen Moment)';$('wcreate').disabled=true;
 try{const j=await walPost('create',{pw:a,...(wMore?{more:1}:{})});
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';$('wpw1').value='';$('wpw2').value='';
  showWords(j.phrase,$('wlist'));$('wnone').style.display='none';$('wwords').style.display='';
 }catch(e){m.textContent='nicht erreichbar'}finally{$('wcreate').disabled=false}
};
$('wrshow').onclick=()=>{$('wrest').style.display='';$('wrshow').parentNode.style.display='none'};
function toastWr(t){let d=$('wrdone');if(!d){d=document.createElement('div');d.id='wrdone';d.className='card sm';$('wrest').parentNode.insertBefore(d,$('wrest'))}d.textContent=T0('Wallet übernommen.')+' '+t}
$('wrcancel').onclick=()=>{$('wrold').value='';$('wrfile').value='';$('wrest').style.display='none';$('wrshow').parentNode.style.display='';$('wrsrc').value='';$('wrpw1').value='';$('wrpw2').value='';$('wrmsg').textContent=''};
/*Wallet-Datei lesen; nur die Konten gehen an den Node (Einstellungen der alten App bleiben draußen)*/
async function wFile(inp){const f=inp.files&&inp.files[0];if(!f)return'';const t=await f.text();try{const j=JSON.parse(t);return JSON.stringify({accounts:j.accounts||[]})}catch(e){return t}}
function chFound(j){if(!j.ok)return j.error||'Fehler';const p=[];if(j.added.length)p.push(T0('Gefunden')+': '+j.added.join(', '));if(j.missing.length)p.push(T0('Schlüssel fehlt')+': '+j.missing.join(', ')+'. '+T0('Dafür brauchst du die alte Wallet-Datei.'));if((j.confirmed||[]).length)p.push(T0('Schon da und bestätigt')+': '+j.confirmed.join(', '));if(!p.length)p.push(j.known?T0('Alle Kanäle sind schon da.'):T0('In dieser Wallet wurde kein Kanal gefunden.'));return p.join(' · ')}
async function chFind(m){m.textContent=T0('suche Kanäle …');try{const j=await (await fetch('/api/wallet/channels/find',{method:'POST'})).json();m.textContent=chFound(j);if(j.ok&&j.added.length)loadChannels()}catch(e){m.textContent=T0('nicht erreichbar')}}
$('chfind').onclick=async()=>{$('chfind').disabled=true;await chFind($('chfindmsg'));$('chfind').disabled=false};
$('chkgo').onclick=async()=>{const m=$('chfindmsg'),b=$('chkgo');const src=await wFile($('chkfile'));if(!src){m.textContent=T0('Bitte die Wallet-Datei auswählen');return}if(!$('chkpw').value){m.textContent=T0('Bitte das Passwort eingeben');return}
 b.disabled=true;m.textContent=T0('lese …');try{const j=await (await fetch('/api/wallet/channels/import',{method:'POST',body:JSON.stringify({pw:$('chkpw').value,src:src})})).json();m.textContent=chFound(j);if(j.ok){$('chkpw').value='';$('chkfile').value='';loadChannels()}}catch(e){m.textContent=T0('nicht erreichbar')}b.disabled=false};
$('wrgo').onclick=async()=>{
 const src=(await wFile($('wrfile')))||$('wrsrc').value,a=$('wrpw1').value,b=$('wrpw2').value,m=$('wrmsg');
 if(!src.trim()){m.textContent='Bitte Wörter oder Dateiinhalt einfügen';return}
 if(a.length<12){m.textContent='Passwort: mindestens 12 Zeichen';return}
 if(a!==b){m.textContent='Die Passwörter sind nicht gleich';return}
 m.textContent='stelle her … (dauert einen Moment)';$('wrgo').disabled=true;
 try{const j=await (await fetch('/api/wallet/restore',{method:'POST',body:JSON.stringify({pw:a,src:src,oldpw:$('wrold').value,...(wMore?{more:1}:{})})})).json();
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  $('wrsrc').value='';$('wrpw1').value='';$('wrpw2').value='';$('wrold').value='';$('wrfile').value='';
  await chFind(m);if((j.notes||[]).length)m.textContent+=' · '+j.notes.map(x=>T0(x)).join(' · ');toastWr(m.textContent);m.textContent='';$('wrest').style.display='none';$('wrshow').parentNode.style.display='';if(wMore){walFresh();return}wShownXpub='';wstate()
 }catch(e){m.textContent='nicht erreichbar'}finally{$('wrgo').disabled=false}};
/*Ein neues Wallet ist da und aktiv*/
async function walFresh(){wMore=false;try{const j=await (await fetch('/api/wallet/state')).json();walClear(j.nr)}catch(e){}try{localStorage.setItem('tab','wallet')}catch(e){}setTimeout(()=>location.reload(),$('wrdone')?3500:0)}
/*Alle Wallets dieses Nodes*/
async function walList(){const b=$('wl2');let j;try{j=await (await fetch('/api/wallet/list')).json()}catch(e){return}if(!j.ok||b.querySelector('input'))return;b.textContent='';
 j.wallets.forEach(w=>{const r=el('div','wlr'),t=el('div','wlt'),n=el('b',null,w.name.replace(/^@/,'')),s=el('small','mut');t.translate=false;
  const ch=w.channels.map(c=>c.name.replace(/^@/,'')).filter(x=>x!==n.textContent);s.textContent=[T0(w.active?'aktiv':w.unlocked?'entsperrt':'gesperrt'),ch.join(', ')].filter(Boolean).join(' · ');t.append(n,s);r.appendChild(t);
  const k=(x,f)=>{const q=el('button','alt',x);q.type='button';q.onclick=()=>f(q);r.appendChild(q)};
  k('Umbenennen',q=>{const i=el('input','pf');i.type='text';i.maxLength=40;i.value=w.own;i.placeholder=w.name;i.setAttribute('aria-label',T0('Name des Wallets'));const save=async()=>{const x=await walPost('name',{nr:w.nr,name:i.value.trim()});if(!x.ok)rToast(T0(x.error||'Fehler'));i.remove();walList();paintWho()};n.replaceWith(i);s.hidden=true;q.textContent=T0('Speichern');q.onclick=save;i.onkeydown=e=>{if(e.key==='Enter')save();if(e.key==='Escape'){i.remove();walList()}};i.focus()});
  if(!w.active)k('Umschalten',q=>{q.disabled=true;walSwitch(w.nr).finally(()=>{q.disabled=false})});b.appendChild(r)})}
$('wlmore').onclick=()=>walMore(true);
$('wack').onchange=()=>{$('wdone').disabled=!$('wack').checked};
$('wdone').onclick=()=>{$('wlist').textContent='';$('wack').checked=false;$('wdone').disabled=true;$('wwords').style.display='none';if(wMore){walFresh();return}wShownXpub='';wstate()};
document.querySelectorAll('.acc>h2').forEach(h=>{h.tabIndex=0;h.setAttribute('role','button');
 const tg=()=>{const c=h.parentNode,was=c.classList.contains('open');document.querySelectorAll('.acc.open').forEach(x=>x.classList.remove('open'));if(!was){c.classList.add('open');c.scrollIntoView({behavior:'smooth',block:'nearest'})}};
 h.onclick=tg;h.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();tg()}}});
/* QR-Code (Byte-Modus, Fehlerkorrektur M, Version 1-10, bis 213 Bytes). Ohne Fremdbibliothek. */
const QR=(function(){
const ECPB=[10,16,26,18,24,16,18,22,22,26],NB=[1,1,1,2,2,4,4,4,5,5];
const EXP=new Array(512),LOG=new Array(256);
(function(){let x=1;for(let i=0;i<255;i++){EXP[i]=x;LOG[x]=i;x<<=1;if(x&256)x^=0x11d}for(let i=255;i<512;i++)EXP[i]=EXP[i-255]})();
const gmul=(a,b)=>a&&b?EXP[LOG[a]+LOG[b]]:0;
function rsGen(n){let g=[1];for(let i=0;i<n;i++){const h=new Array(g.length+1).fill(0);for(let j=0;j<g.length;j++){h[j]^=g[j];h[j+1]^=gmul(g[j],EXP[i])}g=h}return g}
function rsRem(data,n){const g=rsGen(n),r=new Array(n).fill(0);for(const b of data){const f=b^r.shift();r.push(0);for(let i=0;i<n;i++)r[i]^=gmul(g[i+1],f)}return r}
function rawMods(v){let r=(16*v+128)*v+64;if(v>=2){const a=Math.floor(v/7)+2;r-=(25*a-10)*a-55;if(v>=7)r-=36}return r}
function alignPos(v){if(v===1)return[];const a=Math.floor(v/7)+2,size=v*4+17,step=Math.ceil((v*4+4)/(a*2-2))*2,r=[6];for(let p=size-7;r.length<a;p-=step)r.splice(1,0,p);return r}
function encode(text){
 const bytes=Array.from(new TextEncoder().encode(text));let v=0;
 for(let t=1;t<=10;t++){const cap=Math.floor(rawMods(t)/8)-ECPB[t-1]*NB[t-1];if(bytes.length+(t>=10?3:2)<=cap){v=t;break}}
 if(!v)throw new Error('zu lang für QR');
 const total=Math.floor(rawMods(v)/8),nb=NB[v-1],ec=ECPB[v-1],dcw=total-ec*nb;
 const bits=[];const put=(val,n)=>{for(let i=n-1;i>=0;i--)bits.push((val>>>i)&1)};
 put(4,4);put(bytes.length,v>=10?16:8);bytes.forEach(b=>put(b,8));
 put(0,Math.min(4,dcw*8-bits.length));while(bits.length%8)bits.push(0);
 const data=[];for(let i=0;i<bits.length;i+=8){let b=0;for(let j=0;j<8;j++)b=b<<1|bits[i+j];data.push(b)}
 for(let p=0xec;data.length<dcw;p^=0xec^0x11)data.push(p);
 const nShort=nb-total%nb,sl=Math.floor(total/nb),blocks=[];
 for(let i=0,k=0;i<nb;i++){const len=sl-ec+(i<nShort?0:1);const d=data.slice(k,k+len);k+=len;blocks.push({d:d,e:rsRem(d,ec)})}
 const out=[];for(let i=0;i<blocks[blocks.length-1].d.length;i++)blocks.forEach((b,j)=>{if(i<b.d.length)out.push(b.d[i])});
 for(let i=0;i<ec;i++)blocks.forEach(b=>out.push(b.e[i]));
 return build(v,out)}
function build(v,cw){
 const n=v*4+17;let best=null,bestPen=1e9;
 for(let mask=0;mask<8;mask++){const m=makeMatrix(v,n,cw,mask),p=penalty(m,n);if(p<bestPen){bestPen=p;best=m}}
 return best}
function makeMatrix(v,n,cw,mask){
 const M=Array.from({length:n},()=>new Array(n).fill(false)),F=Array.from({length:n},()=>new Array(n).fill(false));
 const set=(x,y,d)=>{if(x>=0&&x<n&&y>=0&&y<n){M[y][x]=d;F[y][x]=true}};
 for(let i=0;i<n;i++){set(6,i,i%2===0);set(i,6,i%2===0)}
 const finder=(cx,cy)=>{for(let dy=-4;dy<=4;dy++)for(let dx=-4;dx<=4;dx++){const d=Math.max(Math.abs(dx),Math.abs(dy));set(cx+dx,cy+dy,d!==2&&d!==4)}};
 finder(3,3);finder(n-4,3);finder(3,n-4);
 const ap=alignPos(v);ap.forEach((cy,i)=>ap.forEach((cx,j)=>{if((i===0&&j===0)||(i===0&&j===ap.length-1)||(i===ap.length-1&&j===0))return;for(let dy=-2;dy<=2;dy++)for(let dx=-2;dx<=2;dx++)set(cx+dx,cy+dy,Math.max(Math.abs(dx),Math.abs(dy))!==1)}));
 // Format-Bits (ECC M = 00)
 const fmtData=(0<<3)|mask;let rem=fmtData;for(let i=0;i<10;i++)rem=(rem<<1)^((rem>>>9)*0x537);
 const fmt=((fmtData<<10)|rem)^0x5412,bit=i=>((fmt>>>i)&1)!==0;
 for(let i=0;i<=5;i++)set(8,i,bit(i));set(8,7,bit(6));set(8,8,bit(7));set(7,8,bit(8));for(let i=9;i<15;i++)set(14-i,8,bit(i));
 for(let i=0;i<8;i++)set(n-1-i,8,bit(i));for(let i=8;i<15;i++)set(8,n-15+i,bit(i));set(8,n-8,true);
 if(v>=7){let r=v;for(let i=0;i<12;i++)r=(r<<1)^((r>>>11)*0x1f25);const vb=(v<<12)|r;for(let i=0;i<18;i++){const b=((vb>>>i)&1)!==0,a=n-11+i%3,c=Math.floor(i/3);set(a,c,b);set(c,a,b)}}
 // Daten
 let k=0;const tb=cw.length*8;
 for(let right=n-1;right>=1;right-=2){if(right===6)right=5;for(let vert=0;vert<n;vert++)for(let j=0;j<2;j++){const x=right-j,up=((right+1)&2)===0,y=up?n-1-vert:vert;if(!F[y][x]&&k<tb){M[y][x]=((cw[k>>>3]>>>(7-(k&7)))&1)!==0;k++}}}
 for(let y=0;y<n;y++)for(let x=0;x<n;x++)if(!F[y][x]){let inv;switch(mask){case 0:inv=(x+y)%2===0;break;case 1:inv=y%2===0;break;case 2:inv=x%3===0;break;case 3:inv=(x+y)%3===0;break;case 4:inv=(Math.floor(x/3)+Math.floor(y/2))%2===0;break;case 5:inv=x*y%2+x*y%3===0;break;case 6:inv=(x*y%2+x*y%3)%2===0;break;default:inv=((x+y)%2+x*y%3)%2===0}if(inv)M[y][x]=!M[y][x]}
 return M}
function penalty(M,n){let p=0;
 for(let pass=0;pass<2;pass++){for(let a=0;a<n;a++){let run=1;for(let b=1;b<n;b++){const c=pass?M[b][a]:M[a][b],pc=pass?M[b-1][a]:M[a][b-1];if(c===pc){run++;if(run===5)p+=3;else if(run>5)p++}else run=1}}}
 for(let y=0;y<n-1;y++)for(let x=0;x<n-1;x++){const c=M[y][x];if(c===M[y][x+1]&&c===M[y+1][x]&&c===M[y+1][x+1])p+=3}
 let dark=0;for(const r of M)for(const c of r)if(c)dark++;p+=Math.floor(Math.abs(dark*20-n*n*10)/(n*n))*10;return p}
function svg(text,px,fg,bg){const M=encode(text),n=M.length,q=4,s=n+q*2;let d='';for(let y=0;y<n;y++)for(let x=0;x<n;x++)if(M[y][x])d+='M'+(x+q)+' '+(y+q)+'h1v1h-1z';
 return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+s+' '+s+'" width="'+px+'" height="'+px+'" shape-rendering="crispEdges"><rect width="'+s+'" height="'+s+'" fill="'+(bg||'#fff')+'"/><path d="'+d+'" fill="'+(fg||'#000')+'"/></svg>'}
return{svg:svg,matrix:encode}})();

/* Anzeige: QR-Code unter einer Adresse, antippen vergrößert. Einstellung "qr": off | recv | all */
function qrBox(text,px){const w=document.createElement('div');w.className='qrbox';let big=false;
 const draw=()=>{try{w.innerHTML=QR.svg(text,big?300:px||150,'#000','#fff')}catch(e){w.textContent=''}};
 draw();w.title=T0('Antippen zum Vergrößern');w.style.cssText='display:inline-block;margin-top:8px;padding:6px;background:#fff;border-radius:10px;cursor:zoom-in;line-height:0';
 w.onclick=()=>{big=!big;draw()};return w}
function qrPut(host,text){if(!host)return;host.textContent='';if(!text)return;host.appendChild(qrBox(text))}
function recvPaint(a){const b=$('wrecvbox');if(b)b.textContent=a||'–';qrPut($('wrecvqr'),a);const k=$('wrecvcp');if(k)k.onclick=async()=>{try{await navigator.clipboard.writeText(a);$('wrecvmsg').textContent=T0('Kopiert')}catch(e){$('wrecvmsg').textContent=T0('Nicht kopiert, bitte von Hand markieren')}}}
$('wunlock').onclick=async()=>{const m=$('whmsg');m.textContent='prüfe …';
 try{const j=await wpost('unlock',$('wpw').value);$('wpw').value='';if(!j.ok){m.textContent=j.error||'Fehler';return}m.textContent='';wstate()}catch(e){m.textContent='nicht erreichbar'}};
$('wrmgo').onclick=async()=>{const m=$('wrmmsg'),pw=$('wrmpw').value;
 if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 if(!['ENTFERNEN','REMOVE'].includes($('wrmok').value.trim())){m.textContent='Zur Bestätigung ENTFERNEN eintippen';return}
 $('wrmgo').disabled=true;m.textContent='entferne …';
 try{const j=await wpost('remove',pw);$('wrmpw').value='';if(!j.ok){m.textContent=j.error||'Fehler';return}
  try{localStorage.setItem('lo','0')}catch(e){}walClear(0);
  m.textContent='Wallet entfernt. Neu einrichten geht mit den 12 Wörtern.';setTimeout(()=>location.reload(),1800)
 }catch(e){m.textContent='nicht erreichbar'}finally{$('wrmgo').disabled=false}};
$('wlock').onclick=async()=>{await wpost('lock');$('wrevbox').style.display='none';$('wrevbox').textContent='';$('wreveal').textContent='Wörter anzeigen';wstate()};
$('wreveal').onclick=async()=>{const m=$('wrmsg');const box=$('wrevbox');
 if(box.style.display!=='none'){box.style.display='none';box.textContent='';$('wreveal').textContent='Wörter anzeigen';return}
 const pw=$('wrpw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='prüfe …';
 try{const j=await wpost('reveal',pw);$('wrpw').value='';if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='Nach dem Aufschreiben wieder verbergen.';showWords(j.phrase,box);box.style.cssText='display:grid;grid-template-columns:repeat(2,1fr);gap:6px;font-family:ui-monospace,monospace;margin-top:8px';$('wreveal').textContent='Wörter verbergen';
 }catch(e){m.textContent='nicht erreichbar'}};



async function loadSpv(){
 try{const j=await (await fetch('/api/spv')).json();const b=$('spvline');if(!b)return;
  if(!j.enabled){b.textContent='Eigene Prüfung der Blockkette ist aus.';return}
  let s;
  if(j.syncing)s='Blockkette wird geprüft: Block '+(j.height>=0?j.height.toLocaleString():0)+(j.hub_tip?' von '+j.hub_tip.toLocaleString():'')+' (beim ersten Mal dauert das einige Minuten)';
  else if(j.error)s='Prüfung der Blockkette: '+j.error;
  else if(j.height>=0){const age=j.tip_age;s='Blockkette selbst geprüft bis Block '+j.height.toLocaleString()+(age>=0?' (letzter Block vor '+(age<3600?Math.round(age/60)+' Min.':Math.round(age/3600)+' Std.')+')':'')+'. Bis Block '+j.checkpointed_until.toLocaleString()+' über Checkpoints, danach Block für Block mit Arbeitsnachweis.'}
  else s='Blockkette noch nicht geladen …';
  b.textContent=s}catch(e){}
}
// ---- Verlauf
let wXpub='',HI={items:[],total:0},hRun=0,hStill=false;
/*Der Node gibt immer 100 Zahlungen auf einmal her. Kommt zwischendurch eine neue dazu, steht keine doppelt da*/
async function histPage(from){const j=await (await fetch('/api/wallet/history?xpub='+encodeURIComponent(wXpub)+'&from='+from)).json();if(!j.ok)throw new Error(j.error||'Fehler');return j}
/*Ohne Angabe von vorn, mit `true` ältere dazu, mit 'still' nur Neues oben dazu: Was schon geladen ist, bleibt stehen*/
async function loadHist(art){
 const still=art==='still';if(!wXpub)return;if(still&&$('hrefresh').disabled){hStill=true;return}hStill=false;
 const me=++hRun,m=$('hmsg'),b=$('hlist'),alt=art===true?HI.items:[];if(!still)m.textContent='lade … (kann etwas dauern)';$('hrefresh').disabled=$('hmore').disabled=true;
 /*Wird inzwischen neu geladen, gilt nur die jüngste Antwort*/
 try{const j=await histPage(alt.length);if(me!==hRun)return;const da=new Set(alt.map(x=>x.txid)),neu=j.items.filter(x=>!da.has(x.txid));
  if(still){const d=new Set(j.items.map(x=>x.txid)),rest=HI.items.filter(x=>!d.has(x.txid));if(rest.length<HI.items.length)neu.push(...rest)}
  HI={items:alt.concat(neu),total:j.total};m.textContent='';if(!alt.length)b.textContent='';if(neu.length||!alt.length)histRows(neu,b);
  const rest=HI.total-HI.items.length;$('hmore').hidden=rest<=0;$('hmore').textContent=T0('Ältere laden')+' ('+HI.items.length+' '+T0('von')+' '+HI.total+')';$('hcsv').hidden=!HI.total
 }catch(e){if(me===hRun)m.textContent=e instanceof TypeError?'nicht erreichbar':e.message}finally{if(me===hRun){$('hrefresh').disabled=$('hmore').disabled=false;if(hStill)loadHist('still')}}
}
$('hmore').onclick=()=>loadHist(true);
/*Alle Zahlungen als Tabelle, die älteste zuerst, mit dem freien Guthaben danach*/
$('hcsv').onclick=async()=>{const m=$('hmsg'),b=$('hcsv');b.disabled=true;
 try{let l=[],total=1;while(l.length<total){m.textContent=T0('hole alle Zahlungen')+' … '+(l.length?l.length+' '+T0('von')+' '+total:'');const j=await histPage(l.length);total=j.total;if(!j.items.length)break;l=l.concat(j.items)}
  /*Im selben Block zuerst, was hereinkommt, sonst sähe das Guthaben dazwischen negativ aus*/
  const da=new Set(),h=x=>x.height>0?x.height:1e12;l=l.filter(x=>!da.has(x.txid)&&da.add(x.txid)).sort((a,b)=>h(a)-h(b)||b.net-a.net);
  /*Trennzeichen und Komma so, wie Excel und LibreOffice sie in der Sprache erwarten*/
  const de=LANG==='de',z=n=>{const s=n<0?'-':'';n=Math.abs(n);return s+Math.floor(n/1e8)+(de?',':'.')+String(n%1e8).padStart(8,'0')},p=n=>String(n).padStart(2,'0'),/*Namen kommen von anderen: Was wie eine Formel aussieht, soll Text bleiben*/q=v=>'"'+String(v).replace(/^(?=[=+-]|@.*[(|!])/,"'").replace(/"/g,'""')+'"';let g=0;
  const r=[(de?['Datum','Uhrzeit','Art','Betrag (LBC)','Gebühr (LBC)','Gebundenes Trinkgeld (LBC)','Freies Guthaben danach (LBC)','Eintrag','Claim-ID','Block','Transaktion']:['Date','Time','Type','Amount (LBC)','Fee (LBC)','Tied tip (LBC)','Free balance afterwards (LBC)','Entry','Claim ID','Block','Transaction']).map(q)];
  l.forEach(x=>{g+=x.net;const d=x.time?new Date(x.time*1000):null;r.push([d?d.getFullYear()+'-'+p(d.getMonth()+1)+'-'+p(d.getDate()):'',d?p(d.getHours())+':'+p(d.getMinutes())+':'+p(d.getSeconds()):'',q(payKind(x.kind)),z(x.net),x.fee!==null&&x.net<0?z(x.fee):'',x.tip?z(x.tip):'',z(g),q(x.name||''),x.claim||'',x.height>0?x.height:'',x.txid])});
  const a=el('a');a.href=URL.createObjectURL(new Blob(['\ufeff'+r.map(x=>x.join(de?';':',')).join('\r\n')+'\r\n'],{type:'text/csv'}));a.download=(de?'lbc-zahlungen-':'lbc-payments-')+new Date().toISOString().slice(0,10)+'.csv';document.body.appendChild(a);a.click();setTimeout(()=>{URL.revokeObjectURL(a.href);a.remove()},1000);
  m.textContent=l.length+' '+T0('Zahlungen gespeichert')
 }catch(e){m.textContent=e instanceof TypeError?'nicht erreichbar':e.message}finally{b.disabled=false}};
$('hrefresh').onclick=()=>{loadHist();if(wNext<Infinity){wNext=0;walTick()}};

// ---- Senden
let sQuote=null;
function sReset(){sQuote=null;$('sbox').style.display='none';$('spw').value='';$('ssum').textContent=''}
async function wjson(path,obj){const r=await fetch('/api/wallet/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
$('smax').onchange=()=>{$('samt').disabled=$('smax').checked;sReset()};
$('sto').oninput=sReset;$('samt').oninput=sReset;
$('sprev').onclick=async()=>{
 const m=$('smsg');sReset();$('sdone').textContent='';
 const to=$('sto').value.trim(),amount=$('smax').checked?'max':$('samt').value.trim();
 if(!to||!amount){m.textContent='Adresse und Betrag angeben';return}
 m.textContent='prüfe Münzen beim Server … (kann etwas dauern)';$('sprev').disabled=true;
 try{const j=await wjson('preview',{to:to,amount:amount});
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';sQuote={to:to,amount:amount,expect_amount:j.amount,expect_fee:j.fee};
  const s=$('ssum');s.textContent='';
  [['An',j.to],['Betrag',lbc(j.amount)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Gesamt',lbc(j.amount+j.fee)],['Wechselgeld',j.change?lbc(j.change)+' an '+j.change_address:'keines'],['Münzen',String(j.inputs)]].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(el('b',null,r[1]));s.appendChild(d)});
  $('sbox').style.display='';
 }catch(e){m.textContent='nicht erreichbar'}finally{$('sprev').disabled=false}
};
$('scancel').onclick=()=>{sReset();$('smsg').textContent=''};
$('ssend').onclick=async()=>{
 if(!sQuote)return;const m=$('smsg');const pw=$('spw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('ssend').disabled=true;
 try{const j=await wjson('send',Object.assign({pw:pw},sQuote));$('spw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';sReset();const sd=$('sdone');sd.textContent='Gesendet. Transaktion ';sd.appendChild(txLink(j.txid));wShownXpub='';wstate();loadSent();
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst Verlauf und Guthaben, bevor du es nochmal versuchst.'}finally{$('ssend').disabled=false}
};
async function loadSent(){try{const j=await (await fetch('/api/wallet/sent')).json();const b=$('shist');b.textContent='';if(!j.sent||!j.sent.length)return;b.appendChild(el('div','mut','Zuletzt gesendet'));
 j.sent.slice(0,10).forEach(x=>{const d=el('div',null,new Date(x.time*1000).toLocaleString()+' · '+lbc(x.amount)+' · Gebühr '+lbc(x.fee));const q=el('div','mut',x.to+' · ');q.style.wordBreak='break-all';q.appendChild(txLink(x.txid,true));d.appendChild(q);b.appendChild(d)})}catch(e){}}
loadSent();

let tipCtx=null,tipQuote=null;
function tipReset(){tipQuote=null;$('tdbox').style.display='none';$('tdpw').value='';$('tdsum').textContent=''}
function tipOpen(name,id,title,mode){tipCtx={name:name||'',id:id};$('tdamt').value=lsGet('tipdef','')||'0.01';$('tdmodes').style.display='';{const r=document.querySelector('input[name=tdmode][value='+(mode==='support'?'support':'tip')+']');if(r)r.checked=true}$('tdtitle').textContent=mode==='support'?'Unterstützen':'Tip senden';$('tdprev').textContent='Prüfen';tipReset();$('tdmsg').textContent='';$('tddone').textContent='';$('tdwho').textContent=title||name||id;$('tipdlg').style.display='flex'}
function tipMode(){const r=document.querySelector('input[name=tdmode]:checked');return r?r.value:'tip'}
document.querySelectorAll('#tdq button').forEach(b=>{b.onclick=()=>{$('tdamt').value=b.dataset.a;tipReset?.()}});
$('ptip').onclick=()=>{if(playClaim)tipOpen('',playClaim,$('playtitle').textContent)};
$('pmore').onclick=async()=>{if(!playClaim)return;let x=null;try{const j=await (await fetch('/api/claims?ids='+encodeURIComponent(playClaim))).json();x=j&&j.ok&&j.items&&j.items[0]}catch(e){}
 if(!x)x={claim_id:playClaim,name:(playInfo&&playInfo.name)||'',title:$('playtitle').textContent,sd_hash:(playInfo&&playInfo.sd)||'',size:(playInfo&&playInfo.size)||0};
 if(!x.name){claimMsg('Dieses Video lässt sich nicht zu Listen hinzufügen (Name unbekannt)');return}lsMenu(x)};
$('tdclose').onclick=()=>{$('tipdlg').style.display='none';tipReset();tipCtx=null};
$('tipdlg').onclick=e=>{if(e.target===$('tipdlg'))$('tdclose').onclick()};
$('tdamt').oninput=tipReset;document.querySelectorAll('input[name=tdmode]').forEach(r=>r.onchange=tipReset);
function supOpen(s){tipCtx={un:{txid:s.txid,vout:s.vout}};$('tdmodes').style.display='none';$('tdtitle').textContent='Support zurückholen';$('tdwho').textContent=s.name+' · '+lbc(s.value);$('tdprev').textContent='Prüfen';tipReset();$('tdmsg').textContent='';$('tddone').textContent='';$('tipdlg').style.display='flex'}
async function supLoad(){const m=$('supmsg'),b=$('suplist');m.textContent='lade …';
 try{const j=await (await fetch('/api/supports')).json();if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent=j.supports.length?'':'keine gefunden';b.textContent='';
  j.supports.forEach(s=>{const d=el('div','stream');const l=el('div',null,s.name+' · '+lbc(s.value));l.style.wordBreak='break-all';d.appendChild(l);d.appendChild(el('div','mut sm','Claim '+s.claim_id.slice(0,10)+'… · Block '+s.height));const bt=el('button','alt','Zurückholen');bt.onclick=()=>supOpen(s);d.appendChild(bt);b.appendChild(d)})
 }catch(e){m.textContent='nicht erreichbar'}}
$('supload').onclick=supLoad;
async function unPost(path,obj){const r=await fetch('/api/unsupport/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
async function tipPost(path,obj){const r=await fetch('/api/tip/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
$('tdprev').onclick=async()=>{
 const m=$('tdmsg');tipReset();$('tddone').textContent='';if(!tipCtx)return;
 const un=tipCtx.un;const amount=$('tdamt').value.trim().replace(',','.');if(!un&&!amount){m.textContent='Betrag angeben';return}
 const mode=un?'unsupport':tipMode();m.textContent='prüfe Claim und Münzen … (kann etwas dauern)';$('tdprev').disabled=true;
 try{const j=un?await unPost('preview',un):await tipPost('preview',{name:tipCtx.name,claim_id:tipCtx.id,amount:amount,mode:mode});
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  if(un){m.textContent='';tipQuote={un:un,expect_amount:j.amount,expect_fee:j.fee};const s=$('tdsum');s.textContent='';
   [['Art','Support zurückholen'],['Von',j.name],['Zurück an',j.to],['Du bekommst',lbc(j.amount)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')']].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(el('b',null,r[1]));s.appendChild(d)});$('tdbox').style.display='';return}
  m.textContent='';tipQuote={name:j.name,claim_id:j.claim_id,amount:amount,mode:mode,expect_amount:j.amount,expect_fee:j.fee};
  const s=$('tdsum');s.textContent='';
  [['Art',mode==='tip'?'Tip':'Unterstützen'],['Video',(j.title||j.name)],['Empfänger',mode==='tip'?j.to:'du selbst (gebunden)'],['Betrag',lbc(j.amount)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Gesamt',lbc(j.amount+j.fee)]].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(el('b',null,r[1]));s.appendChild(d)});
  $('tdbox').style.display='';
 }catch(e){m.textContent='nicht erreichbar'}finally{$('tdprev').disabled=false}
};
$('tdsend').onclick=async()=>{
 if(!tipQuote)return;const m=$('tdmsg');const pw=$('tdpw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('tdsend').disabled=true;
 try{const j=tipQuote.un?await unPost('send',{pw:pw,txid:tipQuote.un.txid,vout:tipQuote.un.vout,expect_amount:tipQuote.expect_amount,expect_fee:tipQuote.expect_fee}):await tipPost('send',Object.assign({pw:pw},tipQuote));$('tdpw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';tipReset();const d=$('tddone');d.textContent='Gesendet. Transaktion ';d.appendChild(txLink(j.txid));wShownXpub='';wstate();loadSent();
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst Verlauf und Guthaben, bevor du es nochmal versuchst.'}finally{$('tdsend').disabled=false}
};

let loadFail=0,bRev=-1;
/*Hat der Node etwas Neues gemeldet, etwa eine Zahlung, gleich nach dem Guthaben sehen, auch wenn gerade eine andere Seite offen ist*/
function walNews(s){if(!s)return;if(bRev>=0&&s[1]!==bRev){wNews=true;if(wNext<Infinity)wNext=0}bRev=s[1]}
async function load(){try{const j=await (await fetch('/api/status')).json();loadFail=0;show(j);if(window.bellStat)bellStat(j.bell);walStat(j.wal);walNews(j.bell)}catch(e){
 /* ein einzelner Aussetzer (Tunnel, Mobilfunk) ist kein Ausfall: erst nach zwei Fehlern in Folge rot, vorher kurz nochmal versuchen */
 if(++loadFail<2){setTimeout(load,2500);return}
 light(1,'bad','Node nicht erreichbar','keine Antwort, Verbindung oder Node prüfen (läuft der Tunnel noch?)')}}
let srvMeta=null,metaSent={},metaRun=0;/*Abgleich der ganzen Liste läuft schon*/
async function metaPull(){try{const j=await (await fetch('/api/meta')).json();if(!j.ok)return;srvMeta=j.meta||{};let ch=false;for(const sd in srvMeta){const m=srvMeta[sd];if(m.ch)m.ch=cleanName(m.ch)}/*überall ohne @, wie auf den Karten*/
 /* Eigene Kopie: Sonst änderte ein nachgetragenes Datum auch srvMeta, und der Node erführe nie davon */
 for(const sd in srvMeta){if(!metaMap[sd]){metaMap[sd]=Object.assign({},srvMeta[sd]);ch=true}else{const o=metaMap[sd],n=srvMeta[sd];for(const k in n){if(!o[k]&&n[k]){o[k]=n[k];ch=true}}}}
 if(ch){metaSave();libSig='';showStreams()}}catch(e){}}
/* Verglichen und geschickt werden nur die Felder, die der Server speichert (der Browser hat zusätzlich z. B. "am"; sonst gälte jeder Eintrag bei jedem Laden als geändert) */
const META_KEYS=['t','th','ch','cid','rt','id'];
const metaSig=m=>META_KEYS.map(k=>m[k]==null?'':String(m[k])).join('\u0001');
async function metaPush(list){
 if(GUEST)return;
 const out=[];for(const sd of list){const m=metaMap[sd];if(!m||!(m.t||m.th||m.ch||m.id))continue;const s=metaSig(m);if(metaSent[sd]===s)continue;
  const sm=srvMeta&&srvMeta[sd];if(sm&&metaSig(sm)===s){metaSent[sd]=s;continue}out.push([sd,s,m])}
 for(let i=0;i<out.length;i+=12){const part=out.slice(i,i+12);const o={};part.forEach(p=>{const e={};META_KEYS.forEach(k=>{if(p[2][k]!=null)e[k]=p[2][k]});o[p[0]]=e});
  try{const j=await (await fetch('/api/meta',{method:'POST',body:JSON.stringify(o)})).json();if(j.ok)part.forEach(p=>metaSent[p[0]]=p[1])}catch(e){break}}}
/* Einsatz und Datum aus der Chain nachtragen. Der Einsatz steht nur auf den Karten, deshalb fragt die Seite ihn nur für die ab, die zu sehen sind (seen).
   Das Datum braucht die Sortierung für alle, danach kennt es der Node. Wer keines hat, wird erst nach 30 Tagen wieder gefragt. */
let clTried=new Set(),clNone={};try{clNone=JSON.parse(localStorage.getItem('smeta0')||'{}')||{}}catch(e){}
async function fillClaims(list,seen){if(GUEST)return;const need=[],by={},day=Math.floor(Date.now()/864e5);
 for(const x of list){const m=metaMap[x.sd];if(!m||!m.id||clTried.has(m.id))continue;
  if((m.rt||day-(clNone[m.id]||0)<30)&&(!seen||m.am!==undefined))continue;
  if(!by[m.id])need.push(m.id);(by[m.id]=by[m.id]||[]).push(x.sd)}
 for(let i=0;i<need.length;i+=30){const part=need.slice(i,i+30).filter(id=>!clTried.has(id));if(!part.length)continue;part.forEach(id=>clTried.add(id));
  try{const j=await (await fetch('/api/claims?ids='+part.join(','))).json();if(!j.ok)continue;const of=id=>(by[id]||[]).map(sd=>metaMap[sd]).filter(Boolean);
   (j.items||[]).forEach(it=>of(it.claim_id).forEach(m=>{m.am=it.amount||0;m.ea=it.effective_amount||0;if(!m.rt&&it.release_time)m.rt=it.release_time;if(!m.nm)m.nm=it.name||''}));
   part.forEach(id=>of(id).forEach(m=>{if(m.am===undefined)m.am=0;if(!m.rt)clNone[id]=day}));
   try{localStorage.setItem('smeta0',JSON.stringify(clNone))}catch(e){}metaSave();libSig='';showStreams()}catch(e){}}}
function libFill(){if($('streams').offsetParent)fillClaims(libNow,1)}
async function loadStreams(){try{const l=await (await fetch('/api/streams')).json();if(!Array.isArray(l))return;showStreams(l);fillClaims(l);libFill();
 if(srvMeta===null)await metaPull();if(!metaRun){metaRun=1;metaPush(l.map(x=>x.sd)).finally(()=>{metaRun=0})}}catch(e){}}
$('set_vis').onchange=async()=>{const r=await fetch('/api/visible/'+(cur.visible?0:1),{method:'POST'});show(await r.json());$('msg').textContent='Gespeichert, gilt sofort.'};



