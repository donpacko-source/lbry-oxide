/*Anonym-Modus (Tor): Karte in den Einstellungen und Warnleiste, wenn er an ist.*/
(function(){
 let st=null;
 const tt=x=>(typeof T0==='function'?T0(x):x);
 function bar(){let b=document.getElementById('an_bar');
  if(!st||!st.on){if(b)b.remove();return}
  if(!b){b=document.createElement('div');b.id='an_bar';b.style.cssText='position:fixed;left:0;right:0;bottom:0;z-index:99999;padding:6px 10px;font-size:12px;text-align:center;color:#fff;cursor:pointer';b.onclick=()=>{try{showTab('settings')}catch(e){}};document.body.appendChild(b)}
  if(st.proxy_ok){b.style.background='#5b3a8c';b.textContent='🧅 '+tt('Anonym-Modus an: alle Verbindungen laufen über')+' '+st.socks}
  else{b.style.background='#b3261e';b.textContent='⚠ '+tt('Anonym-Modus: Tor-Proxy nicht erreichbar. Es geht nichts ins Netz.')+' ('+st.socks+')'}}
 function card(){const box=document.getElementById('an_body');if(!box||!st)return;box.textContent='';
  const el=(t,tx,c)=>{const e=document.createElement(t);if(tx!=null)e.textContent=tx;if(c)e.className=c;return e};
  box.appendChild(el('div',tt('Alle ausgehenden Verbindungen laufen über Tor (SOCKS5). Geht der Proxy nicht, geht gar nichts raus. Es gibt keinen Rückfall auf eine direkte Verbindung.')));
  const s=el('div',null);s.style.cssText='margin:8px 0;font-weight:600';
  s.textContent=st.on?(st.proxy_ok?'🧅 '+tt('An. Proxy erreichbar')+' ('+st.socks+')':'⚠ '+tt('An. Proxy nicht erreichbar')+' ('+st.socks+'): '+st.proxy_err):tt('Aus');box.appendChild(s);
  if(st.restart){const r=el('div','⟳ '+tt('Änderung wirkt nach einem Neustart des Nodes.'));r.style.color='#b3261e';box.appendChild(r)}
  const row=el('div');row.style.cssText='display:flex;gap:8px;align-items:center;flex-wrap:wrap;margin:8px 0';
  const lb=el('label',null,'sm');lb.style.cssText='display:flex;gap:6px;align-items:center';const cb=document.createElement('input');cb.type='checkbox';cb.checked=!!st.want;lb.appendChild(cb);lb.appendChild(document.createTextNode(tt('Anonym-Modus')));row.appendChild(lb);
  const inp=document.createElement('input');inp.value=st.socks;inp.size=18;inp.setAttribute('aria-label','SOCKS5');inp.style.cssText='padding:8px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)';row.appendChild(inp);
  const go=el('button',tt('Speichern'));const m=el('span',null,'sm mut');row.appendChild(go);row.appendChild(m);box.appendChild(row);
  go.onclick=async()=>{m.textContent='…';try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({anon_socks:inp.value.trim(),anon_mode:cb.checked?'1':'0'})})).json();m.textContent=j.ok?tt('gespeichert'):(j.error||'Fehler');load()}catch(e){m.textContent='Fehler'}};
  const d=el('details');d.appendChild(el('summary',tt('Was geschützt ist, und was nicht')));
  const ul=el('ul',null,'sm');ul.style.cssText='margin:6px 0 0 18px';
  ['✔ '+tt('Verbindungen zu Hubs, Peers, Reflektoren und Webseiten gehen über Tor. Namen löst Tor auf (kein DNS-Leck).'),
   '✔ '+tt('Aus: DHT, Portfreigabe (UPnP), Feed, Brücke, Marktankündigungen, Handel (KDF), Seeding und eingehende Verbindungen.'),
   '✘ '+tt('Tor selbst ist nicht dabei: Du musst Tor starten (zum Beispiel das Tor Expert Bundle oder den Tor Browser, dann ist der Port 9050 oder 9150).'),
   '✘ '+tt('Alles auf der Blockchain ist öffentlich (Veröffentlichungen, Zahlungen, Likes mit LBC).'),
   '✘ '+tt('Der Betreiber des Tor-Ausgangs sieht unverschlüsselten Verkehr (zum Beispiel Hub-Abfragen). Wer beide Enden beobachtet, kann Zeiten abgleichen.'),
   '✘ '+tt('Spuren auf diesem Gerät bleiben (Browser-Speicher, Verlauf, Weiterschauen).'),
   '⚠ '+tt('Ohne DHT gibt es weniger Quellen: geladen wird nur von Hubs und Reflektoren. Es kann sein, dass nicht jedes Video lädt.'),
   '⚠ '+tt('Am besten schützt ein System, das nur über Tor ins Netz kommt. Getestet nur mit einem lokalen Test-Proxy, nicht mit echtem Tor.')].forEach(x=>ul.appendChild(el('li',x)));
  d.appendChild(ul);box.appendChild(d)}
 async function load(){try{st=await (await fetch('/api/anon')).json()}catch(e){return}bar();card()}
 load();setInterval(()=>{if(st&&st.on)load()},15000);window.anonLoad=load;
})();
