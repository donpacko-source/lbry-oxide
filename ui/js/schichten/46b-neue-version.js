/*Neue Version von LBRY Oxide: Zeile auf der Node-Seite. Nachsehen tut der Node (newver.rs), in der Glocke meldet er es selbst (notes.rs)*/
let NV=null;
/*Dorthin, wo es die Version gibt: Projektseite in der App oder GitHub*/
function newVerGo(){if(!NV)return;if(NV.via==='lbry'&&NV.channel&&typeof projOpen==='function'){projOpen(NV.channel,NV.project,'');return}const a=el('a');a.href=NV.url;a.target='_blank';a.rel='noopener noreferrer';document.body.appendChild(a);a.click();a.remove()}
async function newVer(){if(GUEST)return;try{const j=await (await fetch('/api/update')).json();if(!j.ok)return;NV=j}catch(e){return}
 $('nv_row').hidden=!NV.newer;$('nv_ver').textContent=NV.version;$('nv_set').hidden=!NV.own;$('set_new').checked=NV.on;if(window.nodeDev)nodeDev();}
if(!GUEST){$('nv_go').onclick=newVerGo;
 setTimeout(newVer,6000);setInterval(()=>{if(!document.hidden)newVer()},3600000)}
