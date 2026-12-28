/*Creator, Sichern, Odysee: den eigenen Kanal auf diesem Node behalten. Das Sichern selbst steht in 67b-sichern.js*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=$('ntb_cr');if(!s||!bar||!window.crSet)return;
const T=T0,DOCS='https://github.com/donpacko-source/lbry-oxide/blob/main/docs/';
const c=el('div','card');c.id='rt_card';c.dataset.cpc='rt';c.appendChild(el('h2',null,'Odysee'));
c.appendChild(el('div','rtp',T('Sichere deinen Kanal auf diesem Node. Dann bleiben deine Videos im LBRY-Netz, auch wenn Odysee sie einmal nicht mehr anbietet. Ein Schlüssel ist dafür nicht nötig.')));
const f=el('form','rtf'),i=el('input'),go=el('button',null,T('Suchen')),hit=el('div'),own=el('div');
i.type='text';i.placeholder=T('@Kanal oder Link von Odysee');i.setAttribute('aria-label',i.placeholder);i.autocomplete='off';i.spellcheck=false;i.enterKeyHint='search';f.append(i,go);c.append(f,hit,own);
/*Zeilen zum Aufklappen*/
const more=(t,text,label,fn)=>{const d=el('details','srd srb'),u=el('summary');u.appendChild(el('span',null,T(t)));d.append(u,el('div','sm mut',T(text)));if(label){const b=el('button','alt',T(label)),l=el('div','inl');b.type='button';b.onclick=fn;l.appendChild(b);d.appendChild(l)}c.appendChild(d)};
const box=el('div');box.style.height='18px';c.appendChild(box);
more('Kommen andere zu mir durch?','Andere Nodes mit LBRY Oxide holen deine Videos direkt bei dir ab, meist auch ohne offenen Port am Router. Ältere LBRY-Apps erreichen dich über einen offenen Port oder eine Brücke. Unter „Netzwerk“ siehst du, was bei dir gerade geht.','Zum Netzwerk',()=>{showTab('netz');window.scrollTo(0,0)});
more('Welches Gerät eignet sich?','Eines, das immer läuft: ein NAS, ein Raspberry Pi oder ein PC mit großer Platte. Ein durchschnittliches Video belegt etwa 216 MB, auf 1 TB passen rund 4.600.','Anleitung für NAS und Raspberry Pi',()=>window.open(DOCS+(LANG==='de'?'DOCKER.de.md':'DOCKER.md'),'_blank','noopener'));
more('Unter dem Kanal weiter veröffentlichen','Dafür brauchst du den Schlüssel des Kanals, und Odysee bietet keinen Export dafür an. Hast du den Kanal auch in LBRY Desktop, übernimmst du dort die Wallet-Datei. Ob ein Konto von Odysee sich in LBRY Desktop laden lässt, ist nicht sicher.','Datei oder Schlüssel einlesen',()=>{showTab('wallet');setTimeout(()=>window.keyFileOpen&&window.keyFileOpen(),300)});
s.appendChild(c);
const b=el('button','fc',T('Inhalte von Odysee sichern'));b.type='button';b.dataset.k='rt';b.onclick=()=>window.crSet('rt');bar.appendChild(b);
/*Ein Kanal: schon gesichert (mit Stand) oder mit Knopf zum Sichern*/
let found=null,mine=[],size={},timer=0;
function row(x){if(pnChans.has(x.id)&&pnInfo[x.id])return pnChanRow(pnInfo[x.id],Math.floor(Date.now()/1000));
 const d=el('div','pnrow'),t=el('div','pntx'),n=el('div','tt',x.name),z=size[x.id],p=z&&(z.cnt?z:z.part);n.translate=false;d.appendChild(avatar(x.name,'av',x.id));
 t.append(n,el('div','pnsub',p&&p.cnt?(z.cnt?'':'≥ ')+nf(p.cnt)+' '+T(p.cnt===1?'Eintrag':'Einträge')+' · '+fmt(p.bytes):T('wird gezählt …')));
 const k=el('button',null,T('Kanal sichern'));k.type='button';k.onclick=e=>{e.stopPropagation();pnChan(x.id,x.name,()=>load())};d.append(t,k);
 d.onclick=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(x.id,0,x.name)};d.classList.add('rtr');return d}
function paint(){hit.textContent='';own.textContent='';if(found)hit.appendChild(row(found));
 if(mine.length){own.appendChild(el('div','rth',T(mine.length===1?'Dein Kanal':'Deine Kanäle')));mine.forEach(x=>own.appendChild(row(x)))}
 if(pnChans.size){const a=el('button','alt',T('Alles Gesicherte ansehen'));a.type='button';a.style.marginTop='10px';a.onclick=()=>{showTab('videos');libSetTab('pn');window.scrollTo(0,0)};own.appendChild(a)}}
async function load(){clearTimeout(timer);if(document.hidden||s.hidden||s.dataset.cp!=='rt')return;
 try{const j=await (await fetch('/api/channel/list')).json();mine=(j.ok&&j.channels||[]).filter(x=>x.claim_id).map(x=>({id:x.claim_id,name:cleanName(x.name)||x.name}))}catch(e){}
 await pnChanLoad(0);const ids=[...mine,...(found?[found]:[])].map(x=>x.id);
 if(ids.length)try{size=(await (await fetch('/api/chansize?ids='+ids.join(',')+'&want=1')).json()).sizes||{}}catch(e){}
 if(!found||hit.firstChild||!busy)paint();timer=setTimeout(load,ids.some(x=>!(size[x]&&size[x].cnt))?4000:20000)}
let busy=false;
f.onsubmit=async e=>{e.preventDefault();let v=i.value.trim();if(!v||busy)return;if(!/^(@|https?:|lbry:)/.test(v))v='@'+v;/*Link zu einem Video: der Kanal davor genügt*/v=v.replace(/^((?:https?:\/\/(?:www\.)?odysee\.com\/|lbry:\/\/)?@[^\/?]+).*$/,'$1');busy=true;go.disabled=true;found=null;hit.textContent='';hit.appendChild(el('div','sm mut rtm',T('wird gesucht …')));let m='';
 try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent(v))).json(),x=j.ok&&(j.items||[])[0];if(!j.ok)m=j.error||'Fehler';else if(!x)m='Diesen Kanal gibt es nicht.';
  else if(x.kind==='channel')found={id:x.claim_id,name:cleanName(x.name)||x.name};else if(x.channel_id)found={id:x.channel_id,name:cleanName((/@[^#:\/]+/.exec(x.url||'')||[''])[0])||x.channel_id.slice(0,8)};else m='Das gehört zu keinem Kanal.'}catch(x){m='Der Node antwortet nicht.'}
 busy=false;go.disabled=false;if(found){paint();load()}else{hit.textContent='';hit.appendChild(el('div','sm rtm',T(m)))}};
const cs=window.crSet;
window.crSet=function(k){const r=cs.apply(this,arguments);if(k==='rt'){paint();load()}return r};
document.addEventListener('visibilitychange',load);
})();
