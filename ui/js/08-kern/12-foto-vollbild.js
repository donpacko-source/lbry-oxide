/* ---- Foto-Vollbild ---- */
const LB={list:[],i:0};
const lbUrl=x=>'/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):'');
function lbOpen(list,i){LB.list=list||[];LB.i=Math.max(0,Math.min(i|0,LB.list.length-1));$('lbdlg').hidden=false;lbShow()}
function lbClose(){$('lbdlg').hidden=true;$('lbimg').removeAttribute('src')}
function lbShow(){const x=LB.list[LB.i];if(!x)return;const im=$('lbimg'),w=$('lbwait');
 $('lbcnt').textContent=(LB.i+1)+' / '+LB.list.length;{const t=$('lbtt');t.textContent=x.title||x.name||'';const at=amtText(x);if(at)t.appendChild(el('small','',at))}
 w.textContent='lädt …';w.style.display='';im.style.visibility='hidden';
 im.onload=()=>{w.style.display='none';im.style.visibility=''};im.onerror=()=>{w.textContent='Bild konnte nicht geladen werden'};
 /* Erst dem Node sagen, dass er das Bild holen soll, sonst wartet /file/ nur */
 const lbGet=async z=>{if(z.local||z._got||GUEST||!z.sd_hash)return;z._got=true;try{await pcPrep(z);await fetch('/api/get/'+z.sd_hash+'?watch=1',{method:'POST'})}catch(e){z._got=false}};
 lbGet(x).then(()=>{if(LB.list[LB.i]===x&&!$('lbdlg').hidden)im.src=lbUrl(x)});
 for(const k of [1,-1]){const n=LB.list[LB.i+k];if(n&&(n.local||n._got)&&(!n.size||n.size<8e6)){const p=new Image();p.src=lbUrl(n)}}
 $('lbprev').style.display=LB.i>0?'':'none';$('lbnext').style.display=LB.i<LB.list.length-1?'':'none';
 const bt=$('lbbot');bt.textContent='';const cn=chanOfUrl(x.url);
 if(cn&&x.channel_id){const c=el('button','chip',cn+' ›');c.type='button';c.onclick=()=>{lbClose();pcGoChan(x.channel_id,cn)};bt.appendChild(c)}
 if(!GUEST&&x.claim_id&&x.name){const tb=el('button','alt','Tip');tb.type='button';tb.onclick=()=>tipOpen(x.name,x.claim_id,x.title||x.name);bt.appendChild(tb)}
 {const sh=el('button','alt','Teilen');sh.type='button';sh.onclick=()=>shareOpen({sd:x.sd_hash,title:x.title||x.name,claim_id:x.claim_id,size:x.size,name:x.name,thumb:x.thumbnail||''});bt.appendChild(sh)}
 {const a=el('a','alt','Speichern');a.href=lbUrl(x);a.setAttribute('download',x.file_name||x.name||'bild');bt.appendChild(a)}}
function lbGo(d){const n=LB.i+d;if(n<0||n>=LB.list.length)return;LB.i=n;lbShow()}
$('lbtip').onclick=()=>{const x=LB.list[LB.i];if(x&&x.claim_id&&x.name)tipOpen(x.name,x.claim_id,x.title||x.name)};$('lbx').onclick=lbClose;$('lbprev').onclick=()=>lbGo(-1);$('lbnext').onclick=()=>lbGo(1);
document.addEventListener('keydown',e=>{if($('lbdlg').hidden)return;if(e.key==='Escape')lbClose();else if(e.key==='ArrowLeft')lbGo(-1);else if(e.key==='ArrowRight')lbGo(1)});
{let sx=0,sy=0,on=false;const st=$('lbstage');st.addEventListener('touchstart',e=>{if(e.touches.length!==1){on=false;return}on=true;sx=e.touches[0].clientX;sy=e.touches[0].clientY},{passive:true});
 st.addEventListener('touchend',e=>{if(!on)return;on=false;const t=e.changedTouches[0],dx=t.clientX-sx,dy=t.clientY-sy;if(Math.abs(dx)>50&&Math.abs(dx)>Math.abs(dy)*1.5)lbGo(dx<0?1:-1)},{passive:true})}
