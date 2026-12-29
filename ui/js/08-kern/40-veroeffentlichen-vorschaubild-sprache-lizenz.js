/* ---- Veröffentlichen: Vorschaubild, Sprache, Lizenz, Video-Maße ---- */
function pubThShow(src){const i=$('pubthimg');if(src){i.src=src;i.hidden=false;$('pubthph').hidden=true;$('pubthdel').hidden=false}else{i.removeAttribute('src');i.hidden=true;$('pubthph').hidden=false;$('pubthdel').hidden=true}}
function pubFresh(x){
 pubVid=null;$('pubvinfo').textContent='';$('pubfrm').hidden=true;$('pubthmsg').textContent='';$('pubthumb').value='';if(pubThObj){try{URL.revokeObjectURL(pubThObj)}catch(e){}pubThObj=''}pubThShow('');
 $('pubtags').value='';$('pubmature').checked=false;if($('pubwhen')){$('pubwhen').value='now';$('pubprem').value='';$('pubprem').hidden=true;$('pubpremnote').hidden=true}$('pubcat').value='';$('pubauth').value='';$('public').value='';
 const l=(window.LANG||'en'),ls=$('publang');ls.value=[...ls.options].some(o=>o.value===l)?l:'';
 pubTagPaint();
 const fv=$('pubfv');fv.removeAttribute('src');
 if(x&&x.sd_hash&&!/\.(md|markdown|txt)$/i.test(x.name||'')){
  fv.onloadedmetadata=()=>{const w=fv.videoWidth|0,h=fv.videoHeight|0,d=Math.round(fv.duration||0);if(!(d>0||w>0))return;pubVid={w:w,h:h,dur:d};
   $('pubfs').max=fv.duration||100;
   const m=Math.floor(d/60),s=String(d%60).padStart(2,'0');$('pubvinfo').textContent=T0('Erkannt')+': '+(w&&h?w+'×'+h+' · ':'')+m+':'+s+' '+T0('Minuten')+' ('+T0('wird im Eintrag gespeichert')+')'};
  fv.src='/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):'')}}
/* Bild verkleinern (höchstens 1280 Pixel breit), als JPEG auf den Node legen, ergibt die öffentliche Adresse */
async function thumbUp(source,w0,h0){
 const sc=Math.min(1,1280/Math.max(1,w0)),w=Math.max(1,Math.round(w0*sc)),h=Math.max(1,Math.round(h0*sc));
 const cv=document.createElement('canvas');cv.width=w;cv.height=h;const cx=cv.getContext('2d');cx.fillStyle='#fff';cx.fillRect(0,0,w,h);cx.drawImage(source,0,0,w,h);
 let blob=null;for(const q of [.85,.7,.55,.4]){blob=await new Promise(r=>cv.toBlob(r,'image/jpeg',q));if(blob&&blob.size<=1400000)break}
 if(!blob||blob.size>1400000)throw new Error(T0('Bild zu groß'));
 const r=await fetch('/api/thumbpub',{method:'POST',headers:{'Content-Type':'image/jpeg'},body:blob});const j=await r.json();
 if(!j.ok)throw new Error(j.error||'Fehler');
 const b=await pubBase();
 if(!b.base)throw new Error(T0('Die öffentliche Adresse des Servers ist unbekannt. Trage die Bild-Adresse von Hand ein.'));
 return{url:b.base+j.path,blob,https:b.https}}
/*Eine Bilddatei einlesen, manche Browser können nur einen der beiden Wege*/
async function picRead(f){try{const b=await createImageBitmap(f);return[b,b.width,b.height]}catch(e){}
 const u=URL.createObjectURL(f),im=new Image();try{im.src=u;await im.decode();return[im,im.naturalWidth,im.naturalHeight]}catch(e){throw new Error(T0('Das Bild lässt sich nicht lesen'))}finally{setTimeout(()=>URL.revokeObjectURL(u),5000)}}
async function pubThSend(source,w0,h0){
 const msg=$('pubthmsg');msg.textContent=T0('lade hoch …');
 try{const r=await thumbUp(source,w0,h0);$('pubthumb').value=r.url;
  if(pubThObj){try{URL.revokeObjectURL(pubThObj)}catch(e){}}pubThObj=URL.createObjectURL(r.blob);pubThShow(pubThObj);pubReset();
  msg.textContent=T0('Hochgeladen')+': '+r.url+(r.https?'':' – '+T0('ohne HTTPS zeigen Odysee und andere Seiten das Bild eventuell nicht'))}
 catch(e){msg.textContent=(e&&e.message)||T0('Fehler')}}
async function pubBase(){let g=gInfo||await gLoad();if(!g||!g.ip)return{base:'',https:false};
 if(g.https===undefined){const u='https://'+g.ip.replace(/\./g,'-')+'.sslip.io';try{const c=new AbortController();const t=setTimeout(()=>c.abort(),4000);await fetch(u+'/',{mode:'no-cors',signal:c.signal,cache:'no-store'});clearTimeout(t);g.https=u}catch(e){g.https=''}}
 return g.https?{base:g.https,https:true}:{base:'http://'+g.ip+':'+g.port,https:false}}
$('pubthfile').onclick=()=>$('pubthin').click();
$('pubthin').onchange=async()=>{const f=$('pubthin').files&&$('pubthin').files[0];$('pubthin').value='';if(!f)return;
 try{await pubThSend(...await picRead(f))}catch(e){$('pubthmsg').textContent=e.message}};
$('pubthvid').onclick=()=>{const f=$('pubfrm');f.hidden=!f.hidden;if(!f.hidden){const v=$('pubfv');if(!(v.videoWidth>0))$('pubthmsg').textContent=T0('Das Video wird geladen …');f.scrollIntoView({block:'nearest'})}};
$('pubfs').oninput=()=>{const v=$('pubfv');try{v.currentTime=parseFloat($('pubfs').value)||0}catch(e){}};
$('pubfok').onclick=()=>{const v=$('pubfv');if(!(v.videoWidth>0)){$('pubthmsg').textContent=T0('Dieses Video lässt sich hier nicht als Bild lesen');return}$('pubfrm').hidden=true;pubThSend(v,v.videoWidth,v.videoHeight)};
$('pubfno').onclick=()=>{$('pubfrm').hidden=true};
$('pubthdel').onclick=()=>{$('pubthumb').value='';pubThShow('');$('pubthmsg').textContent='';pubReset()};
pubTagPaint();
$('pubch').onchange=pubReset;
$('pubclose').onclick=()=>{pubReset();$('pubcard').style.display='none'};
$('pubcancel').onclick=()=>{pubReset();$('pubmsg').textContent=''};
$('pubprev').onclick=async()=>{
 const m=$('pubmsg');pubReset();$('pubdone').textContent='';const b=pubBody();
 if(!b.channel){m.textContent='Kein Kanal vorhanden';return}
 if(!b.title||!b.name){m.textContent='Titel und Name angeben';return}
 m.textContent='prüfe Kanal, Namen und Münzen beim Server … (kann etwas dauern)';$('pubprev').disabled=true;
 try{const j=await pjson('preview',b);
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';pubQuote=Object.assign({},b,{expect_bid:j.bid,expect_fee:j.fee});
  const s=$('pubsum');s.textContent='';
  [['Adresse',j.url],['Datei',fmt(j.size)+' · '+j.media_type],...(b.fee_cur?[['Preis für Zuschauer',b.fee_amt+' LBC']]:[]),['Einsatz',lbc(j.bid)],['Gebühr',lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],['Gesamt',lbc(j.bid+j.fee)],['Wechselgeld',j.change?lbc(j.change):'keines']].forEach(r=>{const d=el('div');d.appendChild(el('span','mut',r[0]+': '));d.appendChild(el('b',null,r[1]));s.appendChild(d)});
  $('pubbox').style.display='';
 }catch(e){m.textContent='nicht erreichbar'}finally{$('pubprev').disabled=false}
};
$('pubgo').onclick=async()=>{
 if(!pubQuote)return;const m=$('pubmsg');const pw=$('pubpw').value;if(!pw){m.textContent='Bitte das Passwort eingeben';return}
 m.textContent='signiere und sende …';$('pubgo').disabled=true;
 try{const q=pubQuote,wantFeed=$('pubfeed')&&$('pubfeed').checked;const j=await pjson('create',Object.assign({pw:pw},pubQuote));$('pubpw').value='';
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  m.textContent='';pubReset();const d=$('pubdone');d.textContent='Gesendet: '+j.url+' · Transaktion ';d.appendChild(txLink(j.txid));wShownXpub='';loadPublished();upLoad();
  if(wantFeed&&j.claim_id&&window.fdAnnounce){const T=x=>window.tr?window.tr(x):x;const fr=document.createElement('span');fr.textContent=' · …';d.appendChild(fr);window.fdAnnounce({channel:q.channel,claim_id:j.claim_id,url:j.url,title:q.title,release:q.release}).then(r=>{fr.textContent=' · '+(r&&r.ok?T('Im Feed angekündigt.'):T('Nicht im Feed angekündigt')+(r&&r.error?' ('+r.error+')':''))}).catch(()=>{fr.textContent=' · '+T('Nicht im Feed angekündigt')})}
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.'}finally{$('pubgo').disabled=false}
};
let pubSet=new Set();
async function loadPublished(){try{const j=await (await fetch('/api/publish/list')).json();const L=$('publist');L.textContent='';
 const ns=new Set((j.published||[]).map(c=>c.sd_hash));const changed=ns.size!==pubSet.size;pubSet=ns;if(changed)upLoad();
 wiz.p=!!(j.published&&j.published.length);renderWiz();
 if(!j.published||!j.published.length){L.textContent='Noch nichts veröffentlicht.';return}
 j.published.forEach(c=>{const d=el('div',null,c.channel+'/'+c.name+' · '+new Date(c.time*1000).toLocaleDateString()+' · ');d.style.margin='4px 0';d.appendChild(txLink(c.txid,true));L.appendChild(d)})}catch(e){}}


