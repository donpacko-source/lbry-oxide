/*ALLK-V1*/
(function(){
function orig(k){return document.querySelector('#mdkinds [data-k="'+k+'"]')||document.querySelector('#pckinds [data-k="'+k+'"]')}
function sync(){document.querySelectorAll('.allk .fc').forEach(function(b){var o=orig(b.dataset.k);b.classList.toggle('on',!!(o&&o.classList.contains('on')&&o.closest('section').dataset.tab===tabNow))})}
document.querySelectorAll('.allk .fc').forEach(function(b){b.addEventListener('click',function(){
 var o=orig(b.dataset.k);if(!o)return;var tab=o.closest('section').dataset.tab;
 if(tabNow!==tab)showTab(tab);o.click();setTimeout(sync,50)})});
var mo=new MutationObserver(sync);['mdkinds','pckinds'].forEach(function(id){var e=document.getElementById(id);if(e)mo.observe(e,{attributes:true,subtree:true,attributeFilter:['class']})});
sync();setInterval(sync,1500);
})();
