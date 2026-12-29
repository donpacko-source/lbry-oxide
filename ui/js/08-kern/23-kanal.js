/* ---- Kanal ---- */
let chQuote=null;
function chReset(){chQuote=null;$('chbox').style.display='none';$('chpw').value='';$('chsum').textContent=''}
async function cjson(path,obj){const r=await fetch('/api/channel/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
function chBody(){return {name:$('chname').value.trim(),bid:$('chbid').value.trim(),title:$('chtitle').value.trim()}}
['chname','chbid','chtitle'].forEach(i=>$(i).oninput=chReset);
$('chprev').onclick=async()=>{
 const m=$('chmsg');chReset();$('chdone').textContent='';
 const b=chBody();if(!b.name){m.textContent='Name eingeben';return}
 m.textContent='prüfe Namen und Münzen beim Server … (kann etwas dauern)';$('chprev').disabled=true;
 try{const j=await cjson('preview',b);
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  if(j.taken){m.textContent=j.name+' ist schon vergeben (Einsatz des Besitzers '+lbc(j.owner_amount)+', ID '+j.claim_id.slice(0,10)+'…). Nimm einen anderen Namen, z. B. mit Zusatz.';return}
  m.textContent=j.name+' ist frei.';chQuote=Object.assign({},b,{expect_bid:j.bid,expect_fee:j.fee});
  const s=$('chsum');s.textContent='';
  [['Name',j.name],['Einsatz',lbc(j.bid)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Gesamt',lbc(j.bid+j.fee)],['Wechselgeld',j.change?lbc(j.change):'keines'],['Münzen',String(j.inputs)]].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(el('b',null,r[1]));s.appendChild(d)});
  $('chbox').style.display='';
 }catch(e){m.textContent='nicht erreichbar'}finally{$('chprev').disabled=false}
};
$('chcancel').onclick=()=>{chReset();$('chmsg').textContent=''};
$('chgo').onclick=async()=>{
 if(!chQuote)return;const m=$('chmsg');const pw=$('chpw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('chgo').disabled=true;
 try{const j=await cjson('create',Object.assign({pw:pw},chQuote));$('chpw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';chReset();const d=$('chdone');d.textContent='Kanal '+j.name+' gesendet. Transaktion ';d.appendChild(txLink(j.txid));wShownXpub='';loadChannels();
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.'}finally{$('chgo').disabled=false}
};
let chans=[];
function loOn(){return !GUEST&&document.documentElement.classList.contains('lo')}
async function loOut(){try{await wpost('lock')}catch(e){}try{localStorage.setItem('lo','1')}catch(e){}location.reload()}
function loOpenWallet(){try{localStorage.setItem('lo','0')}catch(e){}document.documentElement.classList.remove('lo');const b=$('lgbox');if(b)b.remove();if(window.showTab)showTab('wallet');window.scrollTo(0,0)}
function loLogin(){if($('lgbox'))return;const o=el('div','lgov');o.id='lgbox';const c=el('div','lgcard');
 const alt=el('button','alt','Abbrechen');alt.onclick=()=>o.remove();
 const mk=(t,fn)=>{const b=el('button',null,t);b.style.width='100%';b.style.marginTop='8px';b.onclick=fn;return b};
 o.onclick=e=>{if(e.target===o)o.remove()};
 fetch('/api/wallet/state').then(r=>r.json()).then(w=>{if(w&&w.exists)return;
  c.textContent='';c.appendChild(el('h2',null,'Noch kein Konto'));c.appendChild(el('div','sm mut','Zum Ansehen brauchst du kein Konto. Für Veröffentlichen, Trinkgeld und Kanäle erstellst du eines oder holst dein altes zurück.'));
  c.appendChild(mk('Neues Konto erstellen',loOpenWallet));c.appendChild(mk('Ich habe schon ein Wallet (12 Wörter)',loOpenWallet));alt.style.marginTop='8px';alt.style.width='100%';c.appendChild(alt)}).catch(()=>{});
 c.appendChild(el('h2',null,'Anmelden'));c.appendChild(el('div','sm mut','Gib das Passwort deines Wallets ein.'));
 /*Liegen mehrere Wallets auf dem Node, wählt man zuerst eins*/const ws=el('select','pf');ws.id='lgsel';ws.hidden=true;ws.setAttribute('aria-label','Wallet');fetch('/api/wallet/list').then(r=>r.json()).then(j=>{if(!j.ok||j.wallets.length<2)return;j.wallets.forEach(x=>{const o=el('option',null,x.name.replace(/^@/,''));o.value=x.nr;o.translate=false;ws.appendChild(o)});ws.value=j.active;ws.hidden=false}).catch(()=>{});
 const pw=document.createElement('input');pw.type='password';pw.id='lgpw';pw.autocomplete='current-password';pw.placeholder='Wallet-Passwort';
 const m=el('div','sm');m.id='lgmsg';m.style.minHeight='18px';const row=el('div','inl'),ok=el('button',null,'Anmelden'),no=el('button','alt','Abbrechen');
 no.onclick=()=>o.remove();
 const go=async()=>{if(!pw.value){m.textContent='Bitte das Passwort eingeben';return}ok.disabled=true;m.textContent='prüfe …';
  try{const j=await walPost('unlock',ws.hidden?{pw:pw.value}:{pw:pw.value,nr:+ws.value});pw.value='';if(!j.ok){m.textContent=j.error||'Fehler';ok.disabled=false;return}
   if(j.nr&&j.nr!==WAL)walClear(j.nr);try{localStorage.setItem('lo','0')}catch(e){}location.reload()}catch(e){m.textContent='nicht erreichbar';ok.disabled=false}};
 ok.onclick=go;pw.onkeydown=e=>{if(e.key==='Enter')go()};o.onclick=e=>{if(e.target===o)o.remove()};
 c.appendChild(ws);c.appendChild(pw);c.appendChild(m);row.appendChild(ok);row.appendChild(no);c.appendChild(row);const fg=el('button','alt','Passwort vergessen? Mit den 12 Wörtern wiederherstellen');fg.style.width='100%';fg.style.marginTop='8px';fg.onclick=()=>loReset(c,o);c.appendChild(fg);o.appendChild(c);document.body.appendChild(o);pw.focus()}
/*Passwort vergessen: mit den 12 Wörtern ein neues setzen. Der Node prüft, ob die Wörter zu diesem Wallet gehören.*/
function loReset(c,o){c.textContent='';c.appendChild(el('h2',null,'Neues Passwort setzen'));c.appendChild(el('div','sm mut','Gib deine 12 Wörter ein und wähle ein neues Passwort. Gehören die Wörter nicht zu diesem Wallet, ändert sich nichts.'));
 const w=document.createElement('textarea');w.id='lgw';w.rows=3;w.placeholder='12 Wörter, durch Leerzeichen getrennt';w.autocomplete='off';w.spellcheck=false;w.setAttribute('autocapitalize','none');w.style.cssText='width:100%;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--soft);color:var(--fg)';
 const mk=(id,t)=>{const i=document.createElement('input');i.type='password';i.id=id;i.autocomplete='new-password';i.placeholder=t;return i},a=mk('lgn1','Neues Passwort (mindestens 12 Zeichen)'),b=mk('lgn2','Neues Passwort wiederholen');
 const m=el('div','sm');m.id='lgmsg';m.style.minHeight='18px';const row=el('div','inl'),ok=el('button',null,'Passwort setzen'),no=el('button','alt','Abbrechen');ok.id='lgset';no.onclick=()=>o.remove();
 const go=async()=>{if(!w.value.trim()){m.textContent='Bitte die 12 Wörter eingeben';return}if([...a.value].length<12){m.textContent='Passwort: mindestens 12 Zeichen';return}if(a.value!==b.value){m.textContent='Die Passwörter sind nicht gleich';return}
  ok.disabled=true;m.textContent='prüfe …';
  try{const j=await (await fetch('/api/wallet/reset',{method:'POST',body:JSON.stringify({pw:a.value,src:w.value})})).json();if(!j.ok){m.textContent=j.error||'Fehler';ok.disabled=false;return}
   const p=a.value;w.value=a.value=b.value='';await wpost('unlock',p);try{localStorage.setItem('lo','0')}catch(e){}location.reload()}catch(e){m.textContent='nicht erreichbar';ok.disabled=false}};
 ok.onclick=go;b.onkeydown=e=>{if(e.key==='Enter')go()};row.append(ok,no);c.append(w,a,b,m,row);w.focus()}
function activeCh(){if(loOn())return undefined;let id='';try{id=localStorage.getItem('activech')||''}catch(e){}return chans.find(c=>c.claim_id===id)||chans[0]}
function greetTxt(){const h=new Date().getHours();return h>=5&&h<11?'guten morgen':h>=11&&h<17?'guten tag':h>=17&&h<22?'guten abend':'noch wach'}
function setHello(t){const e=$('hello');if(!e)return;const d=new Date(),_k=String(d.getHours())+':'+d.getMinutes()+'|'+(t||greetTxt());if(e._k===_k)return;e._k=_k;const b=document.createElement('b');b.textContent='['+String(d.getHours()).padStart(2,'0')+':'+String(d.getMinutes()).padStart(2,'0')+']';e.textContent='';e.appendChild(b);e.appendChild(document.createTextNode(' '+(t||greetTxt())))}
function paintWho(){if(GUEST)return;const w=$('whoami'),c=activeCh();setHello();
 w.textContent=c?String(c.name).replace(/^@/,''):APPN;
 /*Ein Wallet ohne Kanal zeigt seinen eigenen Namen, wenn es mehrere gibt*/if(!c&&WALN>1&&!loOn())fetch('/api/wallet/list').then(r=>r.json()).then(j=>{const x=(j.wallets||[]).find(y=>y.active);if(x&&!activeCh())w.textContent=x.name.replace(/^@/,'')}).catch(()=>{});
 $('swc').hidden=false;$('who').classList.add('sw');if(window.statPaint)statPaint()}
function chDefault(sel){const c=activeCh();if(c&&sel)for(const o of sel.options)if(o.value===c.name){sel.value=c.name;break}}
/*Kanalsuche als eigenes Fenster, erreichbar über das Menü am Kanalnamen*/
function chFindOpen(){const d=el('div','fdlg');d.id='chfdlg';const b=el('div','fbox');b.setAttribute('role','dialog');const h=el('div','fh');h.appendChild(el('b',null,'Meine Kanäle suchen'));const x=el('button','ghost','Schließen');x.type='button';x.onclick=()=>d.remove();h.appendChild(x);b.appendChild(h);
 const m=el('div','sm');m.id='chfout';m.style.cssText='margin-top:14px;line-height:1.6;word-break:break-word';b.appendChild(m);const n=el('div','sm mut','Durchsucht die Blockchain nach Kanälen, die zu deiner Wallet gehören. Das kostet nichts und ändert nichts auf der Blockchain.');n.style.cssText='margin-top:14px;line-height:1.5';b.appendChild(n);
 d.onclick=e=>{if(e.target===d)d.remove()};d.appendChild(b);document.body.appendChild(d);chFind(m)}
/*Mehrere Wallets auf einem Node: Immer eins ist aktiv. Nach dem Umschalten gehören Guthaben, Kanäle und eigene Inhalte zu einem anderen Konto*/
let WAL=0,WALN=0;
function walClear(nr){['ci:last','sw_projects','kmn','kmat','kmseen','activech','mych'].forEach(k=>{try{localStorage.removeItem(k)}catch(e){}});lsSet('wal',String(nr))}
async function walPost(path,o){try{return await (await fetch('/api/wallet/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)})).json()}catch(e){return{ok:false,error:'nicht erreichbar'}}}
async function walSwitch(nr){const j=await walPost('switch',{nr});if(!j.ok){rToast(T0(j.error||'Fehler'));return}try{localStorage.setItem('lo','0')}catch(e){}walClear(nr);location.reload()}
/*Aus dem Status: Hat ein anderes Gerät umgeschaltet, lädt die Seite neu, sobald niemand dabei gestört wird*/
function walStat(w){if(!w||GUEST)return;if(WALN!==w[1]){WALN=w[1];paintWho()}const nr=w[0],was=WAL||+lsGet('wal','0')||0;WAL=nr;if(!was){lsSet('wal',String(nr));return}if(was===nr)return;walClear(nr);
 const go=()=>{const a=document.activeElement,busy=[...document.querySelectorAll('video,audio')].some(v=>!v.paused&&!v.muted)||a&&/^(INPUT|TEXTAREA)$/.test(a.tagName)&&a.value;if(busy){setTimeout(go,5000);return}location.reload()};rToast(T0('Auf diesem Node ist jetzt ein anderes Wallet aktiv.'));setTimeout(go,1500)}
function chMenu(){const old=$('chmenu');if(old){old.remove();return}
 if(GUEST)return;const m=el('div','chmenu');m.id='chmenu';const cur=activeCh();if(chans.length>1)m.appendChild(el('div','hd','Kanal wechseln'));
 (chans.length>1?chans:[]).forEach(c=>{const d=el('div','it');d.appendChild(avatar(c.name,'av',c.claim_id));d.appendChild(el('span',null,String(c.name).replace(/^@/,'')));if(cur&&c.claim_id===cur.claim_id)d.appendChild(el('span','ck','✓'));
  d.onclick=e=>{e.stopPropagation();try{localStorage.setItem('activech',c.claim_id)}catch(x){}m.remove();paintWho();chDefault($('pubch'));chDefault($('cmch'))};m.appendChild(d)});
 const wl=el('div');m.appendChild(wl);if(!loOn())fetch('/api/wallet/list').then(r=>r.json()).then(j=>{if(!$('chmenu')||!j.ok||j.wallets.length<2)return;wl.appendChild(el('div','hd','Wallet wechseln'));
  j.wallets.forEach(w=>{const d=el('div','it'),t=el('span');t.translate=false;t.textContent=w.name.replace(/^@/,'');const s=w.channels.map(c=>c.name.replace(/^@/,'')).filter(n=>n!==t.textContent);if(s.length)t.appendChild(el('small',null,s.slice(0,3).join(', ')+(s.length>3?' …':'')));d.appendChild(t);if(w.active)d.appendChild(el('span','ck','✓'));
   d.onclick=e=>{e.stopPropagation();m.remove();if(!w.active)walSwitch(w.nr)};wl.appendChild(d)})}).catch(()=>{});
 m.appendChild(el('div','hd','Konto'));const acc=el('div');m.appendChild(acc);
 const item=(t,fn)=>{const d=el('div','it');d.appendChild(el('span',null,t));d.onclick=e=>{e.stopPropagation();fn(d)};acc.appendChild(d)};
 /*Ohne Wallet ist niemand angemeldet: Dann steht hier „Anmelden“ (neues Konto oder 12 Wörter), nicht „Abmelden“*/
 const login=()=>item('Anmelden',()=>{m.remove();loLogin()});
 if(loOn())login();
 else{fetch('/api/wallet/state').then(r=>r.json()).then(w=>{if(!$('chmenu')||!w)return;if(!w.exists)return login();item('Abmelden',()=>loOut());item('Wallet verwalten',()=>{m.remove();showTab('wallet');window.scrollTo(0,0)});item('Weiteres Wallet',()=>{m.remove();walMore(true)});item('Meine Kanäle suchen',()=>{m.remove();chFindOpen()})}).catch(()=>{})}
 /*Im klassischen Aussehen ist die gewohnte Kopfzeile weg*/(document.documentElement.classList.contains('kl')?document.body:document.querySelector('.top')).appendChild(m)}
$('who').onclick=e=>{e.stopPropagation();chMenu()};$('who').onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();chMenu()}};
document.addEventListener('click',()=>{const m=$('chmenu');if(m)m.remove()});
async function loadChannels(){if(GUEST){try{const j=await (await fetch('/api/profile')).json();chans=j.channels||[];mychSoft()}catch(e){}return}
try{const j=await (await fetch('/api/channel/list')).json();const L=$('chlist');L.textContent='';
 wiz.c=!!(j.channels&&j.channels.length);renderWiz();
 chans=j.channels||[];paintWho();
 if(!j.channels||!j.channels.length){L.textContent='Noch kein Kanal.';mychSoft();return}
 j.channels.forEach(c=>{const d=el('div',null,c.name+' · Einsatz '+lbc(c.bid)+' · '+new Date(c.time*1000).toLocaleDateString()+' · ');d.appendChild(txLink(c.txid,true));L.appendChild(d)});mychSoft()}catch(e){}}

