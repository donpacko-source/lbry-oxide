/*WHITE-V1*/
function whiteApply(){const r=document.documentElement,st=r.style,L=Math.max(0,Math.min(100,parseInt(lsGet('white','100'))));const V=['--bg','--card','--soft','--bd'];
if(r.dataset.theme!=='light'||L>=100){V.forEach(k=>st.removeProperty(k));if(r.dataset.theme==='light'&&L>=100)return;return}
const h=n=>{n=Math.round(n);const x=Math.max(0,Math.min(255,n)).toString(16);return x.length<2?'0'+x:x},g=(n,b)=>'#'+h(n)+h(n+(b||0))+h(n-(b||0)*2);
const t=(100-L)/100,bg=255-t*34;st.setProperty('--bg',g(bg,t*1.2));st.setProperty('--card',g(bg-9));st.setProperty('--soft',g(bg-16));st.setProperty('--bd',g(bg-32))}
(function(){const e=$('set_white');if(!e)return;e.value=lsGet('white','100');const lab=()=>{const v=parseInt(e.value);$('set_white_v').textContent=v>=100?'(100 %)':'('+v+' %)'};lab();e.oninput=()=>{lsSet('white',e.value);lab();whiteApply()};const sh=()=>{$('set_white_w').style.display=document.documentElement.dataset.theme==='light'?'':'none'};sh();
try{new MutationObserver(sh).observe(document.documentElement,{attributes:true,attributeFilter:['data-theme']})}catch(x){}whiteApply()})();
