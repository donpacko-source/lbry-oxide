/* ---- Meine Inhalte: Titel, Beschreibung, Tags, Preis, Lizenz, Vorschaubild und Datei ändern ---- */
let meCur=null,meQuote=null,meNew=null,meText=null,meSeq=0;
/*Nach jeder Änderung am Formular gelten die geprüften Kosten nicht mehr*/
function meDirty(){if(!meQuote)return;meQuote=null;$('mesum').style.display='none';$('mepw').style.display='none';$('mego').textContent='Kosten prüfen'}
function meReset(){const b=$('mebox');if(!b)return;/*Eine schon geladene neue Datei bleibt auf dem Node*/if(meNew&&meNew.up&&window.rToast)rToast(T0('Die neue Datei liegt unter „Vorbereitet“.'));
 meSeq++;meCur=null;meNew=null;meText=null;meQuote=null;b.style.display='none';$('mesum').style.display='none';$('mepw').style.display='none';$('mepw').value='';['memsg','methmsg','mefmsg'].forEach(i=>{$(i).textContent=''});$('metx').hidden=true;$('metx').value='';$('mefv').removeAttribute('src');$('mego').textContent='Kosten prüfen'}
function meThumb(src){const i=$('methimg');if(src){i.src=src;i.hidden=false;$('methph').hidden=true;$('methdel').hidden=false}else{i.removeAttribute('src');i.hidden=true;$('methph').hidden=false;$('methdel').hidden=true}}
const meIsText=c=>/^text\/(markdown|plain)/.test(c.media_type||'')&&(c.size||0)<300000;
function meFile(){const c=meCur,n=meNew;$('mefn').textContent=n?n.name+' · '+fmt(n.size):(c.file?c.file+' · ':'')+fmt(c.size||0);$('mefno').hidden=!n;$('metxt').hidden=!!n||!meIsText(c)||!c.sd||!$('metx').hidden;$('mefsel').hidden=!!n||!$('mefsel').options.length||$('mefsel').options.length<2}
/*Anderswo dürfen Texte länger sein: So lang wie bisher dürfen sie bleiben*/
function meText0(i,v,n){i.maxLength=Math.max(n,(v||'').length);i.value=v||''}
/*c: Eintrag aus „Meine Inhalte“, i: was der Node sonst noch über ihn weiß (Datei, SD-Hash)*/
function meOpen(c,i){mcReset();$('mcdone').textContent='';meCur=Object.assign({},c,{file:(i&&i.file_name)||c.file_name||'',sd:(i&&i.sd_hash)||c.sd_hash||''});$('met').translate=false;$('met').textContent=LANG==='de'?'„'+(c.title||c.name)+'“ ändern':'Edit “'+(c.title||c.name)+'”';
 meText0($('meti'),c.title,200);meText0($('mede'),c.description,1500);$('meta').value=c.tags||'';window.feeSet('me',c.fee);
 const l=$('melic');l.textContent='';[...$('public').options].forEach(o=>l.appendChild(o.cloneNode(true)));if(c.license&&!c.lic){const o=el('option',null,T0('Bisherige Lizenz')+': '+c.license);o.value='alt';l.insertBefore(o,l.firstChild);l.value='alt'}else l.value=c.lic||'';
 $('methumb').value=c.thumbnail||'';$('methad').open=false;meThumb(c.thumbnail?thumbSrc(c.thumbnail):'');
 $('mefsel').textContent='';$('metx').hidden=true;meFile();const me=meSeq;
 fetch('/api/upload').then(r=>r.json()).then(j=>{if(me!==meSeq)return;const s=$('mefsel'),a=(j.mine||[]).filter(x=>x.publishable&&!x.pub&&!x.queued);s.textContent='';s.appendChild(el('option',null,'Oder eine vorbereitete Datei nehmen'));s.firstChild.value='';a.forEach(x=>{const o=el('option',null,x.name+' · '+fmt(x.size));o.value=x.sd_hash;o.translate=false;o._x=x;s.appendChild(o)});meFile()}).catch(()=>{});
 $('mebox').style.display='';$('mebox').scrollIntoView({behavior:'smooth',block:'center'})}
