/*CREATOR-V10*/
(function(){
const s=document.querySelector('section[data-tab=upload]');if(!s)return;
const $=id=>document.getElementById(id);
const V={"part": "Größe eines Teils in GB (1 bis 20)", "max": "Größte Datei in GB (1 bis 5000)", "save": "Speichern", "saving": "speichere …", "saved": "gespeichert", "err": "Fehler", "nr": "nicht erreichbar", "space": "Du brauchst Platz für die Datei und noch einmal so viel für die vorbereiteten Teile.", "badn": "Bitte ganze Zahlen eingeben.", "pjob": "Teile: jeder Teil ist ein eigener Stream (Endungen .001, .002 …). Veröffentliche alle und fasse sie danach unter „Playlists“ zusammen."};
const c=document.createElement('div');c.className='card';c.id='gf_card';c.dataset.cpc='up';
c.innerHTML="<h2>Große Dateien</h2><div class=\"sm mut\" style=\"margin-top:6px\">Ein LBRY-Stream fasst höchstens etwa 21 GB. Größere Dateien teilt der Node beim Vorbereiten in gleich große Teile mit den Endungen .001, .002 und so weiter. Jeder Teil ist ein eigener Stream, den man einzeln laden und seeden kann. Die Teile fasst du danach unter „Playlists“ zusammen.</div><div class=\"sm mut\" style=\"margin:10px 0 4px\">Größe eines Teils in GB (1 bis 20)</div><input id=\"gf_part\" type=\"text\" class=\"pf\" style=\"width:100%\" inputmode=\"numeric\"><div class=\"sm mut\" style=\"margin:10px 0 4px\">Größte Datei in GB (1 bis 5000)</div><input id=\"gf_max\" type=\"text\" class=\"pf\" style=\"width:100%\" inputmode=\"numeric\"><div class=\"sm mut\" style=\"margin-top:8px\">Du brauchst Platz für die Datei und noch einmal so viel für die vorbereiteten Teile.</div><div class=\"inl\" style=\"margin-top:10px\"><button type=\"button\" id=\"gf_go\">Speichern</button><span class=\"sm mut\" id=\"gf_msg\" style=\"align-self:center\"></span></div>";
const ups=s.querySelectorAll('[data-cpc=up]'),first=ups[ups.length-1];/*ans Ende: die Dateiliste ist wichtiger*/if(first&&first.nextSibling)s.insertBefore(c,first.nextSibling);else s.appendChild(c);
async function load(){try{const j=await (await fetch('/api/settings')).json();if(!j||!j.ok)return;
 const g=k=>{const x=(j.settings||[]).find(y=>y.key===k);if(!x)return '';return (x.value!==''&&x.value!=null)?x.value:x.default};
 $('gf_part').value=g('upload_part_gb')||'20';$('gf_max').value=g('upload_max_gb')||'200'}catch(e){}}
$('gf_go').onclick=async()=>{const m=$('gf_msg'),p=$('gf_part').value.trim(),x=$('gf_max').value.trim();
 if(!/^\d+$/.test(p)||!/^\d+$/.test(x)){m.textContent=V.badn;return}
 m.textContent=V.saving;$('gf_go').disabled=true;
 try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({upload_part_gb:p,upload_max_gb:x})})).json();
  m.textContent=j.ok?V.saved:(j.error||V.err);if(j.ok)setTimeout(()=>{if(m.textContent===V.saved||m.textContent==='saved')m.textContent=''},3000)}
 catch(e){m.textContent=V.nr}finally{$('gf_go').disabled=false}};
load();
window.__gfPjob=V.pjob;
})();
