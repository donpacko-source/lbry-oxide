/*BRMOVE-V1*/
document.getElementById('br_setup')&&document.getElementById('br_setup').addEventListener('click',function(){showTab('netz');teil('netz').then(function(){return new Promise(function(r){setTimeout(r,150)})}).then(function(){var b=document.querySelector('#br_tabs [data-bp=op]');if(!b||b.hidden)b=document.querySelector('#br_tabs [data-bp=ei]');if(b)b.click()}).catch(function(){})});