/*Maße und Länge eines Videos liest der Browser aus der vorbereiteten Datei*/
function meProbe(n){return new Promise(ok=>{const v=$('mefv');let t=0;const end=()=>{clearTimeout(t);v.onloadedmetadata=v.onerror=null;ok()};v.onloadedmetadata=()=>{Object.assign(n,{w:v.videoWidth|0,h:v.videoHeight|0,dur:Math.round(v.duration||0)});end()};v.onerror=end;t=setTimeout(end,8000);v.src='/file/'+n.sd_hash+'?live=1&size='+Math.round(n.size)})}
async function meTake(n){const me=meSeq;meNew=n;meDirty();meFile();if(/\.(mp4|m4v|mov|webm|mkv|avi|ogv|mpe?g|ts)$/i.test(n.name))await meProbe(n);if(me===meSeq&&meNew===n)$('mefmsg').textContent=T0('Die alte Datei bleibt auf deinem Node, bis du sie in der Bibliothek löschst. Wer sie schon geladen hat, behält seine Kopie.')}
function meBody(){const c=meCur,b={txid:c.txid,vout:c.vout,title:$('meti').value,description:$('mede').value,tags:$('meta').value,...window.feeEdit('me',c.fee)},l=$('melic').value,t=$('methumb').value.trim();
 if(l!=='alt'&&l!==(c.lic||''))b.license=l;if(t!==(c.thumbnail||''))b.thumb=t;if(meNew)Object.assign(b,{sd_hash:meNew.sd_hash,w:meNew.w||0,h:meNew.h||0,dur:meNew.dur||0});return b}
