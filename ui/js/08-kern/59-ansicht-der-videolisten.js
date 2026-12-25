/* ---- Ansicht der Videolisten ---- */
var vmode='big';try{const v=localStorage.getItem('vmode');if(v==='grid'||v==='list')vmode=v}catch(e){}
document.body.dataset.v=vmode;
const VSW=[['big','Groß','<rect x="4" y="4" width="16" height="7" rx="2"/><rect x="4" y="14" width="16" height="6" rx="2"/>'],['grid','Kompakt','<rect x="4" y="4" width="7" height="7" rx="1.5"/><rect x="13" y="4" width="7" height="7" rx="1.5"/><rect x="4" y="13" width="7" height="7" rx="1.5"/><rect x="13" y="13" width="7" height="7" rx="1.5"/>'],['list','Liste','<path d="M4 7h3M10 7h10M4 12h3M10 12h10M4 17h3M10 17h10"/>']];
function vswPaint(){document.querySelectorAll('.seg.vsw button').forEach(b=>b.classList.toggle('on',b.dataset.v===vmode))}
function vswSet(m){vmode=m;document.body.dataset.v=m;try{localStorage.setItem('vmode',m)}catch(e){}vswPaint()}
function vsw(){const d=el('div','seg vsw');VSW.forEach(x=>{const b=el('button');b.dataset.v=x[0];b.title=x[1];b.setAttribute('aria-label',x[1]);b.innerHTML='<svg viewBox="0 0 24 24">'+x[2]+'</svg>';b.onclick=()=>vswSet(x[0]);d.appendChild(b)});setTimeout(vswPaint,0);return d}
(function(){const a=$('discord');if(a)a.appendChild(vsw());
 const f=document.querySelector('#feedabos .inl');if(f)f.appendChild(vsw());
 const c=$('csort');if(c&&c.parentNode)c.parentNode.appendChild(vsw())})();

