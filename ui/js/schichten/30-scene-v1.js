/*SCENE-V1*/
(function(){
var host=document.getElementById('nz_found');if(!host||!host.parentNode)return;
var T=function(x){return window.tr?window.tr(x):x};
var AC=(getComputedStyle(document.documentElement).getPropertyValue('--ac')||'').trim()||'#19c9b8';var COL={aus:AC,seed:AC,serve:AC,onr:AC,dir:AC};
var show=true;
var css=document.createElement('style');
css.textContent='.sz{margin-top:10px}.sz-h{display:flex;justify-content:space-between;align-items:center;gap:8px;font-size:13px;color:var(--mut)}.sz-h b{font-weight:600}.sz canvas{width:100%;height:230px;display:block}.sz.sv canvas{height:300px;touch-action:manipulation;cursor:pointer}.sz-cap{font-size:14px;line-height:1.5;color:var(--fg);min-height:44px}.sz-cap em{font-style:normal;font-weight:600}.sz-sw{padding:4px 10px;min-height:32px;font-size:12px}.sz-rl{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px;margin:12px 0 8px}.sz-rl button{display:flex;flex-direction:column;gap:2px;align-items:center;padding:10px 4px;min-height:52px;--rc:var(--ac)}.sz-rl small{font-size:11px;color:var(--mut)}.sz-rl button.on{border-color:var(--rc);box-shadow:0 0 0 1px var(--rc) inset}.sz-rl button.lock{opacity:.55;border-style:dashed}.sz-op{display:flex;flex-wrap:wrap;gap:8px;margin:0 0 6px}.sz-op button{min-height:40px;padding:6px 12px;border-radius:999px;--oc:#fff}.sz-op button.on{border-color:var(--oc);box-shadow:0 0 0 1px var(--oc) inset}.sz-op button.lock{opacity:.5;border-style:dashed}.sz-ck{display:flex;gap:10px;align-items:center;flex-wrap:wrap;font-size:12px;color:var(--mut);margin:0 0 8px}.sz-ck button{padding:2px 10px;min-height:28px;font-size:12px}.sz-fw{display:none;gap:10px;align-items:center;flex-wrap:wrap;font-size:13px;line-height:1.45;margin:0 0 10px}.sz-fw button{padding:4px 14px;min-height:32px;font-size:13px;border:1px solid var(--ac);border-radius:10px}.sz-why{font-size:13px;line-height:1.45;color:var(--warn,#c98a1a);min-height:0;margin:0 0 6px}.sz-ex{font-size:13px;line-height:1.5;color:var(--mut)}.sz-ex b{color:var(--fg);font-weight:600}.sz-on #br_roles,.sz-on #br_modebox,.sz-on #brl_seed,.sz-on #brl_dir,.sz-on #brl_onr,.sz-on #brl_pm,.sz-on #br_adv1{display:none!important}';
document.head.appendChild(css);
var box=document.createElement('div');box.id='nz_scene';box.className='sz';
box.innerHTML='<div class="sz-h"><span id="sz_role"></span></div><canvas id="sz_c" role="img"></canvas><div id="sz_cap" class="sz-cap" aria-live="polite"></div><div id="sz_ctl"><div class="mq" hidden></div><div class="sz-rl" id="sz_rl"></div><div class="sz-why" id="sz_why"></div><div class="sz-ck" id="sz_ck"></div><div class="sz-fw" id="sz_fw"></div><div class="sz-op" id="sz_op"></div><div class="sz-ex" id="sz_ex"></div></div>';
host.parentNode.insertBefore(box,host);
var cv=document.getElementById('sz_c'),cx=cv.getContext('2d'),cap=document.getElementById('sz_cap');
var W=0,H=0,DPR=Math.min(2,window.devicePixelRatio||1),last=0,acc=0;
var reduce=window.matchMedia&&matchMedia('(prefers-reduced-motion: reduce)').matches;
var S={mode:'off',links:[],found:[],seeders:0,hashes:0,cache:null,today:0,limit:0,lastGet:-1,tx:0,rx:0,peers:0,net:0,onr:false,dir:false,ok:false};
var disp={tx:0,rx:0},kRole={aus:0,seed:0,serve:0},kOnr=0,kDir=0,prevGet=-1;
var parts=[],rip=[],dots=[];
function R(a,b){return a+Math.random()*(b-a)}
function lerp(a,b,t){return a+(b-a)*t}
function al(h,a){var v=Math.max(0,Math.min(255,Math.round(a*255))).toString(16);return h+(v.length<2?'0'+v:v)}
function nf(n){return Number(n).toLocaleString(document.documentElement.lang==='en'?'en-US':'de-DE')}
function dec(n,d){return nf(Number(n.toFixed(d)))}
function mbs(b){return b>=1e6?dec(b/1e6,1)+' MB/s':b>=1e3?dec(b/1e3,0)+' KB/s':dec(b,0)+' B/s'}
function gb(b){return b>=1e9?dec(b/1e9,1)+' GB':dec(b/1e6,0)+' MB'}
var HOLD=null;function hold(k){HOLD={k:k,t:Date.now()+30000}}
window.szRoleNow=function(){return role()};
window.szHeld=function(){return HOLD&&Date.now()<HOLD.t}
function role(){var m=S.mode==='serve'?'serve':S.mode==='seed'?'seed':'aus';if(HOLD){if(Date.now()>=HOLD.t||m===HOLD.k)HOLD=null;else return HOLD.k}return m}
function mk(n){while(dots.length<n)dots.push({x:R(.05,.95),y:R(.08,.92),vx:R(-.0003,.0003),vy:R(-.0003,.0003),ph:R(0,6.28)});dots.length=n}
function sync(){box.querySelector('canvas').style.display=cap.style.display=document.getElementById('sz_ctl').style.display=show?'':'none';document.documentElement.classList.toggle('sz-on',show);}
function vis(){return show&&!document.hidden&&box.offsetParent!==null}
function j(u){return fetch(u).then(function(r){return r.json()}).catch(function(){return null})}
async function poll(){
 if(!vis()||poll.on)return;poll.on=1;try{await pull()}finally{poll.on=0}}
async function pull(){
 var r=await Promise.all([j('/api/bridge'),j('/api/traffic'),j('/api/settings'),j('/api/status'),j('/api/capabilities'),FW.load()]);var nc=r[4];if(nc&&nc.ok){var pc=S.cap;if(pc&&pc.ok){['seed','serve'].forEach(function(k){if(nc[k]&&nc[k].why==='checking'&&pc[k]&&pc[k].why!=='checking'){nc[k]=pc[k]}})}S.cap=nc;S.way=nc.way||null}S.dir=me();
 var b=r[0],tr=r[1],se=r[2],s=r[3];if(!b)return;
 S.ok=true;S.mode=b.mode||'off';S.links=b.links||[];S.found=b.found||[];S.seeders=b.seeders||0;S.hashes=b.hashes||0;S.videos=b.videos||0;S.cache=b.cache||null;
 S.today=b.stats?b.stats.today:0;S.limit=b.stats?b.stats.limit:0;S.lastGet=b.stats?b.stats.last_get:-1;S.hashes=b.mode==='seed'&&b.stats?b.stats.offered:S.hashes;
 if(tr&&tr.rate){S.tx=tr.rate.tx||0;S.rx=tr.rate.rx||0;S.peers=tr.peer_n||0}
 var g=function(k){var x=((se&&se.settings)||[]).find(function(y){return y.key===k});return x?x.value:''};
 S.onr=g('offer_onramp')==='1';S.vz=g('offer_dir')==='1';S.keep=g('onramp_keep')==='1';
 if(s&&s.netsize)S.net=s.netsize;
 if(S.lastGet>=0&&prevGet>=0&&S.lastGet<prevGet+0&&S.lastGet<4)burst(2);
 prevGet=S.lastGet;
 mk(Math.max(10,Math.min(34,Math.round((S.net||150)/6))));
 box.classList.toggle('sv',role()==='serve');if(window.brSeed)await brSeed.load(role()==='serve');
 text();ctl();draw.done=false;
}

var RL=[{k:'seed',n:'Seeder',s:'wählt den Weg selbst'},{k:'aus',n:'Nur direkt',s:'mit offenem Port'},{k:'serve',n:'Brücke',s:'freiwillig'}];
var WY={no_iroh:'Geht hier nicht: dieses Programm wurde ohne iroh gebaut.',checking:'Dein Anschluss wird geprüft …',android:'Geht hier nicht: ein Handy hat keine feste öffentliche Adresse.',unverified:'Eine Brücke ist hier ungeprüft: Von außen konnte niemand testen, ob du erreichbar bist.',shared_address:'Eine Brücke betreiben geht hier nicht: dein Anschluss teilt sich die Adresse mit anderen, von außen kommt niemand an.',router_blocks:'Eine Brücke betreiben geht hier nicht: dein Router lässt keine Verbindungen von außen durch. Mit einer Portfreigabe geht es.',unreachable:'Eine Brücke betreiben geht hier nicht: dein Gerät ist von außen nicht erreichbar.'};
var SOFT={unverified:1};
function whyc(k){var c=S.cap;return c?(k==='serve'?c.serve.why:k==='seed'?c.seed.why:''):''}
function roleOk(k){var c=S.cap;if(!c||k===role())return true;if(SOFT[whyc(k)])return true;return k==='serve'?!!c.serve.ok:k==='seed'?!!c.seed.ok:true}
function why(k){var w=whyc(k);return w&&(SOFT[w]||!roleOk(k))?T(WY[w]||''):''}
/*Zu jeder Lage (way.rs) genau ein Satz. Was hier steht, tut der Node auch*/
var GT={phone:'Dein Handy gibt nichts ab und trägt sich nicht ins LBRY-Netz ein. Mit „Seeder“ gibt es ab, was vollständig bei dir liegt.',viewer:'Zuschauer-Modus: Dein Node gibt nichts ab. Ändern kannst du das unter „Mitmachen“.',off:'Der Node ist ausgeschaltet und gibt nichts ab.',hidden:'Die Sichtbarkeit ist aus: Dein Node trägt sich nicht als Anbieter ein.',direct:'Du bist von außen erreichbar und gibst direkt ab, ohne Brücke. Wer bei dir lädt, sieht deine IP-Adresse.',direct_unknown:'Du gibst direkt ab, sofern dein Port von außen offen ist. Das konnte noch niemand prüfen.',closed:'Von außen kommt niemand zu dir durch, deshalb gibst du gerade nichts ab. Öffne den Port am Router oder wähle „Seeder“, dann geht es auch ohne.',share:'Andere LBRY Oxide laden direkt bei dir, auch ohne offenen Port, und sehen dabei deine IP-Adresse. Die übrigen LBRY-Apps erreichen dich nur mit offenem Port, oder als „Seeder“ über eine Brücke.',share_phone:'Im WLAN laden andere LBRY Oxide direkt von deinem Handy, was vollständig darauf liegt. Sie sehen dabei deine IP-Adresse.',share_viewer:'Zuschauer-Modus: Gesehenes bleibt einen Tag. Bis dahin laden es andere LBRY Oxide direkt bei dir und sehen dabei deine IP-Adresse.',share_wait:'Du bist gerade im Mobilfunknetz. Dein Handy gibt erst im WLAN wieder ab.',bridge:'Eine Brücke gibt deine Videos weiter. Sie sieht, was du anbietest, und deine IP-Adresse. Wer dein Video lädt, sieht nur die Adresse der Brücke.',mesh:'Andere LBRY Oxide laden direkt bei dir, auch ohne offenen Port, und sehen dabei deine IP-Adresse. Für die übrigen LBRY-Apps sucht dein Node noch eine Brücke.',both:'Andere LBRY Oxide laden direkt bei dir und sehen dabei deine IP-Adresse. Für die übrigen LBRY-Apps gibt eine Brücke deine Videos weiter, sie sehen nur die Adresse der Brücke.',search:'Noch keine Brücke verbunden. Bis dahin kann niemand bei dir laden.',serve:'Du reichst Daten deiner Seeder weiter, nach außen mit deiner IP-Adresse. Deine eigenen Videos gibst du direkt ab.',serve_closed:'Achtung: Von außen kommt niemand zu dir durch. So erreicht auch niemand deine Seeder. Prüfe Port und Firewall.'};
window.szWay=function(){return S.way||{}};
function ph(){return !!(S.way&&S.way.phone)}
function rlab(x){return !ph()?x:x.k==='aus'?(shr()?{k:x.k,n:'Beim Schauen',s:'nur im WLAN'}:{k:x.k,n:'Nichts abgeben',s:'nur nutzen'}):x.k==='seed'?{k:x.k,n:x.n,s:'gibt Videos ab'}:x}
function giv(){var w=S.way;return w?w.giving:''}
function me(){return !!(S.way&&S.way.mesh&&S.way.mesh.on)}
/*Weitergeben, was man schaut (seen.rs): ohne Rolle, im Zuschauer-Modus und auf dem Handy*/
function shr(){var w=S.way||{};return !!(w.share&&w.share.set==='1')}
function dirNow(){var x=giv();return x==='direct'||x==='direct_unknown'||x==='share'}
function rtxt(r){var x=giv(),w=S.way||{},o=[GT[x==='bridge'&&me()?'both':x==='share'?(w.viewer?'share_viewer':ph()?'share_phone':x):x==='phone'&&shr()&&w.mobile?'share_wait':x]||''];
 if(r==='seed'&&x==='direct')o.push('Geht der Port später zu, gibt dein Node von selbst auf anderem Weg ab.');
 if(r==='seed'&&w.always&&(!ph()||w.pinned))o.push(w.pinned?'Du nutzt immer eine Brücke, zuerst die fest eingetragene.':'Du nutzt immer eine Brücke, auch wenn dein Port offen ist.');
 if(r==='serve')o.push(w.access==='invited'?'Zugang: nur Eingeladene.':'Zugang: offen für alle. Ändern kannst du das im Reiter „Brücke“.');return o.filter(Boolean)}
/*Seeder: Weg selbst wählen lassen oder immer eine Brücke nehmen*/
function setWay(v){hold(role());fetch('/api/settings',{method:'POST',body:JSON.stringify({seed_way:v})}).then(function(){[2300,5000,9000].forEach(function(t){setTimeout(poll,t)})});if(S.way)S.way.always=v==='bridge';ctl()}
var KT=[{v:'0',n:'Durchreichen',col:COL.onr,txt:'Du speicherst nichts. Ein Blob geht vom Seeder durch deine Brücke zum Client, höchstens ein paar Minuten im Arbeitsspeicher.'},{v:'1',n:'Selber speichern',lowdisk:true,col:COL.serve,txt:'Du behältst die ausgelieferten Blobs auf der Platte, mit Ablauf und Größenlimit. Der Seeder wird entlastet, aber du hältst dann fremde Inhalte.'}];
function ctl(){
 var rl=document.getElementById('sz_rl'),r=role();
 var sg=[r,S.vz,S.onr,S.dir,S.keep,giv(),S.way&&S.way.always,S.way&&S.way.access,S.way&&S.way.pinned,ph(),shr(),!!(S.way&&S.way.mobile),!!(S.way&&S.way.viewer),roleOk('seed'),roleOk('serve'),whyc('seed'),whyc('serve'),!!S.cap,document.documentElement.lang].join('|');
 if(ctl._s===sg){tidy(r);return}ctl._s=sg;
 if(!rl.children.length){RL.forEach(function(x){var b=document.createElement('button');b.type='button';b.dataset.k=x.k;b.style.setProperty('--rc',COL[x.k]);b.onclick=function(){pick(x.k)};rl.appendChild(b)})}
 Array.prototype.forEach.call(rl.children,function(b,i){var x=rlab(RL[i]),ok=roleOk(x.k);b.className=(r===x.k?'on':'')+(ok?'':' lock');b.innerHTML='<span>'+(ok?'':'\u{1F512} ')+T(x.n)+'</span><small>'+T(ok?(SOFT[whyc(x.k)]&&r!==x.k?'ungeprüft':x.s):'gesperrt')+'</small>'});
 var w=[];RL.forEach(function(x){if(x.k!==r&&(!roleOk(x.k)||SOFT[whyc(x.k)]))w.push(why(x.k))});document.getElementById('sz_why').textContent=w.filter(function(v,i){return v&&w.indexOf(v)===i}).join(' ');
 var op=document.getElementById('sz_op'),ex=rtxt(r);op.textContent='';
 if(r==='seed'&&!ph()){[['auto','Weg selbst wählen'],['bridge','Immer über eine Brücke']].forEach(function(o){var on=(S.way&&S.way.always?'bridge':'auto')===o[0],b=document.createElement('button');b.type='button';b.className=on?'on':'';b.setAttribute('aria-pressed',String(on));b.style.setProperty('--oc',COL.seed);b.textContent=(on?'● ':'○ ')+T(o[1]);b.onclick=function(){if(!on)setWay(o[0])};op.appendChild(b)})}
 if(r==='serve'){KT.forEach(function(o){var low=o.lowdisk&&S.cap&&S.cap.check&&S.cap.check.disk_free_gb>0&&S.cap.check.disk_free_gb<2;if(low){var lb=document.createElement('button');lb.type='button';lb.className='lock';lb.textContent='\u{1F512} '+T(o.n);lb.onclick=function(){document.getElementById('sz_why').textContent=T('Zu wenig freier Platz (unter 2 GB).')};op.appendChild(lb);return}var on=(S.keep?'1':'0')===o.v,b=document.createElement('button');b.type='button';b.className=on?'on':'';b.style.setProperty('--oc',o.col);b.textContent=(on?'● ':'○ ')+T(o.n);b.onclick=function(){keep(o.v)};op.appendChild(b);if(on)ex.push(o.txt)});if(!S.vz||!S.onr){fetch('/api/settings',{method:'POST',body:JSON.stringify({offer_dir:'1',offer_onramp:'1'})}).then(function(){setTimeout(poll,1200)})}}
 document.getElementById('sz_ex').innerHTML=ex.map(function(t){return T(t)}).join('<br><br>');
 tidy(r);
}
function tidy(r){ckPaint();fwPaint();
 var bar=document.getElementById('br_tabs'),ei=bar&&bar.querySelector('[data-bp=ei]'),op=document.getElementById('brtb_op');if(!bar||!ei)return;
 var a=document.getElementById('br_adv1'),sd=document.getElementById('br_seed');
 var aOk=!!a&&!a.hidden&&Array.prototype.some.call(a.querySelectorAll('label'),function(l){return getComputedStyle(l).display!=='none'});
 var sdOk=!!sd&&!sd.hidden;
 var setd=function(e,v){if(e&&e.style.display!==v)e.style.display=v};
 if(a)setd(a,aOk?'':'none');
 setd(ei,(r==='seed'&&sdOk)?'':'none');
 if(op)setd(op,r==='serve'?'':'none');
 var cbx=document.getElementById('br_cachebox');if(cbx&&cbx.hidden===!!S.keep)cbx.hidden=!S.keep;
 var on=bar.querySelector('.brtb.on');
 if(on&&on.style.display==='none'){var n=bar.querySelector('[data-bp=nz]');n&&n.click()}
 var inf=document.getElementById('nz_info'),ex=document.getElementById('nz_ex'),ctlb=document.getElementById('sz_ctl');
 if(ctlb&&inf&&!inf.dataset.mv){inf.dataset.mv='1';var par=ctlb.parentNode;par.appendChild(inf);if(ex)par.appendChild(ex)}
}
function ckPaint(){var c=S.cap,e=document.getElementById('sz_ck');if(!e||!c||!c.check)return;var k=c.check,t;
 if(k.running)t=T('Prüfung läuft …');else if(k.age<0)t=T('Die Prüfung startet gleich …');else if(k.dht===false)t=T('Netz noch nicht bereit, die Prüfung wird später wiederholt.')+(k.disk_free_gb?' · '+T('frei')+' '+k.disk_free_gb+' GB':'');else{var m=Math.floor(k.age/60);t=T('Geprüft')+' '+(m<1?T('gerade eben'):T('vor {m} Min.').replace('{m}',m))+' · '+T('Brücken gefunden')+': '+k.bridges+' · '+T('Von außen erreichbar')+': '+T(k.reach==='ok'?'ja':k.reach==='no'?'nein':'ungeprüft')+(k.disk_free_gb?' · '+T('frei')+' '+k.disk_free_gb+' GB':'')}
 if(e._t===t)return;e._t=t;e.textContent='';var sp=document.createElement('span');sp.textContent=t;e.appendChild(sp);
 if(!k.running&&k.age>=0&&k.dht!==false){var b=document.createElement('button');b.type='button';b.className='alt';b.textContent=T('Erneut prüfen');b.onclick=function(){b.disabled=true;fetch('/api/capabilities/check',{method:'POST'}).then(function(){[1500,6000,15000,30000].forEach(function(d){setTimeout(poll,d)})})};e.appendChild(b)}}
/*Windows: Nur wenn der Node direkt abgeben könnte und ihn noch niemand erreicht hat. Bei geteilter Adresse hilft auch eine offene Firewall nicht*/
function fwPaint(){var e=document.getElementById('sz_fw'),x=giv(),c=S.cap||{},w=S.way||{},h=null;if(!e)return;
 if(FW.win&&/^(direct_unknown|closed|bridge|search|serve|serve_closed)$/.test(x)&&w.reach!=='yes'&&!(w.always&&role()==='seed')&&!/^(cgnat|dslite)$/.test(c.kind||''))h=FW.hint();
 var k=h?h.join('|'):'';if(e._k===k)return;e._k=k;e.textContent='';e.style.display=h?'flex':'none';if(!h)return;
 var sp=document.createElement('span');sp.textContent=h[0];e.appendChild(sp);
 if(h[1]){var b=document.createElement('button');b.type='button';b.textContent=T('Firewall freigeben');b.onclick=function(){FW.set(true)};e.appendChild(b)}}
document.addEventListener('fw',fwPaint);
function pick(k,go){if(!roleOk(k)){document.getElementById('sz_why').textContent=why(k);return}if((S.way||{}).viewer){document.getElementById('sz_why').textContent=T('Du bist im Zuschauer-Modus. Schalte ihn zuerst unter „Mitmachen“ aus.');return}if(k===role())return;
 if(k==='serve'&&window.brAsk&&!go){brAsk(function(){pick(k,1)});return}hold(k);
 document.getElementById('sz_ex').textContent=T('Rolle wird umgeschaltet …');
 if(window.brRoleApply)brRoleApply(k);else{var b=k==='serve'?{offer_seed:'0',offer_dir:'1',offer_onramp:'1'}:k==='seed'?{offer_seed:'1',offer_dir:'0',offer_onramp:'0'}:{offer_seed:'0',offer_dir:'0',offer_onramp:'0'};fetch('/api/settings',{method:'POST',body:JSON.stringify(b)})}
 [1500,3500,7000].forEach(function(t){setTimeout(poll,t)})}
function keep(v){hold(role());fetch('/api/settings',{method:'POST',body:JSON.stringify({onramp_keep:v})}).then(function(){S.keep=v==='1';var e=document.getElementById('br_keep');if(e)e.value=v;ctl();setTimeout(poll,1200)})}
function pts(){
 var r=role(),me={x:.5*W,y:(r==='serve'?.42:.7)*H};
 var hubs=[],seeders=[],cl=[];
 if(r==='seed'&&!dirNow()){var n=Math.max(1,Math.min(3,S.links.length||1));for(var i=0;i<n;i++){var l=S.links[i]||{},f=S.found.find(function(z){return z.id===l.id});hubs.push({x:W*(S.dir?[.24,.76,.5][i]:n===1?.5:.3+i*.2),y:H*.36,ok:!!l.connected,ms:f?f.ms:null})}}
 if(r==='serve'&&window.brSeed)seeders=brSeed.place(W,H,me);
 var nc=r==='aus'&&!dirNow()?0:Math.max(1,Math.min(5,S.peers||1));for(var c=0;c<nc;c++)cl.push({x:W*(nc===1?.5:.18+c*.64/(nc-1)),y:H*(.1+(c%2)*.05)});
 return {me:me,hubs:hubs,seeders:seeders,cl:cl,r:r};
}
function burst(n){for(var i=0;i<n;i++)spawn(null)}
function spawn(){var P=pts();if(P.r!=='serve'&&dirNow()&&P.cl.length&&(P.r==='seed'||S.tx>S.rx)){parts.push({a:P.me,b:P.cl[(Math.random()*P.cl.length)|0],t:0,sp:.7,col:COL.seed});return}
 if(P.r==='seed'){var h=P.hubs.filter(function(x){return x.ok})[0]||P.hubs[0];if(!h)return;var c=P.cl[(Math.random()*P.cl.length)|0];if(S.dir&&c&&(!h.ok||Math.random()<.5))parts.push({a:P.me,b:c,t:0,sp:.9,col:COL.dir});else{parts.push({a:P.me,b:h,t:0,sp:.5,col:COL.seed,nx:c?{b:c,col:COL.serve}:null,hub:h})}}
 else if(P.r==='serve'){var s=window.brSeed?brSeed.source(P.seeders):null,c2=P.cl[(Math.random()*P.cl.length)|0];if(s&&c2)parts.push({a:s,b:P.me,t:0,sp:.55,col:COL.seed,nx:{b:c2,col:COL.serve},hub:P.me});else if(c2)parts.push({a:P.me,b:c2,t:0,sp:.7,col:COL.serve})}
 else{var d=dots[(Math.random()*dots.length)|0];if(d)parts.push({a:{x:d.x*W,y:d.y*H},b:P.me,t:0,sp:.35,col:AC})}}
function resize(){var r=cv.getBoundingClientRect();W=r.width;H=r.height;cv.width=W*DPR;cv.height=H*DPR;cx.setTransform(DPR,0,0,DPR,0,0)}
window.addEventListener('resize',function(){if(show)resize()});
if(window.ResizeObserver)new ResizeObserver(function(){if(show)resize()}).observe(cv);
function tick(dt){
 var r=role(),f=Math.min(1,dt*3);
 ['aus','seed','serve'].forEach(function(k){kRole[k]=lerp(kRole[k],r===k?1:0,f)});
 kOnr=lerp(kOnr,(r==='serve'&&S.onr)?1:0,f);kDir=lerp(kDir,(r==='seed'&&S.dir)?1:0,f);
 disp.tx=lerp(disp.tx,S.tx,Math.min(1,dt*1.5));disp.rx=lerp(disp.rx,S.rx,Math.min(1,dt*1.5));
 dots.forEach(function(d){d.x+=d.vx;d.y+=d.vy;if(d.x<.04||d.x>.96)d.vx*=-1;if(d.y<.06||d.y>.94)d.vy*=-1});
 var rate=r==='aus'?Math.min(2,Math.max(disp.rx,dirNow()?disp.tx:0)/150000):Math.min(6,disp.tx/150000);
 acc+=rate*dt;while(acc>=1){acc-=1;spawn()}
 parts.forEach(function(p){p.t+=dt*p.sp});
 parts=parts.filter(function(p){if(p.t>=1){if(p.nx&&parts.length<60)parts.push({a:p.b,b:p.nx.b,t:0,sp:.7,col:p.nx.col});else rip.push({x:p.b.x,y:p.b.y,t:0,col:p.col});return false}return true});
 rip.forEach(function(x){x.t+=dt*.9});rip=rip.filter(function(x){return x.t<1});
}
function node(x,y,rad,col,a,hollow){
 cx.globalAlpha=a;
 if(hollow){cx.strokeStyle=col;cx.setLineDash([3,3]);cx.lineWidth=1.2;cx.beginPath();cx.arc(x,y,rad,0,6.283);cx.stroke();cx.setLineDash([]);cx.globalAlpha=1;return}
 var g=cx.createRadialGradient(x,y,0,x,y,rad*2.6);g.addColorStop(0,al(col,.35*a));g.addColorStop(1,al(col,0));cx.fillStyle=g;cx.beginPath();cx.arc(x,y,rad*2.6,0,6.283);cx.fill();
 cx.fillStyle=col;cx.beginPath();cx.arc(x,y,rad,0,6.283);cx.fill();cx.globalAlpha=1;
}
function line(a,b,col,w,al2,dash){cx.strokeStyle=col;cx.globalAlpha=al2;cx.lineWidth=w;cx.setLineDash(dash||[]);cx.beginPath();cx.moveTo(a.x,a.y);cx.lineTo(b.x,b.y);cx.stroke();cx.setLineDash([]);cx.globalAlpha=1}
function fgc(){return getComputedStyle(document.documentElement).getPropertyValue('--fg')||'#fff'}
function fnt(){return getComputedStyle(document.body).fontFamily||'sans-serif'}
function lab(t,x,y,a,hi){cx.globalAlpha=a;cx.fillStyle=hi?fgc():getComputedStyle(document.documentElement).getPropertyValue('--mut')||'#8fa2ad';cx.font=(hi?'12px ':'11px ')+fnt();cx.textAlign='center';cx.fillText(t,x,y);cx.globalAlpha=1}
function draw(){
 if(!W)return;cx.clearRect(0,0,W,H);
 var P=pts(),me=P.me,r=P.r,C=COL[r];
 dots.forEach(function(d,i){var tw=.5+.5*Math.sin(performance.now()/1500+d.ph);node(d.x*W,d.y*H,1.4,'#8fa2ad',.22+.18*tw)});
 cx.strokeStyle=C;cx.globalAlpha=.16;cx.lineWidth=1;cx.setLineDash([2,7]);cx.beginPath();cx.arc(me.x,me.y,Math.min(W,H)*.28,0,6.283);cx.stroke();cx.setLineDash([]);cx.globalAlpha=1;
 if(r!=='serve'&&dirNow())P.cl.forEach(function(c){line(me,c,COL.seed,1.2,.25)});
 if(r==='seed'){P.hubs.forEach(function(h){line(me,h,COL.seed,1.5,h.ok?.45:.15,h.ok?null:[3,4]);P.cl.forEach(function(c){line(h,c,COL.serve,1,h.ok?.18:.06)})});
  if(kDir>.05)P.cl.forEach(function(c,i){if(i%2===0)line(me,c,COL.dir,1.2,.5*kDir,[4,5])})}
 if(r==='serve'){P.seeders.forEach(function(s){line(s,me,s.ok?COL.seed:'#8fa2ad',s.ok?s.w:1,s.ok?.45:.3,s.ok?null:[4,5])});P.cl.forEach(function(c){line(me,c,COL.serve,1.2,.25)})}
 if(kOnr>.05){var rad=13+9,fl=S.cache&&S.cache.gb?Math.min(1,S.cache.bytes/(S.cache.gb*1e9)):.1;cx.strokeStyle=COL.onr;cx.globalAlpha=.8*kOnr;cx.lineWidth=2;cx.beginPath();cx.arc(me.x,me.y,rad,-Math.PI/2,-Math.PI/2+6.283*Math.max(.04,fl));cx.stroke();cx.globalAlpha=1}
 rip.forEach(function(x){cx.strokeStyle=x.col;cx.globalAlpha=(1-x.t)*.3;cx.lineWidth=1.5;cx.beginPath();cx.arc(x.x,x.y,x.t*22,0,6.283);cx.stroke();cx.globalAlpha=1});
 P.cl.forEach(function(c){node(c.x,c.y,3.5,AC,.8)});
 P.hubs.forEach(function(h){node(h.x,h.y,8,COL.serve,h.ok?1:.6,!h.ok);if(h.ms!=null)lab(h.ms+' ms',h.x,h.y+22,.8)});
 P.seeders.forEach(function(s){node(s.x,s.y,s.r,s.ok?COL.seed:'#8fa2ad',s.ok?.95:.7,!s.ok);if(s.sel){cx.strokeStyle=fgc();cx.lineWidth=1.8;cx.beginPath();cx.arc(s.x,s.y,s.r+8,0,6.283);cx.stroke()}if(s.name){lab(s.name,s.x,s.y+s.r+(s.sel?23:17),1,1);lab(s.sub,s.x,s.y+s.r+(s.sel?36:30),.8)}});
 var rad2=r==='serve'?13:r==='seed'?10:7;node(me.x,me.y,rad2,C,1);
 if(r==='serve'){cx.textAlign='left';cx.fillStyle=fgc();cx.font='600 12px '+fnt();cx.fillText(T('Du'),me.x+(kOnr>.3?28:20),me.y-9)}else lab(T('Du'),me.x,me.y+rad2+(kOnr>.3?30:18),.9);
 if(P.hubs.length)lab(T('Brücke'),P.hubs[0].x,P.hubs[0].y-16,.7);
 parts.forEach(function(p){var x=lerp(p.a.x,p.b.x,Math.min(1,p.t)),y=lerp(p.a.y,p.b.y,Math.min(1,p.t));node(x,y,2.4,p.col,.9)});
}
function text(){
 var r=role(),C=COL[r],h='',tx=S.tx;
 var up=tx>1000?'<em>'+mbs(tx)+'</em>':T('gerade ruhig');
 if(r!=='serve'&&dirNow()){h=T('Du gibst direkt ab')+': '+up+(r==='seed'&&S.today?' · '+T('heute')+' '+gb(S.today)+(S.limit?' / '+gb(S.limit):''):'')}
 else if(r==='seed'){var n=S.links.filter(function(l){return l.connected}).length;
  h=(n?T('Du gibst ab')+': ':S.dir?T('Du gibst direkt ab')+': ':T('Noch keine Verbindung zu einer Brücke'))+(n||S.dir?up:'')+((n||S.dir)&&S.today?' · '+T('heute')+' '+gb(S.today)+(S.limit?' / '+gb(S.limit):''):'')}
 else if(r==='serve'){h='<em>'+S.seeders+'</em> '+(document.documentElement.lang==='en'?(S.seeders===1?'seeder':'seeders'):T('Seeder'))+' · '+(S.videos?nf(S.videos)+' '+T('Videos im Verzeichnis'):nf(S.hashes)+' '+T('Teile im Verzeichnis'))+' · '+T('Abgabe')+': '+up+(S.onr&&S.cache?' · '+T('Zwischenspeicher')+' '+gb(S.cache.bytes):'')}
 else{h=T((S.way||{}).viewer?'Du schaust zu':giv()==='phone'?'Dein Handy gibt nichts ab':'Du gibst gerade nichts ab')+(S.net?' · ≈ <em>'+nf(S.net)+'</em> '+T('Nodes im Netz'):'')+(S.rx>1000?' · '+T('Empfang')+' <em>'+mbs(S.rx)+'</em>':'')}
 var tk=r+'|'+h;if(text._k===tk)return;text._k=tk;
 cap.innerHTML=h;box.style.setProperty('--c',C);cap.querySelectorAll('em').forEach(function(e){e.style.color=C});
 var rn=document.getElementById('sz_role');rn.innerHTML='<b style="color:'+C+'">● '+((S.way||{}).viewer?T('Zuschauen'):{aus:T(ph()?(shr()?'Beim Schauen':'Nichts abgeben'):'Nur direkt'),seed:T('Seeder')+(dirNow()||giv()==='mesh'?' · '+T('direkt'):giv()==='bridge'?' · '+T(S.dir?'direkt und über eine Brücke':'über eine Brücke'):''),serve:T('Brücke')}[r])+'</b>'+(S.ok?'':'');
 cv.setAttribute('aria-label',cap.textContent);
}
function loop(ts){var am=animNow(),rd=reduce||am==='aus',dt=Math.min(.06,(ts-last)/1000);last=ts;if(vis()){if(!rd)tick(dt);if(!rd||!draw.done||am==='aus'){draw();draw.done=rd}}if(am==='voll')requestAnimationFrame(loop);else setTimeout(function(){requestAnimationFrame(loop)},am==='dezent'?250:1000)}
sync();resize();mk(24);text();
setInterval(poll,2000);poll();requestAnimationFrame(function(ts){last=ts;loop(ts)});
/*Punkt antippen: nächster Seeder im Umkreis eines Fingers*/
cv.addEventListener('click',function(e){if(role()!=='serve'||!window.brSeed)return;var q=cv.getBoundingClientRect(),x=e.clientX-q.left,y=e.clientY-q.top,b=null,bd=30;pts().seeders.forEach(function(s){var d=Math.hypot(s.x-x,s.y-y);if(d<bd){bd=d;b=s}});if(b)brSeed.open(b.id)});
window.__scene={S:S,poll:poll,spawn:spawn,redraw:function(){draw.done=false},pts:pts};
})();
