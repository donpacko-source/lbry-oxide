/*Reiter "Trend" und "Paare" im Markt (Langzeitverlauf stündlich gemessen, aktivste Paare). Nur Anzeige; "Laden" holt nur Coin-Daten, nichts wird gehandelt.*/
window.kdTrDays=window.kdTrDays||7;
const TR_NS='http://www.w3.org/2000/svg',TR_OK='#2e9e5b',TR_BAD='#d4483b';
function trQ(sorted,q){const i=(sorted.length-1)*q,a=Math.floor(i),b=Math.ceil(i);return sorted[a]+(sorted[b]-sorted[a])*(i-a)}
/*Fläche mit Linie; Skala von der 5. bis zur 95. Perzentile, Ausreißer werden am Rand abgeschnitten. pick(i) meldet den angetippten Punkt.*/
function trSpark(vals,ts,col,w,h,pick){const idx=[];vals.forEach((x,i)=>{if(x!=null&&isFinite(x))idx.push(i)});if(idx.length<2)return null;
 const sv=idx.map(i=>vals[i]).sort((a,b)=>a-b);let lo=trQ(sv,.05),hi=trQ(sv,.95);if(!(hi>lo)){const d=Math.abs(lo)*.05||1;lo-=d;hi+=d}
 const t0=ts[idx[0]],t1=ts[idx[idx.length-1]],tr=(t1-t0)||1;const X=i=>3+(ts[i]-t0)/tr*(w-6),Y=i=>{const f=Math.max(0,Math.min(1,(vals[i]-lo)/(hi-lo)));return h-4-f*(h-10)};
 const s=document.createElementNS(TR_NS,'svg');s.setAttribute('viewBox','0 0 '+w+' '+h);s.setAttribute('width','100%');s.setAttribute('height',h);s.setAttribute('role','img');s.style.touchAction='pan-y';s.style.cursor='pointer';
 const L='M'+idx.map(i=>X(i).toFixed(1)+' '+Y(i).toFixed(1)).join('L');const fi=idx[0],la=idx[idx.length-1];
 const a=document.createElementNS(TR_NS,'path');a.setAttribute('d',L+'L'+X(la).toFixed(1)+' '+h+'L'+X(fi).toFixed(1)+' '+h+'Z');a.setAttribute('fill',col);a.setAttribute('fill-opacity','.14');s.appendChild(a);
 const p=document.createElementNS(TR_NS,'path');p.setAttribute('d',L);p.setAttribute('fill','none');p.setAttribute('stroke',col);p.setAttribute('stroke-width','1.5');p.setAttribute('stroke-linejoin','round');s.appendChild(p);
 const dot=document.createElementNS(TR_NS,'circle');dot.setAttribute('r','2.6');dot.setAttribute('fill',col);dot.setAttribute('cx',X(la).toFixed(1));dot.setAttribute('cy',Y(la).toFixed(1));s.appendChild(dot);
 const at=ev=>{const r=s.getBoundingClientRect();const fx=(ev.clientX-r.left)/(r.width||1)*w;let b=la,bd=1e9;idx.forEach(i=>{const d=Math.abs(X(i)-fx);if(d<bd){bd=d;b=i}});dot.setAttribute('cx',X(b).toFixed(1));dot.setAttribute('cy',Y(b).toFixed(1));if(pick)pick(b)};
 s.addEventListener('pointerdown',at);s.addEventListener('pointermove',ev=>{if(ev.buttons||ev.pointerType==='mouse')at(ev)});
 return{svg:s,min:sv[0],max:sv[sv.length-1],first:vals[fi],last:vals[la]}}
