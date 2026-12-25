/*Schriftart: pro Gerät (localStorage), gilt für die ganze Oberfläche über die CSS-Variable --ff.*/
(function(){
const ST={inter:'InterUI,system-ui,-apple-system,"Segoe UI",Roboto,sans-serif',system:'system-ui,-apple-system,"Segoe UI",Roboto,sans-serif',serif:'Georgia,"Times New Roman",serif',oxanium:'OxaniumUI,InterUI,system-ui,sans-serif',mono:'ui-monospace,SFMono-Regular,Menlo,Consolas,monospace'};
function apply(k){const h=document.documentElement;if(k&&ST[k]){h.style.setProperty('--ff',ST[k]);h.dataset.ff=k}else{h.style.removeProperty('--ff');delete h.dataset.ff}}
let k='';try{k=localStorage.getItem('ui:ff')||''}catch(e){}
apply(k);
const sel=document.getElementById('set_ff');
if(sel){sel.value=ST[k]?k:'';sel.addEventListener('change',()=>{const v=sel.value;try{if(v)localStorage.setItem('ui:ff',v);else localStorage.removeItem('ui:ff')}catch(e){}apply(v)})}
})();
