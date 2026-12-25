
/* Abfragen im Takt pausieren, solange die Seite nicht sichtbar ist (Akku, Datenverkehr über den Tunnel). Ausnahme: Funktionen mit .always */
(function(){const si=window.setInterval;window.setInterval=function(f,t){const a=[].slice.call(arguments,2);if(typeof f!=='function')return si.apply(window,arguments);
 return si.apply(window,[function(){if(document.hidden&&!f.always)return;return f.apply(this,arguments)},t].concat(a))};
 document.addEventListener('visibilitychange',()=>{if(!document.hidden)try{window.dispatchEvent(new Event('lbry-visible'))}catch(e){}})})();
