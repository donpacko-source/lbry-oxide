/*IDBOX-V1*/
(function(){
const $=id=>document.getElementById(id),T=x=>window.tr?window.tr(x):x;
const css=document.createElement('style');css.textContent='.idbox{margin:10px 0;padding:10px 12px;border:1px solid var(--bd);border-radius:12px}.idbox .idl{font-size:13px;font-weight:600}.idbox .idv{font-family:ui-monospace,monospace;font-size:12.5px;word-break:break-all;user-select:all;margin:6px 0}.idbox .idh{font-size:12.5px;color:var(--mut)}.idbox button{width:auto;padding:5px 12px;margin-top:6px}';document.head.appendChild(css);
function box(id){let b=$(id);if(b)return b;if(id==='idbox_nz'){const a=$('sz_ex');if(!a||!a.parentNode)return null;b=document.createElement('div');b.id=id;b.className='idbox';b.hidden=true;a.parentNode.insertBefore(b,a.nextSibling)}return b}
function copy(t,btn){const ok=()=>{const o=btn.dataset.o||btn.textContent;btn.dataset.o=o;btn.textContent=T('Kopiert');setTimeout(()=>{btn.textContent=o},2000)};
 try{navigator.clipboard.writeText(t).then(ok,()=>{fb()})}catch(e){fb()}
 function fb(){const x=document.createElement('textarea');x.value=t;document.body.appendChild(x);x.select();try{document.execCommand('copy')}catch(e){}x.remove();ok()}}
function paint(b,lab,id,hint){const sig=lab+id;if(b.dataset.s===sig)return;b.dataset.s=sig;b.textContent='';
 const l=document.createElement('div');l.className='idl';l.textContent=T(lab);b.appendChild(l);
 const v=document.createElement('div');v.className='idv';v.textContent=id;b.appendChild(v);
 const h=document.createElement('div');h.className='idh';h.textContent=T(hint);b.appendChild(h);
 const k=document.createElement('button');k.type='button';k.className='alt';k.textContent=T('ID kopieren');k.onclick=()=>copy(id,k);b.appendChild(k);b.hidden=false}
async function tick(){
 let st;try{st=await (await fetch('/api/bridge')).json()}catch(e){return}
 const ok=st&&st.ok&&/^[0-9a-f]{64}$/i.test(st.id||'');
 const o=box('idbox_op'),n=box('idbox_nz');
 if(!ok||(st.mode!=='serve'&&st.mode!=='seed')){[o,n].forEach(x=>{if(x){x.hidden=true;x.dataset.s=''}});return}
 const same='Die ID bleibt nach Neustart und Rollenwechsel gleich, solange die Datei bridge_key.bin des Nodes erhalten bleibt.';
 if(st.mode==='serve'){if(o)paint(o,'Deine Brücken-ID',st.id,'Gib sie an Seeder weiter: Sie tragen sie im Reiter „Netz“ unter „Seeder“ bei der festen Brücke ein. '+same);if(n){n.hidden=true;n.dataset.s=''}}
 else{if(n)paint(n,'Deine Seeder-ID',st.id,'Gib sie dem Betreiber deiner Brücke, damit er dich unter „Nur Eingeladene“ einträgt. '+same);if(o){o.hidden=true;o.dataset.s=''}}
}
tick();setInterval(()=>{if(document.visibilityState==='visible')tick()},4000);
})();
