/* ---- Kanalprofil: lesen (Banner, Beschreibung, Website) und ändern ---- */
const CPF={};
function chanProfile(id,name){const c=CPF[id];if(c&&Date.now()-c.t<180000)return c.p;
 const p=(async()=>{try{const r=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://@'+cleanName(name)+'#'+id))).json();return (r.items||[]).find(x=>x.kind==='channel'&&x.claim_id===id)||null}catch(e){return null}})();
 CPF[id]={t:Date.now(),p:p};return p}
function paintBanner(b,url){const s=thumbSrc(url);if(!s)return;const i=new Image();i.onload=()=>{b.style.backgroundImage='url("'+s+'")';b.classList.add('has')};i.src=s}
function profInfo(box,p){if(!p)return;
 if(p.description){const d=el('div','mdesc');mdLines(p.description,d);box.appendChild(d)}
 if(/^https?:\/\//i.test(p.website||'')){const a=el('a','mweb',p.website.replace(/^https?:\/\//i,'').replace(/\/$/,''));a.href=p.website;a.target='_blank';a.rel='noopener noreferrer nofollow';box.appendChild(a)}}
/* Bild mittig auf Seitenverhältnis zuschneiden, verkleinern, als JPEG zum Node hochladen. Ergibt die öffentliche Adresse. */
async function imgUpload(file,tw,th){
 let bm;try{bm=await createImageBitmap(file)}catch(e){throw new Error(T0('Das Bild lässt sich nicht lesen'))}
 const ar=tw/th,sar=bm.width/bm.height;let sw=bm.width,sh=bm.height,sx=0,sy=0;
 if(sar>ar){sw=Math.round(bm.height*ar);sx=Math.round((bm.width-sw)/2)}else{sh=Math.round(bm.width/ar);sy=Math.round((bm.height-sh)/2)}
 const k=Math.min(1,sw/tw),w=Math.round(tw*Math.max(k,.25)),h=Math.round(th*Math.max(k,.25));
 const cv=document.createElement('canvas');cv.width=w;cv.height=h;const cx=cv.getContext('2d');cx.fillStyle='#fff';cx.fillRect(0,0,w,h);cx.drawImage(bm,sx,sy,sw,sh,0,0,w,h);
 let blob=null;for(const q of [.88,.75,.6,.45]){blob=await new Promise(r=>cv.toBlob(r,'image/jpeg',q));if(blob&&blob.size<=1400000)break}
 if(!blob||blob.size>1400000)throw new Error(T0('Bild zu groß'));
 const j=await (await fetch('/api/thumbpub',{method:'POST',headers:{'Content-Type':'image/jpeg'},body:blob})).json();if(!j.ok)throw new Error(j.error||'Fehler');
 const b=await pubBase();if(!b.base)throw new Error(T0('Die öffentliche Adresse des Servers ist unbekannt. Trage die Bild-Adresse von Hand ein.'));
 return {url:b.base+j.path,preview:URL.createObjectURL(blob),https:b.https}}
function profilePanel(c){
 const w=el('div','pprof');const P={thumb:'',cover:'',quote:null};
 const msg=el('div','sm mut');msg.style.marginTop='8px';
 const mk=(t,ph,ml)=>{const i=el('input','pp-in');i.type='text';i.placeholder=T0(ph);i.maxLength=ml;i.autocomplete='off';i.setAttribute('aria-label',T0(t));return i};
 const ti=mk('Titel','Anzeigename des Kanals',200),web=mk('Website','Website (https://…)',300),mail=mk('E-Mail','E-Mail (optional, öffentlich sichtbar)',100),tags=mk('Tags','Tags, durch Komma getrennt (höchstens 5)',300);
 const de=el('textarea','pp-in');de.rows=4;de.maxLength=1500;de.placeholder=T0('Beschreibung');
 const mkImg=(label,cls,tw,th,key)=>{const row=el('div');const hd=el('div','sm');hd.style.marginTop='12px';hd.appendChild(el('b',null,T0(label)));row.appendChild(hd);
  const box=el('div',cls);const img=el('img');img.alt='';img.hidden=true;box.appendChild(img);
  const act=el('div');act.style.cssText='display:flex;gap:8px;flex-wrap:wrap;margin-top:8px';
  const pick=el('button','alt',T0('Bild wählen …'));pick.type='button';const del=el('button','alt',T0('Entfernen'));del.type='button';del.hidden=true;
  const fi=document.createElement('input');fi.type='file';fi.accept='image/jpeg,image/png,image/webp';fi.hidden=true;
  const show=u=>{if(u){const s=u.startsWith('blob:')?u:thumbSrc(u);if(s){img.src=s;img.hidden=false}else img.hidden=true;del.hidden=false}else{img.removeAttribute('src');img.hidden=true;del.hidden=true}};
  const dirty=()=>{P.quote=null;sum.style.display='none';pw.style.display='none';go.textContent=T0('Kosten prüfen')};
  pick.onclick=()=>fi.click();
  fi.onchange=async()=>{const f=fi.files&&fi.files[0];fi.value='';if(!f)return;msg.textContent=T0('lade hoch …');
   try{const r=await imgUpload(f,tw,th);P[key]=r.url;show(r.preview);dirty();msg.textContent=T0('Hochgeladen')+(r.https?'':' – '+T0('ohne HTTPS zeigen Odysee und andere Seiten das Bild eventuell nicht'))}catch(e){msg.textContent=(e&&e.message)||T0('Fehler')}};
  del.onclick=()=>{P[key]='';show('');dirty()};
  act.appendChild(pick);act.appendChild(del);row.appendChild(box);row.appendChild(act);row.appendChild(fi);return {row,show}};
 const A=mkImg('Profilbild','pp-av',400,400,'thumb'),B=mkImg('Banner','pp-ban',1600,500,'cover');
 const sum=el('div','sm');sum.style.cssText='line-height:1.6;margin-top:8px;display:none';
 const pw=el('input','pp-in');pw.type='password';pw.placeholder=T0('Passwort zur Bestätigung');pw.autocomplete='current-password';pw.style.display='none';
 const go=el('button',null,T0('Kosten prüfen'));go.type='button';
 const body=()=>({claim_id:c.claim_id,title:ti.value,description:de.value,thumb:P.thumb,cover:P.cover,website:web.value.trim(),email:mail.value.trim(),tags:tags.value});
 const post=async(path,o)=>(await fetch('/api/channel/edit/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)})).json();
 [ti,de,web,mail,tags].forEach(i=>i.addEventListener('input',()=>{P.quote=null;sum.style.display='none';pw.style.display='none';go.textContent=T0('Kosten prüfen')}));
 go.onclick=async()=>{go.disabled=true;
  try{
   if(!P.quote){msg.textContent=T0('prüfe …');const j=await post('preview',body());if(!j.ok){msg.textContent=j.error||'Fehler';return}
    P.quote={fee:j.fee};sum.textContent='';
    [[T0('Kanal'),j.name],[T0('Gebühr'),lbc(j.fee)+' ('+j.rate+' Dewies/Byte, '+j.fee_source+')'],[T0('Einsatz'),T0('bleibt unverändert')+' ('+lbcS(j.bid)+')']].forEach(x=>{const d=el('div');d.appendChild(el('span','mut',x[0]+': '));d.appendChild(document.createTextNode(x[1]));sum.appendChild(d)});
    sum.appendChild(el('div','mut',T0('Die Änderung ist nach der Bestätigung (ca. 5 Minuten) im Netz sichtbar.')));
    sum.style.display='';pw.style.display='';go.textContent=T0('Änderung senden');msg.textContent='';return}
   if(!pw.value){msg.textContent=T0('Bitte das Passwort eingeben');return}
   msg.textContent=T0('signiere und sende …');
   const j=await post('send',Object.assign(body(),{pw:pw.value,expect_fee:P.quote.fee}));pw.value='';
   if(!j.ok){msg.textContent=j.error||'Fehler';return}
   if(P.thumb){chCache[c.claim_id]=P.thumb;chSave()}delete CPF[c.claim_id];
   P.quote=null;sum.style.display='none';pw.style.display='none';go.textContent=T0('Kosten prüfen');
   msg.textContent=T0('Gesendet. Transaktion ')+j.txid.slice(0,12)+'… '+T0('Die Änderung erscheint nach der Bestätigung.')
  }catch(e){msg.textContent=T0('Unklar, ob gesendet (keine Antwort). Prüfe zuerst den Verlauf im Wallet, bevor du es nochmal versuchst.')}finally{go.disabled=false}};
 const info=el('div','sm mut');info.style.marginTop='8px';info.textContent=T0('Bilder werden auf deinem Node gespeichert und über deine öffentliche Adresse angezeigt. Ändern kostet nur die kleine Netzwerkgebühr, der Einsatz bleibt.');
 const ld=el('div','sm mut');ld.textContent=T0('lade …');
 w.appendChild(ld);
 [A.row,B.row,ti,de,web,mail,tags,sum,pw].forEach(x=>w.appendChild(x));
 const bar=el('div','inl');bar.style.marginTop='8px';bar.appendChild(go);w.appendChild(bar);w.appendChild(msg);w.appendChild(info);
 chanProfile(c.claim_id,c.name).then(p=>{ld.remove();if(!p)return;meText0(ti,p.title,ti.maxLength);meText0(de,p.description,1500);web.value=p.website||'';mail.value=p.email||'';tags.value=(p.tags||[]).join(', ');
  P.thumb=p.thumbnail||'';P.cover=p.cover||'';A.show(P.thumb);B.show(P.cover)});
 return w}
function followPanel(c){
 const w=el('div');const sel=el('select');sel.setAttribute('aria-label','Follower anzeigen');sel.style.cssText='padding:9px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg);max-width:100%';
 [['0','Aus (niemand sieht Follower)'],['1','Nur die Anzahl zeigen'],['2','Anzahl und Namen zeigen']].forEach(o=>{const op=el('option',null,o[1]);op.value=o[0];sel.appendChild(op)});
 const msg=el('div','sm mut');msg.style.marginTop='8px';const list=el('div','sm');list.style.marginTop='8px';
 const info=el('div','sm mut');info.style.marginTop='8px';info.textContent=T0('Follower werden nur von Nodes gemeldet, die das freiwillig tun. Odysee und die LBRY-Desktop-App melden nichts. Der Austausch zwischen den Nodes kommt in einem der nächsten Updates.');
 const paint=j=>{if(!j||!j.ok){msg.textContent=(j&&j.error)||T0('Fehler');return}
  sel.value=String(j.vis);list.textContent='';
  msg.textContent=j.vis===0?T0('Aus: die Anzeige ist abgeschaltet.'):(j.count+' '+T0('Follower'));
  (j.items||[]).forEach(f=>list.appendChild(el('div',null,f.name||f.id.slice(0,8))))};
 sel.onchange=async()=>{msg.textContent='…';try{paint(await (await fetch('/api/followers/vis',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({ch:c.claim_id,vis:parseInt(sel.value,10)})})).json())}catch(e){msg.textContent=T0('Fehler')}};
 (async()=>{try{paint(await (await fetch('/api/followers?ch='+encodeURIComponent(c.claim_id))).json())}catch(e){}})();
 w.appendChild(sel);w.appendChild(msg);w.appendChild(list);w.appendChild(info);return w}
/* Kanal verwalten (neuen Kanal anlegen): sitzt als Abschnitt in der Bearbeiten-Ansicht, ohne Kanal als eigene Karte */
const CHM=$('chmgr');
/* Gesamtgröße des eigenen Kanals: gleiche Quelle wie bei fremden Kanälen (der Node zählt im Hintergrund und merkt sich den Stand). */
async function ownSize(id,st,info,alive){
 const hdr=el('span'),row=el('div','sm mut');row.style.margin='4px 0 8px';st.appendChild(hdr);info.insertBefore(row,info.firstChild);
 const nf=v=>v.toLocaleString(LANG==='en'?'en':'de');
 for(let k=0;k<40&&alive();k++){
  let sv=null;try{const j=await (await fetch('/api/chansize?ids='+id+'&want=1')).json();sv=j&&j.ok&&j.sizes&&j.sizes[id]}catch(e){}
  if(sv&&(sv.upd||(sv.part&&sv.part.cnt))){const by=sv.upd?sv.bytes:sv.part.bytes,pre=sv.upd?(sv.approx?'≈ ':''):'≥ ';
   hdr.textContent=' · '+pre+chSzFmt(by);
   row.textContent=pre+chSzFmt(by)+' '+T0('aller Inhalte')+(sv.cnt?' · '+nf(sv.cnt)+' '+T0(chLabel(id)):'')+(sv.local?' · '+chSzFmt(sv.local)+' '+T0('auf deinem Node'):'')+(sv.counting?' · '+T0('aktualisiere …'):'');
   if(sv.upd&&!sv.counting)return}
  await new Promise(r=>setTimeout(r,k<3?2500:6000))}}
/*Nur neu zeichnen, wenn sich etwas geändert hat oder der Stand älter als drei Minuten ist. Sonst baute sich die Seite bei jedem Öffnen zweimal auf*/
let mySig='',myAt=0;
function mychSoft(){const s=JSON.stringify([(chans||[]).map(c=>[c.claim_id,c.name,c.bid]),mySel,LANG]);
 if(!GUEST&&tabNow!=='kanal'&&!$('mych').childElementCount){clearTimeout(mychSoft.t);mychSoft.t=setTimeout(()=>{if(!$('mych').childElementCount)mychSoft.now()},4000);return}
 if(s===mySig&&$('mych').childElementCount&&Date.now()-myAt<180000)return;mychSoft.now()}
mychSoft.now=()=>{mySig=JSON.stringify([(chans||[]).map(c=>[c.claim_id,c.name,c.bid]),mySel,LANG]);myAt=Date.now();mychPaint()};
async function mychPaint(){
 const box=$('mych');if(!box)return;const tok=++myTok;/*Das Formular zum Löschen gehört zu „Meine Inhalte“ und muss die Seite überleben*/['mcbox','mcdone'].forEach(i=>{const e=$(i);if(e&&box.contains(e))$('mycontent').appendChild(e)});box.textContent='';
 if(CHM&&!GUEST&&(!chans||!chans.length)){CHM.classList.add('card');const h=CHM.querySelector('h2');if(h)h.hidden=false;CHM.hidden=false;box.appendChild(CHM)}
 if(!chans||!chans.length)return;
 const c=chans.find(x=>x.claim_id===mySel)||chans[0];
 let msec=null;
 const card=el('div','card mc');const ban=el('div','mban');card.appendChild(ban);
 const hd=el('div','mhd');hd.appendChild(avatar(c.name,'av',c.claim_id));
 hd.appendChild(el('div','mnm',cleanName(c.name)||c.name));hd.appendChild(el('div','sub','lbry://'+c.name));
 const st=el('div','mst');const sb=el('span',null,c.bid?'Einsatz '+lbcS(c.bid):'');if(c.bid)st.appendChild(sb);const sv=el('span');st.appendChild(sv);
 if(!GUEST){const pb=el('button','alt mpen',myEdit?'← Zur Ansicht':'✎ Bearbeiten');pb.type='button';pb.setAttribute('aria-label',T0('Kanal bearbeiten'));pb.onclick=()=>{myEdit=!myEdit;card.classList.toggle('edit',myEdit);card.querySelectorAll('.cfg.open').forEach(x=>x.classList.remove('open'));pb.textContent=myEdit?T0('← Zur Ansicht'):T0('✎ Bearbeiten');window.scrollTo(0,0)};hd.appendChild(pb)}
 card.classList.toggle('edit',myEdit&&!GUEST);
 card.appendChild(hd);
 chanProfile(c.claim_id,c.name).then(p=>{if(tok!==myTok||!p)return;paintBanner(ban,p.cover);profInfo(isec,p)});
 if(chans.length>1){const w=el('div','msw');chans.forEach(x=>{const b=el('button','fc'+(x.claim_id===c.claim_id?' on':''),x.name);b.type='button';b.onclick=()=>{mySel=x.claim_id;try{localStorage.setItem('mych',mySel)}catch(e){}mychPaint()};w.appendChild(b)});card.appendChild(w)}
 if(!GUEST){const mm=el('div','mmenu ed');card.appendChild(mm);
  const IC={up:'<path d="M12 16V4"/><path d="M7 9l5-5 5 5"/><path d="M4 16v3a1 1 0 001 1h14a1 1 0 001-1v-3"/>',pen:'<path d="M4 20h4L19 9l-4-4L4 16z"/><path d="M13.5 6.5l4 4"/>',yt:'<rect x="3" y="6" width="18" height="12" rx="4"/><path d="M10 9.5v5l4.5-2.5z"/>',list:'<path d="M4 6h16M4 12h16M4 18h10"/>',pl:'<rect x="3" y="5" width="14" height="10" rx="2"/><path d="M7 19h14"/>',gear:'<circle cx="12" cy="12" r="3"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1"/>',msg:'<path d="M4 5h16v11H9l-5 4z"/>',coin:'<circle cx="12" cy="12" r="8"/><path d="M12 8v8M9.5 10.5c0-1 1-1.5 2.5-1.5s2.5.6 2.5 1.6-1 1.4-2.5 1.4-2.5.5-2.5 1.5 1 1.6 2.5 1.6 2.5-.6 2.5-1.6"/>',del:'<path d="M5 7h14M9 7V4h6v3M7 7l1 13h8l1-13"/>',star:'<path d="M12 4l2.5 5 5.5.8-4 3.9.9 5.5-4.9-2.6-4.9 2.6.9-5.5-4-3.9 5.5-.8z"/>'};
  const grp=t=>mm.appendChild(el('div','mgh',t));
  const row=(ic,t,sub,fn)=>{const r=el('div','mm'+(fn?'':' soon'));r.innerHTML='<span class="ic"><svg viewBox="0 0 24 24">'+IC[ic]+'</svg></span>';
   const b=el('div');b.style.cssText='flex:1;min-width:0';b.appendChild(el('div','mt',t));if(sub)b.appendChild(el('small',null,sub));r.appendChild(b);
   r.appendChild(el('span','chev',fn?'›':'bald'));if(fn){r.tabIndex=0;r.setAttribute('role','button');r.onclick=fn;r.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();fn()}}}mm.appendChild(r)};
  const jump=e=>()=>{const t=e();if(t)t.scrollIntoView({behavior:'smooth',block:'start'})};
  const cfg=e=>()=>{const t=e();if(!t)return;const was=t.classList.contains('open');card.querySelectorAll('.cfg.open').forEach(x=>x.classList.remove('open'));if(!was){t.classList.add('open');t.scrollIntoView({behavior:'smooth',block:'start'})}};
  grp('Erstellen');
  row('up','Video hochladen','Datei wählen, Kosten vorher sehen',()=>{crUp();window.scrollTo(0,0)});
  row('pen','Beitrag schreiben','Text mit Titel veröffentlichen',()=>{if(openPost)openPost()});
  row('yt','YouTube-Videos holen','Aus deinem Google-Export übernehmen',()=>{crSet('yt');showTab('upload');window.scrollTo(0,0)});
  grp('Verwalten');
  row('list','Meine Inhalte','Ändern und löschen',()=>{crSet('pub');showTab('upload');window.scrollTo(0,0)});
  row('pl','Listen','Später ansehen und Playlists',()=>lsOpen());
  row('gear','Kanal bearbeiten','Bild, Banner, Links, Einsatz',cfg(()=>pfs));
  row('up','Kanal verwalten','Kanäle suchen, importieren oder neu anlegen',cfg(()=>msec));
  row('del','Kanal löschen','Einsatz zurückholen, der Kanal verschwindet',cfg(()=>{if(!dsec.classList.contains('open'))delAsk();return dsec}));
  grp('Community & Auswertung');
  row('msg','Kommentare','Neueste Kommentare ansehen',cfg(()=>cs));
  row('star','Reposts','Empfehlungen auf deinem Kanal',jump(()=>rs));
  row('msg','Follower','Anzeige ein- oder ausschalten',cfg(()=>fs));
  row('coin','Einnahmen & Statistik','Tips, Abrufe, Seeder',null)}
 const sec=(title,more)=>{const w=el('div','msec');const h=el('div','mh');h.appendChild(el('span',null,title));if(more){const b=el('button',null,'Alle ansehen');b.type='button';b.onclick=more;h.appendChild(b)}w.appendChild(h);card.appendChild(w);return w};
 const open=()=>{showTab('suchen');window.scrollTo(0,0);loadChannel(c.claim_id,0,c.name)};
 let mtab=lsGet('mtab','v');
 const tabsEl=el('div','fchips pv');tabsEl.style.cssText='padding:6px 14px 4px';card.appendChild(tabsEl);
 const vs=sec('Videos',open);vs.classList.add('pv','mnoh');vs.dataset.mt='v';const vbox=el('div','vgrid');vbox.style.marginTop='0';vs.appendChild(vbox);skel(vbox,2);
 const ps=sec('Beiträge');ps.dataset.mt='p';ps.classList.add('mnoh');const pbox=el('div');ps.appendChild(pbox);const openPost=postComposer(ps,c);if(openPost&&ps.lastElementChild!==pbox)ps.lastElementChild.classList.add('ed');
 const rs=sec('Reposts');rs.dataset.mt='r';rs.classList.add('mnoh');const rbox=el('div');rbox.id='mypicks';rs.appendChild(rbox);picksPaint();
 const fsec=sec('Feed');fsec.dataset.mt='f';fsec.classList.add('mnoh');const fbox=el('div');fsec.appendChild(fbox);let fdone=false;
 const isec=sec('Info');isec.dataset.mt='i';isec.classList.add('pv','mnoh');isec.appendChild(st);
 const noPosts={v:false},hasRep=()=>(picks||[]).some(x=>x.kind!=='comment');
 const mtPaint=()=>{tabsEl.textContent='';
  const L=[['v','Videos'],['p','Beiträge'],['r','Reposts'],['f','Feed'],['i','Info']].filter(o=>!(o[0]==='p'&&noPosts.v)&&!(o[0]==='r'&&!hasRep()));
  if(!L.some(o=>o[0]===mtab))mtab='v';
  const ct=CHT[c.claim_id],nf=v=>chNum(c.claim_id,v),cnt={v:ct&&ct.video?ct.video:0,p:ct&&ct.doc?ct.doc:0,r:(picks||[]).filter(x=>x.kind!=='comment').length};
  L.forEach(o=>{const b=el('button','fc'+(o[0]===mtab?' on':''),T0(o[1])+(cnt[o[0]]?' '+nf(cnt[o[0]]):''));b.type='button';b.onclick=()=>{mtab=o[0];try{localStorage.setItem('mtab',mtab)}catch(e){}mtPaint()};tabsEl.appendChild(b)});
  card.querySelectorAll('[data-mt]').forEach(x=>x.classList.toggle('mhid',x.dataset.mt!==mtab));if(mtab==='f'&&!fdone&&window.fdChanFeed){fdone=true;window.fdChanFeed(c.claim_id,fbox)}};
 mtPaint();chTypes(c.claim_id).then(()=>{if(tok===myTok)mtPaint()});
 const cs=sec('Community');cs.classList.add('ed','cfg');const cbox=el('div');cbox.textContent='lade …';cbox.className='sm mut';cs.appendChild(cbox);
 const fs=sec('Follower');fs.classList.add('ed','cfg');
 if(CHM&&!GUEST){msec=sec('Kanal verwalten');const ms=msec;ms.classList.add('ed','cfg');CHM.classList.remove('card');const h=CHM.querySelector('h2');if(h)h.hidden=true;CHM.hidden=false;CHM.style.padding='0';ms.appendChild(CHM)}
 /*Das Formular dafür ist dasselbe wie bei „Meine Inhalte“*/const dsec=sec('Kanal löschen');dsec.classList.add('ed','cfg');const delAsk=async()=>{const m=$('mcdone');if(!GUEST){dsec.append($('mcbox'),m);const w=el('div','sm mut','prüfe …');dsec.appendChild(w);try{await mcPreview({channel:c.claim_id},w)}finally{w.remove()}}};
 const pfs=sec('Kanal bearbeiten');pfs.classList.add('ed','cfg');pfs.appendChild(profilePanel(c));fs.appendChild(followPanel(c));
 box.appendChild(card);picksPaint();
 chanInfo(c.claim_id,cleanName(c.name),i=>{if(tok!==myTok)return;const am=chanAmt(i);if(am){sv.textContent='';sv.appendChild(document.createTextNode(am.join('')))}});
 let items=[];
 try{const j=await (await fetch('/api/channel?id='+encodeURIComponent(c.claim_id)+'&offset=0&order=release_time')).json();
  if(tok!==myTok)return;vbox.textContent='';
  if(!j.ok)throw 0;items=j.items||[];
  if(j.total){sv.parentNode.insertBefore(el('span',null,chNum(c.claim_id,chAll(c.claim_id,j.total))+' Einträge'),sv);ownSize(c.claim_id,sv.parentNode,isec,()=>tok===myTok)}
  const isPost=x=>/^text\//.test(x.media_type||'');
  const vids0=items.filter(x=>!isPost(x)),posts=items.filter(isPost);
  if(!vids0.length)vs.appendChild(el('div','sm mut','Noch keine Videos auf diesem Kanal.'));
  vids0.slice(0,4).forEach(x=>vbox.appendChild(vTile(x)));fillClaims(vids0.slice(0,4),1);
  if(!posts.length){pbox.appendChild(el('div','sm mut','Noch keine Beiträge.'));noPosts.v=true;mtPaint()}
  posts.slice(0,3).forEach(x=>pbox.appendChild(postCard(x)))}
 catch(e){if(tok!==myTok)return;vbox.textContent='';vs.appendChild(el('div','sm mut','Videos gerade nicht abrufbar.'))}
 // Community: neueste Kommentare unter den neuesten Videos
 const vids=items.filter(x=>x.claim_id).slice(0,6);const all=[];
 await Promise.all(vids.map(async x=>{try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(x.claim_id)+'&page=1')).json();
  if(j.ok)(j.items||[]).filter(k=>!k.parent_id).forEach(k=>all.push({k:k,v:x.title||x.name}))}catch(e){}}));
 if(tok!==myTok)return;
 cbox.textContent='';cbox.className='';
 if(!all.length){cbox.className='sm mut';cbox.textContent=vids.length?'Noch keine Kommentare unter den neuesten Videos.':'Sobald Videos da sind, erscheinen hier die Kommentare.';return}
 all.sort((a,b)=>b.k.time-a.k.time);
 const who=new Set(all.map(a=>a.k.channel_id||a.k.channel_name));
 all.slice(0,5).forEach(a=>{const r=el('div','mcm');r.appendChild(authorLink(avatar(a.k.channel_name,'av',a.k.channel_id),a.k.channel_id,a.k.channel_name));
  const b=el('div');b.style.minWidth='0';const t=el('div','t');const nb=authorLink(el('b',null,a.k.channel_name),a.k.channel_id,a.k.channel_name);t.appendChild(nb);t.appendChild(document.createTextNode(' · bei „'+a.v+'“ · '+relDate(a.k.time)));b.appendChild(t);b.appendChild(el('div','x',a.k.text.length>200?a.k.text.slice(0,200)+' …':a.k.text));{const rb=cmRemoveBtn(a.k.id,c.name,()=>r.remove());rb.style.marginTop='6px';b.appendChild(rb)}r.appendChild(b);cbox.appendChild(r)});
 cbox.appendChild(el('div','sm mut',who.size+' Kommentierende unter den neuesten '+vids.length+' Videos'));cbox.lastChild.style.marginTop='6px';
}

