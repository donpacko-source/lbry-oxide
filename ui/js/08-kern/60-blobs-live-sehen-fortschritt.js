/* ---- Blobs: live sehen, Fortschritt je Stream, Fehler ---- */
var blTitleAt=0,blTab='live',blTimer=null,blBusy=false,blStreams=[],blMaps={},blTitle={},blLast=0,blKind={timeout:'Zeitüberschreitung',hash:'Hash passt nicht',missing:'Peer hat ihn nicht',busy:'Peer abgewiesen oder voll',other:'Fehler'};
function blAgo(t,now){const d=Math.max(0,(now||Math.floor(Date.now()/1000))-t);return d<5?'jetzt':d<60?'vor '+d+' s':d<3600?'vor '+Math.round(d/60)+' min':'vor '+Math.round(d/3600)+' h'}
function blShort(h){return h&&h.length>12?h.slice(0,4)+'…'+h.slice(-4):(h||'')}
function blRow(dot,main,sub,right){const r=el('div','bl-row');r.appendChild(el('i','bl-dot '+dot));const m=el('div','bl-m');m.appendChild(el('b',null,main));m.appendChild(el('i',null,sub));r.appendChild(m);const t=el('div','bl-t');t.innerHTML=right;r.appendChild(t);return r}
function blName(sd){return blTitle[sd]||blShort(sd)||'Blob'}
function blTabSet(t){blTab=t;document.querySelectorAll('#bltabs .fc').forEach(b=>b.classList.toggle('on',b.dataset.b===t));
 $('bl-live').hidden=t!=='live';$('bl-streams').hidden=t!=='streams';$('bl-fail').hidden=t!=='fail';$('bl-index').hidden=t!=='index';if(t==='index'&&window.biLoad)window.biLoad();blTick(true)}
document.querySelectorAll('#bltabs .fc').forEach(b=>b.onclick=()=>blTabSet(b.dataset.b));
function blPaintLive(j){
 const s=$('blsum');s.textContent='';
 [[j.running.length,'laufen',''],[j.ok10,'ok (10 min)',''],[j.fail10,'fehlgeschlagen',j.fail10?'bad':''],[j.peers10,'Peers','']].forEach(x=>{const d=el('span');d.appendChild(el('b',x[2],String(x[0])));d.appendChild(document.createTextNode(x[1]));s.appendChild(d)});
 $('blfn').textContent=j.failed.length?String(j.failed.length):'';
 const L=$('blev');L.textContent='';
 if(!j.running.length&&!j.events.length){L.className='sm mut';L.textContent='Noch keine Abrufe seit dem Start.';return}
 L.className='';
 j.running.forEach(r=>L.appendChild(blRow('p',blName(r.sd)+(r.num>=0?' · Blob '+(r.num+1):''),r.peer+' · lädt …','läuft')));
 j.events.slice(0,40).forEach(e=>L.appendChild(blRow(e.ok?'':'f',blName(e.sd)+(e.num>=0?' · Blob '+(e.num+1):''),e.peer+(e.ok?'':' · '+(blKind[e.kind]||'Fehler')),(e.ok?fmt(e.bytes)+'<br>':'')+(e.ms>=1000?(e.ms/1000).toFixed(1)+' s':e.ms+' ms')+'<br>'+blAgo(e.at,j.now))))}
function blPaintFail(j){
 const L=$('blfl');L.textContent='';
 if(!j.failed.length){L.className='sm mut';L.textContent='Nichts fehlgeschlagen.';return}
 L.className='';
 j.failed.forEach(f=>L.appendChild(blRow('f',blName(f.sd)+(f.num>=0?' · Blob '+(f.num+1):''),f.peer+' · '+f.tries+(f.tries===1?' Versuch':' Versuche'),'<span style="color:#c9786f">'+esc(blKind[f.kind]||'Fehler')+'</span><br>'+blAgo(f.at,j.now))))}
