/*KAPITEL-V1: Kapitel aus der Beschreibung lesen und im Player zeigen. Das Formular dazu steht im Creator-Studio (24b).*/
(function(){
const $=id=>document.getElementById(id);
if(typeof playDesc!=='function'||!$('pchan'))return;
const raw=(t,c)=>window.rawEl?window.rawEl(t,c):document.createTextNode(t);
function el(t,c,x,css){const e=document.createElement(t);if(c)e.className=c;if(x!=null)e.textContent=x;if(css)e.style.cssText=css;return e}
function btn(x,fn,alt){const b=el('button',alt===false?null:'alt',x);b.type='button';b.onclick=fn;return b}
const clock=s=>{s=Math.max(0,Math.floor(s));const h=Math.floor(s/3600),m=Math.floor(s/60)%60,q=String(s%60).padStart(2,'0');return h?h+':'+String(m).padStart(2,'0')+':'+q:m+':'+q};
/*Eine Kapitelzeile beginnt mit einer Zeitmarke: „2:30 Thema“. Ab zwei aufsteigenden Zeilen, die erste bei 0:00.*/
function chapLines(d){const a=[];String(d||'').split('\n').forEach(l=>{const m=/^\s*(?:[-*•]\s*)?[([]?((?:\d{1,2}:)?\d{1,2}:\d{2})[)\]]?\s*(?:[-–—:|]\s*)?(\S.*)$/.exec(l);if(!m)return;const q=m[1].split(':').map(Number);if(q[q.length-1]>59||(q.length===3&&q[1]>59))return;a.push({t:q.length===3?q[0]*3600+q[1]*60+q[2]:q[0]*60+q[1],n:m[2].trim().slice(0,100)})});return a}
function chapCheck(a,dur){if(a.length<2)return a.length?'Mindestens zwei Kapitel sind nötig.':'';if(a[0].t!==0)return'Das erste Kapitel muss bei 0:00 beginnen.';for(let i=1;i<a.length;i++)if(a[i].t<=a[i-1].t)return'Die Zeiten müssen aufsteigend sein.';if(dur>0&&a[a.length-1].t>=dur)return'Ein Kapitel liegt hinter dem Ende des Videos.';return''}
window.chapParse=d=>{const a=chapLines(d);return a.length>=2&&!chapCheck(a,0)?a:[]};
window.chapLib={lines:chapLines,check:chapCheck};
/* im Player */
const ps=el('style');ps.textContent='#pchap{margin:8px 0 2px;padding:0 12px}#pchap .cbar{display:flex;gap:3px;height:6px}#pchap .cbar i{display:block;border-radius:3px;background:var(--bd);overflow:hidden;cursor:pointer;min-width:3px}#pchap .cbar i b{display:block;height:100%;width:0;background:var(--ac,#2e9e5b)}#pchap .cnow{display:flex;justify-content:space-between;gap:10px;align-items:center;width:100%;background:none;border:0;box-shadow:none;color:inherit;padding:7px 0;font-size:13px;text-align:left;cursor:pointer}#pchap .clist button{display:grid;grid-template-columns:64px 1fr;gap:8px;width:100%;background:none;border:0;border-top:1px solid var(--bd);border-radius:0;box-shadow:none;color:inherit;padding:9px 2px;font-size:13px;text-align:left;cursor:pointer}#pchap .clist button[aria-current=true]{color:var(--ac,#2e9e5b);font-weight:650}.player.mini #pchap{display:none!important}';document.head.appendChild(ps);
const V=$('player'),pc=el('div');pc.id='pchap';pc.hidden=true;$('pchan').parentNode.insertBefore(pc,$('pchan'));
let C=[],cSd='',cOpen=false,cIx=-1,cDur=0;
function chapSeek(t){try{V.currentTime=t;const p=V.play();if(p&&p.catch)p.catch(()=>{})}catch(e){}}
function chapBuild(){pc.textContent='';cIx=-1;cDur=isFinite(V.duration)&&V.duration>0?V.duration:0;const ok=C.length>=2&&cDur>0&&C[C.length-1].t<cDur;pc.hidden=!ok;if(!ok)return;
 const bar=el('div','cbar');C.forEach((c,i)=>{const e=i+1<C.length?C[i+1].t:cDur;const s=el('i');s.style.flex=(e-c.t)+' 1 0';s.title=clock(c.t)+' '+c.n;s.appendChild(el('b'));s.onclick=()=>chapSeek(c.t);bar.appendChild(s)});pc.appendChild(bar);
 const now=btn('',()=>{cOpen=!cOpen;li.hidden=!cOpen;now.setAttribute('aria-expanded',cOpen);ar.textContent=cOpen?'▴':'▾'});now.className='cnow';const nt=el('span',null,null,'overflow:hidden;text-overflow:ellipsis;white-space:nowrap');nt.id='pchapn';const ar=el('span','mut',cOpen?'▴':'▾');now.setAttribute('aria-expanded',cOpen);now.appendChild(nt);now.appendChild(ar);pc.appendChild(now);
 const li=el('div','clist');li.hidden=!cOpen;C.forEach(c=>{const b=btn('',()=>chapSeek(c.t));b.className='';b.appendChild(el('span','mut',clock(c.t)));b.appendChild(raw(c.n));li.appendChild(b)});pc.appendChild(li);chapTick()}
function chapTick(){if(pc.hidden||!C.length)return;const t=V.currentTime||0;let ix=0;C.forEach((c,i)=>{if(t+.05>=c.t)ix=i});
 const bs=pc.querySelectorAll('.cbar b');C.forEach((c,i)=>{const e=i+1<C.length?C[i+1].t:cDur;if(bs[i])bs[i].style.width=Math.max(0,Math.min(100,(t-c.t)/(e-c.t)*100))+'%'});
 if(ix!==cIx){cIx=ix;const n=$('pchapn');n.textContent='';n.appendChild(raw(C[ix].n));pc.querySelectorAll('.clist button').forEach((b,i)=>b.setAttribute('aria-current',i===ix))}}
V.addEventListener('timeupdate',chapTick);V.addEventListener('seeked',chapTick);V.addEventListener('durationchange',()=>{if(C.length)chapBuild()});
function chapSet(sd,d){if(sd!==cSd)cOpen=false;cSd=sd;C=d==null?[]:window.chapParse(d);chapBuild()}
const pd0=playDesc;window.playDesc=async function(){const pi=playInfo;chapSet(pi?pi.sd:'',pi&&pi.desc!=null?pi.desc:null);const r=await pd0.apply(this,arguments);if(playInfo&&pi&&playInfo.sd===pi.sd&&playInfo.desc!=null&&!C.length)chapSet(pi.sd,playInfo.desc);return r};
})();