const trK=v=>v>=1e6?(v/1e6).toFixed(1)+' M':v>=1e3?(v/1e3).toFixed(1)+' k':String(Math.round(v));
const trNum=v=>{if(v&&typeof v==='object')v=v.decimal;return parseFloat(v)||0};
/*Kennzahl-Karte: Wert, Veränderung und kleiner Verlauf*/
function trCard(label,vals,ts,fmt,col,goodUp,ro){const c=el('div');c.style.cssText='border:1px solid var(--bd);border-radius:12px;padding:10px 12px;min-width:0';const l=el('div','mut',label);l.style.fontSize='12px';c.appendChild(l);
 const sp=trSpark(vals,ts,col,120,28,i=>{if(ro)ro.textContent=label+': '+fmt(vals[i])+' · '+new Date(ts[i]*1000).toLocaleString([], {day:'2-digit',month:'2-digit',hour:'2-digit',minute:'2-digit'})});
 const v=el('div');v.style.cssText='display:flex;align-items:baseline;gap:6px;margin:2px 0 4px;white-space:nowrap';
 if(sp){const n=el('span',null,fmt(sp.last));n.style.cssText='font-size:18px;font-weight:700;font-variant-numeric:tabular-nums';v.appendChild(n);const ch=sp.first?((sp.last-sp.first)/Math.abs(sp.first))*100:0;const d=el('span','mut',(ch>=0?'▲ ':'▼ ')+Math.abs(ch).toFixed(0)+' %');d.style.fontSize='11px';if(goodUp!==null&&Math.abs(ch)>=5)d.style.color=((ch>=0)===goodUp)?TR_OK:TR_BAD;v.appendChild(d);c.appendChild(v);c.appendChild(sp.svg);c.title=T0('min')+' '+fmt(sp.min)+' · '+T0('max')+' '+fmt(sp.max)}else{v.appendChild(el('span','mut','–'));c.appendChild(v)}
 return c}
/*Eine Zeile "Name … Wert" mit Haarlinie*/
function trLine(a,b,first){const r=el('div');r.style.cssText='display:flex;justify-content:space-between;gap:12px;padding:9px 0;'+(first?'':'border-top:1px solid var(--bd)');const x=el('span','mut',a);const y=el('span',null,b);y.style.cssText='text-align:right;font-variant-numeric:tabular-nums';r.appendChild(x);r.appendChild(y);return r}
async function kdTrendLoad(){kdScanLoad();kdPartnersLoad();const box=$('kd_trend');if(!box)return;const rel=$('kd_rel')?$('kd_rel').value:'LTC';let j=null;try{j=await (await fetch('/api/kdf/trend?rel='+encodeURIComponent(rel))).json()}catch(e){}
 if(!j||!j.ok)return;box.textContent='';const now=Date.now()/1000,since=now-window.kdTrDays*86400;const all=(j.rows||[]).filter(r=>r[0]>=since),mk=(j.market||[]).filter(r=>r[0]>=since);
 /*unvollständige Messpunkte (kein Gebot oder kein Angebot) zählen nicht*/
 const rows=all.filter(r=>r[1]!=null&&r[2]!=null&&r[1]>0&&r[2]>0),hid=all.length-rows.length;
 const h=el('div');h.style.cssText='display:flex;justify-content:space-between;align-items:center;gap:8px;margin-bottom:10px';const tt=el('b',null,T0('Verlauf')+' LBC/'+rel);tt.style.fontSize='15px';h.appendChild(tt);
 const sg=el('div');sg.style.cssText='display:flex;border:1px solid var(--bd);border-radius:999px;overflow:hidden';[1,7,30].forEach(dd=>{const b=el('button',null,dd+' T');b.type='button';b.style.cssText='background:'+(dd===window.kdTrDays?'rgba(46,158,91,.18)':'none')+';border:0;color:inherit;padding:4px 11px;font-size:12px;cursor:pointer;opacity:'+(dd===window.kdTrDays?'1':'.7');b.onclick=()=>{window.kdTrDays=dd;kdTrendLoad()};sg.appendChild(b)});h.appendChild(sg);box.appendChild(h);
 if(rows.length<6){const n=el('div','mut sm',T0('Noch zu wenig Daten für einen Trend: es wird stündlich ein Punkt gemessen, solange Node und KDF laufen.')+' ('+rows.length+')');box.appendChild(n)}
 else{const ts=rows.map(r=>r[0]);const spr=rows.map(r=>(r[2]-r[1])/((r[1]+r[2])/2)*100);
  const gr=el('div');gr.style.cssText='display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px';const ro=el('div','mut');ro.style.cssText='font-size:11px;min-height:14px;margin-top:6px';ro.textContent=T0('Antippen zeigt Wert und Uhrzeit');
  gr.appendChild(trCard(T0('Spanne'),spr,ts,v=>Math.max(0,v).toFixed(0)+' %',TR_OK,false,ro));
  gr.appendChild(trCard(T0('Offene Angebote'),rows.map(r=>r[5]!=null&&r[6]!=null?r[5]+r[6]:null),ts,v=>String(Math.round(v)),'#378ADD',null,ro));
  gr.appendChild(trCard(T0('Angebot')+' (LBC)',rows.map(r=>r[3]),ts,v=>trK(v),'#D85A30',false,ro));
  gr.appendChild(trCard(T0('Gesuch')+' (LBC)',rows.map(r=>r[4]),ts,v=>trK(v),TR_OK,true,ro));
  box.appendChild(gr);box.appendChild(ro)}
 /*Markt im Überblick: nur Werte, die der Node wirklich hat*/
 const ov=el('div');ov.style.marginTop='14px';const t2=el('b',null,T0('Markt im Überblick'));t2.style.fontSize='15px';ov.appendChild(t2);const ls=el('div');ls.className='sm';ls.style.marginTop='4px';let first=true;const add=(a,b)=>{ls.appendChild(trLine(a,b,first));first=false};
 const U=window.kdUsd;if(U&&U.usd>0)add(T0('Außenpreis')+' ('+(U.src==='uniswap'?'wLBC Uniswap':'CoinPaprika')+')','$'+U.usd.toPrecision(3)+(U.chg24!=null?' · 24 h '+(U.chg24>=0?'+':'')+(+U.chg24).toFixed(1)+' %':''));
 if(U&&U.liq>0)add(T0('Liquidität')+' (Uniswap)','$'+trK(U.liq));
 const bk=window.kdBk;if(bk){const all2=(bk.asks||[]).concat(bk.bids||[]);const pk=new Set(all2.map(x=>x.pubkey).filter(Boolean));if(pk.size)add(T0('Anbieter')+' LBC/'+rel,String(pk.size));const mins=(bk.asks||[]).map(x=>trNum(x.base_min_volume||x.min_volume)).filter(v=>v>0);if(mins.length)add(T0('Kleinste Mindestmenge'),trK(Math.min.apply(null,mins))+' LBC')}
 const my=(window.kdMy||[]).filter(o=>o.t>=Date.now()-86400000);const mv=my.reduce((s,o)=>s+(o.lbc||0),0);if(window.kdKonto)add(T0('Dein Volumen 24 h'),Math.round(mv)+' LBC');
 const lm=mk.length?mk[mk.length-1]:null;if(lm&&lm[1]!=null)add(T0('Marktvolumen 24 h')+' (CoinPaprika)','$'+trK(+lm[1]));
 if(first)add(T0('Noch keine Zusatzdaten'),'–');ov.appendChild(ls);box.appendChild(ov);
 const f=el('div','mut');f.style.cssText='font-size:11px;margin-top:10px;line-height:1.5';f.textContent=(hid>0?hid+' '+T0('unvollständige Messpunkte ausgeblendet')+'. ':'')+T0('Angebot und Gesuch: LBC im Preisband ±10 % um die Mitte')+(rows.length?'. '+rows.length+' '+T0('Messungen')+' '+T0('seit')+' '+new Date(rows[0][0]*1000).toLocaleDateString():'');box.appendChild(f)}
