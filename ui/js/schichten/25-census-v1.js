/*CENSUS-V1*/
(function(){
const s=document.querySelector('section[data-tab=netz]');if(!s)return;
const $=id=>document.getElementById(id);
const tr=x=>(window.tr?window.tr(x):x);
const V={"on": "Kennzahlen für andere Nodes bereitstellen", "run": "Netz jetzt auswerten", "running": "Auswertung läuft … (das kann ein paar Minuten dauern)", "none": "Noch keine Auswertung.", "nodes": "Nodes", "streams": "Streams", "stored": "belegt", "median": "Median je Node", "cov": "Abdeckung der 4096 Bereiche:", "z": "ohne Node", "o": "1 Node", "tw": "2 Nodes", "th": "3 oder mehr", "top": "Die schwersten Nodes", "age": "vor", "h": "Std.", "saved": "gespeichert", "err": "Fehler", "nr": "nicht erreichbar", "me": "Dein Node", "mecov": "Bereiche mit mindestens einem Stream", "mefull": "vollständige Streams", "mecap": "Jedes Kästchen ist ein Bereich (000 bis fff), von links oben nach rechts unten. Je dunkler, desto mehr Streams.", "share": "Anteil am Gesamtbestand (geschätzt)", "sharecap": "Gerechnet gegen etwa 9,4 PB, die Hochrechnung aus unserer Messung vom 28. November (43,3 Millionen Streams). Eine volle Kopie von allem wären 100 %.", "det": "Einzelne Fächer anzeigen", "fullest": "Deine vollsten Fächer", "of": "von ca.", "look": "Fach nachsehen (000 bis fff)", "bad": "Bitte drei Zeichen von 0 bis f", "info": "Erklärung", "i0": "Was ist das?", "i1": "Das Netz hält LBRY-Inhalte verteilt auf vielen Nodes. Damit man sieht, wie viel wo liegt und was fehlt, werden alle Streams nach ihrem Hash in 4096 Fächer (000 bis fff) einsortiert. Jedes Fach enthält etwa gleich viele Streams, rund 10.580.", "i2": "Anteil am Gesamtbestand: deine belegten Bytes gegen etwa 9,4 PB (geschätzt, nicht gemessen). 100 % wäre eine Kopie von allem.", "i3": "Belegt: der Platz, den dein Node jetzt nutzt.", "i4": "Vollständige Streams: Streams, bei denen alle Teile da sind. Nur diese zählen für die Karte.", "i5": "Fächer mit mindestens einem Stream: in wie vielen der 4096 Fächer du etwas hältst. Das zeigt die Streuung, nicht, wie viel vom Inhalt du abdeckst.", "i6": "Karte und Fach-Abfrage: ein Kästchen je Fach, dunkler heißt mehr Streams von dir. Die Prozentzahl je Fach zählt Streams, nicht Bytes.", "i7": "Netz jetzt auswerten: fragt die anderen Nodes, die mitmachen, nach ihren Kennzahlen und zählt zusammen. So sieht man, welche Fächer niemand oder nur ein Node hält.", "i8": "Weitergegeben werden nur Zahlen (Streams, Blobs, Bytes, Limit, Laufzeit, Version) und die Karte. Keine Hashes, Titel, Namen oder Dateien. Deine IP ist im DHT ohnehin sichtbar. Mit dem Schalter unten machst du nicht mehr mit.", "i9": "Alle Angaben sind selbst gemeldet und nicht geprüft.", "when": "Stand:"};
const c=document.createElement('div');c.className='card';c.id='cz_card';c.dataset.ngc='cz';
c.innerHTML="<h2 style=\"display:flex;justify-content:space-between;align-items:center;gap:8px\"><span>Netz-Gewicht der Nodes</span><button type=\"button\" id=\"cz_i\" aria-label=\"Erklärung\" title=\"Erklärung\" style=\"min-width:34px;padding:2px 10px;border-radius:50%\">i</button></h2><div id=\"cz_info\" class=\"sm\" hidden style=\"margin-top:8px;padding:10px;border-radius:8px;background:rgba(128,128,128,.12)\"><b>Was ist das?</b><div style=\"margin-top:6px\">Das Netz hält LBRY-Inhalte verteilt auf vielen Nodes. Damit man sieht, wie viel wo liegt und was fehlt, werden alle Streams nach ihrem Hash in 4096 Fächer (000 bis fff) einsortiert. Jedes Fach enthält etwa gleich viele Streams, rund 10.580.</div><ul style=\"margin:6px 0 0 18px;padding:0\"><li style=\"margin-top:4px\">Anteil am Gesamtbestand: deine belegten Bytes gegen etwa 9,4 PB (geschätzt, nicht gemessen). 100 % wäre eine Kopie von allem.</li><li style=\"margin-top:4px\">Belegt: der Platz, den dein Node jetzt nutzt.</li><li style=\"margin-top:4px\">Vollständige Streams: Streams, bei denen alle Teile da sind. Nur diese zählen für die Karte.</li><li style=\"margin-top:4px\">Fächer mit mindestens einem Stream: in wie vielen der 4096 Fächer du etwas hältst. Das zeigt die Streuung, nicht, wie viel vom Inhalt du abdeckst.</li><li style=\"margin-top:4px\">Karte und Fach-Abfrage: ein Kästchen je Fach, dunkler heißt mehr Streams von dir. Die Prozentzahl je Fach zählt Streams, nicht Bytes.</li><li style=\"margin-top:4px\">Netz jetzt auswerten: fragt die anderen Nodes, die mitmachen, nach ihren Kennzahlen und zählt zusammen. So sieht man, welche Fächer niemand oder nur ein Node hält.</li></ul><div style=\"margin-top:6px\">Weitergegeben werden nur Zahlen (Streams, Blobs, Bytes, Limit, Laufzeit, Version) und die Karte. Keine Hashes, Titel, Namen oder Dateien. Deine IP ist im DHT ohnehin sichtbar. Mit dem Schalter unten machst du nicht mehr mit.</div><div class=\"mut\" style=\"margin-top:6px\">Alle Angaben sind selbst gemeldet und nicht geprüft.</div></div><div class=\"sm mut\" style=\"margin-top:6px\">Dein Node meldet zweimal am Tag (00:00 und 12:00 UTC) im DHT, dass er mitmacht, und gibt auf Anfrage Kennzahlen heraus: Zahl der Streams und Blobs, belegte Bytes, Limit, Laufzeit und eine Karte, wie viele Streams er in jedem von 4096 Bereichen vollständig hält. Titel, Namen oder Dateien werden nicht genannt. Jeder Node, der den Zensus kann, darf diese Angaben abrufen. Programme, die ihn nicht kennen, sehen davon nichts.</div><h3 style=\"margin:14px 0 4px\">Dein Node</h3><div id=\"cz_me\" class=\"sm\"></div><label class=\"sm\" style=\"display:flex;gap:8px;align-items:center;margin-top:10px\"><input type=\"checkbox\" id=\"cz_on\"><span>Kennzahlen für andere Nodes bereitstellen</span><span class=\"sm mut\" id=\"cz_sm\"></span></label><div class=\"inl\" style=\"margin-top:10px\"><button type=\"button\" id=\"cz_run\">Netz jetzt auswerten</button><span class=\"sm mut\" id=\"cz_msg\" style=\"align-self:center\"></span></div><div id=\"cz_res\" class=\"sm\" style=\"margin-top:10px\"></div>";
s.appendChild(c);
const F=n=>(typeof fmt==='function')?fmt(n):String(n);
function el(tag,cls,text,css){const e=document.createElement(tag);if(cls)e.className=cls;if(text!==undefined)e.textContent=text;if(css)e.style.cssText=css;return e}
function row(box,a,b){const d=el('div',null,undefined,'display:flex;gap:8px;justify-content:space-between;padding:3px 0');d.appendChild(el('span','mut',a));d.appendChild(el('span',null,b));box.appendChild(d)}
$('cz_i').onclick=()=>{const b=$('cz_info');b.hidden=!b.hidden};
let timer=null;
async function loadMe(){try{const j=await (await fetch('/api/census/me')).json();if(!j||!j.ok)return;const b=$('cz_me');b.textContent='';
 const PB94=9.4e15,PER=43342368/4096;
 const pc=(j.bytes/PB94*100);
 const g=el('div');row(g,V.share,'≈ '+(pc<0.01?pc.toFixed(4):pc.toFixed(2))+' %');row(g,V.stored,F(j.bytes));row(g,V.mefull,String(j.complete));row(g,V.mecov,j.held+' / '+j.total+' ('+(j.held*100/j.total).toFixed(1)+' %)');b.appendChild(g);
 b.appendChild(el('div','sm mut',V.sharecap,'margin-top:4px'));
 const hx=j.cover||'';const cnt=i=>parseInt(hx.substr(i*2,2),16)||0;
 const d=el('details',null,undefined,'margin-top:8px');d.appendChild(el('summary',null,V.det,'cursor:pointer'));
 const mx=Math.max(1,j.max||1);
 const cv=el('canvas',null,undefined,'width:100%;max-width:320px;aspect-ratio:1;image-rendering:pixelated;margin-top:6px;border-radius:6px');cv.width=64;cv.height=64;const x=cv.getContext('2d');
 for(let i=0;i<4096;i++){const n=cnt(i);x.fillStyle=n?'rgba(16,140,90,'+(0.25+0.75*Math.min(1,n/Math.min(mx,6)))+')':'rgba(128,128,128,0.15)';x.fillRect(i%64,Math.floor(i/64),1,1)}
 d.appendChild(cv);d.appendChild(el('div','sm mut',V.mecap,'margin:4px 0'));
 const fa=(i,n)=>{const p=n*100/PER;return i.toString(16).padStart(3,'0')+': '+n+' '+V.of+' '+Math.round(PER)+' ('+(p<0.1?p.toFixed(3):p.toFixed(2))+' %)'};
 const idx=[];for(let i=0;i<4096;i++)if(cnt(i))idx.push(i);idx.sort((a,c)=>cnt(c)-cnt(a)||a-c);
 if(idx.length){d.appendChild(el('div',null,V.fullest,'margin-top:6px;font-weight:600'));idx.slice(0,15).forEach(i=>d.appendChild(el('div','mut',fa(i,cnt(i)),'padding:2px 0')))}
 const inp=el('input');inp.type='text';inp.maxLength=3;inp.placeholder=V.look;inp.style.cssText='margin-top:8px;width:100%;max-width:320px';const out=el('div',null,undefined,'margin-top:4px');
 inp.oninput=()=>{const v=inp.value.trim().toLowerCase();out.textContent='';if(!v)return;if(!/^[0-9a-f]{3}$/.test(v)){out.textContent=V.bad;return}const i=parseInt(v,16);out.textContent=fa(i,cnt(i));cv.style.outline='';};
 d.appendChild(inp);d.appendChild(out);b.appendChild(d)}catch(e){}}
function paint(j){const b=$('cz_res');b.textContent='';
 $('cz_run').disabled=!!j.running;
 let msg='';if(j.running){const en=(typeof LANG!=='undefined'&&LANG==='en');msg=V.running;
  if(j.phase===1)msg=en?'Searching the network for nodes …':'Suche Nodes im Netz …';
  else if(j.phase===2&&j.total)msg=en?('Asked '+j.done+' of '+j.total+' addresses, '+j.got+' reports received (max. about 2.5 min)'):('Abgefragt: '+j.done+' von '+j.total+' Adressen, '+j.got+' Berichte erhalten (höchstens etwa 2,5 Min.)')}
 $('cz_msg').textContent=msg;
 if(j.none||!j.nodes&&j.nodes!==0){if(!j.running)b.appendChild(el('div','mut',V.none));return}
 const when=el('div','mut',undefined,'margin-bottom:6px');when.appendChild(el('span',null,V.when));when.appendChild(el('span',null,' '+new Date(j.at*1000).toLocaleString()));b.appendChild(when);
 const g=el('div');
 row(g,V.nodes,String(j.nodes));row(g,V.streams,String(j.streams));row(g,V.stored,F(j.bytes));row(g,V.median,F(j.median_bytes));b.appendChild(g);
 const sh=j.shards||{};const h=el('div',null,undefined,'margin-top:8px');h.appendChild(el('div','mut',V.cov));
 row(h,V.z,String(sh.zero));row(h,V.o,String(sh.one));row(h,V.tw,String(sh.two));row(h,V.th,String(sh.three_plus));b.appendChild(h);
 const l=(j.list||[]).slice(0,10);if(l.length){const t=el('div',null,undefined,'margin-top:8px');t.appendChild(el('div','mut',V.top));
  l.forEach(x=>{const r=el('div',null,undefined,'display:flex;gap:8px;justify-content:space-between;padding:3px 0');
   r.appendChild(el('span','mut',x.addr+'  '+x.ver));r.appendChild(el('span',null,F(x.bytes)+' · '+x.streams));t.appendChild(r)});b.appendChild(t)}}
async function load(){try{const j=await (await fetch('/api/census')).json();paint(j);clearTimeout(timer);if(j.running)timer=setTimeout(load,2000)}catch(e){}}
async function loadSet(){try{const j=await (await fetch('/api/settings')).json();if(!j||!j.ok)return;const x=(j.settings||[]).find(y=>y.key==='census_public');if(!x)return;const v=(x.value!==''&&x.value!=null)?x.value:x.default;$('cz_on').checked=String(v)!=='0'}catch(e){}}
{const l=$('cz_on').closest('label')||$('cz_on').parentNode;if(l)l.classList.add('noph')}
$('cz_on').onchange=async()=>{const m=$('cz_sm');m.textContent='…';
 try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({census_public:$('cz_on').checked?'1':'0'})})).json();
  m.textContent=j.ok?V.saved:(j.error||V.err);if(j.ok)setTimeout(()=>{m.textContent=''},2500);else $('cz_on').checked=!$('cz_on').checked}
 catch(e){m.textContent=V.nr;$('cz_on').checked=!$('cz_on').checked}};
$('cz_run').onclick=async()=>{$('cz_run').disabled=true;$('cz_msg').textContent=V.running;
 try{const j=await (await fetch('/api/census/run',{method:'POST'})).json();if(!j.ok){$('cz_msg').textContent=j.error||V.err;$('cz_run').disabled=false;return}}catch(e){$('cz_msg').textContent=V.nr;$('cz_run').disabled=false;return}
 clearTimeout(timer);timer=setTimeout(load,3000)};
const st=window.showTab;
if(typeof st==='function'){window.showTab=function(n){const r=st.apply(this,arguments);if(n==='netz'){loadSet();load();loadMe()}return r}}
loadSet();load();loadMe();
})();
