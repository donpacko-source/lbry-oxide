/* ---- Kommentare ---- */
let cmClaim='',cmPage=1,cmItems=[],cmReplyTo='',cmMine={},cmOpenKids={};
function cmClose(){cmClaim='';$('cmbox').style.display='none'}
function cmSetReply(c){cmReplyTo=c?c.id:'';const r=$('cmreply');if(c){r.textContent='Antwort an '+c.channel_name+' (zum Abbrechen hier tippen)';r.style.display='';r.style.cursor='pointer';r.onclick=()=>cmSetReply(null)}else r.style.display='none'}
async function cmOpen(claimId,rd){
 if(rdAt&&!rd){rdPrev=claimId||'';return}/* Der Kasten steht gerade unter einem Artikel */
 cmClaim=claimId;cmPage=1;cmItems=[];cmNewList=[];cmTools();cmMine={};cmOpenKids={};cmSetReply(null);$('cmlist').textContent='';$('cmmsg').textContent='';$('cmcount').textContent='';{const pc=$('ptc');if(pc)pc.textContent=''}$('cmmore').style.display='none';
 if(!claimId){$('cmbox').style.display='none';return}
 $('cmbox').style.display='';
 const sel=$('cmch');sel.textContent='';
 try{const j=await (await fetch('/api/channel/list')).json();(j.channels||[]).forEach(c=>{const o=el('option',null,c.name);o.value=c.name;sel.appendChild(o)});chDefault(sel)}catch(e){}
 $('cmform').style.display=sel.options.length?'':'none';
 cmLoad();
}
async function cmLoad(){
 const id=cmClaim;if(!id)return;$('cmcount').textContent=' lade …';
 try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(id)+'&page='+cmPage)).json();
  if(id!==cmClaim)return;
  if(!j.ok){$('cmcount').textContent='';$('cmlist').textContent=j.error||'Fehler';return}
  cmItems=cmItems.concat(j.items);$('cmcount').textContent=' ('+j.total_items+')';{const pc=$('ptc');if(pc)pc.textContent=j.total_items>0?String(j.total_items):''}
  cmRender();$('cmmore').style.display=cmPage<j.total_pages?'':'none';
 }catch(e){$('cmcount').textContent='';$('cmlist').textContent='Kommentar-Server nicht erreichbar'}
}
/* Kommentar als Ersteller entfernen: wird auf dem Kommentar-Server gelöscht und ist dann für alle weg. Zweistufig, ohne Browser-Dialog. */
function cmRemoveBtn(commentId,chName,done){
 const b=el('button','alt',T0('Entfernen'));b.type='button';let armed=0,tm=0;
 b.onclick=async()=>{if(!armed){armed=1;b.textContent=T0('Wirklich für alle entfernen?');b.style.color='var(--bad)';tm=setTimeout(()=>{armed=0;b.textContent=T0('Entfernen');b.style.color=''},4000);return}
  clearTimeout(tm);b.disabled=true;b.textContent='…';
  try{const j=await (await fetch('/api/comments/remove',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({channel:chName,comment_id:commentId})})).json();
   if(!j.ok){b.disabled=false;armed=0;b.style.color='';b.textContent=T0('Entfernen');rToast('<span class="x">'+T0('Nicht entfernt')+':</span> '+esc(j.error||'Fehler'));return}
   done()}catch(e){b.disabled=false;armed=0;b.style.color='';b.textContent=T0('Entfernen');rToast('<span class="x">'+T0('Nicht entfernt')+':</span> '+T0('nicht erreichbar'))}};
 return b}
