/*RELEASE-V1: Release-Angaben beim Veröffentlichen von Software. Kommen als lesbarer Block ans Ende der Beschreibung*/
(function(){
const cat=$('pubcat');if(!cat)return;const T=x=>window.tr?window.tr(x):x,LK='rel_last';
const P='style="margin-top:6px;width:100%;padding:11px;border-radius:10px;border:1px solid var(--bd);background:var(--card);color:var(--fg)"';
const box=document.createElement('div');box.id='rel_box';box.hidden=true;box.style.cssText='background:var(--soft);border-radius:14px;padding:12px 14px;margin-top:8px';
box.innerHTML='<b class="sm">Release-Angaben</b><div class="sm mut" style="margin-top:2px">So findet jeder die passende Datei und sieht, was neu ist. Veröffentliche für jedes System eine eigene Datei mit demselben Projektnamen.</div>'
+'<input id="rel_proj" maxlength="60" placeholder="Projekt (immer gleich schreiben)" autocomplete="off" '+P+'><input id="rel_ver" maxlength="40" placeholder="Version, z. B. 1.2.0" autocomplete="off" autocapitalize="none" '+P+'>'
+'<div style="display:grid;grid-template-columns:1fr 1fr;gap:8px"><select id="rel_os" aria-label="Betriebssystem" '+P+'><option value="">System: egal</option><option>Windows</option><option>Linux</option><option>macOS</option><option>Android</option></select><select id="rel_cpu" aria-label="Prozessor" '+P+'><option value="">Prozessor: egal</option><option value="x86-64">x86-64 (PC)</option><option value="ARM64">ARM64 (Handy, Raspberry Pi)</option><option>x86</option><option>ARM</option></select></div>'
+'<textarea id="rel_chg" rows="3" maxlength="900" placeholder="Was ist neu? (optional)" '+P+'></textarea><div id="rel_sum" class="sm mut" style="margin-top:6px;word-break:break-all"></div>';
cat.insertAdjacentElement('afterend',box);
const F={project:$('rel_proj'),version:$('rel_ver'),os:$('rel_os'),cpu:$('rel_cpu'),changes:$('rel_chg')},sum=$('rel_sum');
let sha='',shaErr='',tit=false,auto='',run=0;
const on=()=>cat.value==='software'&&!box.hidden,vals=()=>({project:F.project.value.trim(),version:F.version.value.trim(),os:F.os.value,cpu:F.cpu.value,changes:F.changes.value.trim(),sha256:sha});
const used=()=>on()&&(F.project.value.trim()||F.version.value.trim());
function paint(){box.hidden=cat.value!=='software';if(box.hidden)return;sum.textContent=sha?'SHA-256: '+sha:shaErr?T('Prüfsumme nicht möglich')+': '+shaErr:T('Prüfsumme wird berechnet')+' …'}
/*Titel und Adresse vorschlagen, solange du sie nicht selbst geschrieben hast*/
function name(){if(!used()||tit)return;const v=vals(),t=[v.project,v.version].filter(Boolean).join(' ')+(v.os?' ('+[v.os,v.cpu].filter(Boolean).join(', ')+')':'');if(!t)return;$('pubtitle').value=t.slice(0,200);if(!pubNameTouched)$('pubname').value=slugify([v.project,v.version,v.os,v.cpu].filter(Boolean).join('-'))}
$('pubtitle').addEventListener('input',()=>{tit=true});
Object.values(F).forEach(e=>e.addEventListener('input',()=>{name();pubReset();pubTagPaint()}));cat.addEventListener('change',()=>{paint();name();if(on()&&!sha)hash()});
async function hash(){const me=++run,sd=pubSd;sha='';shaErr='';paint();if(!on()||!sd)return;
 try{for(;;){const j=await (await fetch('/api/filehash?sd='+sd,{method:'POST'})).json();if(me!==run)return;if(!j.ok||j.error)throw new Error(j.error||'');if(!j.running){sha=j.sha256;break}sum.textContent=T('Prüfsumme wird berechnet')+' … '+(j.total?Math.round(100*j.done/j.total)+' %':'');await new Promise(r=>setTimeout(r,700))}}
 catch(e){if(me!==run)return;shaErr=(e&&e.message)||T('nicht erreichbar')}paint();pubReset()}
/*Beim Öffnen: Programmdateien erkennen und Angaben vorschlagen*/
const po=window.pubOpen;window.pubOpen=async function(x){tit=false;Object.values(F).forEach(e=>e.value='');run++;sha='';shaErr='';const r=await po.apply(this,arguments);
 const n=x&&x.name||'',e=pcExt({file_name:n}),g=relGuess(n);
 if(!cat.value&&!(x&&x.hint)&&PC_EXE.has(e)&&!['js','bin','sh','bat','ps1','vbs','lnk'].includes(e)){cat.value='software';pubTagPaint()}
 let l={};try{l=JSON.parse(localStorage.getItem(LK)||'{}')||{}}catch(er){}
 F.version.value=g.version;F.os.value=g.os;F.cpu.value=g.cpu;
 if(l.project&&n.toLowerCase().replace(/[^a-z0-9]/g,'').startsWith(String(l.key||''))&&l.key){F.project.value=l.project;if(l.version===g.version||!g.version){F.version.value=l.version;F.changes.value=l.changes||''}}
 else F.project.value=on()||PC_EXE.has(e)?n.replace(/\.[^.]+$/,'').split(/[-_ ]v?\d|[-_ ](?:win|linux|mac|android|x86|x64|arm|setup|installer)/i)[0].replace(/[-_]+/g,' ').trim():'';
 paint();if(!(x&&x.ptitle))name();pubTagPaint();if(on())hash();return r};
/*Beschreibung und Tags*/
const pb=window.pubBody;window.pubBody=function(){const b=pb.apply(this,arguments);if(used())b.desc=relBuild(b.desc,vals());return b};
const tl=window.pubTagList;window.pubTagList=function(){const a=tl.apply(this,arguments);if(used()&&F.os.value){const o=F.os.value.toLowerCase();if(!a.includes(o))a.splice(a.indexOf('software')+1,0,o)}return a};
/*Vor dem Prüfen: Angaben vollständig?*/
$('pubcard').addEventListener('click',e=>{if(e.target!==$('pubprev')||!used())return;const v=vals(),L=relBuild($('pubdesc').value,v).length;
 const m=!v.project||!v.version?'Bitte Projekt und Version angeben oder beide leer lassen':!sha&&!shaErr?'Einen Moment, die Prüfsumme wird noch berechnet':L>1500?'Beschreibung und Neuerungen sind zusammen zu lang':'';
 if(m){e.stopPropagation();e.preventDefault();$('pubmsg').textContent=T(m)+(L>1500&&v.project&&v.version?' ('+L+' / 1500)':'')}},true);
/*Nach dem Senden für die nächste Datei desselben Projekts merken*/
new MutationObserver(()=>{if(/^Gesendet|^Sent/.test($('pubdone').textContent)&&used()){const v=vals();try{localStorage.setItem(LK,JSON.stringify({project:v.project,version:v.version,changes:v.changes,key:v.project.toLowerCase().replace(/[^a-z0-9]/g,'')}))}catch(e){}}}).observe($('pubdone'),{childList:true,characterData:true,subtree:true});
paint()})();