async function mePost(path,obj){const r=await fetch('/api/update/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
['meti','mede','meta','mecur','meamt','melic','methumb','metx'].forEach(i=>$(i).addEventListener('input',meDirty));
$('methumb').addEventListener('change',()=>meThumb($('methumb').value.trim()?thumbSrc($('methumb').value.trim()):''));
$('methfile').onclick=()=>$('methin').click();$('methdel').onclick=()=>{$('methumb').value='';meThumb('');$('methmsg').textContent='';meDirty()};
$('methin').onchange=async()=>{const f=$('methin').files&&$('methin').files[0],m=$('methmsg'),me=meSeq;$('methin').value='';if(!f)return;m.textContent=T0('lade hoch …');
 try{const r=await thumbUp(...await picRead(f));if(me!==meSeq)return;$('methumb').value=r.url;meThumb(URL.createObjectURL(r.blob));meDirty();m.textContent=T0('Hochgeladen')+(r.https?'':' – '+T0('ohne HTTPS zeigen Odysee und andere Seiten das Bild eventuell nicht'))}catch(e){if(me===meSeq)m.textContent=T0(e.message)}};
$('mefpick').onclick=()=>$('mefin').click();
$('mefin').onchange=async()=>{const f=$('mefin').files&&$('mefin').files[0],m=$('mefmsg'),me=meSeq,b=$('mefpick');$('mefin').value='';if(!f)return;b.disabled=$('mego').disabled=true;
 try{const r=await fileReady(f,f.name,x=>{if(me===meSeq)m.textContent=x});if(me!==meSeq)return;r.up=true;$('metx').hidden=true;meText=null;await meTake(r)}catch(e){if(me===meSeq)m.textContent=T0(e.message)}finally{b.disabled=$('mego').disabled=false}};
$('mefsel').onchange=()=>{const o=$('mefsel').selectedOptions[0];if(o&&o._x)meTake({sd_hash:o._x.sd_hash,name:o._x.name,size:o._x.size})};
$('mefno').onclick=()=>{meNew=null;$('mefsel').value='';$('mefmsg').textContent='';$('mefv').removeAttribute('src');meDirty();meFile()};
/*Beitrag: Der Text ist die Datei. Er wird erst beim Prüfen der Kosten neu gespeichert*/
$('metxt').onclick=async()=>{const m=$('mefmsg'),me=meSeq,c=meCur;$('metxt').disabled=true;m.textContent=T0('lade …');try{const t=await relText({sd_hash:c.sd,size:c.size,name:c.name,file_name:c.file,title:c.title});if(me!==meSeq)return;meText=t;const x=$('metx');x.value=t;x.hidden=false;m.textContent='';meFile();x.focus()}catch(e){if(me===meSeq)m.textContent=T0('Der Text konnte nicht geladen werden. Vielleicht fehlen gerade Peers, versuche es gleich noch einmal.')}finally{$('metxt').disabled=false}};
async function meTextUp(){const t=$('metx').value;if(meText===null||t===meText)return;if(!t.trim())throw new Error('Bitte einen Text schreiben');
 /*Kurze Beiträge tragen ihren Text auch als Beschreibung, sie wird mitgenommen*/if($('mede').value.trim()===meText.trim().slice(0,1500).trim())$('mede').value=t.slice(0,1500);
 const n=(meCur.file||meCur.name+'.md').replace(/\.[^.]+$/,'')+'-'+Date.now().toString(36).slice(-4)+'.md',r=await fileReady(new Blob([t],{type:'text/markdown'}),n,x=>{$('memsg').textContent=x});meNew=r;meText=t}
$('mecancel').onclick=meReset;
$('mego').onclick=async()=>{
 if(!meCur)return;const m=$('memsg');
 if(!$('meti').value.trim()){m.textContent='Bitte einen Titel angeben';return}
 $('mego').disabled=true;
 try{
  if(!meQuote){m.textContent='prüfe …';try{await meTextUp()}catch(e){m.textContent=T0(e.message);return}m.textContent='prüfe …';const b=meBody(),j=await mePost('preview',b);
   if(!j.ok){m.textContent=j.error||'Fehler';return}
   meQuote={fee:j.fee};const s=$('mesum');s.textContent='';const lic=$('melic').selectedOptions[0];
   /*Drittes Feld: Name von einem Menschen, wird nicht übersetzt*/[['Adresse',j.name,1],...('fee_cur' in b?[['Neuer Preis',b.fee_cur?b.fee_amt+' LBC':T0('Kostenlos')]]:[]),...('license' in b?[['Neue Lizenz',b.license?lic.textContent:T0('Keine Angabe')]]:[]),...('thumb' in b?[['Vorschaubild',T0(b.thumb?'wird ausgetauscht':'wird entfernt')]]:[]),...(meNew?[['Neue Datei',meNew.name+' · '+fmt(meNew.size),1]]:[]),
    ['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Einsatz','bleibt unverändert ('+lbcS(j.bid)+')']].forEach(x=>{const d=el('div');d.appendChild(el('span','mut',T0(x[0])+': '));d.appendChild(x[2]?rawEl(x[1]):document.createTextNode(x[1]));s.appendChild(d)});
   s.appendChild(el('div','mut','Die Änderung ist nach der Bestätigung (ca. 5 Minuten) im Netz sichtbar.')).style.marginTop='4px';
   s.style.display='';$('mepw').style.display='';$('mego').textContent='Änderung senden';m.textContent='';return}
  const pw=$('mepw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
  m.textContent='signiere und sende …';
  const j=await mePost('send',Object.assign(meBody(),{pw:pw,expect_fee:meQuote.fee}));$('mepw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  meNew=null;meReset();const d=$('mcdone');d.textContent='Gesendet. Transaktion ';d.appendChild(txLink(j.txid));d.appendChild(document.createTextNode('. Die Änderung erscheint nach der Bestätigung.'));loadPublished()
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.'}finally{$('mego').disabled=false}};

