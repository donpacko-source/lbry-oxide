/* Themen-Chips unter der Suchleiste */
const TOPICS=['krypto','politik','gaming','musik','natur','geschichte','technik','dokus','humor','gesundheit','kochen','sport','wissenschaft'];
function topicQ(s,c){const M={krypto:'crypto',politik:'politics',gaming:'gaming',musik:'music',natur:'nature',geschichte:'history',technik:'technology',dokus:'documentary',humor:'humor',gesundheit:'health',kochen:'cooking',sport:'sports',wissenschaft:'science'};const l=String(s).split(/[,;]+/).map(x=>x.trim().toLowerCase()).filter(Boolean);if(!l.length)return s;const en=l.map(x=>M[x]||x);if(c==='en')return en.join(', ');if(c==='de')return l.join(', ');const both=l.concat(en.filter(x=>!l.includes(x)));return (both.length<=5?both:(LANG==='en'?en:l)).join(', ')}
function topicLabel(x){const E={krypto:'Crypto',politik:'Politics',gaming:'Gaming',musik:'Music',natur:'Nature',geschichte:'History',technik:'Tech',dokus:'Docs',humor:'Humor',gesundheit:'Health',kochen:'Cooking',sport:'Sports',wissenschaft:'Science'};return LANG==='en'&&E[x]?E[x]:x[0].toUpperCase()+x.slice(1)}
function tagList(){return (disc.tags||'').split(/[,;]+/).map(x=>x.trim().toLowerCase()).filter(Boolean)}
disc.tags=(disc.tags||'').split(/[,;]+/).map(x=>x.trim().toLowerCase()).filter(x=>TOPICS.includes(x)).join(', ');
function tickPaint(){const l=tagList();document.querySelectorAll('#trk .tc').forEach(c=>c.classList.toggle('on',l.includes(c.dataset.t)));tickAct()}
function tickAct(){const w=$('disctags').closest('.sin');w.classList.toggle('act',!!$('disctags').value.trim())}
(function(){const t=$('trk');
 TOPICS.forEach(x=>{const b=document.createElement('span');b.setAttribute('role','button');b.tabIndex=0;b.className='tc';b.dataset.t=x;b.textContent=topicLabel(x);
  b.onclick=()=>{let l=tagList();l=l.includes(x)?l.filter(y=>y!==x):l.concat(x);disc.tags=l.join(', ');discSave();tickPaint();discLoad(false)};t.appendChild(b)});
 $('sbar').querySelector('.sico').addEventListener('click',()=>$('disctags').focus());$('disctags').addEventListener('focus',tickAct);$('disctags').addEventListener('blur',tickAct);$('disctags').addEventListener('input',tickAct)})();
