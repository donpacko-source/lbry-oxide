/* HANDY-V2: Was die Android-App meldet. Steht schon in der Seite (meta droid): leer = kein Handy, "t" = Node in Termux, "a101" = App mit
   Akku-Ausnahme, Benachrichtigung und Mobilnetz (je 0/1). Danach fragt droidUp() den Node. */
const DROID=(()=>{const v=(document.querySelector('meta[name=droid]')||{}).content||'';return GUEST||v.indexOf('{{')===0?'':v})();
const droid={app:false,bat:false,notif:true,metered:false};
function droidSet(v){const k=JSON.stringify(droid);droid.app=v[0]==='a';if(droid.app){droid.bat=v[1]==='1';droid.notif=v[2]==='1';droid.metered=v[3]==='1'}return k!==JSON.stringify(droid)}
droidSet(DROID);
async function droidUp(){if(!droid.app||document.hidden)return;try{const j=await(await fetch('/api/android')).json();if(j&&j.v&&droidSet(j.v)&&window.mobRows)mobRows()}catch(e){}}
if(droid.app){let n=0;setInterval(()=>{if(++n%8===0||$('mbcard').offsetParent)droidUp()},4000);document.addEventListener('visibilitychange',()=>{droidUp();setTimeout(droidUp,1500)});try{navigator.connection.addEventListener('change',()=>setTimeout(droidUp,1200))}catch(e){}}
/*Im Mobilnetz lädt die App nichts von selbst, außer in der Stufe Performance*/
function mobHold(){return droid.app&&droid.metered&&enNow()!=='high'}
/* ENERGIE-V1: Stufen Schwach, Mittel, Performance */
function enNow(){let v='';try{v=localStorage.getItem('energy')||''}catch(e){}return['low','mid','high'].includes(v)?v:(ANIM_DEF==='dezent'?'mid':'high')}
function enName(){return{low:'Schwach',mid:'Mittel',high:'Performance'}[enNow()]}
(function(){const card=$('encard');
 /* Nur auf dem Handy: auf Servern, PC und Pi ändert die Karte Abgabegrenzen und gehört dort nicht hin. */
 if(!card||!DROID){if(card)card.style.display='none';return}
 const EN=LANG==='en',app=droid.app;
 const P={
  low:{n:EN?'Low':'Schwach',bat:1,anim:'aus',pre:'0',node:{max_sessions:'4',seed_mb_day:'512',peer_daily_gb:'1',mobile_data:'0'},
   d:EN?'Saves battery and data. No animations, nothing is preloaded'+(app?', new videos from subscriptions load on Wi-Fi only':'')+', at most 4 connections. If you share through a bridge: at most 512 MB a day.':'Spart Akku und Daten. Keine Animationen, nichts wird vorgeladen'+(app?', neue Abo-Videos laden nur im WLAN':'')+', höchstens 4 Verbindungen. Falls du über eine Brücke abgibst: höchstens 512 MB pro Tag.'},
  mid:{n:EN?'Medium':'Mittel',bat:2,anim:'dezent',pre:'1',node:{max_sessions:'0',seed_mb_day:'2048',peer_daily_gb:'4',mobile_data:'0'},
   d:EN?'Balanced. Calm display, connections set automatically.'+(app?' Preloading and new videos from subscriptions on Wi-Fi only.':'')+' If you share through a bridge: at most 2 GB a day.':'Ausgewogen. Ruhige Anzeige, Verbindungen automatisch.'+(app?' Vorladen und neue Abo-Videos nur im WLAN.':'')+' Falls du über eine Brücke abgibst: höchstens 2 GB pro Tag.'},
  high:{n:'Performance',bat:3,anim:'voll',pre:'1',node:{max_sessions:'0',seed_mb_day:'10240',peer_daily_gb:'10',mobile_data:'1'},
   d:EN?'Full effect. All animations.'+(app?' Preloading and new videos from subscriptions on mobile data too, so better with an unlimited plan.':'')+' If you share through a bridge: at most 10 GB a day. Uses the most battery.':'Volle Wirkung. Alle Animationen.'+(app?' Vorladen und neue Abo-Videos auch im Mobilnetz, also besser mit unbegrenztem Tarif.':'')+' Falls du über eine Brücke abgibst: höchstens 10 GB pro Tag. Braucht am meisten Akku.'}};
 const bat=n=>{let r='<svg width="38" height="20" viewBox="0 0 38 20" aria-hidden="true"><rect x="1" y="1" width="31" height="18" rx="4" fill="none" stroke="currentColor" stroke-width="1.7"/><rect x="33" y="6.5" width="3.5" height="7" rx="1.2" fill="currentColor"/>';for(let i=0;i<3;i++)r+='<rect x="'+(4+9.4*i)+'" y="4.5" width="7.4" height="11" rx="1.6" fill="currentColor" opacity="'+(i<n?1:.18)+'"/>';return r+'</svg>'};
 card.translate=false;card.innerHTML='<div class="srb"><h2>'+(EN?'Energy and data':'Energie und Daten')+'</h2><div class="sm mut">'+(EN?'How much effort may the app spend? Changes battery, data and animations.':'Wie viel darf die App aufwenden? Ändert Akku, Daten und Animationen.')+'</div><div class="enrow" id="en_row"></div><div class="sm endesc" id="en_desc"></div><div class="sm mut ennow" id="en_now"></div><div class="sm mut" id="en_msg"></div><button type="button" class="srch enman" id="en_man">'+(EN?'Set sharing limits by hand ›':'Abgabe von Hand einstellen ›')+'</button></div>';
 const row=$('en_row');
 Object.keys(P).forEach(k=>{const b=document.createElement('button');b.type='button';b.className='enb';b.dataset.k=k;b.innerHTML=bat(P[k].bat)+'<b>'+P[k].n+'</b>';b.onclick=()=>pick(k);row.appendChild(b)});
 function show(){const k=enNow();row.querySelectorAll('.enb').forEach(b=>{b.classList.toggle('on',b.dataset.k===k);b.setAttribute('aria-pressed',String(b.dataset.k===k))});$('en_desc').textContent=P[k].d}
 async function pick(k){try{localStorage.setItem('energy',k);localStorage.setItem('anim',P[k].anim);localStorage.setItem('prefetch',P[k].pre)}catch(e){}
  $('set_anim').value=animNow();$('set_prefetch').checked=P[k].pre!=='0';animApply();lgApply();flDiag();show();now();
  const m=$('en_msg');m.textContent='…';
  try{const r=await fetch('/api/settings',{method:'POST',body:JSON.stringify(P[k].node)});const j=await r.json();m.textContent=(r.ok&&j.ok!==false&&!j.error)?(EN?'Saved, applies right away.':'Gespeichert, gilt sofort.'):(j.error||(EN?'Node limits not saved':'Grenzen des Nodes nicht gespeichert'))}catch(e){m.textContent=EN?'Node not reachable':'Node nicht erreichbar'}}
 async function now(){if(document.hidden||!card.offsetParent)return;try{const j=await (await fetch('/api/resources')).json();if(j&&j.ok){$('en_now').textContent=(EN?'Now: RAM ':'Jetzt: RAM ')+Math.round(j.rss/1048576)+' MB · CPU '+(j.cpu>=0?j.cpu.toFixed(0):'–')+' %'}}catch(e){}}
 /*Netz → Feintuning gibt es nur, wenn das Handy abgibt. Sonst bleibt man bei der Rollenwahl stehen.*/
 $('en_man').onclick=()=>{showTab('netz');teil('netz').then(async()=>{for(let i=0;i<8;i++){await new Promise(r=>setTimeout(r,300));const b=document.querySelector('#br_tabs [data-bp=ei]');if(b&&b.style.display!=='none'&&b.offsetParent&&!$('br_seed').hidden){b.click();$('br_mb').scrollIntoView({block:'center'});$('br_mb').focus({preventScroll:true});return}}}).catch(()=>{})};
 show();setInterval(now,4000)})();
