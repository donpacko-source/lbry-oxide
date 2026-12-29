/* ---- Meine Inhalte: auflisten und löschen ---- */
let mcQuote=null;
function mcReset(){meReset();mcQuote=null;$('mcbox').style.display='none';$('mcname').value='';$('mcpw').value='';$('mcmsg').textContent=''}
/*Die Liste selbst steht in 24r (Creator-Bereich)*/
function contentsOpen(quiet){if(GUEST)return;if(quiet!==true)$('mycontent').scrollIntoView({behavior:'smooth',block:'start'});teil('creator').then(()=>window.ciLoad&&window.ciLoad()).catch(()=>{})}
async function mcPost(path,obj){const r=await fetch('/api/abandon/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
/*c: Eintrag mit txid und vout, oder {channel: Claim-ID}*/
async function mcPreview(c,btn){
 mcReset();$('mcdone').textContent='';btn.disabled=true;
 try{const j=await mcPost('preview',c.channel?{channel:c.channel}:{txid:c.txid,vout:c.vout});
  if(!j.ok){$('mcdone').textContent=j.error||'Fehler';return}
  const ch=j.kind==='channel',n=$('mcname');mcQuote={txid:j.txid,vout:j.vout,expect_amount:j.amount,expect_fee:j.fee};mcQuote.name=ch?j.name:'';
  $('mct').translate=false;$('mct').textContent=ch?(LANG==='de'?'Kanal '+j.name+' löschen?':'Delete channel '+j.name+'?'):LANG==='de'?'„'+(j.title||j.name)+'“ löschen?':'Delete “'+(j.title||j.name)+'”?';
  const s=$('mcsum');s.textContent='';
  [['Adresse',j.name,1],['Einsatz zurück',lbc(j.amount)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')']].forEach(x=>{const d=el('div');d.appendChild(el('span','mut',x[0]+': '));d.appendChild(x[2]?rawEl(x[1]):document.createTextNode(x[1]));s.appendChild(d)});
  const say=t=>{s.appendChild(el('div',ch?'':'mut',t)).style.marginTop='6px'};
  if(ch){say('Der Kanal verschwindet nach der Bestätigung (ca. 5 Minuten) für alle und kommt nicht wieder. Wer ihm folgt, verliert ihn. Kommentare gehen in seinem Namen nicht mehr.');
   if(j.entries)say(LANG==='de'?(j.entries===1?'Ein Eintrag von dir gehört':j.entries+' Einträge von dir gehören')+' zu diesem Kanal. Sie bleiben im Netz, stehen dann aber ohne Kanal da und lassen sich nur noch löschen, nicht mehr ändern. Willst du sie nicht behalten, lösche zuerst sie.':(j.entries===1?'One of your entries belongs':j.entries+' of your entries belong')+' to this channel. They stay on the network, but without a channel, and can only be deleted, no longer changed. If you do not want to keep them, delete them first.');
   n.placeholder=(LANG==='de'?'Zur Bestätigung den Namen eintippen: ':'Type the name to confirm: ')+j.name}
  else say(j.kind==='collection'?'Die Playlist verschwindet nach der Bestätigung (ca. 5 Minuten) aus dem Netz. Die Videos darin bleiben.':'Der Eintrag verschwindet nach der Bestätigung (ca. 5 Minuten) aus dem Netz. Wer ihn schon geladen hat, behält seine Kopie.');
  n.value='';n.hidden=!ch;$('mcbox').style.display='';$('mcbox').scrollIntoView({behavior:'smooth',block:'center'});
 }catch(e){$('mcdone').textContent='nicht erreichbar'}finally{btn.disabled=false}}
$('mccancel').onclick=mcReset;
$('mcgo').onclick=async()=>{
 if(!mcQuote)return;const pw=$('mcpw').value,m=$('mcmsg');if(mcQuote.name&&$('mcname').value.trim().replace(/^@/,'').toLowerCase()!==mcQuote.name.replace(/^@/,'').toLowerCase()){m.textContent='Der Name stimmt nicht';return}if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('mcgo').disabled=true;
 try{const ch=mcQuote.name,j=await mcPost('send',Object.assign({pw:pw},mcQuote));$('mcpw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  mcReset();const d=$('mcdone');d.textContent='Gesendet. Transaktion ';d.appendChild(txLink(j.txid));d.appendChild(document.createTextNode(ch?'. Der Kanal verschwindet nach der Bestätigung.':'. Der Eintrag verschwindet nach der Bestätigung.'));wShownXpub='';if(ch){rToast(T0('Kanal gelöscht. Er verschwindet nach der Bestätigung (ca. 5 Minuten) für alle.'));myEdit=false;loadChannels()}else if(window.pnLoad)window.pnLoad(true)
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.'}finally{$('mcgo').disabled=false}};

