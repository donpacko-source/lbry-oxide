/*Neue Version von LBRY Oxide: Glocke, Zeile auf der Node-Seite, Schalter in den Einstellungen. Nachsehen tut der Node (newver.rs)*/
let NV=null;
/*Dorthin, wo es die Version gibt: Projektseite in der App oder GitHub*/
function newVerGo(){if(!NV)return;if(NV.via==='lbry'&&NV.channel&&typeof projOpen==='function'){projOpen(NV.channel,NV.project,'');return}const a=el('a');a.href=NV.url;a.target='_blank';a.rel='noopener noreferrer';document.body.appendChild(a);a.click();a.remove()}
async function newVer(){if(GUEST)return;try{const j=await (await fetch('/api/update')).json();if(!j.ok)return;NV=j}catch(e){return}
 $('nv_row').hidden=!NV.newer;$('nv_ver').textContent=NV.version;$('nv_set').hidden=!NV.own;$('set_new').checked=NV.on;if(window.nodeDev)nodeDev();
 if(NV.newer&&window.bellPush)window.bellPush({id:'up:'+NV.version,t:Math.floor(Date.now()/1000),cid:'',n:NV.project,x:T0('Version')+' '+NV.version+' '+T0('ist da')+'. '+T0('Du hast')+' '+NV.own+'.',v:'',k:'update'})}
if(!GUEST){$('nv_go').onclick=newVerGo;
 $('set_new').onchange=async e=>{const on=e.target.checked;try{const j=await (await fetch('/api/settings',{method:'POST',body:JSON.stringify({update_hint:on?'1':'0'})})).json();if(!j.ok)throw 0}catch(x){e.target.checked=!on}newVer()};
 setTimeout(newVer,6000);setInterval(()=>{if(!document.hidden)newVer()},3600000)}
