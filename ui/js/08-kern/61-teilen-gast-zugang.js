/* ---- Teilen & Gast-Zugang ---- */
var gInfo=null;
async function gLoad(){try{gInfo=await (await fetch('/api/guest')).json()}catch(e){gInfo=null}return gInfo}
async function gPost(a){try{gInfo=await (await fetch('/api/guest/'+a,{method:'POST'})).json()}catch(e){gInfo=null}return gInfo}
const q1=t=>encodeURIComponent(t).replace(/[!'()*]/g,c=>'%'+c.charCodeAt(0).toString(16).toUpperCase());
function gLink(g,v){if(!g||!g.enabled)return'';
 let q='';if(v&&/^[0-9a-f]{96}$/.test(v.sd||'')){q='?v='+v.sd+'&t='+q1(String(v.title||'').slice(0,100))+(/^[0-9a-f]{40}$/.test(v.claim_id||'')?'&c='+v.claim_id:'')+(v.size>0?'&s='+Math.round(v.size):'')+(/^https:\/\/[^\s"'<>]{4,400}$/.test(v.thumb||'')?'&i='+q1(v.thumb):'')}
 if(GUEST)return location.origin+(window.GUEST_LINK||'/')+q;
 return(g.https?g.https:'http://'+(g.ip||location.hostname)+':'+g.port)+'/g/'+g.token+(v&&v.sid?'/'+v.sid:q)}
function copyText(t,msgEl,ok){const done=()=>{if(msgEl){msgEl.textContent=ok||'Kopiert';setTimeout(()=>{msgEl.textContent=''},2500)}};
 const fb=()=>{const i=document.createElement('textarea');i.value=t;i.style.cssText='position:fixed;opacity:0';document.body.appendChild(i);i.select();try{document.execCommand('copy')}catch(e){}i.remove();done()};
 if(navigator.clipboard&&window.isSecureContext)navigator.clipboard.writeText(t).then(done,fb);else fb()}
var shV=null;
function shPaint(){const g=gInfo;$('shoff').style.display=g&&g.enabled?'none':'';$('shon-box').style.display=g&&g.enabled?'':'none';
 if(g&&g.enabled){$('shlink').value=gLink(g,shV);{const n=!!navigator.share;document.querySelectorAll('.shb[data-sh=native]').forEach(b=>b.style.display=n?'':'none')}
  $('shnote').textContent=(g.ip?'':'Die öffentliche Adresse des Servers ist unbekannt, bitte in der Adresse oben von Hand eintragen. ')+'Der Link funktioniert, solange dein Node läuft. Wer ihn hat, kann zusehen und stöbern, mehr nicht. '+(GUEST?'':'Du kannst ihn unter Einstellungen jederzeit sperren.');
  const lb=$('shlbry');const u=shV&&shV.name&&shV.claim_id?'lbry://'+shV.name+'#'+shV.claim_id:'';lb.style.display=u?'':'none';lb.onclick=()=>copyText(u,$('shmsg'),'lbry-Adresse kopiert')}}
async function shareOpen(v){shV=v||null;if(v&&!GUEST&&/^[0-9a-f]{96}$/.test(v.sd||'')){try{const j=await (await fetch('/api/share',{method:'POST',body:JSON.stringify({sd:v.sd,title:v.title||'',thumb:v.thumb||'',claim:v.claim_id||'',size:Math.round(v.size||0)})})).json();if(j&&j.ok)v.sid=j.id}catch(e){}}$('shwho').textContent=v&&v.title?v.title:'Gast-Zugang';$('shmsg').textContent='';$('sharedlg').style.display='flex';if(GUEST)gInfo={enabled:true};else await gLoad();shPaint();shProbe()}
async function shProbe(){const g=gInfo;if(!g||!g.enabled||!g.ip||GUEST||g.https!==undefined)return;const u='https://'+g.ip.replace(/\./g,'-')+'.sslip.io';try{const c=new AbortController();const t=setTimeout(()=>c.abort(),4000);await fetch(u+'/',{mode:'no-cors',signal:c.signal,cache:'no-store'});clearTimeout(t);g.https=u}catch(e){g.https=''}shPaint()}
$('shon').onclick=async()=>{$('shon').disabled=true;await gPost('create');$('shon').disabled=false;shPaint();if(gInfo&&gInfo.enabled)gsPaint()};
document.querySelectorAll('.shb').forEach(b=>b.onclick=()=>{const u=$('shlink').value,t=(shV&&shV.title?shV.title:'Video auf LBRY')+' – '+APPN,e=encodeURIComponent,k=b.dataset.sh;
 if(!u)return;if(k==='native'||k==='sg'||k==='dc'){if(navigator.share){navigator.share({title:t,text:t,url:u}).catch(()=>{});return}copyText(t+'\n'+u,$('shmsg'),'Text kopiert, jetzt in der App einfügen');return}
 const L={wa:'https://wa.me/?text='+e(t+'\n'+u),tg:'https://t.me/share/url?url='+e(u)+'&text='+e(t),x:'https://twitter.com/intent/tweet?text='+e(t)+'&url='+e(u),fb:'https://www.facebook.com/sharer/sharer.php?u='+e(u),rd:'https://www.reddit.com/submit?url='+e(u)+'&title='+e(t),mail:'mailto:?subject='+e(t)+'&body='+e(t+'\n\n'+u),sms:'sms:?&body='+e(t+' '+u)}[k];
 if(L)window.open(L,'_blank','noopener')});
$('shcopy').onclick=()=>copyText($('shlink').value,$('shmsg'),'Link kopiert');
$('shclose').onclick=()=>{$('sharedlg').style.display='none'};
$('sharedlg').onclick=e=>{if(e.target===$('sharedlg'))$('shclose').onclick()};
$('pshare').onclick=()=>{if(playInfo)shareOpen(playInfo)};
function gsPaint(){const g=gInfo;if(!g){$('gsstate').textContent='nicht erreichbar';return}
 const on=!!g.enabled;$('gsstate').textContent=on?'Gast-Zugang ist AN (Port '+g.port+'). Teile den Link nur mit Leuten, denen du vertraust.':'Gast-Zugang ist aus.';
 $('gslink').style.display=on?'':'none';$('gslink').value=on?gLink(g,null):'';
 $('gson').style.display=on?'none':'';$('gscopy').style.display=on?'':'none';$('gsnew').style.display=on?'':'none';$('gsoff').style.display=on?'':'none';if(window.setGs)setGs()}
async function gsLoad(){await gLoad();gsPaint()}
$('gson').onclick=async()=>{await gPost('create');gsPaint()};
$('gsnew').onclick=async()=>{if(!confirm('Neuen Link erzeugen? Der alte Link funktioniert danach nicht mehr.'))return;await gPost('create');gsPaint()};
$('gsoff').onclick=async()=>{await gPost('revoke');gsPaint()};
$('gscopy').onclick=()=>copyText($('gslink').value,$('gsstate'),'Link kopiert');
/* Einladungslink: ?v=<sd>&t=<Titel>&c=<claim>&s=<Größe> öffnet gleich das Video */
function inviteOpen(){let u;try{u=new URL(location.href)}catch(e){return}
 const v=(u.searchParams.get('v')||'').toLowerCase();if(!/^[0-9a-f]{96}$/.test(v))return;
 const c=u.searchParams.get('c')||'';const sz=parseFloat(u.searchParams.get('s')||'0');
 try{history.replaceState(null,'','/')}catch(e){}
 watch({sd_hash:v,title:(u.searchParams.get('t')||'Video').slice(0,120),claim_id:/^[0-9a-f]{40}$/.test(c)?c:'',size:sz>0?sz:0,name:''},true)}
$('playclose').onclick=()=>{playMini(false);cmClose();const v=$('player');v.pause();v.removeAttribute('src');v.load();$('playbox').style.display='none'};
