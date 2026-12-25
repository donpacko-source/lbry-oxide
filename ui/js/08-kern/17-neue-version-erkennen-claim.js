/* ---- Neue Version erkennen (Claim hat dieselbe ID, aber einen neuen sd_hash) ---- */
const pcUpd={};let pcUpdBusy=0;
async function pcUpdCheck(nm,id,sd){const k=id,now=Date.now(),c=pcUpd[k];if(c&&now-c.t<1800000)return c.sd&&c.sd!==sd?c.item:null;
 if(pcUpdBusy>=2)return null;pcUpdBusy++;try{const j=await (await fetch('/api/resolve?u='+encodeURIComponent('lbry://'+nm+'#'+id))).json();const it=j.ok&&(j.items||[])[0];pcUpd[k]={t:now,sd:it&&it.sd_hash||'',item:it||null};return it&&it.sd_hash&&it.sd_hash!==sd?it:null}catch(e){pcUpd[k]={t:now,sd:'',item:null};return null}finally{pcUpdBusy--}}