window.kdTrendLoad=kdTrendLoad;
/*Zusätzliche Partner (nachgeladen) als Auswahl und Knopf ergänzen*/
async function kdPartnersLoad(){try{const j=await (await fetch('/api/kdf/partners')).json();if(!j||!j.ok||!Array.isArray(j.partners))return;const sel=$('kd_rel'),c=$('kd_chips');if(!sel)return;const have=new Set([...sel.options].map(o=>o.value));
 j.partners.forEach(t=>{if(have.has(t))return;const o=document.createElement('option');o.textContent=t;sel.appendChild(o);if(c&&c.dataset.ok){const b=el('button','alt');b.type='button';b.dataset.t=t;b.style.cssText='display:inline-flex;align-items:center;padding:6px 10px';b.appendChild(kdIco(t,18));b.appendChild(document.createTextNode(t));b.onclick=()=>{$('kd_rel').value=t;kdMark();$('kd_go').click()};c.appendChild(b)}});window.kdPartners=j.partners}catch(e){}}
window.kdPartnersLoad=kdPartnersLoad;
/*Paar nachladen (Coin-Daten von Komodo holen); Meldung erscheint in msg*/
async function kdAddPair(coin,msg,btn,onok){if(btn)btn.disabled=true;msg.textContent=T0('lade')+' '+coin+' … '+T0('das dauert einen Moment (große Coin-Liste)');try{const k=await kdPost('/api/kdf/trade/partner_add',{coin:coin});window.kdScanMsg=k.ok?coin+' '+T0(k.restart===false?'geladen. Du kannst das Paar gleich benutzen.':'geladen. Damit KDF das Paar kennt, muss es einmal neu starten.'):(k.error||'Fehler');msg.textContent=window.kdScanMsg;if(k.ok){await kdPartnersLoad();if(onok)onok();if(k.restart!==false)kdRestartBtn(msg)}}catch(e){msg.textContent=T0('nicht erreichbar')}if(btn)btn.disabled=false}
/*KDF neu starten, damit ein nachgeladenes Paar überall (Orderbuch, Guthaben, Einzahlen, Auszahlen) bekannt ist. Bricht nie einen laufenden Swap ab.*/
function kdRestartBtn(msg){if(!msg||msg.parentNode.querySelector('.kd_rs'))return;const b=kdGhost(T0('KDF jetzt neu starten'));b.className='kd_rs';b.style.marginTop='8px';b.style.display='block';
 b.onclick=async()=>{b.disabled=true;try{const st=await (await fetch('/api/kdf/stop',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({force:false})})).json();if(!st.ok){msg.textContent=st.swap_active?T0('Es läuft ein Swap. Neustart erst nach dem Swap.'):(st.error||'Fehler');b.disabled=false;return}
  let pw=null;if(window.kdKonto){pw=($('kd_pw')&&$('kd_pw').value)||prompt(T0('Passwort des Handelskontos:'))||'';if(!pw){msg.textContent=T0('Abgebrochen. KDF ist jetzt aus: oben wieder einschalten.');b.disabled=false;return}}
  await new Promise(z=>setTimeout(z,800));const j=await kdPost('/api/kdf/start',pw?{password:pw}:{});if($('kd_pw'))$('kd_pw').value='';msg.textContent=j.ok?T0('KDF neu gestartet. Das Paar ist jetzt überall verfügbar.'):(j.error||'Fehler');if(j.ok){b.remove();window.kdScanMsg='';if(window.kdLoad)setTimeout(window.kdLoad,1500)}else b.disabled=false}catch(e){msg.textContent=T0('nicht erreichbar');b.disabled=false}};
 msg.parentNode.insertBefore(b,msg.nextSibling)}
