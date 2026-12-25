/*PREM-V1*/
(function(){var w=document.getElementById('pubwhen'),d=document.getElementById('pubprem'),n=document.getElementById('pubpremnote');if(!w)return;
function f(t){var z=new Date(t.getTime()-t.getTimezoneOffset()*60000);return z.toISOString().slice(0,16)}
function lim(){var now=new Date();d.min=f(new Date(now.getTime()+5*60000));d.max=f(new Date(now.getTime()+7*86400000))}
w.addEventListener('change',function(){var on=w.value==='prem';d.hidden=!on;n.hidden=!on;if(on){lim();if(!d.value)d.value=f(new Date(Date.now()+86400000))}else d.value=''});
var ob=pubBody;pubBody=function(){var b=ob.apply(this,arguments);if(w.value==='prem'){var t=d.value?Math.floor(new Date(d.value).getTime()/1000):1;b.release=t}else b.release=0;return b};
})();
