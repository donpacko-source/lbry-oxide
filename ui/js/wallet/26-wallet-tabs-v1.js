/*WALLET-TABS-V1*/
(function(){
const s=document.querySelector('section[data-tab=wallet]');if(!s)return;
const $=id=>document.getElementById(id);
const map={whave:'ov send more',wsup:'ov',wsend:'send',wrecv:'recv',whist:'hist',wlist2:'more',wsec:'more',wview:'more',wrm:'more'};
Object.keys(map).forEach(id=>{const e=$(id);if(e)e.dataset.wpc=map[id]});
['wsend','wrecv','wsup','wlist2','wsec','wview','wrm','whist'].forEach(id=>{const e=$(id);if(e)e.classList.add('open')});
['wsup','wlist2','wsec','wview','wrm'].forEach(id=>{const h=document.querySelector('#'+id+'>h2');if(h)h.tabIndex=-1});
const ad=document.createElement('div');ad.className='card';ad.id='wadr';ad.dataset.wpc='recv';ad.hidden=true;ad.innerHTML='<h2>Alle Adressen</h2><div class="mut sm" style="margin-top:6px;line-height:1.5;max-width:70ch">Eine Zahlung gibt immer ganze Münzen aus. Der Rest kommt als Wechselgeld auf eine neue Adresse deiner Wallet. Ein Explorer zeigt das wie eine Zahlung an jemand Fremden, das Geld gehört aber weiter dir.</div><div id="wadrbox" style="margin-top:8px"></div>';
const rc=$('wrecv');if(rc&&rc.parentNode)rc.parentNode.insertBefore(ad,rc.nextSibling);
const NI=[['ov','Übersicht'],['send','Senden'],['recv','Empfangen'],['hist','Verlauf'],['trade','Handel'],['more','Mehr']];
let cur='ov';
const bar=document.createElement('div');bar.className='fchips ntb ownonly';bar.id='ntb_wal';bar.hidden=true;
NI.forEach(([k,t])=>{const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k=k;b.textContent=t;b.onclick=()=>set(k);bar.appendChild(b)});
s.insertBefore(bar,s.firstChild);
function set(k){cur=k;if(k==='trade')teil('handel').then(()=>window.kdLoad()).catch(()=>{});s.dataset.wg=k;if(k==='more')teil('kette').then(()=>window.keLoad()).catch(()=>{});bar.querySelectorAll('.fc').forEach(b=>b.classList.toggle('on',b.dataset.k===k));try{window.scrollTo(0,0)}catch(e){}}
window.walSet=set;
function sync(){const hv=$('whave');const on=!!hv&&hv.style.display!=='none';bar.hidden=!on;{const i=$('wimp');if(i)i.hidden=!on}if(on)s.dataset.wb='1';else delete s.dataset.wb}
set('ov');sync();
const hv=$('whave');if(hv)try{new MutationObserver(sync).observe(hv,{attributes:true,attributeFilter:['style']})}catch(e){}
const wb=$('wbal');
if(wb)try{new MutationObserver(()=>{const l=wb.querySelector(':scope>.slist');if(!l)return;const p=l.previousElementSibling,b=$('wadrbox');b.textContent='';if(p&&p.classList.contains('mut'))b.appendChild(p);b.appendChild(l);ad.hidden=false}).observe(wb,{childList:true})}catch(e){}
/*Ganz oben in der Übersicht: Kanäle suchen, Wallet-Datei oder Kanal-Schlüssel einlesen (nur wenn es schon ein Wallet gibt)*/
const T=x=>window.tr?window.tr(x):x,mk=(t,c,x,st)=>{const e=document.createElement(t);if(c)e.className=c;if(x)e.textContent=T(x);if(st)e.style.cssText=st;return e};
const wi=mk('div','inl');wi.id='wimp';wi.dataset.wpc='ov';wi.style.cssText='gap:8px;flex-wrap:wrap;margin:4px 0 10px';wi.hidden=true;
[['Datei oder Schlüssel einlesen',()=>window.keyFileOpen()],['Meine Kanäle suchen',()=>chFindOpen()]].forEach(([t,f])=>{const b=mk('button','alt',t,'border:1px solid var(--bd)');b.type='button';b.onclick=f;wi.appendChild(b)});
if(hv)hv.parentNode.insertBefore(wi,hv);sync();
window.keyFileOpen=()=>{const d=mk('div','fdlg'),b=mk('div','fbox');d.id='kfdlg';b.setAttribute('role','dialog');const h=mk('div','fh');h.appendChild(mk('b',null,'Datei oder Schlüssel einlesen'));const x=mk('button','ghost','Schließen');x.type='button';const shut=()=>{d.querySelectorAll('input,textarea').forEach(i=>i.value='');d.remove()};x.onclick=shut;d.onclick=e=>{if(e.target===d)shut()};h.appendChild(x);b.appendChild(h);
 const p=(t,st)=>b.appendChild(mk('div','sm mut',t,'margin-top:10px;line-height:1.5;'+(st||''))),ip='margin-top:8px;width:100%;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';
 p('Übernimmt alte Kanäle aus LBRY Desktop in diese Wallet. Wähle die Wallet-Datei (default_wallet) oder füge den Kanal-Schlüssel ein.');
 const f=mk('input',null,null,'margin-top:10px;width:100%');f.type='file';f.id='kf_f';f.setAttribute('aria-label',T('Wallet-Datei'));b.appendChild(f);
 const k=mk('textarea',null,null,ip+';font-family:monospace;font-size:12px');k.id='kf_k';k.rows=3;k.placeholder=T('Oder Schlüssel einfügen')+' (-----BEGIN …)';k.spellcheck=false;k.autocapitalize='none';k.autocomplete='off';b.appendChild(k);
 const pw=mk('input',null,null,ip);pw.type='password';pw.id='kf_p';pw.placeholder=T('Wallet-Passwort dieses Nodes');pw.autocomplete='current-password';b.appendChild(pw);
 const r=mk('div','inl',null,'margin-top:10px'),g=mk('button',null,'Schlüssel übernehmen');g.type='button';g.id='kf_g';r.appendChild(g);b.appendChild(r);const m=mk('div','sm',null,'margin-top:8px;line-height:1.5;word-break:break-word');m.id='kf_m';b.appendChild(m);
 p('Übernommen werden nur Kanal-Schlüssel, nicht das Guthaben. LBC aus einer anderen Wallet sendest du einfach an deine Adresse unter „Empfangen“.');
 g.onclick=async()=>{let src=await wFile(f);const t=k.value.trim();if(!src&&t){const a=t.match(/-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]+?-----END [A-Z ]*PRIVATE KEY-----/g);if(a){const c={};a.forEach((z,i)=>c['k'+i]=z);src=JSON.stringify({accounts:[{certificates:c}]})}else if(t[0]==='{')src=t;else{m.textContent=T('Das ist kein Kanal-Schlüssel. Er beginnt mit -----BEGIN.');return}}
  if(!src){m.textContent=T('Bitte eine Datei wählen oder einen Schlüssel einfügen');return}if(!pw.value){m.textContent=T('Bitte das Passwort eingeben');return}
  g.disabled=true;m.textContent=T('lese …');try{const j=await (await fetch('/api/wallet/channels/import',{method:'POST',body:JSON.stringify({pw:pw.value,src:src})})).json();m.textContent=j.ok?chFound(j):T(j.error||'Fehler');if(j.ok){pw.value=k.value=f.value='';loadChannels()}}catch(e){m.textContent=T('nicht erreichbar')}g.disabled=false};
 d.appendChild(b);document.body.appendChild(d)};
const rs=$('wrshow');if(rs&&rs.parentNode)rs.parentNode.dataset.wpc='none';
/*Ohne Wallet gibt es keine Reiter: Die Blockchain-Karte steht dann direkt auf der Seite*/
addEventListener('load',()=>{const st=window.showTab;if(typeof st==='function')window.showTab=function(n){const r=st.apply(this,arguments);if(n==='wallet')setTimeout(()=>{if(!s.dataset.wb||cur==='more')teil('kette').then(()=>window.keLoad()).catch(()=>{})},600);return r}});
const mb=document.querySelector('#side [data-go=wallet]');if(mb)mb.addEventListener('click',()=>set('ov'),true);
})();
