/* ---- Meine Inhalte: Titel, Beschreibung, Tags ändern ---- */
let meCur=null,meQuote=null;
function meReset(){meCur=null;meQuote=null;const b=$('mebox');if(!b)return;b.style.display='none';$('mesum').style.display='none';$('mepw').style.display='none';$('mepw').value='';$('memsg').textContent='';$('mego').textContent='Kosten prüfen'}
function meOpen(c){mcReset();$('mcdone').textContent='';meCur=c;$('met').translate=false;$('met').textContent=LANG==='de'?'„'+(c.title||c.name)+'“ ändern':'Edit “'+(c.title||c.name)+'”';
 $('meti').value=c.title||'';$('mede').value=c.description||'';$('meta').value=c.tags||'';window.feeSet('me',c.fee);
 $('mebox').style.display='';$('mebox').scrollIntoView({behavior:'smooth',block:'center'})}
function meBody(){return {txid:meCur.txid,vout:meCur.vout,title:$('meti').value,description:$('mede').value,tags:$('meta').value,...window.feeEdit('me',meCur.fee)}}
async function mePost(path,obj){const r=await fetch('/api/update/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
['meti','mede','meta','mecur','meamt'].forEach(i=>{$(i).addEventListener('input',()=>{if(meQuote){meQuote=null;$('mesum').style.display='none';$('mepw').style.display='none';$('mego').textContent='Kosten prüfen'}})});
$('mecancel').onclick=meReset;
$('mego').onclick=async()=>{
 if(!meCur)return;const m=$('memsg');
 if(!$('meti').value.trim()){m.textContent='Bitte einen Titel angeben';return}
 $('mego').disabled=true;
 try{
  if(!meQuote){m.textContent='prüfe …';const j=await mePost('preview',meBody());
   if(!j.ok){m.textContent=j.error||'Fehler';return}
   meQuote={fee:j.fee};const s=$('mesum');s.textContent='';const fe=window.feeEdit('me',meCur.fee);
   [['Adresse',j.name],...('fee_cur' in fe?[['Neuer Preis',fe.fee_cur?fe.fee_amt+' LBC':T0('Kostenlos')]]:[]),['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Einsatz','bleibt unverändert ('+lbcS(j.bid)+')']].forEach(x=>{const d=el('div');d.appendChild(el('span','mut',x[0]+': '));d.appendChild(document.createTextNode(x[1]));s.appendChild(d)});
   s.appendChild(el('div','mut','Die Änderung ist nach der Bestätigung (ca. 5 Minuten) im Netz sichtbar.')).style.marginTop='4px';
   s.style.display='';$('mepw').style.display='';$('mego').textContent='Änderung senden';m.textContent='';return}
  const pw=$('mepw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
  m.textContent='signiere und sende …';
  const j=await mePost('send',Object.assign(meBody(),{pw:pw,expect_fee:meQuote.fee}));$('mepw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  meReset();const d=$('mcdone');d.textContent='Gesendet. Transaktion ';d.appendChild(txLink(j.txid));d.appendChild(document.createTextNode('. Die Änderung erscheint nach der Bestätigung.'))
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.'}finally{$('mego').disabled=false}};