/* Erlaubnisse von Android, nur in der App. Die Frage beim ersten Start stellt die App selbst. */
(function(){const card=$('mbcard');if(!card||!droid.app){if(card)card.style.display='none';return}
 const EN=LANG==='en',T=(d,e)=>EN?e:d;card.translate=false;
 card.innerHTML='<h2>'+T('Im Hintergrund','In the background')+'</h2><div class="sm mut">'+T('Freiwillig. Ohne diese Erlaubnisse läuft die App auch, Android beendet sie dann aber früher.','Optional. The app also runs without these permissions, but Android stops it earlier then.')+'</div><div id="mb_rows"></div><div class="sm mut" id="mb_msg"></div>';
 const ask=async w=>{$('mb_msg').textContent='';try{const j=await(await fetch('/api/android/ask',{method:'POST',body:JSON.stringify({what:w})})).json();if(!j.ok)throw 0}catch(e){$('mb_msg').textContent=T('Die App hat nicht reagiert.','The app did not respond.')}};
 const r=(t,sub,ok,btn,w)=>{const d=document.createElement('div');d.className='sr';const l=document.createElement('div');l.className='srl';l.textContent=t;const s=document.createElement('span');s.style.display='block';s.textContent=sub;l.appendChild(s);d.appendChild(l);
  if(ok){const c=document.createElement('span');c.className='mbok';c.textContent='✓ '+T('erlaubt','allowed');d.appendChild(c)}else{const b=document.createElement('button');b.type='button';b.className='alt';b.textContent=btn;b.onclick=()=>ask(w);d.appendChild(b)}return d};
 window.mobRows=()=>$('mb_rows').replaceChildren(
  r(T('Akku nicht einschränken','Do not restrict battery'),droid.bat?T('Android lässt die App im Hintergrund weiterlaufen.','Android lets the app keep running in the background.'):T('Android darf die App im Hintergrund bremsen oder beenden.','Android may slow down or stop the app in the background.'),droid.bat,T('Erlauben','Allow'),'battery'),
  r(T('Mitteilung „LBRY Oxide läuft“','Notification “LBRY Oxide is running”'),droid.notif?T('Darüber lässt sich die App auch beenden.','You can also stop the app from it.'):T('Ohne sie siehst du nicht, dass die App läuft.','Without it you cannot see that the app is running.'),droid.notif,T('Erlauben','Allow'),'notif'),
  r(T('App-Seite von Android','App page in Android'),T('Dort „App verwalten, wenn ungenutzt“ ausschalten. Samsung: Die App darf nicht unter Akku → „Schlafende Apps“ stehen.','Turn off “Manage app if unused” there. Samsung: the app must not be listed under Battery → “Sleeping apps”.'),false,T('Öffnen','Open'),'app'));
 mobRows()})();
