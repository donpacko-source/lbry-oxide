/* ---- Meine Inhalte: auflisten und löschen ---- */
let mcQuote=null;
function mcReset(){meReset();mcQuote=null;$('mcbox').style.display='none';$('mcpw').value='';$('mcmsg').textContent=''}
/*Die Liste selbst steht in 24r (Creator-Bereich)*/
function contentsOpen(quiet){if(GUEST)return;if(quiet!==true)$('mycontent').scrollIntoView({behavior:'smooth',block:'start'});teil('creator').then(()=>window.ciLoad&&window.ciLoad()).catch(()=>{})}
async function mcPost(path,obj){const r=await fetch('/api/abandon/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
async function mcPreview(c,btn){
 mcReset();$('mcdone').textContent='';btn.disabled=true;
 try{const j=await mcPost('preview',{txid:c.txid,vout:c.vout});
  if(!j.ok){$('mcdone').textContent=j.error||'Fehler';return}
  mcQuote={txid:c.txid,vout:c.vout,expect_amount:j.amount,expect_fee:j.fee};
  $('mct').translate=false;$('mct').textContent=LANG==='de'?'„'+(j.title||j.name)+'“ löschen?':'Delete “'+(j.title||j.name)+'”?';
  const s=$('mcsum');s.textContent='';
  [['Adresse',j.name],['Einsatz zurück',lbc(j.amount)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')']].forEach(x=>{const d=el('div');d.appendChild(el('span','mut',x[0]+': '));d.appendChild(document.createTextNode(x[1]));s.appendChild(d)});
  s.appendChild(el('div','mut','Der Eintrag verschwindet nach der Bestätigung (ca. 5 Minuten) aus dem Netz. Wer ihn schon geladen hat, behält seine Kopie.')).style.marginTop='6px';
  $('mcbox').style.display='';$('mcbox').scrollIntoView({behavior:'smooth',block:'center'});
 }catch(e){$('mcdone').textContent='nicht erreichbar'}finally{btn.disabled=false}}
$('mccancel').onclick=mcReset;
$('mcgo').onclick=async()=>{
 if(!mcQuote)return;const pw=$('mcpw').value,m=$('mcmsg');if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('mcgo').disabled=true;
 try{const j=await mcPost('send',Object.assign({pw:pw},mcQuote));$('mcpw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  mcReset();const d=$('mcdone');d.textContent='Gesendet. Transaktion ';d.appendChild(txLink(j.txid));d.appendChild(document.createTextNode('. Der Eintrag verschwindet nach der Bestätigung.'));wShownXpub='';
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.'}finally{$('mcgo').disabled=false}};

