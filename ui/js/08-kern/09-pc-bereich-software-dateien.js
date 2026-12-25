/* ---- PC-Bereich: Software, Dateien ---- */
const PC_ZIP=new Set(['zip','cbz','jar','apk','3mf','docx','xlsx','pptx','odt','epub','whl','aab','xpi']),PC_IMG=new Set(['png','jpg','jpeg','gif','webp','avif','bmp']),PC_TXT=new Set(['txt','md','log','json','csv','xml','ini','cfg','yml','yaml','py','js','ts','c','h','cpp','rs','go','java','sh','bat','html','css','gcode','nfo']);
const PC_EXE=new Set(['exe','msi','bat','cmd','scr','com','ps1','vbs','sh','run','jar','apk','dmg','pkg','deb','rpm','appimage','appx','msix','lnk','js','bin']);
const PC_WEAP=/\b(ar-?15|ar-?10|ak-?47|ak-?74|fgc-?9|fgc-?2|ghost[\s_-]?gun|firearms?|handguns?|pistol|rifle|shotgun|suppressor|silencer|glock|lower[\s_-]?receiver|fosscad|fcg|auto[\s_-]?sear|lightning[\s_-]?link|full[\s_-]?auto|liberator|schusswaffe|waffen?|3d2a|sbr|smg|9\s?mm|\.223|5\.56)\b/i;
function pcWeapHide(){try{return localStorage.getItem('pcweap')!=='0'}catch(e){return true}}
function pcIsWeap(x){return PC_WEAP.test([x.title,x.name,x.file_name,(x.tags||[]).join(' ')].join(' '))}
/* Vor jedem Laden/Vorschau: Datei nicht anbieten, außer sie liegt schon auf dem Node oder du hast sie bereitgestellt */
async function pcPrep(x){if(x.local||x._prep||!x.sd_hash)return;x._prep=true;try{await fetch('/api/offer?sd='+x.sd_hash+'&on=0',{method:'POST'})}catch(e){}}
/* 3D-Druck-Dateien sind in dieser Version nicht vorgesehen und werden in allen PC-Listen übersprungen */
function pcIs3d(x){const e=(/\.([a-z0-9]{1,8})$/i.exec(x.file_name||'')||[])[1]||'';if(['stl','3mf','obj','step','stp','iges','igs','glb','gltf','fbx','blend','amf','scad','f3d','gcode'].includes(e.toLowerCase()))return true;return (x.tags||[]).some(t=>/^(3d|3d-print|3d-druck|3dprint|3dprinting|stl|3mf|3d-model)$/i.test(String(t)))}
function pcExt(x){const m=/\.([a-z0-9]{1,8})$/i.exec(x.file_name||'');return m?m[1].toLowerCase():''}
function amtText(x){const a=+x.amount||0,s=Math.max(0,(+x.effective_amount||0)-a);return[a?'Einlage '+lbcS(a):'',s?'Support '+lbcS(s):''].filter(Boolean).join(' · ')}
function amtLine(x){const t=amtText(x);return t?el('div','pcamt',t):null}
function tipBtns(x,into){if(GUEST||!x.claim_id||!x.name)return;const t=x.title||x.name;const a=el('button','alt','Tip');a.type='button';a.onclick=e=>{e.stopPropagation();tipOpen(x.name,x.claim_id,t)};into.appendChild(a);const b=el('button','alt','Unterstützen');b.type='button';b.onclick=e=>{e.stopPropagation();tipOpen(x.name,x.claim_id,t,'support')};into.appendChild(b)}
function pcTile(x,kind){metaPut(x);const e=pcExt(x),d=el('div','pct k-'+({software:'sw','3d':'3d',ai:'ai'}[kind]||'o'));
 {const pi=el('div','pci',(e==='appimage'?'app':e||'FILE').toUpperCase().slice(0,5)),ts=thumbSrc(x.thumbnail);if(ts){const im=new Image();im.alt='';im.decoding='async';im.onload=()=>{pi.textContent='';pi.style.backgroundImage='url('+ts+')';pi.classList.add('has')};im.src=ts}d.appendChild(pi)}
 const m=el('div','pcm');m.appendChild(el('div','tt',x.title||x.name));
 const cn=chanOfUrl(x.url),cid=x.channel_id,sub=[];if(x.size)sub.push(fmt(x.size));if(pcIsAi(x)){const ai=pcAiInfo(x);if(ai.params)sub.push(ai.params);if(ai.quant)sub.push(ai.quant)}if(x.release_time)sub.push(relDate(x.release_time));
 {const l=el('div','pcs');l.style.cssText='display:flex;flex-wrap:wrap;align-items:center;gap:4px 8px';if(cn&&cid)l.appendChild(pcChanChip(cid,cn));else if(cn)sub.unshift(cn);l.appendChild(document.createTextNode(sub.join(' · ')));m.appendChild(l)}
 {const al=amtLine(x);if(al)m.appendChild(al)}
 const rl=kind==='software'?relOf(x):relParse(x.description);if(rl){const g=el('div','pcg');[rl.version,[rl.os,rl.cpu].filter(Boolean).join(' ')].filter(Boolean).forEach(t=>g.appendChild(el('i','',t)));m.appendChild(g)}
 const tg=rl?[]:(x.tags||[]).slice(0,3);if(tg.length){const g=el('div','pcg');tg.forEach(t=>g.appendChild(el('i','',t)));m.appendChild(g)}
 d.appendChild(m);d.onclick=()=>pcOpen(x);return d}
function pcGoChan(cid,cn){rdClose();pcClose();showTab('suchen');window.scrollTo(0,0);loadChannel(cid,0,cn)}
function pcChanChip(cid,cn){const kb=el('button','chip');kb.type='button';kb.title='Kanal öffnen';kb.appendChild(document.createTextNode(cn+' '));kb.appendChild(el('span','chv','›'));kb.onclick=e=>{e.stopPropagation();pcGoChan(cid,cn)};return kb}