var blView='bar';try{const v=localStorage.getItem('blview');if(v==='heat'||v==='ranges')blView=v}catch(e){}
function blRuns(map){const r=[];for(let i=0;i<map.length;){let j=i;while(j<map.length&&map[j]===map[i])j++;r.push([map[i],i,j-i]);i=j}return r}
function blRangeText(map,ch){const out=[];blRuns(map).forEach(r=>{if(r[0]===ch)out.push(r[2]===1?String(r[1]+1):(r[1]+1)+'–'+(r[1]+r[2]))});
 return out.length>8?out.slice(0,8).join(', ')+' … (+'+(out.length-8)+')':out.join(', ')}
function blBar(map){const b=el('div','bl-bar');blRuns(map).forEach(r=>{const i=el('i',r[0]==='1'?'ok':r[0]==='p'?'wa':r[0]==='f'?'ba':'');i.style.flexGrow=r[2];if(r[0]==='p'||r[0]==='f')i.style.minWidth='3px';b.appendChild(i)});return b}
function blHeat(map){const n=map.length,cells=Math.min(60,n),g=el('div','bl-heat');g.style.gridTemplateColumns='repeat('+cells+',1fr)';
 for(let c=0;c<cells;c++){const a=Math.floor(c*n/cells),z=Math.max(a+1,Math.floor((c+1)*n/cells));let ok=0,p=0,f=0;for(let k=a;k<z;k++){const ch=map[k];if(ch==='1')ok++;else if(ch==='p')p++;else if(ch==='f')f++}
  const x=el('i');if(f)x.style.background='#c9786f';else if(p)x.style.background='#b99a5b';else if(ok)x.style.background=ok===z-a?'#4f9e86':'color-mix(in srgb,#4f9e86 '+Math.round(100*ok/(z-a))+'%,var(--bd))';g.appendChild(x)}return g}
function blRanges(map){const d=el('div','bl-rng');
 [['1','Da',''],['p','Lädt','y'],['f','Fehlgeschlagen','r'],['0','Fehlt','']].forEach(x=>{const t=blRangeText(map,x[0]);if(!t)return;const l=el('div',x[2]);const b=el('b',null,x[1]+': ');l.appendChild(b);l.appendChild(document.createTextNode('Blob '+t));d.appendChild(l)});return d}
function blVwPaint(){document.querySelectorAll('#blvw button').forEach(b=>b.classList.toggle('on',b.dataset.v===blView))}
document.querySelectorAll('#blvw button').forEach(b=>b.onclick=()=>{blView=b.dataset.v;try{localStorage.setItem('blview',blView)}catch(e){}blVwPaint();blTick(true)});
function blOpen(x,map){const done=!map.includes('0')&&!map.includes('p')&&!map.includes('f');
 if(done){play(x.sd,x.title,'',x.size,false)}else{const pc=Math.round(100*[...map].filter(c=>c==='1').length/Math.max(1,map.length));rToast('<span class="x">Noch nicht fertig:</span> '+'<code style="font:inherit;background:none;padding:0;border:0">'+esc(x.title||'Video')+'</code> ist erst zu '+pc+' % da. Mit „Ansehen“ startet die laufende Wiedergabe.')}}
