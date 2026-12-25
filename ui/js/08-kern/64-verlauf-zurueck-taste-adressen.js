/* ---- Verlauf: Zurück-Taste, Adressen (#/tab) ----
   Jeder Tab und jede offene Ebene (Player, Seitenmenü, Dialoge) bekommt einen Verlaufseintrag.
   Zurück schließt zuerst die oberste Ebene, dann wechselt es den Tab; die Seite wird nie neu geladen. */
const NAVT=['abos','videos','upload','pc','medien','wallet','node','settings','kanal','subs','blobs','speicher','netz','traffic','suchen','shorts','feed','mitmachen','tab'];
const NAVOV=[
 ['cr',()=>tabNow==='upload'&&!!window.crOpen&&crOpen(),()=>crMenu()],
 ['set',()=>tabNow==='settings'&&!!window.setIs&&setIs(),()=>setHome()],
 ['play',()=>{const p=$('playbox');return !!p&&p.style.display!=='none'&&!p.classList.contains('mini')},()=>playMini(true)],
 ['side',()=>{const e=$('side');return !!e&&e.classList.contains('on')&&!document.documentElement.classList.contains('docked')},()=>sideClose()],
 ['lb',()=>!!$('lbdlg')&&!$('lbdlg').hidden,()=>lbClose()],
 ['rd',()=>!!$('rddlg')&&!$('rddlg').hidden,()=>rdClose()],
 ['bk',()=>!!$('bkdlg')&&!$('bkdlg').hidden,()=>bkClose()],
 ['pc',()=>!!$('pcdlg')&&!$('pcdlg').hidden,()=>pcClose()],
 ['f',()=>!!$('fdlg')&&!$('fdlg').hidden,()=>fClose()],
 ['tip',()=>!!$('tipdlg')&&$('tipdlg').style.display==='flex',()=>$('tdclose').click()],
 ['share',()=>!!$('sharedlg')&&$('sharedlg').style.display==='flex',()=>$('shclose').click()],
 ['sh',()=>!!$('shsheet')&&$('shsheet').classList.contains('on'),()=>shCloseSheet()]
];
const NAV={ov:[],pend:false,want:null,silent:false,ok:!!(window.history&&history.pushState)};
function navUrl(t){return '#/'+t}
function navSync(){
 if(!NAV.ok||NAV.silent||NAV.pend)return;
 try{
  const V=NAVOV.filter(o=>{try{return o[1]()}catch(e){return false}}).map(o=>o[0]);
  NAV.ov=NAV.ov.filter(k=>V.includes(k)).concat(V.filter(k=>!NAV.ov.includes(k)));
  const hs=history.state,st=hs&&typeof hs.t==='string'?hs:{t:null,d:0};
  const wt=tabNow,wd=V.length,sd=st.d|0;
  if(st.t===wt&&sd===wd)return;
  if(st.t!==wt){
   if(sd>0||st.t===null)history.replaceState({t:wt,d:wd},'',navUrl(wt));
   else history.pushState({t:wt,d:wd},'',navUrl(wt));
  }else if(wd>sd){
   for(let d=sd+1;d<=wd;d++)history.pushState({t:wt,d:d},'',navUrl(wt));
  }else{
   NAV.pend=true;NAV.want=wt;history.go(wd-sd);
   setTimeout(()=>{if(NAV.pend){NAV.pend=false;navSync()}},500);
  }
 }catch(e){}
}
if(NAV.ok){
 const _showTab=showTab;
 showTab=function(n){_showTab.apply(this,arguments);navSync()};
 NAVOV.forEach(o=>{});
 const mo=new MutationObserver(()=>navSync());
 ['playbox','side','lbdlg','rddlg','bkdlg','pcdlg','fdlg','tipdlg','sharedlg','shsheet'].forEach(id=>{const e=$(id);if(e)mo.observe(e,{attributes:true,attributeFilter:['hidden','class','style']})});
 window.addEventListener('popstate',e=>{
  NAV.pend=false;
  const s=e.state,want=NAV.want;NAV.want=null;
  if(!s||typeof s.t!=='string'){try{history.replaceState({t:tabNow,d:0},'',navUrl(tabNow))}catch(x){}return}
  /* Ebene wurde geschlossen, nachdem der Tab gewechselt hat (z. B. Seitenmenü → Einstellungen): Tab behalten, neuen Eintrag anlegen */
  if(want&&want===tabNow&&s.t!==want){
   NAV.ov=[];
   try{history.replaceState({t:s.t,d:0},'',navUrl(s.t));history.pushState({t:want,d:0},'',navUrl(want))}catch(x){}
   setTimeout(navSync,0);return;
  }
  const target=s.d|0;
  while(NAV.ov.length>target){const k=NAV.ov.pop();const o=NAVOV.find(z=>z[0]===k);try{o&&o[2]()}catch(x){}}
  if(target>NAV.ov.length){try{history.replaceState({t:s.t,d:NAV.ov.length},'',navUrl(s.t))}catch(x){}}
  if(s.t!==tabNow&&NAVT.includes(s.t)&&document.querySelector('section[data-tab="'+s.t+'"]')){
   NAV.silent=true;try{_showTab(s.t);window.scrollTo(0,0)}catch(x){}NAV.silent=false;lzGo(s.t);
  }
  setTimeout(navSync,0);
 });
 /* Start: Adresse #/tab hat Vorrang vor dem gemerkten Tab; Eintrag anlegen ohne neuen Schritt */
 try{
  const m=/^#\/([a-z]+)$/.exec(location.hash||'');
  if(m&&NAVT.includes(m[1])&&m[1]!==tabNow&&document.querySelector('section[data-tab="'+m[1]+'"]')&&!GUEST){NAV.silent=true;_showTab(m[1]);NAV.silent=false}
  history.replaceState({t:tabNow,d:0},'',navUrl(tabNow));
 }catch(e){}
}