/*Hinweis nur, wenn der Beschuss gerade nicht laufen kann*/
function flDiag(){const T0=x=>window.tr?window.tr(x):x,e=$('fl_diag');if(!e)return;const off=gfxNow()==='aus';e.textContent=off?'':window.matchMedia&&matchMedia('(prefers-reduced-motion: reduce)').matches?T0('Dein Gerät meldet „weniger Bewegung“ (Systemeinstellung, auch Energiesparmodus). Dann gibt es keinen Beschuss.'):animNow()!=='voll'?T0('Gerade ohne Wirkung, weil „Animationen“ nicht auf „Alle“ steht.'):'';e.hidden=!e.textContent}
function flDemo(){flDiag();if(animNow()!=='voll'||gfxNow()==='aus')return;FL.demo=true;const dsd='demo'+Date.now();flowArrive(20,20,dsd,null,[0,1,2,3,4,5,6,7,8,9]);clearTimeout(FL.dt);FL.dt=setTimeout(()=>{FL.demo=false},3500)}
$('set_gfx').value=gfxNow();$('set_gfx').onchange=e=>{lsSet('gfx',e.target.value);flDemo()};flDiag();
$('set_skin').value=skinNow();$('set_skin').onchange=e=>{try{localStorage.setItem('gskin',e.target.value)}catch(x){}};
$('set_ring').value=RV.view()==='ring'&&lsGet('ringview','')===''?lsGet('ringstyle','globe'):lsGet('ringview',lsGet('ringstyle','globe'));$('set_ring').onchange=e=>{const v=e.target.value;lsSet('ringview',v);lsSet('ringstyle',v==='ring'?'ring':'globe');RV.csig=''};$('set_req').checked=lsGet('ringreq','0')==='1';$('set_req').onchange=e=>lsSet('ringreq',e.target.checked?'1':'0');
$('set_lang').value=LANG;$('set_lang').onchange=e=>{try{localStorage.setItem('lang',e.target.value)}catch(x){}location.reload()};$('set_font').value=lsGet('fsize',FSIZE);$('set_font').onchange=e=>{lsSet('fsize',e.target.value);fontApply()};fontApply();
$('set_autonext').checked=lsGet('autonext','1')!=='0';$('set_autonext').onchange=e=>lsSet('autonext',e.target.checked?'1':'0'); $('set_autopip').checked=lsGet('autopip','1')!=='0';$('set_autopip').onchange=e=>lsSet('autopip',e.target.checked?'1':'0');
$('set_autoplay').checked=lsGet('autoplay','1')!=='0';$('set_autoplay').onchange=e=>lsSet('autoplay',e.target.checked?'1':'0');
$('set_askmax').value=lsGet('askmax','');$('set_askmax').onchange=e=>{const v=parseFloat(e.target.value);lsSet('askmax',v>0?String(v):'');e.target.value=v>0?v:''};
$('set_subauto').checked=lsGet('subauto','1')!=='0';$('set_subauto').onchange=e=>lsSet('subauto',e.target.checked?'1':'0');
$('set_subann').checked=lsGet('subann','1')!=='0';$('set_subann').onchange=e=>lsSet('subann',e.target.checked?'1':'0');
$('set_tip').value=lsGet('tipdef','');$('set_tip').onchange=e=>{const v=e.target.value.trim().replace(',','.');if(v===''||/^\d{1,6}(\.\d{1,8})?$/.test(v))lsSet('tipdef',v);else e.target.value=lsGet('tipdef','')};
$('set_hide').value=lsGet('hide','');$('set_hide').onchange=e=>{lsSet('hide',e.target.value.trim());hideParse()};
let hideTags=new Set(),hideChans=new Set();