async function blPaintStreams(){
 let l;try{l=await (await fetch('/api/streams')).json()}catch(e){return}
 if(!Array.isArray(l))return;l.forEach(x=>{blTitle[x.sd]=x.title||blShort(x.sd)});
 l.sort((a,b)=>(a.complete-b.complete)||String(a.title).localeCompare(String(b.title)));blStreams=l;
 const box=$('blst');if(!l.length){box.className='sm mut';box.textContent='Noch keine Streams auf dem Node.';return}
 box.className='';
 const maps={};let fetched=0;
 for(const x of l){if(x.complete)continue;if(fetched>=6)break;fetched++;try{const j=await (await fetch('/api/blobmap?sd='+x.sd)).json();if(j.ok)maps[x.sd]=j.map}catch(e){}}
 if(blTab!=='streams')return;
 box.textContent='';blVwPaint();
 l.forEach(x=>{const map=x.complete?'1'.repeat(x.total):(maps[x.sd]||blMaps[x.sd]||'0'.repeat(x.total));blMaps[x.sd]=map;
  const n=Math.max(1,map.length),have=[...map].filter(ch=>ch==='1').length,run=[...map].filter(ch=>ch==='p').length,bad=[...map].filter(ch=>ch==='f').length,miss=n-have-run-bad;
  const c=el('div','bl-st');
  const t=el('div','t');t.title=x.complete?'Video ansehen':'Noch nicht vollständig';t.appendChild(document.createTextNode(x.title||blShort(x.sd)));t.appendChild(el('span',null,' · '+fmt(x.size)));
  const pc=el('em',null,x.complete?'✓':Math.floor(100*have/n)+' %');if(x.complete)pc.style.color='#4f9e86';t.appendChild(pc);t.onclick=()=>blOpen(x,map);c.appendChild(t);
  const v=blView==='heat'?blHeat(map):blView==='ranges'?null:blBar(map);
  if(blView==='ranges'){const m=blBar(map);m.classList.add('mini');c.appendChild(m)}else{v.onclick=()=>blOpen(x,map);c.appendChild(v)}
  if(blView==='ranges'&&!x.complete)c.appendChild(blRanges(map));
  const st=el('div','sm mut');st.textContent=x.complete?'vollständig · '+x.total+' Blobs':have+' von '+n+(run?' · '+run+' lädt':'')+(bad?' · '+bad+' fehlgeschlagen':'')+(blView==='heat'?' · ein Feld = '+Math.max(1,Math.round(n/Math.min(60,n)))+' Blobs':'');if(x.complete)st.style.color='#4f9e86';c.appendChild(st);
  const a=el('div');a.style.marginTop='4px';
  if(!x.complete){const b=el('button','bl-lnk','Fehlende nachladen');b.onclick=async()=>{b.textContent='gestartet …';try{await fetch('/api/get/'+x.sd+'?watch=1',{method:'POST'})}catch(e){}setTimeout(()=>blTick(true),1500)};a.appendChild(b)}
  if(x.have>0){const b=el('button','bl-lnk g',x.complete?'Abspielen':'Ansehen');b.onclick=()=>play(x.sd,x.title,'',x.size,!x.complete);a.appendChild(b)}
  c.appendChild(a);box.appendChild(c)})}
async function blTick(force){
 if(blBusy||tabNow!=='blobs'||document.hidden)return;
 if(!force&&Date.now()-blLast<(blTab==='streams'?6000:3000))return;
 blBusy=true;blLast=Date.now();
 try{const j=await (await fetch('/api/blobs')).json();if(j&&j.ok){if(blTab!=='streams'&&Date.now()-blTitleAt>30000){blTitleAt=Date.now();try{const l=await (await fetch('/api/streams')).json();if(Array.isArray(l))l.forEach(x=>{blTitle[x.sd]=x.title||blShort(x.sd)})}catch(e){}}
  blPaintLive(j);blPaintFail(j);if(blTab==='streams')await blPaintStreams()}}catch(e){}
 blBusy=false}
$('blretry').onclick=async()=>{$('blmsg').textContent='…';try{const j=await (await fetch('/api/blobs/retry',{method:'POST'})).json();$('blmsg').textContent=j.started?j.started+' Download'+(j.started>1?'s':'')+' gestartet':'nichts zu starten'}catch(e){$('blmsg').textContent='nicht erreichbar'}setTimeout(()=>blTick(true),1500)};
$('blclear').onclick=async()=>{try{await fetch('/api/blobs/clear',{method:'POST'})}catch(e){}blTick(true)};
function blStart(){clearInterval(blTimer);blTimer=setInterval(()=>{if(tabNow!=='blobs'){clearInterval(blTimer);blTimer=null;return}blTick(false)},1500);blTick(true)}
