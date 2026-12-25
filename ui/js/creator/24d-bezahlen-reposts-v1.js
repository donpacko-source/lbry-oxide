/* ---- Bezahlte Inhalte, Preise und Reposts im LBRY-Netz ---- */
(function(){
const T=x=>window.tr?window.tr(x):x,$=i=>document.getElementById(i);
const num=(n,d)=>n.toLocaleString(typeof LANG!=='undefined'&&LANG==='en'?'en':'de-DE',{minimumFractionDigits:d===2?2:0,maximumFractionDigits:d});
window.feeText=f=>!f?'':f.cur==='USD'?num(f.amount/100,2)+' $':num(f.amount/1e8,8)+' '+f.cur;
/* Preisfelder in den Formularen */
function sync(p){const on=$(p+'cur').value==='lbc';$(p+'amt').hidden=!on;$(p+'pnote').hidden=!on}
/*Neue Preise gibt es nur in LBC. Ein alter Preis in anderer Währung bleibt stehen, bis man ihn hier ändert.*/
window.feeSet=(p,f)=>{const s=$(p+'cur'),l=!!f&&f.cur==='LBC';[...s.options].filter(o=>o.value==='alt').forEach(o=>o.remove());if(f&&!l){const o=document.createElement('option');o.value='alt';o.textContent=T('Bisheriger Preis (nicht in LBC)');s.appendChild(o)}s.value=l?'lbc':f?'alt':'';$(p+'amt').value=l?String(f.amount/1e8):'';sync(p)};
window.feeEdit=(p,f)=>{const cur=$(p+'cur').value;if(cur==='alt')return{};const amt=cur?$(p+'amt').value.trim().replace(',','.'):'';
 if(!f&&!cur||f&&f.cur==='LBC'&&cur&&parseFloat(amt)===f.amount/1e8)return{};return{fee_cur:cur,fee_amt:amt}};
['pub','me'].forEach(p=>$(p+'cur').addEventListener('change',()=>{sync(p);if(p==='pub')pubReset()}));
$('pubamt').addEventListener('input',()=>pubReset());
if(typeof pubOpen==='function'){const o=window.pubOpen;window.pubOpen=function(){window.feeSet('pub',null);return o.apply(this,arguments)}}

/* Käufe */
let buys=new Set(),buysOk=false;const byS={};
async function buysLoad(){if(GUEST)return;try{const j=await (await fetch('/api/buys')).json();if(j&&j.ok){buys=new Set(j.buys.map(b=>b.claim_id));buysOk=true}}catch(e){}}
buysLoad();
const mine=x=>{try{const c=x.channel_id||x._chanId;return !GUEST&&!!c&&(chans||[]).some(k=>k.claim_id===c)}catch(e){return false}};
const isHere=x=>{if(x.local)return true;try{const h=(allStreams||[]).find(z=>z.sd===x.sd_hash);return !!(h&&h.complete)}catch(e){return false}};
const need=x=>!!(x&&x.fee&&x.sd_hash&&!buys.has(x.claim_id)&&!mine(x)&&!isHere(x));
/* Ein kostenloser Eintrag für dieselbe Datei hebt die Sperre auf */
function learn(x){if(!x||!x.sd_hash)return;if(!x.fee)byS[x.sd_hash]=null;else if(byS[x.sd_hash]!==null)byS[x.sd_hash]=x}
window.feeBadge=x=>{const ok=buys.has(x.claim_id);const b=el('div','badge fee'+(ok?' ok':''));if(ok)b.textContent=T('Gekauft');else b.appendChild(window.rawEl(window.feeText(x.fee)));return b};
window.payNeed=need;

/* Dialog für Kauf und Repost: Angaben, Prüfen, Passwort, Senden */
let D=null,Q=null,CX=null;
function dlg(){if(D)return D;D=el('div','fdlg');D.id='paydlg';D.hidden=true;
 D.innerHTML='<div class="fbox" role="dialog"><div class="fh"><b id="py_t"></b><button class="ghost" id="py_x" type="button">Schließen</button></div><div id="py_w" class="sm mut" style="margin-top:6px;word-break:break-word"></div><div id="py_f"></div><div id="py_s" class="sm" style="line-height:1.7;margin-top:10px;word-break:break-word"></div><input type="password" id="py_p" placeholder="Passwort zur Bestätigung" autocomplete="current-password" hidden style="margin-top:10px;width:100%;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)"><div class="inl" style="margin-top:12px"><button id="py_g" type="button"></button><span class="mut sm" id="py_m" style="align-self:center"></span></div><div id="py_n" class="sm mut" style="margin-top:12px;line-height:1.5"></div></div>';
 document.body.appendChild(D);D.onclick=e=>{if(e.target===D)shut()};$('py_x').onclick=shut;$('py_g').onclick=go;$('py_p').onkeydown=e=>{if(e.key==='Enter')go()};return D}
function shut(){if(CX&&CX.busy)return;D.hidden=true;Q=null;CX=null;$('py_p').value=''}
const say=t=>{$('py_m').textContent=t||''};
function unquote(){Q=null;$('py_s').textContent='';$('py_p').hidden=true;$('py_p').value='';$('py_g').textContent=T('Kosten prüfen');say('')}
function open(c){dlg();CX=c;$('py_t').textContent=T(c.title);$('py_w').textContent='';$('py_w').appendChild(window.rawEl(c.what));$('py_f').textContent='';$('py_n').textContent=T(c.note);$('py_g').hidden=false;$('py_g').disabled=false;unquote();if(c.form)c.form($('py_f'));D.hidden=false}
const post=async(p,o)=>(await fetch('/api/'+p,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)})).json();
function row(a,b,raw){const d=el('div');d.appendChild(el('span','mut',T(a)+': '));const v=el('b');if(raw)v.appendChild(window.rawEl(b));else v.textContent=b;d.appendChild(v);$('py_s').appendChild(d)}
async function go(){const c=CX;if(!c||c.busy)return;const g=$('py_g');
 if(c.done){const f=c.done;c.done=null;shut();f();return}
 const pw=$('py_p').value;if(Q&&!pw){say(T('Bitte das Passwort eingeben'));return}
 c.busy=true;g.disabled=true;let sent=false;
 try{
  if(!Q){say(T('prüfe …'));const b=c.body(),j=await post(c.api+'/preview',b);if(!j.ok){say(T(j.error||'Fehler'));return}
   $('py_s').textContent='';c.rows(j);row('Gebühr',lbc(j.fee));row('Gesamt',lbc(j.amount+j.fee));
   Q=Object.assign({},b,{expect_amount:j.amount,expect_fee:j.fee});$('py_p').hidden=false;g.textContent=T(c.act);say('');$('py_p').focus();return}
  say(T('signiere und sende …'));sent=true;const j=await post(c.api+'/send',Object.assign({pw:pw},Q));$('py_p').value='';
  if(!j.ok){say(T(j.error||'Fehler'));return}
  Q=null;$('py_f').textContent='';$('py_p').hidden=true;say('');const s=$('py_s');s.textContent=T('Gesendet. Transaktion')+' ';s.appendChild(txLink(j.txid));
  try{wShownXpub='';wstate()}catch(e){}
  const after=c.after(j);if(after){c.done=after.fn;g.textContent=T(after.label)}else g.hidden=true;
 }catch(e){say(T(sent?'Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.':'nicht erreichbar'))}
 finally{c.busy=false;g.disabled=false}}

