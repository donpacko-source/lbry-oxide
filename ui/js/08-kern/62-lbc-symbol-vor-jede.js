/* ---- LBC-Symbol vor jede Betragsanzeige ---- */
(function(){
 const RX=/\bLBC\b/,SKIP=new Set(['SCRIPT','STYLE','TEXTAREA','INPUT','OPTION','TITLE','SELECT','CODE','PRE']);
 /* Neu gebaute Symbole starten sonst bei 0 Grad, waehrend die alten schon mitten in der Drehung sind: das sah aus wie Zucken. Alle laufen daher nach derselben Uhr. */
 let ICS=[],DUR=0,DT=0;
 function sync(){if(!ICS.length)return;const L=ICS;ICS=[];const n=performance.now();if(!DUR||n-DT>3000){try{DUR=parseFloat(getComputedStyle(L[0]).animationDuration)||11}catch(e){DUR=11}DT=n}const d='-'+((n/1000)%DUR).toFixed(3)+'s';L.forEach(i=>{i.style.animationDelay=d})}
 function fix(t){
  const p=t.parentNode;if(!p||SKIP.has(p.nodeName)||(p.classList&&p.classList.contains('lbcw'))||(p.closest&&p.closest('.cmtext,.lvcl,.fdt,[translate=no]')))return;
  if(window.tr&&!(window.trNo&&t.parentNode&&t.parentNode.closest&&t.parentNode.closest(window.trNo))){const r0=window.tr(t.nodeValue);if(r0!==t.nodeValue)t.nodeValue=r0}const v=t.nodeValue;if(!RX.test(v))return;
  /*Im Handel stehen überall Beträge: dort bleibt das drehende Symbol weg (wie in der App), übersetzt wird trotzdem*/
  if(p.closest&&p.closest('#kd_card'))return;
  const f=document.createDocumentFragment(),re=/(\d[\d.,]*\s*)?\bLBC\b/g;let last=0,m;
  while((m=re.exec(v))){
   if(m.index>last)f.appendChild(document.createTextNode(v.slice(last,m.index)));
   const w=document.createElement('span');w.className='lbcw';
   if(m[1])w.appendChild(document.createTextNode(m[1]));
   const ic=document.createElement('span');ic.className='lbci';ICS.push(ic);w.appendChild(ic);w.appendChild(document.createTextNode('LBC'));f.appendChild(w);
   last=m.index+m[0].length}
  if(last<v.length)f.appendChild(document.createTextNode(v.slice(last)));
  p.replaceChild(f,t);sync()}
 function walk(n){
  if(n.nodeType===3){fix(n);return}
  if(n.nodeType!==1||SKIP.has(n.nodeName)||n.classList.contains('lbcw'))return;
  const w=document.createTreeWalker(n,NodeFilter.SHOW_TEXT),L=[];while(w.nextNode())L.push(w.currentNode);L.forEach(fix)}
 new MutationObserver(ms=>{ms.forEach(m=>{if(m.type==='characterData')fix(m.target);else m.addedNodes.forEach(walk)})})
  .observe(document.body,{childList:true,subtree:true,characterData:true});
 walk(document.body)})();

