function hideParse(){hideTags=new Set();hideChans=new Set();lsGet('hide','').split(',').map(s=>s.trim().toLowerCase()).filter(Boolean).forEach(s=>{if(s[0]==='@')hideChans.add(s.replace(/^@/,'').split(/[#:]/)[0]);else hideTags.add(s)})}
hideParse();
function isHidden(x){if(!hideTags.size&&!hideChans.size)return false;
 if((x.tags||[]).some(g=>hideTags.has(String(g).toLowerCase())))return true;
 const cn=String((x.url||'').split('/')[0]||'').replace(/^lbry:\/\//,'').replace(/^@/,'').split(/[#:]/)[0].toLowerCase();return !!cn&&hideChans.has(cn)}
async function srvLoad(){try{const j=await (await fetch('/api/settings')).json();if(!j.ok)return;
 const map={pay_limit_lbc:'st_pay',lock_min:'st_lock',reflector_upstream:'st_refl',hubs:'st_hubs',comment_url:'st_cmt'};
 j.settings.forEach(s=>{const e=$(map[s.key]);if(e){e.value=s.value;e.placeholder=e.type==='number'?s.default:'Standard: '+s.default}if(s.key==='evict_oldest'){$('st_evict').checked=(s.value||s.default)==='1'}})}catch(e){}}
async function srvSave(keys,msg,btn,more){msg.textContent='speichere …';btn.disabled=true;const body={};const map={pay_limit_lbc:'st_pay',lock_min:'st_lock',reflector_upstream:'st_refl',hubs:'st_hubs',comment_url:'st_cmt'};
 keys.forEach(k=>body[k]=$(map[k]).value.trim());Object.assign(body,more||{});
 try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify(body)})).json();
  if(!j.ok){msg.textContent=j.error||'Fehler';return}msg.textContent=LANG==='de'?'gespeichert':'saved';setTimeout(()=>{if(msg.textContent==='gespeichert'||msg.textContent==='saved')msg.textContent=''},3000);srvLoad();if(body.hubs!=null)hubLoad()
 }catch(e){msg.textContent='nicht erreichbar'}finally{btn.disabled=false}}
$('st_evict').onchange=async()=>{const c=$('st_evict'),m=$('st_evmsg');m.textContent=' speichere …';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({evict_oldest:c.checked?'1':'0'})})).json();m.textContent=j.ok?' gespeichert':' '+(j.error||'Fehler');if(!j.ok)c.checked=!c.checked;setTimeout(()=>{m.textContent=''},3000)}catch(e){m.textContent=' nicht erreichbar';c.checked=!c.checked}};
$('st_paysave').onclick=()=>srvSave(['pay_limit_lbc','lock_min'],$('st_paymsg'),$('st_paysave'));
$('st_srvsave').onclick=()=>srvSave(['reflector_upstream','hubs','comment_url'],$('st_srvmsg'),$('st_srvsave'));
$('st_srvreset').onclick=()=>{['st_refl','st_hubs','st_cmt'].forEach(i=>$(i).value='');srvSave(['reflector_upstream','hubs','comment_url'],$('st_srvmsg'),$('st_srvsave'),{hubs_auto:''})};
srvLoad();
/*Ersatz-Server, die der Node selbst gefunden hat. Geladen, sobald der Bereich „Server“ aufgeht*/
let hubT=0;async function hubLoad(){clearTimeout(hubT);try{const j=await (await fetch('/api/hubs')).json();if(!j.ok)return;const s=$('st_hstat'),n=a=>a.replace(/:50001$/,''),w=j.list.filter(x=>!x.own).map(x=>n(x.a)+' ('+x.ms+' ms)');
 $('st_hauto').checked=j.on;s.hidden=!j.on;s.textContent=[j.used?T0('Zuletzt benutzt')+': '+n(j.used):'',j.busy?T0('sucht gerade …'):w.length?T0('Ersatz')+': '+w.join(', '):j.at?T0('zurzeit kein Ersatz gefunden'):''].filter(Boolean).join(' · ');
 if(j.busy)hubT=setTimeout(hubLoad,4000)}catch(e){}}
$('st_hauto').onchange=async()=>{const c=$('st_hauto');try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({hubs_auto:c.checked?'1':'0'})})).json();if(!j.ok)throw 0;hubLoad()}catch(e){c.checked=!c.checked;$('st_srvmsg').textContent=T0('nicht erreichbar')}};
$('pw_go').onclick=async()=>{const m=$('pw_msg'),o=$('pw_old').value,n=$('pw_new').value,n2=$('pw_new2').value;
 if(!o||!n){m.textContent='Altes und neues Passwort eingeben';return}if(n!==n2){m.textContent='Die neuen Passwörter sind nicht gleich';return}
 m.textContent='ändere … (kann einige Sekunden dauern)';$('pw_go').disabled=true;
 try{const j=await (await fetch('/api/wallet/password',{method:'POST',body:JSON.stringify({old:o,new:n})})).json();
  if(!j.ok){m.textContent=j.error||'Fehler';return}
  ['pw_old','pw_new','pw_new2'].forEach(i=>$(i).value='');m.textContent='Passwort geändert, Wallet ist jetzt gesperrt';wShownXpub='';wstate()
 }catch(e){m.textContent='nicht erreichbar'}finally{$('pw_go').disabled=false}};
let t0='abos';try{t0=localStorage.getItem('tab')||'abos'}catch(e){}
if(GUEST)t0='abos';
try{if(!GUEST&&localStorage.getItem('mseen')!=='1'){t0='mitmachen';localStorage.setItem('mseen','1')}}catch(e){}
showTab(['abos','videos','upload','pc','medien','wallet','node','settings','kanal','subs','blobs','speicher','netz','traffic','mitmachen'].includes(t0)?t0:'abos');
function pbReset(){const p=$('playbox');p.classList.remove('float');['left','top','right','bottom','width'].forEach(k=>p.style[k]='')}