function kdGhost(t){const b=el('button',null,t);b.type='button';b.style.cssText='background:none;color:#2e9e5b;border:1px solid rgba(46,158,91,.6);border-radius:999px;padding:4px 14px;font-size:12px;cursor:pointer';return b}
/*Aus der Liste direkt in den Markt des Paares: Coin wählen, Orderbuch öffnen, nach oben rollen*/
async function kdGoPair(c){const s=$('kd_rel');if(!s)return;const has=()=>[...s.options].some(o=>o.value===c||o.textContent===c);if(!has())await kdPartnersLoad();if(!has())return;
 const neu=s.value!==c;s.value=c;kdMark();const b=$('kd_book');if(b&&neu)b.textContent=T0('lade …');$('kd_go').click();const v=document.querySelector('#kd_vt [data-k=book]');if(v)v.click();const t=$('kd_chips')||$('kd_card');if(t)t.scrollIntoView({block:'center',behavior:'auto'})}
window.kdGoPair=kdGoPair;
/*Aktivste Paare: zuerst die Coins mit Angeboten im Swap-Netz (KDF), denn die lassen sich handeln oder nachladen. Die Börsen (CoinPaprika) stehen zugeklappt darunter*/
async function kdScanLoad(force,auto){const box=$('kd_scan');if(!box)return;
 if(!$('kd_scan_add')){const ad=el('div');ad.id='kd_scan_add';ad.style.cssText='margin-top:14px;display:flex;gap:8px;align-items:center;flex-wrap:wrap';const inp=document.createElement('input');inp.placeholder=T0('Kürzel hinzufügen, z. B. PPC');inp.maxLength=12;inp.autocomplete='off';inp.autocapitalize='characters';inp.style.cssText='flex:1;min-width:140px;text-transform:uppercase';const bt=kdGhost(T0('Laden'));const mg=el('div','mut');mg.style.cssText='font-size:12px;flex-basis:100%';
  bt.onclick=()=>{const c=inp.value.trim().toUpperCase();if(!/^[A-Z0-9]{2,12}$/.test(c)){mg.textContent=T0('Kürzel ungültig');return}kdAddPair(c,mg,bt,()=>{inp.value='';kdScanLoad(true)})};
  ad.appendChild(inp);ad.appendChild(bt);ad.appendChild(mg);box.parentNode.insertBefore(ad,box.nextSibling)}
 if(!force&&Date.now()-(window.kdScanAt||0)<300000)return;window.kdScanAt=Date.now();let j=null;try{j=await (await fetch('/api/kdf/scan')).json()}catch(e){}
 if(!j||!j.ok)return;
 const own=j.own||[],exch=j.rows||[],rows=own.length?own:exch,ext=!own.length&&!!exch.length;
 /*KDF antwortet im Hintergrund: bis die Liste da ist, wird nachgefragt, solange der Reiter zu sehen ist*/
 const net=j.net===true,ready=j.kdf==='ok';if(ready&&!j.warm)window.kdScanAsk=0;else{window.kdScanAt=0;clearTimeout(window.kdScanT);const n=window.kdScanAsk=(window.kdScanAsk||0)+1;if(n<=60)window.kdScanT=setTimeout(()=>{if(box.offsetParent)kdScanLoad(true,true);else window.kdScanAsk=0},ready?31000:n<=3?4000:15000)}
 const key=JSON.stringify([own,exch,j.kdf,net,ext,j.few]);if(auto&&key===window.kdScanKey&&box.firstChild)return;window.kdScanKey=key;box.textContent='';
 const hd=el('div');hd.style.cssText='display:flex;justify-content:space-between;align-items:baseline;gap:8px';const tt=el('b',null,T0('Aktivste Paare'));tt.style.fontSize='15px';hd.appendChild(tt);const so=el('span','mut',ext?'CoinPaprika':net?'KDF':'');so.style.fontSize='12px';hd.appendChild(so);box.appendChild(hd);
 const sub=el('div','mut',ext?T0('Sortiert nach Volumen 24 h, alle Börsen'):net||!own.length?T0('Offene Angebote gegen LBC im Netz der Atomic Swaps, nach Menge sortiert'):T0('Nur deine geladenen Paare, noch nicht die ganze Liste'));sub.style.cssText='font-size:12px;margin:2px 0 6px';box.appendChild(sub);
 if(!ready&&rows.length){const w=el('div','sm');w.id='kd_scan_why';w.style.cssText='margin:4px 0 10px;padding:9px 12px;border:1px solid var(--bd);border-radius:10px;line-height:1.5';w.textContent=(!j.kdf?T0('Frage KDF nach allen Coins mit Angeboten …'):j.kdf==='KDF läuft nicht'?T0('KDF ist aus. Schalte es oben ein, dann erscheinen alle Coins mit Angeboten.'):T0('KDF hat noch keine Liste geliefert')+': '+T0(j.kdf)+'. '+T0('Der Node fragt weiter nach.'))+(net&&j.kage>600?' '+T0('Stand der Liste: vor')+' '+Math.round(j.kage/60)+' min.':'');box.appendChild(w)}
 if(ready&&j.few){const w=el('div','sm');w.id='kd_scan_few';w.style.cssText='margin:4px 0 10px;padding:9px 12px;border:1px solid var(--bd);border-radius:10px;line-height:1.5';w.textContent=T0('KDF kennt bisher nur wenige Coins, deshalb fehlen Paare. Die ganze Liste kommt beim nächsten Start von KDF dazu.');box.appendChild(w);kdRestartBtn(w)}
 const bad=j.status&&j.status!==''&&j.status.indexOf('ok')!==0;
 const msg=el('div','mut');msg.style.cssText='font-size:12px;margin-top:8px';msg.textContent=window.kdScanMsg||'';
 if(!rows.length){const n=el('div','mut sm',bad?T0('Abruf fehlgeschlagen')+': '+j.status+'. '+T0('Neuer Versuch in wenigen Minuten.'):(j.kdf&&j.kdf!=='ok'?'KDF: '+j.kdf:T0('Erste Messung läuft … (der Node fragt einmal pro Stunde nach)')));box.appendChild(n);box.appendChild(msg);
  if(!bad&&(window.kdScanTry=(window.kdScanTry||0)+1)<=6)setTimeout(()=>kdScanLoad(true),15000);if(bad&&(window.kdScanTry=(window.kdScanTry||0)+1)<=12)setTimeout(()=>kdScanLoad(true),180000);return}
 window.kdScanTry=0;
 const draw=(rows,ext,box,off)=>rows.forEach((x,i)=>{const r=el('div');r.style.cssText='display:grid;grid-template-columns:20px 1fr auto;gap:12px;align-items:center;padding:11px 0;border-top:1px solid var(--bd)';const n=el('span','mut',String(i+1+(off||0)));n.style.fontSize='12px';r.appendChild(n);
  const m=el('div');const nm=el('div',null,x.other);nm.style.cssText='font-weight:700;display:flex;align-items:center;gap:6px';try{nm.insertBefore(kdIco(x.other,18),nm.firstChild)}catch(e){}m.appendChild(nm);
  const parts=[];if(ext){parts.push(x.ex);parts.push('$'+trK(x.vol)+' 24 h')}else{parts.push(x.offers+' '+T0(x.offers===1?'offenes Angebot':'Angebote'));if(x.lbc>0)parts.push(trK(x.lbc)+' LBC')}if(x.chg!=null)parts.push((x.chg>=0?'+':'')+(+x.chg).toFixed(Math.abs(x.chg)<10?1:0)+' %');if(x.jump)parts.push(T0('Ausschlag'));if(x.thin)parts.push(T0('dünn'));if(x.outlier)parts.push(T0('Ausreißer'));
  const meta=el('div','mut',parts.join(' · '));meta.style.cssText='font-size:12px;margin-top:2px';m.appendChild(meta);r.appendChild(m);
  const rt=el('div');rt.style.cssText='text-align:right';if(x.partner){const s=el('span',null,T0('Handelbar')+' ›');s.style.cssText='font-size:12px;color:'+TR_OK;rt.appendChild(s);r.style.cursor='pointer';r.tabIndex=0;r.setAttribute('role','button');r.dataset.pair=x.other;r.onclick=()=>kdGoPair(x.other);r.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();kdGoPair(x.other)}}}else if(x.can){const b=kdGhost(T0('Laden'));b.title=T0('Lädt die Coin-Daten für')+' '+x.other+'. '+T0('Nichts wird gehandelt.');b.onclick=()=>kdAddPair(x.other,msg,b,()=>kdScanLoad(true));rt.appendChild(b)}else{const s=el('span','mut',T0('nur Börse'));s.style.fontSize='12px';rt.appendChild(s)}r.appendChild(rt);box.appendChild(r)});
 /*Lange Liste: erst die größten, der Rest auf Wunsch*/
 const cut=!ext&&rows.length>15&&!window.kdScanAll?12:rows.length;draw(rows.slice(0,cut),ext,box);
 if(cut<rows.length){const m=kdGhost(T0('Alle anzeigen')+' ('+rows.length+')');m.id='kd_scan_all';m.style.margin='10px auto 4px';m.style.display='block';m.onclick=()=>{window.kdScanAll=true;const a=document.createDocumentFragment();draw(rows.slice(cut),ext,a,cut);m.replaceWith(a)};box.appendChild(m)}
 box.appendChild(msg);
 if(own.length&&exch.length){const d=el('details'),s=el('summary','mut',T0('An Börsen')+' (CoinPaprika)');s.style.cssText='font-size:13px;padding:10px 0;cursor:pointer';d.id='kd_scan_ex';d.style.borderTop='1px solid var(--bd)';d.open=!!window.kdScanEx;d.ontoggle=()=>{window.kdScanEx=d.open};d.appendChild(s);draw(exch,true,d);box.appendChild(d)}
 const ft=el('div','mut');ft.style.cssText='font-size:11px;margin-top:8px;line-height:1.5';ft.textContent=T0('Nur Anzeige. Ausschlag: Preissprung über 25 % zwischen zwei Messungen. Dünn: wenig Volumen oder höchstens 2 Angebote.')+(j.age!=null&&exch.length?' · '+T0('gemessen vor')+' '+Math.round(j.age/60)+' min':'');box.appendChild(ft)}
window.kdScanLoad=kdScanLoad;