/* Kaufen */
window.buyOpen=(x,then)=>{
 if(GUEST){rToast('<span class="x">'+T('Dieser Beitrag kostet')+' '+window.feeText(x.fee)+'.</span> '+T('Kaufen geht nur mit einem eigenen Node.'));return}
 open({title:'Beitrag kaufen',what:(x.title||x.name)+' · '+window.feeText(x.fee),api:'buy',act:'Jetzt kaufen',note:'Der Betrag geht direkt an den Anbieter und lässt sich nicht zurückholen. Der Kauf steht öffentlich auf der Blockchain.',
  body:()=>({claim_id:x.claim_id,name:x.name||''}),
  rows:j=>{row('Preis',window.feeText(j.price));if(j.price.cur!=='LBC')row('In LBC zum aktuellen Kurs',lbc(j.amount));row('Empfänger',j.to,true)},
  after:()=>{buys.add(x.claim_id);return then?{label:'Weiter',fn:then}:null}})};
const gate=(x,then)=>{learn(x);if(!need(x))return false;
 if(!buysOk&&!GUEST){buysLoad().then(()=>{need(x)?window.buyOpen(x,then):then()});return true}
 window.buyOpen(x,then);return true};
/* Alle Wege zum Abspielen und Laden führen hier vorbei */
const w0=window.watch;window.watch=function(x){const a=arguments,t=this;if(gate(x,()=>w0.apply(t,a)))return;return w0.apply(t,a)};
const r0=window.readOpen;window.readOpen=function(x){const a=arguments,t=this;if(gate(x,()=>r0.apply(t,a)))return;return r0.apply(t,a)};
const v0=window.vTile;window.vTile=function(x){learn(x);
 if(x&&x.kind==='repost'&&x.repost_of){const h=el('div','vc');h.appendChild(el('div','sm mut',T('Repost wird geladen …')));
  fetch('/api/claims?ids='+encodeURIComponent(x.repost_of)).then(r=>r.json()).then(j=>{const o=j&&j.ok&&j.items&&j.items[0];if(o)h.replaceWith(window.vTile(o));else h.firstChild.textContent=T('Das Original dieses Reposts ist nicht mehr da.')}).catch(()=>{h.firstChild.textContent=T('nicht erreichbar')});return h}
 return v0.apply(this,arguments)};
