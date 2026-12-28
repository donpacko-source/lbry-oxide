/*HEIMNETZ-V1: Zugang für andere Geräte im Heimnetz, Einstellungen → Zugriff (src/net/homeui.rs)*/
(function(){
const box=$('acc_home'),b=$('hm_body');if(!box||!b||GUEST)return;
const T=T0,E=(t,c,x)=>{const e=document.createElement(t);if(c)e.className=c;if(x!==undefined)e.textContent=x;return e},H=window.HOME_MODE;let J=null,edit=false;
const F='width:100%;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--soft);color:var(--fg);margin-top:8px';
const field=(p,a)=>{const i=E('input');i.type='password';i.placeholder=T(p);i.autocomplete=a;i.setAttribute('aria-label',T(p));i.style.cssText=F;return i};
const btn=(t,c,f)=>{const x=E('button',c,T(t));x.type='button';x.onclick=f;return x};
async function post(o,msg,u){try{const j=await (await fetch(u||'/api/home',{method:'POST',body:JSON.stringify(o||{})})).json();if(!j.ok){msg.textContent=T(j.error||'Fehler');return false}J=j;paint();return true}catch(e){msg.textContent=T('Der Node antwortet nicht.');return false}}
/*Neues Passwort eingeben, vom Heimnetz aus zusammen mit dem bisherigen*/
function pwForm(first){const d=E('div'),old=H&&!first?field('Bisheriges Passwort','current-password'):null,a=field('Neues Passwort (mindestens 8 Zeichen)','new-password'),c=field('Neues Passwort wiederholen','new-password'),m=E('div','sm mut hmsg');
 if(old)d.appendChild(old);d.append(a,c);
 const go=btn(first?'Einschalten':'Speichern','',async()=>{m.textContent='';if([...a.value].length<8){m.textContent=T('Das Passwort braucht mindestens 8 Zeichen');return}if(a.value!==c.value){m.textContent=T('Die beiden Passwörter sind nicht gleich.');return}
  go.disabled=true;const ok=await post(first?{key:a.value,on:true}:{key:a.value,now:old?old.value:''},m);go.disabled=false;if(ok)edit=false,paint()});
 const l=E('div','inl');l.appendChild(go);if(!first)l.appendChild(btn('Abbrechen','alt',()=>{edit=false;paint()}));d.append(l,m);return d}
function paint(){b.textContent='';if(!J)return;box.hidden=!J.possible;window.hmOn=J.on;$('acc_homev').textContent=T(J.on?'an':'aus');
 b.appendChild(E('div','sm mut',T('Öffne diese Oberfläche auch auf deinem Handy oder einem anderen PC. Dafür braucht sie ein Passwort. Aus dem Internet kommt niemand herein, auch nicht mit Passwort.')));
 const msg=E('div','sm mut hmsg');
 if(!J.on){if(J.password&&!edit){const l=E('div','inl');l.append(btn('Einschalten','',()=>post({on:true},msg)),btn('Passwort ändern','alt',()=>{edit=true;paint()}));b.append(l,msg)}else b.appendChild(pwForm(!J.password));return}
 const url=H?location.origin:J.url;
 if(J.problem){b.appendChild(E('div','sm warn',T(J.problem)))}
 else if(url){const r=E('div','hmurl'),t=E('div'),k=E('b',null,url);k.translate=false;t.append(k,E('div','sm mut',T('Diese Adresse im Browser des anderen Geräts öffnen, im selben WLAN oder Netzwerk.')));const cp=btn('Adresse kopieren','alt',()=>copyText(url,msg));t.appendChild(cp);r.append(qrBox(url,112),t);b.appendChild(r)}
 else{const n=E('div','sm mut',T('Dieses Gerät hat keine Adresse im Heimnetz. Auf einem gemieteten Server ist das normal, dort bleibt es beim SSH-Tunnel.'));n.style.marginTop='10px';b.appendChild(n)}
 /*Windows lässt von sich aus niemanden herein*/
 if(!H&&window.FW&&FW.win){const h=FW.hint();if(h&&(h[1]||h[0]===FW.note())){const w=E('div','sm warn');w.style.marginTop='10px';w.appendChild(E('div',null,h[0]));if(h[1])w.appendChild(btn('Firewall freigeben','alt',()=>FW.set(true)));b.appendChild(w)}}
 /*Wallet und Handel*/
 {const l=E('div','sr'),n=E('label','srl',T('Wallet auch im Heimnetz')),w=E('input','sw');w.type='checkbox';w.id='hm_money';n.htmlFor='hm_money';w.checked=!!J.money;l.append(n,w);
  const h=E('div','srt sm mut',T('Zahlungen, Wallet-Passwort und die 12 Wörter sind hier ab Werk gesperrt, denn die Übertragung ist nicht verschlüsselt. Wer in deinem WLAN mitliest, könnte sie sehen. Schalte es nur in einem Netz ein, dem du vertraust.'));
  const ask=E('div');w.onchange=async()=>{msg.textContent='';ask.textContent='';if(w.checked&&H){w.checked=false;const p=field('Passwort dieser Oberfläche','current-password'),g=btn('Erlauben','',async()=>{if(await post({money:true,now:p.value},msg)){H.money=true}});const x=E('div','inl');x.appendChild(g);ask.append(p,x);p.focus();return}
   if(!await post({money:w.checked},msg))w.checked=!w.checked;else if(H)H.money=w.checked};b.append(l,h,ask)}
 /*Angemeldete Geräte*/
 if(J.logins.length){b.appendChild(E('div','hmh',T('Angemeldet')));J.logins.forEach(x=>{const r=E('div','hmdev'),n=E('span'),q=E('b',null,x.name);q.translate=false;n.append(q,E('span','sm mut',T('zuletzt')+' '+new Date(x.day*1000).toLocaleDateString(LOC,{day:'numeric',month:'short'})));r.append(n,btn('Abmelden','alt',()=>post(null,msg,'/api/home/logout?id='+x.id)));b.appendChild(r)})}
 if(edit)b.appendChild(pwForm(false));
 const l=E('div','inl');if(!edit)l.appendChild(btn('Passwort ändern','alt',()=>{edit=true;paint()}));
 if(J.logins.length>1)l.appendChild(btn('Alle abmelden','alt',()=>post(null,msg,'/api/home/logout')));
 if(H)l.appendChild(btn('Dieses Gerät abmelden','alt',async()=>{try{await fetch('/logout',{method:'POST'})}catch(e){}location.reload()}));
 l.appendChild(btn('Ausschalten','alt',async()=>{if(H&&!confirm(T('Danach kommst du über das Heimnetz nicht mehr herein. Einschalten geht dann nur auf dem Gerät selbst. Trotzdem ausschalten?')))return;await post({on:false},msg)}));b.append(l,msg)}
window.hmLoad=async()=>{try{J=await (await fetch('/api/home')).json();if(!J.ok)J=null}catch(e){J=null}if(J)paint()};
box.addEventListener('toggle',()=>{if(box.open){hmLoad();if(window.FW)FW.load()}});document.addEventListener('fw',()=>{if(box.open&&J&&J.on&&!edit)paint()});hmLoad();
})();
