/*CREATOR-V6*/
(function(){
const s=document.querySelector('section[data-tab=upload]'),bar=document.getElementById('ntb_cr');if(!s||!bar||!window.crSet)return;
const $=id=>document.getElementById(id);
const tr=x=>(window.tr?window.tr(x):x);
const V={"bk_load": "Meine Videos laden", "bk_loading": "lade … (der Server prüft deine Wallet, das kann etwas dauern)", "bk_flt": "Filter nach Titel", "bk_all": "Alle", "bk_none": "Keine", "bk_sel": "ausgewählt", "op0": "Tag hinzufügen", "op1": "Tag entfernen", "op2": "Text an die Beschreibung anhängen", "op3": "Text an den Anfang der Beschreibung setzen", "op4": "In der Beschreibung ersetzen", "op5": "Im Titel ersetzen", "op6": "Vor den Titel setzen", "op7": "An den Titel anhängen", "ph_tag": "Tags, durch Komma getrennt", "ph_txt": "Text", "ph_find": "Suchen nach", "ph_repl": "Ersetzen durch", "bk_prev": "Vorschau", "bk_nochg": "Bei keinem der ausgewählten Videos würde sich etwas ändern.", "bk_pick": "Wähle zuerst Videos aus.", "bk_chg": "würden sich ändern:", "bk_skip": "ohne Änderung oder nicht möglich:", "bk_fee1": "Gebühr etwa", "bk_fee2": "LBC je Eintrag, insgesamt etwa", "bk_fee3": "LBC.", "bk_feeerr": "Die Gebühr konnte nicht berechnet werden:", "bk_before": "vorher:", "bk_after": "nachher:", "bk_pw": "Wallet-Passwort", "bk_ok": "Ich habe Vorschau und Gebühr geprüft", "bk_go": "Änderungen senden", "bk_stop": "Stopp", "st_wait": "wartet", "st_run": "läuft …", "st_done": "gesendet", "st_err": "Fehler:", "st_conf": "wartet auf Bestätigung, neuer Versuch folgt", "st_stop": "angehalten", "pr_done": "Fertig:", "pr_of": "von", "pr_sent": "gesendet", "pr_failed": "mit Fehler", "pr_note": "Geänderte Einträge erscheinen in der Liste erst nach der Bestätigung im nächsten Block.", "bk_nopw": "Bitte das Wallet-Passwort eingeben.", "bk_nocheck": "Bitte bestätige zuerst die Vorschau.", "bk_empty": "Nichts veröffentlicht oder noch nicht bestätigt.", "bk_toolong": "Beschreibung zu lang", "km_load": "Kommentare laden", "km_own": "Meine eigenen Kommentare anzeigen", "km_prog": "lade Video", "km_of": "von", "km_none": "Es gibt keine Kommentare zu deinen letzten Videos.", "km_new": "neu", "km_reply": "Antworten", "km_send": "Senden", "km_cancel": "Abbrechen", "km_ph": "Deine Antwort …", "km_sent": "Gesendet.", "km_locked": "Das Wallet ist gesperrt. Gib dein Passwort ein und sende erneut.", "km_pw": "Wallet-Passwort", "km_more": "Mehr anzeigen", "km_ans": "Antwort", "km_chan": "Kanal:", "km_err": "Fehler", "km_total": "Kommentare, davon neu:", "km_limit": "Es werden die Kommentare der 25 neuesten Videos geladen."};
const mk=(id,key,html,label)=>{const c=document.createElement('div');c.className='card';c.id=id;c.dataset.cpc=key;c.innerHTML=html;s.appendChild(c);
 const b=document.createElement('button');b.type='button';b.className='fc';b.dataset.k=key;b.textContent=tr(label);b.onclick=()=>window.crSet(key);bar.appendChild(b)};
mk('bk_card','bk',"<h2>Sammelbearbeitung</h2><div class=\"sm mut\" style=\"margin-top:6px\">Ändere Titel, Beschreibung oder Tags mehrerer Videos auf einmal. Jede Änderung ist ein Eintrag in der Blockchain und kostet eine kleine Gebühr in LBC. Vorschaubild und Kategorie lassen sich hier nicht ändern.</div><div class=\"sm mut\" style=\"margin-top:6px\">Der Node gibt nur bestätigte Münzen aus. Hast du wenig Guthaben in einer Münze, wird etwa ein Eintrag pro Block (ungefähr alle 2,5 Minuten) geändert. Lass diese Seite dann offen, bis alles durch ist.</div><div class=\"inl\" style=\"margin-top:10px\"><button type=\"button\" id=\"bk_load\">Meine Videos laden</button><span class=\"sm mut\" id=\"bk_msg\" style=\"align-self:center\"></span></div><div id=\"bk_area\" hidden><div class=\"inl\" style=\"margin-top:10px;gap:6px;flex-wrap:wrap\"><input type=\"text\" id=\"bk_flt\" placeholder=\"Filter nach Titel\" autocomplete=\"off\" class=\"pf\" style=\"flex:1;min-width:150px\"><button type=\"button\" class=\"alt\" id=\"bk_all\">Alle</button><button type=\"button\" class=\"alt\" id=\"bk_none\">Keine</button></div><div id=\"bk_cnt\" class=\"sm mut\" style=\"margin-top:6px\"></div><div id=\"bk_list\" style=\"max-height:340px;overflow:auto;margin-top:6px;border:1px solid var(--bd);border-radius:12px\"></div><div class=\"rt-box\"><select id=\"bk_op\" style=\"width:100%;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)\"><option value=\"0\">Tag hinzufügen</option><option value=\"1\">Tag entfernen</option><option value=\"2\">Text an die Beschreibung anhängen</option><option value=\"3\">Text an den Anfang der Beschreibung setzen</option><option value=\"4\">In der Beschreibung ersetzen</option><option value=\"5\">Im Titel ersetzen</option><option value=\"6\">Vor den Titel setzen</option><option value=\"7\">An den Titel anhängen</option></select><input type=\"text\" id=\"bk_a\" autocomplete=\"off\" class=\"pf\" style=\"margin-top:6px;width:100%\"><input type=\"text\" id=\"bk_b\" autocomplete=\"off\" class=\"pf\" style=\"margin-top:6px;width:100%\" hidden><div class=\"inl\" style=\"margin-top:8px\"><button type=\"button\" class=\"alt\" id=\"bk_prev\">Vorschau</button></div><div id=\"bk_pbox\" class=\"sm\" style=\"margin-top:8px\"></div></div><div class=\"rt-box\"><input type=\"password\" id=\"bk_pw\" placeholder=\"Wallet-Passwort\" autocomplete=\"current-password\" class=\"pf\" style=\"width:100%\"><label class=\"sm\" style=\"display:flex;gap:8px;align-items:center;margin-top:8px\"><input type=\"checkbox\" id=\"bk_ok\"><span>Ich habe Vorschau und Gebühr geprüft</span></label><div class=\"inl\" style=\"margin-top:8px\"><button type=\"button\" id=\"bk_go\">Änderungen senden</button><button type=\"button\" class=\"alt\" id=\"bk_stop\" hidden>Stopp</button></div><div id=\"bk_prog\" class=\"sm\" style=\"margin-top:8px\"></div></div></div>","Sammelbearbeitung");
mk('km_card','km','<h2>Kommentare</h2><div class="inl" style="margin-top:8px;align-items:center;justify-content:space-between"><span class="sm mut" id="km_msg"></span><button type="button" class="alt" id="km_load">Aktualisieren</button></div><div id="km_fail" class="sm" style="margin-top:8px;line-height:1.5"></div><div id="km_list"></div><div class="inl" style="margin-top:8px"><button type="button" class="alt" id="km_more" hidden>Mehr anzeigen</button></div><label class="sm" id="km_ol" style="display:flex;gap:8px;align-items:center;margin-top:14px"><input type="checkbox" id="km_own"><span>Meine eigenen Kommentare anzeigen</span></label>',"Kommentare");
function el(tag,cls,text,css){const e=document.createElement(tag);if(cls)e.className=cls;if(text!==undefined)e.textContent=text;if(css)e.style.cssText=css;return e}
function sp(box,txt,o){const x=document.createElement('span');x.textContent=txt;if(o&&o.b)x.style.fontWeight='650';if(o&&o.m)x.className='mut';box.appendChild(x);return x}
const N=n=>(typeof nf==='function'?nf(n):String(n));
const post=async(u,o)=>(await fetch(u,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(o)})).json();
let CL=null,CLat=0;
async function mine(force){if(!force&&CL&&Date.now()-CLat<120000)return CL;const j=await (await fetch('/api/claims/mine')).json();if(j&&j.ok){CL=j.claims||[];CLat=Date.now()}else throw new Error((j&&j.error)||V.km_err);return CL}
window.myClaims=()=>mine(false);

/* ================= Sammelbearbeitung ================= */
let SEL={},ROWS=[],PLAN=[],RUN=0;
const OPS=['tag_add','tag_del','desc_append','desc_prepend','desc_replace','title_replace','title_prefix','title_suffix'];
function normTags(x){return (x||'').split(',').map(a=>a.trim().toLowerCase()).filter(Boolean)}
function applyOp(c,op,a,b){
 let ti=c.title||'',de=c.description||'',tg=normTags(c.tags);
 switch(op){
  case 'tag_add':normTags(a).forEach(x=>{if(!tg.includes(x)&&tg.length<5)tg.push(x)});break;
  case 'tag_del':{const d=normTags(a);tg=tg.filter(x=>!d.includes(x))}break;
  case 'desc_append':if(a&&!de.endsWith(a))de=de?de+'\n\n'+a:a;break;
  case 'desc_prepend':if(a&&!de.startsWith(a))de=de?a+'\n\n'+de:a;break;
  case 'desc_replace':if(a)de=de.split(a).join(b);break;
  case 'title_replace':if(a)ti=ti.split(a).join(b);break;
  case 'title_prefix':if(a&&!ti.startsWith(a))ti=a+ti;break;
  case 'title_suffix':if(a&&!ti.endsWith(a))ti=ti+a;break;
 }
 return {title:ti,description:de,tags:tg.join(', ')};
}
function opUi(){const o=OPS[+$('bk_op').value],a=$('bk_a'),b=$('bk_b');
 const two=o==='desc_replace'||o==='title_replace';b.hidden=!two;
 a.placeholder=tr(o.startsWith('tag')?V.ph_tag:(two?V.ph_find:V.ph_txt));b.placeholder=tr(V.ph_repl);$('bk_pbox').textContent='';PLAN=[]}
function paintList(){const L=$('bk_list');L.textContent='';const f=($('bk_flt').value||'').toLowerCase();
 ROWS.forEach(c=>{const t=(c.title||c.name||'');if(f&&!t.toLowerCase().includes(f))return;
  const r=el('label','sm',undefined,'display:flex;gap:8px;align-items:center;padding:8px 10px;border-top:1px solid var(--bd)');
  const cb=document.createElement('input');cb.type='checkbox';cb.checked=!!SEL[c.claim_id];cb.onchange=()=>{SEL[c.claim_id]=cb.checked;cnt()};r.appendChild(cb);
  const tt=el('span',null,undefined,'overflow:hidden;text-overflow:ellipsis;white-space:nowrap;flex:1');tt.appendChild(window.rawEl(t,'white-space:nowrap'));r.appendChild(tt);
  const st=el('span','mut',undefined,'font-size:12px');st.dataset.cid=c.claim_id;r.appendChild(st);L.appendChild(r)});cnt()}
function cnt(){const n=Object.keys(SEL).filter(k=>SEL[k]).length;const b=$('bk_cnt');b.textContent='';sp(b,String(n),{b:1});sp(b,' ');sp(b,V.bk_sel)}
function setSt(cid,txt,col){const e=document.querySelector('#bk_list [data-cid="'+cid+'"]');if(e){e.textContent=txt;e.style.color=col||''}}
$('bk_load').onclick=async()=>{const m=$('bk_msg');m.textContent=V.bk_loading;$('bk_load').disabled=true;
 try{const cl=await mine(true);ROWS=cl;m.textContent='';
  if(!cl.length){m.textContent=V.bk_empty;return}
  $('bk_area').hidden=false;paintList();opUi()}catch(e){m.textContent=e.message||V.km_err}finally{$('bk_load').disabled=false}};
$('bk_flt').oninput=paintList;
$('bk_all').onclick=()=>{const f=($('bk_flt').value||'').toLowerCase();ROWS.forEach(c=>{if(!f||(c.title||c.name||'').toLowerCase().includes(f))SEL[c.claim_id]=true});paintList()};
$('bk_none').onclick=()=>{SEL={};paintList()};
$('bk_op').onchange=opUi;
function plan(){const o=OPS[+$('bk_op').value],a=$('bk_a').value,b=$('bk_b').value;PLAN=[];let skipped=0;
 ROWS.filter(c=>SEL[c.claim_id]).forEach(c=>{const n=applyOp(c,o,a,b);
  const same=n.title===(c.title||'')&&n.description===(c.description||'')&&n.tags===normTags(c.tags).join(', ');
  const bad=n.title.length>200||n.description.length>1500||!n.title.trim();
  if(same||bad){skipped++;setSt(c.claim_id,bad&&!same?V.bk_toolong:'','');return}
  PLAN.push({c,n})});
 return {skipped}}
$('bk_prev').onclick=async()=>{const box=$('bk_pbox');box.textContent='';
 const sel=Object.keys(SEL).filter(k=>SEL[k]).length;if(!sel){box.textContent=V.bk_pick;return}
 const r=plan();if(!PLAN.length){box.textContent=V.bk_nochg;return}
 const l1=el('div');sp(l1,String(PLAN.length),{b:1});sp(l1,' ');sp(l1,V.bk_chg);box.appendChild(l1);
 if(r.skipped){const l2=el('div','mut');sp(l2,String(r.skipped));sp(l2,' ');sp(l2,V.bk_skip);box.appendChild(l2)}
 PLAN.slice(0,3).forEach(p=>{const d=el('div',null,undefined,'margin-top:8px;padding:8px 10px;border:1px solid var(--bd);border-radius:10px');
  const k=['title','description','tags'].find(f=>(p.n[f]||'')!==(f==='tags'?normTags(p.c.tags).join(', '):(p.c[f]||'')));
  {const dt=el('div',null,undefined,'font-weight:650');dt.appendChild(window.rawEl(p.c.title||p.c.name));d.appendChild(dt)}
  const old=k==='tags'?normTags(p.c.tags).join(', '):(p.c[k]||'');
  const a=el('div','mut');sp(a,V.bk_before+' ');a.appendChild(window.rawEl(old.slice(0,160)||'–'));d.appendChild(a);
  const b=el('div');sp(b,V.bk_after+' ');b.appendChild(window.rawEl((p.n[k]||'').slice(0,160)||'–'));d.appendChild(b);box.appendChild(d)});
 const fe=el('div',null,undefined,'margin-top:8px');box.appendChild(fe);
 try{const f=PLAN[0];const j=await post('/api/update/preview',{txid:f.c.txid,vout:f.c.vout,title:f.n.title,description:f.n.description,tags:f.n.tags});
  if(!j.ok){sp(fe,V.bk_feeerr);sp(fe,' ');sp(fe,j.error||V.km_err)}
  else{const per=j.fee/1e8;sp(fe,V.bk_fee1);sp(fe,' ');sp(fe,per.toFixed(4),{b:1});sp(fe,' ');sp(fe,V.bk_fee2);sp(fe,' ');sp(fe,(per*PLAN.length).toFixed(3),{b:1});sp(fe,' ');sp(fe,V.bk_fee3)}
 }catch(e){sp(fe,V.bk_feeerr);sp(fe,' ');sp(fe,String(e.message||e))}};
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
$('bk_stop').onclick=()=>{RUN=0;$('bk_stop').hidden=true};
$('bk_go').onclick=async()=>{const pw=$('bk_pw').value,pr=$('bk_prog');pr.textContent='';
 if(!PLAN.length){const r=plan();if(!PLAN.length){pr.textContent=V.bk_nochg;return}}
 if(!$('bk_ok').checked){pr.textContent=V.bk_nocheck;return}
 if(!pw){pr.textContent=V.bk_nopw;return}
 const my=++RUN;$('bk_go').disabled=true;$('bk_stop').hidden=false;
 PLAN.forEach(p=>setSt(p.c.claim_id,V.st_wait,''));
 let ok=0,bad=0,total=PLAN.length;const paint=()=>{pr.textContent='';sp(pr,V.pr_done+' ');sp(pr,String(ok+bad),{b:1});sp(pr,' ');sp(pr,V.pr_of);sp(pr,' ');sp(pr,String(total),{b:1});sp(pr,' · ');sp(pr,String(ok));sp(pr,' ');sp(pr,V.pr_sent);if(bad){sp(pr,' · ');sp(pr,String(bad));sp(pr,' ');sp(pr,V.pr_failed)}};
 paint();let stopAll=false;
 for(const p of PLAN){if(RUN!==my||stopAll)break;
  let tries=0;
  for(;;){if(RUN!==my){setSt(p.c.claim_id,V.st_stop,'');break}
   setSt(p.c.claim_id,V.st_run,'');
   let pv=null,j=null,err='';
   try{pv=await post('/api/update/preview',{txid:p.c.txid,vout:p.c.vout,title:p.n.title,description:p.n.description,tags:p.n.tags});
    if(pv.ok){j=await post('/api/update/send',{pw:pw,txid:p.c.txid,vout:p.c.vout,title:p.n.title,description:p.n.description,tags:p.n.tags,expect_fee:pv.fee});if(!j.ok)err=j.error||V.km_err}
    else err=pv.error||V.km_err}catch(e){err=String(e.message||e)}
   if(j&&j.ok){ok++;setSt(p.c.claim_id,V.st_done,'#2f9e6b');paint();break}
   if(/Passwort|Fehlversuche|Prüfung/.test(err)){setSt(p.c.claim_id,V.st_err+' '+err,'#c9a14f');bad++;stopAll=true;paint();break}
   if(/Guthaben reicht nicht|unbestätigt|Zahlung läuft|Es läuft schon/.test(err)&&tries<20){tries++;setSt(p.c.claim_id,V.st_conf,'');for(let i=0;i<60&&RUN===my;i++)await sleep(1000);continue}
   setSt(p.c.claim_id,V.st_err+' '+err,'#c9a14f');bad++;paint();break}}
 $('bk_pw').value='';$('bk_go').disabled=false;$('bk_stop').hidden=true;
 const nt=el('div','mut',V.pr_note,'margin-top:6px');pr.appendChild(nt);PLAN=[];CL=null};

/* ================= Kommentare ================= */
let KM=[],KMshown=0,KMmine={},KMchan=[],KMseen=0;
const KMPAGE=25;
function ago(ts){const d=Math.max(0,Date.now()/1000-ts);if(d<3600)return Math.max(1,Math.round(d/60))+' min';if(d<86400)return Math.round(d/3600)+' h';return new Date(ts*1000).toLocaleDateString()}
let KMvids=0,KMat=0;
/*Video eines Kommentars öffnen, dort stehen alle Kommentare*/
async function kmVid(id){try{const j=await (await fetch('/api/claims?ids='+id)).json();if(j&&j.ok&&j.items&&j.items[0])window.watch(j.items[0])}catch(e){}}
function kmPaint(){const L=$('km_list');L.textContent='';const own=$('km_own').checked;
 const items=KM.filter(c=>own||!KMmine[c.channel_id]),mineN=KM.filter(c=>KMmine[c.channel_id]).length;
 $('km_ol').style.display=mineN?'flex':'none';
 const nw=items.filter(c=>c.time>KMseen).length,m=$('km_msg');try{localStorage.setItem('kmn',String(items.length))}catch(e){}
 m.textContent=items.length+' '+tr(items.length===1?'Kommentar':'Kommentare')+(nw?' · '+nw+' '+tr('neu'):'');
 if(!items.length){L.appendChild(el('div','sm mut',tr(!KMvids?'Du hast noch nichts veröffentlicht.':mineN?'Bisher gibt es nur deine eigenen Kommentare.':KMbad>=KMvids?'':'Zu deinen Videos hat noch niemand kommentiert.'),'margin-top:14px'));$('km_more').hidden=true;return}
 items.slice(0,KMshown).forEach(c=>{
  const r=el('div',null,undefined,'padding:10px 0;border-top:1px solid var(--bd)');
  {const vt=el('div','sm mut',undefined,'overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:12px');vt.appendChild(window.rawEl(c.vtitle||'','white-space:nowrap'));vt.style.cursor='pointer';vt.setAttribute('role','link');vt.onclick=()=>kmVid(c.claim_id);r.appendChild(vt)}
  const h=el('div','sm',undefined,'margin-top:2px');{const nm=window.rawEl(c.channel_name||'?','font-weight:650');authorLink(nm,c.channel_id,c.channel_name);h.appendChild(nm)}sp(h,'  ·  ');sp(h,ago(c.time),{m:1});
  if(c.parent_id){sp(h,'  ·  ');sp(h,V.km_ans,{m:1})}
  if(c.time>KMseen){sp(h,'  ');const nb=sp(h,V.km_new,{b:1});nb.style.color='#2f9e6b'}
  r.appendChild(h);{const ct=el('div',null,undefined,'margin-top:4px');ct.appendChild(window.rawEl(c.text));r.appendChild(ct)}
  const act=el('div','inl',undefined,'margin-top:6px');const bt=el('button','alt',V.km_reply);bt.type='button';act.appendChild(bt);r.appendChild(act);
  const fm=el('div',null,undefined,'margin-top:6px');fm.hidden=true;r.appendChild(fm);
  bt.onclick=()=>{if(!fm.hidden){fm.hidden=true;return}fm.hidden=false;fm.textContent='';
   const ta=el('textarea',null,undefined,'width:100%;padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)');ta.rows=2;ta.maxLength=2000;ta.placeholder=tr(V.km_ph);fm.appendChild(ta);
   const sel=el('select',null,undefined,'margin-top:6px;width:100%;padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)');KMchan.forEach(x=>{const o=el('option',null,x.name);o.value=x.name;sel.appendChild(o)});if(KMchan.length>1)fm.appendChild(sel);
   const pw=el('input',null,undefined,'margin-top:6px;width:100%;padding:10px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)');pw.type='password';pw.placeholder=tr(V.km_pw);pw.hidden=true;fm.appendChild(pw);
   const row=el('div','inl',undefined,'margin-top:6px');const sd=el('button',null,V.km_send);sd.type='button';const cn=el('button','alt',V.km_cancel);cn.type='button';const ms=el('span','sm mut',undefined,'align-self:center');
   row.appendChild(sd);row.appendChild(cn);row.appendChild(ms);fm.appendChild(row);
   cn.onclick=()=>{fm.hidden=true};
   sd.onclick=async()=>{const text=ta.value.trim();if(!text)return;const ch=sel.value||(KMchan[0]&&KMchan[0].name);if(!ch){ms.textContent=V.km_err;return}
    sd.disabled=true;ms.textContent='…';
    try{if(!pw.hidden&&pw.value){const u=await post('/api/wallet/unlock',{pw:pw.value});pw.value='';if(!u.ok){ms.textContent=u.error||V.km_err;return}pw.hidden=true}
     const j=await post('/api/comments/create',{channel:ch,claim_id:c.claim_id,text:text,parent_id:c.id});
     if(!j.ok){if(/gesperrt/.test(j.error||'')){pw.hidden=false;pw.focus();ms.textContent=V.km_locked}else ms.textContent=j.error||V.km_err;return}
     ms.textContent=V.km_sent;ta.value=''}catch(e){ms.textContent=V.km_err}finally{sd.disabled=false}}};
  L.appendChild(r)});
 $('km_more').hidden=items.length<=KMshown}
let kmBusy=false,KMbad=0;
async function kmLoad(force){if(kmBusy)return;kmBusy=true;const m=$('km_msg'),fb=$('km_fail');$('km_load').disabled=true;fb.textContent='';m.textContent=tr('Suche deine Videos …');
 try{
  let ch=null;try{ch=await (await fetch('/api/channel/list')).json()}catch(e){}
  KMchan=(ch&&ch.channels)||[];KMmine={};KMchan.forEach(x=>{KMmine[x.claim_id]=1});
  try{KMseen=+(localStorage.getItem('kmseen')||0)}catch(e){KMseen=0}
  const cl=(await mine(force===true)).slice().sort((a,b)=>(b.release_time||0)-(a.release_time||0)||(b.height||0)-(a.height||0)).slice(0,25);
  const out=[];let done=0,why='',next=0;KMvids=cl.length;KMbad=0;
  /*vier zugleich; ein Fehler wird gezählt und angezeigt, nicht verschluckt*/
  const run=async()=>{while(next<cl.length){const c=cl[next++];
   try{const j=await (await fetch('/api/comments?claim_id='+c.claim_id+'&page=1')).json();if(!j||!j.ok)throw new Error((j&&j.error)||V.km_err);
    (j.items||[]).forEach(x=>{x.claim_id=c.claim_id;x.vtitle=c.title||c.name;out.push(x)})}catch(e){KMbad++;why=why||e.message||V.km_err}
   done++;m.textContent=tr('lade')+' '+done+'/'+cl.length+' …'}};
  await Promise.all([run(),run(),run(),run()]);
  KM=out.sort((a,b)=>b.time-a.time);KMshown=KMPAGE;KMat=Date.now();kmPaint();
  if(KMbad){if(KMbad>=KMvids)m.textContent='';fb.textContent=tr(KMbad>=KMvids?'Die Kommentare lassen sich gerade nicht laden':'Nicht bei allen Videos geladen')+' ('+(KMvids-KMbad)+'/'+KMvids+'): '+tr(why)}
  const mx=KM.reduce((a,c)=>Math.max(a,c.time),0);try{if(mx)localStorage.setItem('kmseen',String(Math.max(KMseen,mx)))}catch(e){}
 }catch(e){m.textContent='';fb.textContent=tr('Deine Videos lassen sich gerade nicht laden')+': '+tr(e.message||V.km_err)}finally{kmBusy=false;$('km_load').disabled=false}}
/*Reiter geöffnet: von selbst laden, höchstens alle zwei Minuten*/
{const cs=window.crSet;window.crSet=function(k){const r=cs.apply(this,arguments);if(k==='km'&&Date.now()-KMat>120000)kmLoad();return r}}
$('km_load').onclick=()=>kmLoad(true);$('km_own').onchange=kmPaint;$('km_more').onclick=()=>{KMshown+=KMPAGE;kmPaint()};
})();
