/*CREATOR-GROUPS-V3: eine Seite. Oben Hochladen und ein Kachelfeld, darunter gleich die eigenen Inhalte. Jeder Bereich ist einen Tipp entfernt, „‹ Creator“ führt immer direkt zurück*/
(function(){
const T=x=>window.tr?window.tr(x):x;
const UP='<path d="M12 16V4M7 9l5-5 5 5"/><path d="M4 16v3a1 1 0 001 1h14a1 1 0 001-1v-3"/>';
/*Kacheln: Schlüssel, Name, Zeichen*/
const K=[['ve','Vorbereitet','<path d="M4 12l5 5L20 6"/>'],['od','Ordner','<path d="M3 6h6l2 2.5h10V19H3z"/>'],['st','Studio','<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M8 5v14M16 5v14M3 12h18"/>'],['sw','Software','<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>'],['rt','Sichern','<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M8.5 12l2.5 2.5 4.5-5"/>'],['pl','Planung','<rect x="4" y="5" width="16" height="15" rx="2"/><path d="M4 10h16M8 3v4M16 3v4"/>'],['pq','Playlists','<path d="M4 6h12M4 11h12M4 16h7"/><path d="M15 14v6l5-3z"/>'],['bk','Viele ändern','<path d="M4 20h4L19 9l-4-4L4 16z"/><path d="M13.5 6.5l4 4"/>'],['km','Kommentare','<path d="M4 5h16v11H11l-5 4v-4H4z"/>'],['sx','Statistik','<path d="M4 20h16M7 20v-7M12 20V5M17 20v-10"/>']];
/*„Sichern“ hat drei Teile nebeneinander*/
const SIC=[['rt','Odysee'],['yt','YouTube'],['sg','Status']],ALL=['pub','up','yt','sg',...K.map(k=>k[0])];
let tries=0,sec,home,hd,sub,open=false,cur='pub';
{const st=document.createElement('style');st.textContent=ALL.map(k=>'section[data-tab=upload][data-cp='+k+'] [data-cpc]:not([data-cpc='+k+'])').join(',')+'{display:none!important}'
 +'#cr_home[hidden],#cr_head[hidden],#cr_sub[hidden]{display:none}#cr_home{margin:4px 0 18px}#cr_home svg{width:20px;height:20px;flex:none;fill:none;stroke:currentColor;stroke-width:1.7;stroke-linecap:round;stroke-linejoin:round}#cr_up{display:flex;align-items:center;justify-content:center;gap:10px;width:100%;min-height:52px;font-size:15.5px;font-weight:600;border-radius:var(--rc);background:var(--glow)!important;color:var(--ac)!important;border:1px solid var(--ac)!important;box-shadow:none}#cr_grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(150px,1fr));gap:8px;margin-top:8px}#cr_grid button{display:flex;align-items:center;gap:10px;min-height:50px;min-width:0;padding:0 12px;text-align:left;font-size:14.5px;font-weight:500;background:var(--card);color:var(--fg);border:1px solid var(--bd);border-radius:var(--rc);box-shadow:none}#cr_grid button svg{stroke:var(--ac)}#cr_grid button span{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}@media(hover:hover){#cr_grid button:hover{background:var(--soft)}}#cr_back{padding:8px 14px 8px 0;color:var(--mut);background:none;border:0;box-shadow:none;font-size:15px;font-weight:500;min-height:44px}';document.head.appendChild(st)}
function paint(){if(!home)return;home.hidden=open;hd.hidden=!open;const s=open&&SIC.some(x=>x[0]===cur);sub.hidden=!s;
 [...sub.children].forEach(b=>b.classList.toggle('on',b.dataset.k===cur));if(typeof navSync==='function')setTimeout(navSync,0);if(!open&&window.crWork)window.crWork()}
/*Zurück zur Übersicht*/
window.crHome=()=>!!home&&!open&&!sec.hidden;window.crMenu=()=>{window.crSet('pub');window.scrollTo(0,0)};window.crOpen=()=>!!home&&open;
function init(){
 const old=document.getElementById('ntb_cr');sec=document.querySelector('section[data-tab=upload]');
 if(!old||!sec||!window.crSet||old.querySelectorAll('.fc').length<10){if(++tries<90)setTimeout(init,tries<30?10:300);return}
 const mk=(t,id,c)=>{const e=document.createElement(t);if(id)e.id=id;if(c)e.className=c;if(t==='button')e.type='button';return e},go=k=>()=>{window.crSet(k);window.scrollTo(0,0)},ic=p=>'<svg viewBox="0 0 24 24" aria-hidden="true">'+p+'</svg><span></span>';
 home=mk('div','cr_home','ownonly');hd=mk('div','cr_head','ownonly');sub=mk('div','cr_sub','fchips ntb ownonly');
 const up=mk('button','cr_up');up.innerHTML=ic(UP);up.lastChild.textContent=T('Video oder Datei hochladen');up.onclick=()=>{go('up')();if(window.upPick)window.upPick()};home.appendChild(up);
 home.appendChild(mk('div','cr_open'));const g=mk('div','cr_grid');K.forEach(([k,n,p])=>{const b=mk('button');b.dataset.k=k;b.innerHTML=ic(p);b.lastChild.textContent=T(n);b.onclick=go(k);g.appendChild(b)});home.appendChild(g);
 const bk=mk('button','cr_back');bk.textContent='‹ '+T('Creator');bk.onclick=window.crMenu;hd.appendChild(bk);
 SIC.forEach(([k,n])=>{const b=mk('button',null,'fc');b.dataset.k=k;b.textContent=T(n);b.onclick=go(k);sub.appendChild(b)});
 old.after(home,hd,sub);
 /*crSet('pub') ist die Übersicht mit den eigenen Inhalten, alles andere öffnet einen Bereich*/
 const cs=window.crSet;window.crSet=function(k){cur=k;open=k!=='pub';const r=cs.apply(this,arguments);paint();return r};
 const w=window.crWant;window.crWant=null;if(w&&w!=='pub'){cur=w;open=true;paint()}else{cs('pub',typeof tabNow!=='undefined'&&tabNow==='upload');paint()}
}
init();
})();