/* Gehört der Beitrag, unter dem gerade Kommentare stehen, einem meiner Kanäle? Dann dürfen Kommentare entfernt werden. */
function cmCreator(){if(GUEST||!cmClaim)return null;const m=Object.values(metaMap).find(x=>x&&x.id===cmClaim);if(!m||!m.cid)return null;return (chans||[]).find(c=>c.claim_id===m.cid)||null}
function goAuthor(id,name){if(!/^[0-9a-f]{40}$/i.test(id||''))return;try{const o=document.getElementById('livedlg');if(o)o.remove();const bp=document.getElementById('bellp');if(bp)bp.remove();if(!$('rddlg').hidden)rdClose()}catch(e){}try{playMini(true)}catch(e){}showTab('suchen');window.scrollTo(0,0);loadChannel(id,0,cleanName(name||''))}
function authorLink(n,id,name){if(!n||!/^[0-9a-f]{40}$/i.test(id||''))return n;n.style.cursor='pointer';n.title='Kanal öffnen';n.setAttribute('role','link');n.tabIndex=0;n.onclick=e=>{e.stopPropagation();goAuthor(id,name)};n.onkeydown=e=>{if(e.key==='Enter'){e.preventDefault();goAuthor(id,name)}};return n}
function cmAgo(t){if(!t)return '';const d=Math.max(0,Date.now()/1000-t);if(d<90)return T0('gerade eben');if(d<5400)return 'vor '+Math.round(d/60)+' Min.';if(d<172800)return 'vor '+Math.round(d/3600)+' Std.';if(d<86400*30)return 'vor '+Math.round(d/86400)+' Tagen';return new Date(t*1000).toLocaleDateString()}
function cmInit(n){const w=String(n||'?').replace(/^@/,'').replace(/[:#].*$/,'').trim();return (w.slice(0,2)||'?').toUpperCase()}
function cmAuthorId(){const m=Object.values(metaMap).find(x=>x&&x.id===cmClaim);return m&&m.cid||''}
const CMI={
 heart:'<svg viewBox="0 0 24 24"><path d="M12 20s-7-4.6-9-9.2C1.8 7.5 3.6 4.5 6.8 4.5c2 0 3.6 1.1 5.2 3 1.6-1.9 3.2-3 5.2-3 3.2 0 5 3 3.8 6.3C19 15.4 12 20 12 20z"/></svg>',
 down:'<svg viewBox="0 0 24 24"><path d="M7 10V3M7 10l4.5 7.5a2 2 0 0 0 3.7-1.3L14.5 13H19a2 2 0 0 0 2-2.3l-1.4-8A2 2 0 0 0 17.6 1H7"/></svg>',
 msg:'<svg viewBox="0 0 24 24"><path d="M21 12a8 8 0 0 1-11.6 7.1L3 21l1.9-5.4A8 8 0 1 1 21 12z"/></svg>',
 dots:'<svg viewBox="0 0 24 24"><circle cx="5" cy="12" r="1.2"/><circle cx="12" cy="12" r="1.2"/><circle cx="19" cy="12" r="1.2"/></svg>'};
let cmSort='new',cmNewList=[];
function cmPill(icon,txt,title){const b=el('button','cmp');b.type='button';if(title)b.title=title;const i=el('span','cmpi');i.innerHTML=CMI[icon];b.appendChild(i);b.appendChild(el('span','cmpn',txt===''||txt===undefined?'':String(txt)));return b}
function cmPaint(lk,dk,c){
 const m=cmMine[c.id]||'';
 lk.classList.toggle('on',m==='like');dk.classList.toggle('on',m==='dislike');
 lk.lastChild.textContent=c.likes>0?String(c.likes):'';dk.lastChild.textContent=c.dislikes>0?String(c.dislikes):'';
}
function cmHue(n){let h=0;const w=String(n||'?');for(let i=0;i<w.length;i++)h=(h*31+w.charCodeAt(i))%360;return h}
function cmNote(host,msg,withPw,retry){
 const n=host.closest('.cmbody').querySelector('.cmnote');n.textContent='';if(!msg){n.hidden=true;return}
 n.hidden=false;n.appendChild(el('span',null,msg));
 if(withPw){const pw=el('input');pw.type='password';pw.placeholder=T0('Wallet-Passwort');pw.autocomplete='current-password';const go=el('button','alt',T0('Entsperren'));go.type='button';
  go.onclick=async()=>{if(!pw.value)return;go.disabled=true;
   try{const u=await (await fetch('/api/wallet/unlock',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({pw:pw.value})})).json();pw.value='';
    if(!u.ok){cmNote(host,u.error||T0('Passwort falsch'),true,retry);return}
    cmNote(host,'');retry()}catch(e){go.disabled=false;cmNote(host,T0('nicht erreichbar'))}};
  n.appendChild(pw);n.appendChild(go)}
}
function cmRow(c,reply,nk){
 const d=el('div','cmrow'+(reply?' cmrep':''));
 const av=el('div','cmav',cmInit(c.channel_name));{const h=cmHue(c.channel_name);av.style.background='hsl('+h+',38%,34%)';av.style.color='#fff'}d.appendChild(av);
 const body=el('div','cmbody');d.appendChild(body);
 const h=el('div','sm mut cmhead');
 if(/^[0-9a-f]{40}$/i.test(c.channel_id||'')&&c.channel_name){const kb=el('button','cmname');kb.type='button';kb.title='Kanal öffnen';kb.appendChild(document.createTextNode(c.channel_name+' '));kb.appendChild(el('span','chv','›'));
  kb.onclick=()=>{if(rdAt)rdClose();try{playMini(true)}catch(e){}showTab('suchen');window.scrollTo(0,0);loadChannel(c.channel_id,0,cleanName(c.channel_name))};h.appendChild(kb)}
 else h.appendChild(document.createTextNode(c.channel_name||'anonym'));
 if(c.channel_id&&c.channel_id===cmAuthorId())h.appendChild(el('span','cmauth',T0('Autor')));
 const tm=el('span',null,'· '+cmAgo(c.time));if(c.time)tm.title=new Date(c.time*1000).toLocaleString();h.appendChild(tm);body.appendChild(h);
 const t=el('div','cmtext',c.text);body.appendChild(t);
 if((c.text||'').length>380||(c.text||'').split('\n').length>7){t.classList.add('cmclamp');const mb=el('button','cmmore3',T0('Mehr'));mb.type='button';mb.onclick=()=>{const o=t.classList.toggle('cmclamp');mb.textContent=o?T0('Mehr'):T0('Weniger')};body.appendChild(mb)}
 const b=el('div','cmacts');
 const lk=cmPill('heart','',T0('Gefällt mir')),dk=cmPill('down','',T0('Gefällt mir nicht'));
 lk.onclick=()=>cmReact(c,'like',lk,dk);dk.onclick=()=>cmReact(c,'dislike',lk,dk);
 cmPaint(lk,dk,c);b.appendChild(lk);b.appendChild(dk);
 if(!reply){const rb=cmPill('msg',nk>0?nk:'',T0('Antworten'));rb.onclick=()=>{cmSetReply(c);$('cmtext').focus()};b.appendChild(rb)}
 if(!GUEST&&/^[0-9a-f]{40}$/i.test(c.channel_id||'')&&!(chans||[]).some(x=>x.claim_id===c.channel_id)){const tb=el('button','cmp cmtip');tb.appendChild(el('span','lbci'));tb.appendChild(el('span','cmpn','Tip'));tb.type='button';tb.onclick=()=>tipOpen('',c.channel_id,c.channel_name||'');b.appendChild(tb)}
 const xs=el('div','cmx');xs.hidden=true;
 if(!GUEST)xs.appendChild(pickBtn({kind:'comment',id:c.id,claim_id:cmClaim,name:'',author:c.channel_name,title:'',text:c.text}));
 {const mc=cmCreator();if(mc)xs.appendChild(cmRemoveBtn(c.id,mc.name,()=>{cmItems=cmItems.filter(x=>x.id!==c.id&&x.parent_id!==c.id);cmRender()}))}
 if(xs.childNodes.length){const mo=cmPill('dots','',T0('Mehr'));mo.classList.add('cmmo');mo.onclick=()=>{xs.hidden=!xs.hidden};b.appendChild(mo)}
 body.appendChild(b);const nt=el('div','cmnote sm');nt.hidden=true;body.appendChild(nt);body.appendChild(xs);return d;
}
function cmTools(){
 const T=$('cmtools');if(!T)return;T.textContent='';
 [['new','Neueste'],['top','Beliebt']].forEach(([k,l])=>{const b=el('button','cmchip'+(cmSort===k?' on':''),T0(l));b.type='button';b.onclick=()=>{cmSort=k;cmTools();cmRender()};T.appendChild(b)});
 if(cmNewList.length){const n=el('button','cmnew','↑ '+cmNewList.length+' '+T0(cmNewList.length===1?'neuer Kommentar':'neue Kommentare'));n.type='button';
  n.onclick=()=>{cmItems=cmNewList.concat(cmItems);cmNewList=[];cmTools();cmRender()};T.appendChild(n)}
}
function cmRender(){
 const L=$('cmlist');L.textContent='';
 const top=cmItems.filter(c=>!c.parent_id),kids={};
 cmItems.filter(c=>c.parent_id).forEach(c=>{(kids[c.parent_id]=kids[c.parent_id]||[]).push(c)});
 if(!cmItems.length){L.textContent='Noch keine Kommentare.';return}
 if(cmSort==='top')top.sort((x,y)=>((y.likes||0)-(x.likes||0))||((y.time||0)-(x.time||0)));
 top.forEach(c=>{L.appendChild(cmRow(c,false,(kids[c.id]||[]).length));
  const ks=(kids[c.id]||[]).slice().sort((x,y)=>(x.time||0)-(y.time||0));
  const open=cmOpenKids[c.id];
  ks.forEach((k,i)=>{const row=cmRow(k,true,0);if(!open&&i>=2)row.hidden=true;row.dataset.k=c.id;L.appendChild(row)});
  if(!open&&ks.length>2){const mb=el('button','cmmore2',T0('weitere Antworten anzeigen')+' ('+(ks.length-2)+')');mb.type='button';mb.onclick=()=>{cmOpenKids[c.id]=1;cmRender()};L.appendChild(mb)}});
 // Antworten, deren Elternkommentar auf einer anderen Seite liegt
 cmItems.filter(c=>c.parent_id&&!cmItems.some(p=>p.id===c.parent_id)).forEach(c=>L.appendChild(cmRow(c,true,0)));
}
/* Neue Kommentare erkennen, solange die Liste offen und sichtbar ist (alle 45 s, nur Seite 1). */
setInterval(async()=>{
 const id=cmClaim;if(!id||document.hidden||!cmItems.length)return;const bx=$('cmbox');if(!bx||bx.offsetParent===null)return;
 try{const j=await (await fetch('/api/comments?claim_id='+encodeURIComponent(id)+'&page=1')).json();if(id!==cmClaim||!j.ok)return;
  const known=new Set(cmItems.concat(cmNewList).map(c=>c.id));const nw=(j.items||[]).filter(c=>!known.has(c.id));
  if(nw.length){cmNewList=nw.concat(cmNewList);cmTools()}}catch(e){}
},45000);
async function cmPost(path,obj){const r=await fetch('/api/comments/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
async function cmReact(c,kind,lk,dk){
 const ch=$('cmch').value;if(!ch){cmNote(lk,T0('Zum Reagieren brauchst du einen Kanal'));return}
 const cur=cmMine[c.id]||'';let action=kind;
 if(cur===kind)action=kind==='like'?'unlike':'undislike';
 const prev={l:c.likes,d:c.dislikes,m:cur};
 const undo=()=>{c.likes=prev.l;c.dislikes=prev.d;if(prev.m)cmMine[c.id]=prev.m;else delete cmMine[c.id];cmPaint(lk,dk,c)};
 if(cur==='like')c.likes=Math.max(0,c.likes-1);if(cur==='dislike')c.dislikes=Math.max(0,c.dislikes-1);
 if(action==='like'){c.likes++;cmMine[c.id]='like'}else if(action==='dislike'){c.dislikes++;cmMine[c.id]='dislike'}else delete cmMine[c.id];
 cmPaint(lk,dk,c);cmNote(lk,'');
 try{const j=await cmPost('react',{channel:ch,comment_id:c.id,action:action});
  if(!j.ok){undo();const e=j.error||T0('Fehler');
   if(/gesperrt/i.test(e))cmNote(lk,T0('Wallet ist gesperrt: Passwort eingeben'),true,()=>cmReact(c,kind,lk,dk));else cmNote(lk,e);return}
 }catch(e){undo();cmNote(lk,T0('nicht erreichbar'))}
}
$('cmmore').onclick=()=>{cmPage++;cmLoad()};
$('cmsend').onclick=async()=>{
 const ch=$('cmch').value,text=$('cmtext').value.trim(),m=$('cmmsg');
 if(!ch){m.textContent='Kein Kanal vorhanden';return}if(!text){m.textContent='Bitte einen Text schreiben';return}
 m.textContent='sende …';$('cmsend').disabled=true;
 try{const pwb=$('cmpw');
  if(!pwb.hidden&&pwb.value){const u=await (await fetch('/api/wallet/unlock',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({pw:pwb.value})})).json();pwb.value='';
   if(!u.ok){m.textContent=u.error||'Passwort falsch';return}pwb.hidden=true}
  const j=await cmPost('create',{channel:ch,claim_id:cmClaim,text:text,parent_id:cmReplyTo});
  if(!j.ok){if(/gesperrt/.test(j.error||'')){pwb.hidden=false;pwb.focus();m.textContent='Wallet ist gesperrt: Passwort eingeben und erneut senden'}else m.textContent=j.error||'Fehler';return}
  $('cmtext').value='';m.textContent='Gesendet.';cmSetReply(null);cmPage=1;cmItems=[];cmLoad();
 }catch(e){m.textContent='Unklar, ob gesendet (keine Antwort). Lade die Kommentare neu.'}finally{$('cmsend').disabled=false}
};


