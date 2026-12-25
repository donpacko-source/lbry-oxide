/*BRCHIP-V1*/
(function(){var c=document.getElementById('brcard');if(!c)return;c.setAttribute('data-b','zug');
c.querySelectorAll('#brchips .fc').forEach(function(b){b.addEventListener('click',function(){c.setAttribute('data-b',b.dataset.b);c.querySelectorAll('#brchips .fc').forEach(function(x){x.classList.toggle('on',x===b)})})})})();
