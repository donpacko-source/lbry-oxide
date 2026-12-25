/* ---- Veröffentlichen ---- */
let pubSd='',pubQuote=null,pubNameTouched=false;
let pubVid=null,pubThObj='';
function pubTagList(){const c=$('pubcat').value,u=$('pubtags').value.split(',').map(x=>x.trim().toLowerCase()).filter(Boolean);
 const all=[];if($('pubmature').checked)all.push('mature');if(c&&c!=='datei')all.push(c);u.forEach(t=>{if(!all.includes(t))all.push(t)});return all}
function pubTagPaint(){const a=pubTagList();$('pubtagn').textContent=a.length?(T0('Tags')+': '+a.slice(0,5).join(' · ')+' ('+Math.min(a.length,5)+'/5)'+(a.length>5?' – '+T0('nur die ersten 5 werden verwendet'):'')):T0('Bis zu 5 Tags, mit Komma getrennt.')}
const T0=x=>window.tr?window.tr(x):x;
function pubReset(){pubQuote=null;$('pubbox').style.display='none';$('pubpw').value='';$('pubsum').textContent=''}
async function pjson(path,obj){const r=await fetch('/api/publish/'+path,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(obj)});return r.json()}
function pubBody(){return {sd_hash:pubSd,channel:$('pubch').value,name:$('pubname').value.trim(),title:$('pubtitle').value.trim(),desc:$('pubdesc').value,thumb:$('pubthumb').value.trim(),tags:pubTagList().slice(0,5).join(', '),bid:$('pubbid').value.trim(),lang:$('publang').value,license:$('public').value,author:$('pubauth').value.trim(),w:pubVid?pubVid.w:0,h:pubVid?pubVid.h:0,dur:pubVid?pubVid.dur:0,fee_cur:$('pubcur').value,fee_amt:$('pubcur').value?$('pubamt').value.trim().replace(',','.'):''}}
function slugify(s){return s.trim().toLowerCase().replace(/[^\p{L}\p{N}]+/gu,'-').replace(/^-+|-+$/g,'').slice(0,80)}
async function pubOpen(x){
 pubSd=x.sd_hash;pubReset();$('pubdone').textContent='';$('pubmsg').textContent='';
 $('pubwho').textContent='Datei: '+x.name+' ('+fmt(x.size)+')';
 $('pubtitle').value=x.name.replace(/\.[^.]+$/,'');pubNameTouched=false;$('pubname').value=slugify($('pubtitle').value);
 const sel=$('pubch');sel.textContent='';
 try{const j=await (await fetch('/api/channel/list')).json();(j.channels||[]).forEach(c=>{const o=el('option',null,c.name);o.value=c.name;sel.appendChild(o)});chDefault(sel)}catch(e){}
 if(!sel.options.length)$('pubmsg').textContent='Du brauchst zuerst einen Kanal (oben anlegen).';
 $('pubcard').style.display='';$('pubcard').scrollIntoView({behavior:'smooth'});
 pubFresh(x);
 if(x.hint){$('pubdesc').value=x.hint;if(x.ptitle){$('pubtitle').value=x.ptitle;$('pubname').value=slugify(x.ptitle)}}
}
$('pubtitle').oninput=()=>{if(!pubNameTouched)$('pubname').value=slugify($('pubtitle').value);pubReset()};
$('pubname').oninput=()=>{pubNameTouched=true;pubReset()};
['pubdesc','pubtags','pubthumb','pubbid','pubch','pubcat','pubauth'].forEach(i=>$(i).oninput=()=>{pubReset();pubTagPaint();if(i==='pubthumb')pubThShow($('pubthumb').value.trim())});
['publang','public','pubmature','pubcat'].forEach(i=>$(i).onchange=()=>{pubReset();pubTagPaint()});

