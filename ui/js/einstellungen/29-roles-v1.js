/*ROLES-V1*/
(function(){
const H=document.documentElement,card=document.getElementById('rolecard');if(!card)return;
const KEYS=['view','cr','se','br'];let st={};
try{st=JSON.parse(localStorage.getItem('roles')||'null')||{}}catch(e){}
let showall=false;try{showall=localStorage.getItem('rall')==='1'}catch(e){}
const msg=document.getElementById('rl_msg'),all=document.getElementById('rl_all'),warn=document.getElementById('rl_warn');
const dlg=document.getElementById('brdlg'),chk=document.getElementById('br_chk'),okb=document.getElementById('br_ok');
function acked(){try{return localStorage.getItem('brack')==='1'}catch(e){return false}}
let after=null;function openDlg(cb){after=cb||null;chk.checked=false;okb.disabled=true;const r=dlg.querySelector('input[name=bra0][value=invited]');if(r)r.checked=true;dlg.classList.add('on')}
/*Zugang schon einmal gewählt? Dann reicht der gelesene Hinweis*/
async function brAsk(cb){let set=false;try{const j=await (await fetch('/api/capabilities')).json();set=!!(j&&j.way&&j.way.access)}catch(e){}if(set&&acked())cb();else openDlg(cb)}
window.brAsk=brAsk;
/*Die Haken zeigen, was der Node wirklich tut, auch wenn die Rolle an anderer Stelle gewechselt wurde*/
let touched=0;window.rlSync=w=>{if(!w||Date.now()-touched<15000)return;const v=w.viewer===undefined?w.giving==='viewer':!!w.viewer,n={view:v,se:!v&&w.role!=='plain',br:!v&&w.role==='serve'};if(['view','se','br'].some(k=>!!st[k]!==n[k])){Object.assign(st,n);if(v)st.cr=false;save();apply()}};
function closeDlg(){dlg.classList.remove('on')}
chk.addEventListener('change',()=>{okb.disabled=!chk.checked});
document.getElementById('br_no').addEventListener('click',closeDlg);
dlg.addEventListener('click',e=>{if(e.target===dlg)closeDlg()});
okb.addEventListener('click',()=>{if(!chk.checked)return;try{localStorage.setItem('brack','1')}catch(e){}const go=after,r=dlg.querySelector('input[name=bra0]:checked');closeDlg();fetch('/api/settings',{method:'POST',body:JSON.stringify({bridge_access:r?r.value:'invited'})}).catch(()=>{}).then(()=>{if(go)go()})});
const brOn=()=>{touched=Date.now();const was=!!st.view;st.view=false;st.se=true;st.br=true;if(was)leaveView();save();apply();if(window.rlNode)rlNode(st)};
function leaveView(){let o=null;try{o=localStorage.getItem('rvisoff')}catch(e){}if(o==='1'){vis(1);try{localStorage.removeItem('rvisoff')}catch(e){}}}
function save(){try{localStorage.setItem('roles',JSON.stringify(st));localStorage.setItem('rall',showall?'1':'0')}catch(e){}}
function hiddenTabs(){return[];const h=[];
 if(!st.cr)h.push('kanal','upload','wallet');
 if(!st.cr&&!st.se&&!st.br)h.push('node');
 if(!st.se&&!st.br)h.push('netz');return h}
function apply(){
 const any=KEYS.some(k=>st[k]);
 H.classList.toggle('rlon',any);H.classList.toggle('rlall',!!showall);
 ['cr','se','br'].forEach(k=>H.classList.toggle('rl-'+k,!!st[k]));H.classList.toggle('rl-vo',!!st.view);
 card.querySelectorAll('input[data-r]').forEach(i=>{i.checked=!!st[i.dataset.r];i.parentNode.classList.toggle('on',i.checked)});
 all.checked=showall;warn.hidden=!st.br;
 try{const T=x=>window.tr?window.tr(x):x;let vb=document.getElementById('vband');
  if(st.view&&!(typeof GUEST!=='undefined'&&GUEST)){if(!vb){vb=document.createElement('div');vb.id='vband';vb.className='sm mut';vb.style.cssText='margin:6px 12px;padding:8px 12px;border-radius:12px;background:var(--soft);display:flex;gap:10px;align-items:center;justify-content:space-between';
    const t=document.createElement('span');t.id='vband_t';const b=document.createElement('button');b.className='alt';b.textContent=T('Ändern');b.onclick=()=>{if(window.showTab)showTab('mitmachen')};vb.appendChild(t);vb.appendChild(b);const top=document.querySelector('.top');if(top)top.insertAdjacentElement('afterend',vb)}}
  else if(vb)vb.remove();vbT()}catch(e){}
 const cur=document.querySelector('section[data-tab]:not([hidden])');
 if(cur&&hiddenTabs().indexOf(cur.dataset.tab)>=0&&window.showTab)showTab('mitmachen');
}
/*Der Text hängt davon ab, ob Gesehenes weitergegeben wird*/
function vbT(){const t=document.getElementById('vband_t');if(!t)return;const x=(window.tr||(z=>z))(typeof shareOn==='function'&&shareOn()?'Zuschauer-Modus: Gesehenes wird nach einem Tag ohne Nutzung gelöscht. Was vorher schon da war, bleibt.':'Zuschauer-Modus: Gesehenes wird nach 6 Stunden ohne Nutzung gelöscht. Was vorher schon da war, bleibt.');if(t.textContent!==x)t.textContent=x}
setInterval(vbT,3000);
function vis(v){try{const a=fetch('/api/settings',{method:'POST',body:JSON.stringify({viewer_mode:v?'0':'1'})}).catch(()=>{});fetch('/api/visible/'+v,{method:'POST'}).then(async()=>{await a;msg.textContent=(window.tr||function(x){return x})('Gespeichert, gilt sofort.')}).catch(()=>{})}catch(e){}}
card.querySelectorAll('input[data-r]').forEach(i=>i.addEventListener('change',()=>{
 const k=i.dataset.r,on=i.checked,was=!!st.view;touched=Date.now();
if(k==='br'&&on){i.checked=false;brAsk(brOn);return}
 if(k==='view'){KEYS.forEach(x=>st[x]=false);st.view=on}
 else{st.view=false;st[k]=on;if(k==='br'&&on)st.se=true;if(k==='se'&&!on)st.br=false}
 if(st.view&&!was){vis(0);try{localStorage.setItem('rvisoff','1')}catch(e){}}
 else if(!st.view&&was)leaveView();
 save();apply();if((k==='se'||k==='br')&&window.rlNode)rlNode(st)}));
all.addEventListener('change',()=>{showall=all.checked;save();apply()});
var go=document.getElementById('rl_go');if(go)go.addEventListener('click',()=>{if(window.showTab)showTab('abos')});
apply();
})();