const s0=window.start;window.start=function(h){const a=arguments,t=this,x=byS[h];if(x&&gate(x,()=>s0.apply(t,a)))return;return s0.apply(t,a)};
const f0=window.fetch;window.fetch=function(u,o){
 if(typeof u==='string'&&u.startsWith('/api/get/')){const x=byS[u.slice(9,105)];if(x&&need(x))return Promise.resolve(new Response(JSON.stringify({ok:false,error:T('Dieser Beitrag kostet')+' '+window.feeText(x.fee)}),{headers:{'Content-Type':'application/json'}}))}
 return f0.apply(this,arguments)};

/* Repost */
window.repostOpen=x=>{
 open({title:'Im LBRY-Netz reposten',what:x.title||x.name,api:'repost',act:'Jetzt reposten',note:'Der Repost erscheint in deinem Kanal, auch auf Odysee und in LBRY Desktop. Der Einsatz bleibt deins: Du bekommst ihn zurück, wenn du den Repost unter „Meine Inhalte“ löschst.',
  form:f=>{const st='margin-top:8px;width:100%;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';
   const s=document.createElement('select');s.id='py_ch';s.style.cssText=st;s.setAttribute('aria-label',T('Kanal'));(chans||[]).forEach(c=>{const o=document.createElement('option');o.value=c.name;o.label=c.name;s.appendChild(o)});f.appendChild(s);
   const i=document.createElement('input');i.id='py_nm';i.type='text';i.value=x.name||'';i.style.cssText=st;i.autocapitalize='none';i.spellcheck=false;i.placeholder=T('Name in der Adresse');i.setAttribute('aria-label',i.placeholder);f.appendChild(i);
   const l=el('div','inl');const b=document.createElement('input');b.id='py_bd';b.type='text';b.inputMode='decimal';b.value='0.001';b.style.cssText=st+';width:110px;margin-top:0';b.setAttribute('aria-label',T('LBC Einsatz'));l.appendChild(b);const n=el('span','sm mut',T('LBC Einsatz'));n.style.alignSelf='center';l.appendChild(n);l.style.marginTop='8px';f.appendChild(l);
   [s,i,b].forEach(e=>e.addEventListener('input',unquote));
   if(!(chans||[]).length){$('py_g').hidden=true;say(T('Zum Reposten brauchst du einen eigenen Kanal.'))}},
  body:()=>({claim_id:x.claim_id,channel:$('py_ch').value,name:$('py_nm').value.trim(),bid:$('py_bd').value.trim().replace(',','.')}),
  rows:j=>{row('Adresse',j.url,true);row('Einsatz',lbc(j.amount))},after:()=>null})};
window.chanReposts=async(box,id,off)=>{const m=el('div','full mut',T('lade …'));box.appendChild(m);
 const alive=()=>chanCtx&&chanCtx.id===id&&chanTab==='r'&&m.isConnected;
 try{const j=await (await fetch('/api/channel/reposts?id='+id+'&offset='+off)).json();if(!alive())return;
  if(!j.ok){m.textContent=T(j.error||'Fehler');return}
  if(!j.items.length&&!off){m.textContent=T('Noch keine Reposts.');return}
  m.remove();j.items.forEach(x=>box.appendChild(window.vTile(x)));
  if(off+20<j.total){const b=el('button','alt full',T('Mehr anzeigen'));b.type='button';b.onclick=()=>{b.remove();window.chanReposts(box,id,off+20)};box.appendChild(b)}
 }catch(e){if(alive())m.textContent=T('nicht erreichbar')}};
})();
