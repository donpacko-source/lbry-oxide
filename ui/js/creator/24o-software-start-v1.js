/*SOFTWARE-START-V2: Oben das Projekt, daneben Release, README, Quellcode, Projektseite und Spiegel als Reiter. Das zuletzt benutzte Projekt steht schon da*/
(function(){
const C=window.swCore,box=$('sw_home');if(!C||!box||GUEST)return;box.translate=false;
const T=T0,{btn,lab,inp}=C,day=t=>new Date(t*1000).toLocaleDateString(),LS='sw_projects';
const TAB=[['rel','Release'],['rm','README'],['gc','Quellcode'],['view','Projektseite'],['sp','Spiegel']];
/*Eigene Merkliste: Projekte, zu denen noch nichts veröffentlicht ist, und ihre GitHub-Adresse*/
const mem=()=>{try{const l=JSON.parse(localStorage.getItem(LS)||'[]');return Array.isArray(l)?l.filter(p=>p&&p.project):[]}catch(e){return[]}},store=l=>{try{localStorage.setItem(LS,JSON.stringify(l.slice(-200)))}catch(e){}};
const keep=(project,source)=>{const l=mem(),o=l.find(p=>relKey(p.project)===relKey(project));if(o){if(source)o.source=source}else l.push({project,source:source||''});store(l)};
let P=new Map(),tab='rel',tok=0,neuOn=false;window.swCtx=null;
const bar=el('div'),pick=el('select'),add=btn('Neu',()=>neu(),true),tabs=el('div','fchips'),info=el('div','sm mut');bar.id='sw_bar';pick.id='sw_pick';pick.setAttribute('aria-label',T('Projekt'));add.id='sw_new';info.id='sw_info';
{const r=el('div');r.style.cssText='display:flex;gap:8px;align-items:center;margin-top:10px';pick.style.cssText='flex:1;min-width:0;'+C.css.replace('width:100%;','').replace('margin-top:4px','');add.style.margin='0';r.append(pick,add);tabs.style.cssText='margin:10px 0 4px;flex-wrap:nowrap;overflow-x:auto;scrollbar-width:none';info.style.cssText='line-height:1.5;overflow-wrap:anywhere';bar.append(r,tabs,info);box.parentNode.insertBefore(bar,box);bar.hidden=true}
TAB.forEach(([k,n])=>{const b=el('button','fc',T(n));b.type='button';b.id='sw_go_'+k;b.dataset.k=k;b.onclick=()=>show(k);tabs.appendChild(b)});
pick.onchange=()=>{const p=P.get(pick.value);if(p)use(p,tab==='sp'||tab==='view'?'rel':tab)};
window.swLink=src=>{const c=window.swCtx;if(c){c.source=src;keep(c.project,src)}};
const put=(project,source,o)=>{const k=relKey(project),x=P.get(k)||{project,source:'',pub:false};if(source&&!x.source)x.source=source;P.set(k,Object.assign(x,o))};
function list(){const c=window.swCtx,k=c&&relKey(c.project);pick.textContent='';[...P.values()].sort((a,b)=>a.project.localeCompare(b.project)).forEach(p=>{const o=el('option',null,p.project);o.value=relKey(p.project);o.selected=o.value===k;pick.appendChild(o)})}
function use(p,k){window.swCtx={project:p.project,source:p.source||''};lsSet('sw_last',p.project);list();show(k||'rel')}
/*Von außen direkt zu einem Teil eines Projekts*/
window.swKeep=keep;window.swGo=(k,project,source)=>{++tok;const o=mem().find(p=>relKey(p.project)===relKey(project));put(project,source||(o&&o.source)||'');const p=P.get(relKey(project));if(source)p.source=source;use(p,k)};
function show(k){const old=tab;tab=k;neuOn=false;const c=window.swCtx;bar.hidden=false;tabs.hidden=info.hidden=false;pick.parentNode.hidden=!P.size;[...tabs.children].forEach(b=>b.classList.toggle('on',b.dataset.k===k));
 if(old==='rm'&&k!=='rm'&&window.rmFlush)window.rmFlush();
 window.swPane(k==='view'?'home':k);if(k==='sp'){info.textContent='';window.spShow();return}
 if(!c){neu();return}
 if(k==='rel')window.swRel(c);else if(k==='rm')window.rmShow(c.project);else if(k==='gc')window.gcShow(c);state(c)}
/*Was der aktive Kanal zu einem Projekt schon veröffentlicht hat*/
async function facts(cid,project){if(!cid)return{l:[],r:[],s:[]};const[l,r,s]=await Promise.all([relList(cid,project),relReadmes(cid,project),relSources(cid,project)]);return{l,r,s}}
const topV=l=>{const a=l.filter(z=>!relDead(z.r)),b=a.length?a:l;return(b.find(z=>!/-/.test(z.r.version))||b[0]).r.version};
/*Eine Zeile zum Stand, bei „Projektseite“ zusätzlich der Weg dorthin*/
async function state(c){const me=++tok,a=activeCh(),k=tab;info.textContent=T('Lädt')+' …';if(k==='view')box.textContent='';
 let f={l:[],r:[],s:[]},off=false;try{f=await facts(a&&a.claim_id,c.project)}catch(e){off=true}if(me!==tok||neuOn)return;
 const src=[...f.l,...f.s].map(z=>z.r.source).find(Boolean),any=f.l.length||f.s.length||f.r.length,b=[];if(src&&!c.source){c.source=src;if(k==='rel'&&!$('sw_repo').value)window.swRel(c)}
 if(f.l.length)b.push(T('Neueste Version')+' '+topV(f.l));if(f.r.length)b.push('README '+T('vom')+' '+day(f.r[0].x.release_time));if(f.s.length)b.push(T('Quellcode')+' '+T('vom')+' '+day(f.s[0].x.release_time));
 info.textContent=off?T('Der Kanal ist gerade nicht erreichbar.'):b.join(' · ')||T('Noch nichts veröffentlicht');
 if(!off&&!any&&mem().some(p=>relKey(p.project)===relKey(c.project))){const x=btn('Aus der Liste entfernen',()=>{store(mem().filter(p=>relKey(p.project)!==relKey(c.project)));P.delete(relKey(c.project));window.swCtx=null;window.swHome()},true);x.id='sw_rm';x.style.cssText='background:none;border:0;box-shadow:none;padding:0 0 0 10px;color:var(--mut);text-decoration:underline;font:inherit;min-height:0';info.appendChild(x)}
 if(k==='view'){if(f.l.length||f.s.length){const v=btn('Projektseite ansehen',()=>projOpen(a.claim_id,c.project,a.name));v.id='sw_view';v.style.marginTop='12px';box.appendChild(v);projOpen(a.claim_id,c.project,a.name)}else{const n=el('div','sm mut',T('Die Projektseite gibt es, sobald ein Release oder der Quellcode veröffentlicht ist.'));n.style.marginTop='12px';box.appendChild(n)}}}
/*Projekte sammeln: erst die gemerkten, dann Entwürfe, dann was der Kanal veröffentlicht hat*/
window.swHome=async()=>{const me=++tok,a=activeCh(),last=relKey(lsGet('sw_last',''));P=new Map();mem().forEach(p=>put(p.project,p.source));
 try{((await (await fetch('/api/readme')).json()).items||[]).forEach(d=>put(d.project,''))}catch(e){}if(me!==tok)return;
 const first=()=>P.get(last)||[...P.values()].sort((x,y)=>x.project.localeCompare(y.project))[0];
 let off=false;const wait=!P.has(last);if(!wait)use(P.get(last),'rel');else{bar.hidden=true;window.swPane('home');box.textContent=T('Lädt')+' …'}const now=tok;
 if(a)try{(await relChan(a.claim_id)).forEach(z=>{if(!z.r.auto&&!z.r.mirror)put(z.r.project,z.r.source,{pub:true})})}catch(e){off=true}
 if(!wait){list();return}if(now!==tok)return;const p=first();if(p)use(p,'rel');else neu(off)};
function neu(off){++tok;neuOn=true;bar.hidden=!P.size;tabs.hidden=info.hidden=true;if(tab==='rm'&&window.rmFlush)window.rmFlush();tab='neu';window.swPane('home');box.textContent='';
 const g=inp('','name/projekt oder GitHub-Adresse',200),n=inp('','So heißt es überall, zum Beispiel Mein Tool',60),m=el('div','sm');g.id='nw_repo';g.autocapitalize='none';n.id='nw_name';m.style.marginTop='8px';let own=false;n.oninput=()=>{own=!!n.value};const rp=()=>(/^(?:https?:\/\/)?(?:www\.)?(?:github\.com\/)?([\w.-]+\/[\w.-]+?)(?:\.git)?(?:[/?#].*)?$/i.exec(g.value.trim())||[])[1]||'';g.oninput=()=>{const r=rp();if(!own&&r)n.value=r.split('/')[1]};
 const b=btn('Weiter',()=>{const r=rp(),p=n.value.replace(/\s+/g,' ').trim();if(g.value.trim()&&!r){m.textContent=T('Gib das Projekt als name/projekt ein, zum Beispiel lbryio/lbcd');return}if(!p){m.textContent=T('Gib einen Namen ein');n.focus();return}const s=r?'https://github.com/'+r:'';keep(p,s);window.swGo('rel',p,s)});b.id='nw_go';
 const row=el('div','inl');row.style.marginTop='14px';row.appendChild(b);if(window.swCtx)row.appendChild(btn('Abbrechen',()=>show('rel'),true));else{const s=btn('Fremde Projekte spiegeln',()=>show('sp'),true);s.id='nw_sp';row.appendChild(s)}
 const hd=el('div','sm',T('Neues Projekt'));hd.style.cssText='font-weight:600;margin-top:14px';box.append(hd);if(off===true)box.append(el('div','sm mut',T('Der Kanal ist gerade nicht erreichbar.')));box.append(lab('GitHub-Projekt (freiwillig)',g),lab('Name des Projekts',n),el('div','sm mut',T('Der Name verbindet Release, README und Quellcode. Ändere ihn später nicht mehr.')),row,m)}
})();
