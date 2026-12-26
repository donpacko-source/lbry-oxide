/*FIREWALL-V1*/
/* Windows-Firewall (firewall.rs): Zustand, Texte und Schalter für „Netz“ und „Wege“. Auf anderen Systemen fragt die Seite nur einmal nach. */
(function(){
const T=x=>window.tr?window.tr(x):x;
const TX={
 open:['Die Firewall lässt andere zu deinem Node durch.','Freigegeben'],
 closed:['Windows lässt von sich aus niemanden zu deinem Node durch. Der Schalter gibt nur dieses Programm frei.','Noch nicht freigegeben'],
 blocked:['Windows sperrt dieses Programm. Das passiert, wenn man die Frage beim ersten Start abbricht. Der Schalter hebt die Sperre auf.','Von Windows gesperrt'],
 locked:['Windows blockiert gerade alle eingehenden Verbindungen, auch freigegebene. Ändern kannst du das in der Windows-Sicherheit unter „Firewall- und Netzwerkschutz“.','Alles blockiert'],
 off:['Die Windows-Firewall ist aus. Hat ein anderes Schutzprogramm die Aufgabe übernommen, erlaube LBRY Oxide dort.','Ausgeschaltet'],
 unknown:['Der Node konnte die Einstellungen der Firewall nicht lesen.','Unbekannt']};
const ASKED='Windows fragt jetzt nach. Siehst du kein Fenster, blinkt unten in der Taskleiste ein Schild.';
let s=null,at=0,run=null,ok=0;const by=()=>s.by?': '+s.by:'';
const st=()=>s&&TX[s.state]?s.state:'unknown',shut=()=>st()==='closed'||st()==='blocked';
function load(now){
 if(run)return run;if(s&&(s.os!=='windows'||(!now&&Date.now()-at<4000)))return Promise.resolve();
 return run=fetch('/api/firewall').then(r=>r.json()).then(take,()=>{}).then(()=>{at=Date.now();run=null})}
function take(j){if(!j||!j.ok)return;const n=JSON.stringify(j)!==JSON.stringify(s);s=j;if(n)document.dispatchEvent(new Event('fw'))}
function wait(open){load(1).then(()=>{if(s.busy)return setTimeout(()=>wait(open),1000);if(open&&st()==='open'&&!s.msg){ok=Date.now();document.dispatchEvent(new Event('fw'))}})}
window.FW={load,
 get win(){return !!s&&s.os==='windows'},get on(){return st()==='open'},get sig(){return JSON.stringify(s)},
 get can(){return !s.busy&&(shut()||st()==='open'&&s.mine)},
 text(){return T(TX[st()][0])+(st()==='open'&&s.mine?' '+T('Das gilt nur für dieses Programm.'):'')+(shut()?' '+T('Windows fragt dabei nach deiner Erlaubnis und nennt den Herausgeber „Unbekannt“, weil das Programm nicht signiert ist.'):'')},
 note(){return s.busy?T(ASKED):s.msg==='denied'?T('Nicht geändert: Windows hat keine Erlaubnis bekommen.'):s.msg==='failed'?T('Das hat nicht geklappt.')+' ('+s.code+')':s.msg==='other'?T('Eine andere Regel in Windows sperrt weiter')+by():st()==='open'&&!s.mine?T('Offen durch eine andere Regel in Windows')+by():T(TX[st()][1])},
 set(open){if(!this.can)return;fetch('/api/firewall',{method:'POST',body:JSON.stringify({open})}).then(r=>r.json()).then(j=>{take(j);wait(open)}).catch(()=>{})},
 /* Hinweis im Reiter „Netz“: [Text, mit Knopf?] oder nichts */
 hint(){return s.busy?[T(ASKED)]:shut()?[s.msg?this.note():T('Die Windows-Firewall lässt noch niemanden zu dir durch.'),1]:Date.now()-ok<60000?[T('Freigegeben. Der Node prüft jetzt, ob dich jemand von außen erreicht.')]:null}};
})();
