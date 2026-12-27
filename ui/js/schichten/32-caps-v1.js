/*CAPS-V1*/
/* Selbsttest: Mitmachen zeigt nur, was dieses Geraet wirklich kann. Das Geraet wird anhand von Portfreigabe, Rueckruf-Probe und Bauart beurteilt. */
(function(){const card=document.getElementById('rolecard');if(!card)return;
const sec=card.closest('section'),T=x=>window.tr?window.tr(x):x;
let caps={se:true,br:true,why:{},line:''},timer=0;
async function j(u){try{return await (await fetch(u)).json()}catch(e){return null}}
/*Weitergeben beim Schauen: gilt neben jeder Rolle, auch im Zuschauer-Modus*/
const sb=document.getElementById('rl_share');if(sb)sb.onchange=()=>{shAt=Date.now();if(window.shareSet)shareSet(sb.checked?'1':'0');share(sb.checked);sb.closest('label').classList.toggle('on',sb.checked)};
let shAt=0;function share(on){const l=card.querySelector('label[data-r="view"] span');if(!l)return;l.textContent=T(on?'Videos nur abspielen. Gesehenes wird nach einem Tag ohne Nutzung gelöscht. Bis dahin laden es andere direkt bei dir.':'Videos nur abspielen. Gesehenes wird nach 6 Stunden ohne Nutzung gelöscht. Dein Node bietet nichts an.')}
function paint(){['se','br'].forEach(k=>{const l=card.querySelector('label[data-r="'+k+'"]');if(!l)return;const i=l.querySelector('input'),sp=l.querySelector('span');
  if(!sp.dataset.o)sp.dataset.o=sp.textContent;
  if(k==='se'&&caps.phone){const b=l.querySelector('b');b.textContent=T('Ich gebe Videos ab');sp.dataset.o=T('Andere LBRY Oxide laden direkt von deinem Handy, was vollständig darauf liegt, für die übrigen LBRY-Apps hilft eine Brücke. Deine IP-Adresse steht dafür im LBRY-Netz. Das läuft auch im Mobilfunknetz und braucht Datenvolumen.')}
  const ok=caps[k];i.disabled=!ok;l.style.opacity=ok?'':'.55';sp.textContent=ok?sp.dataset.o:T(caps.why[k]||'')});
 let c=document.getElementById('rl_caps');if(!c){c=document.createElement('div');c.id='rl_caps';c.className='sm mut';c.style.cssText='margin-top:10px;line-height:1.5';const w=document.getElementById('rl_warn');w.parentNode.insertBefore(c,w)}
 c.textContent=caps.line}
async function pull(){
 const cp=await j('/api/capabilities');if(!cp||!cp.seed||!cp.serve)return;window.BRCAP=cp;if(window.rlSync)rlSync(cp.way);
 const sh=cp.way&&cp.way.share;if(sb&&sh&&Date.now()-shAt>4000){sb.checked=sh.set==='1';sb.closest('label').classList.toggle('on',sb.checked);share(sb.checked)}
 const noiroh=!cp.iroh,pub=!!cp.public,checking=!!cp.checking,why={};
 const WY={no_iroh:'Geht hier nicht: dieses Programm wurde ohne iroh gebaut.',checking:'Dein Anschluss wird geprüft …',android:'Geht hier nicht: ein Handy hat keine feste öffentliche Adresse.',shared_address:'Geht hier nicht: dein Anschluss teilt sich die Adresse mit anderen (CGNAT oder DS-Lite), von außen kommt niemand an.',router_blocks:'Geht hier nicht: dein Router lässt keine Verbindungen von außen durch (Portfreigabe fehlt oder wurde abgelehnt).',unreachable:'Geht hier nicht: dein Gerät ist von außen nicht erreichbar.'};
 if(!cp.seed.ok)why.se=WY[cp.seed.why]||'';
 if(!cp.serve.ok)why.br=WY[cp.serve.why]||'';
 caps={se:!noiroh,br:!noiroh&&pub,why:why,phone:!!(cp.way&&cp.way.phone),line:cp.way&&cp.way.phone?T(cp.way.mesh&&cp.way.mesh.on?'Dein Handy gibt ab, was vollständig bei dir liegt.':sh&&sh.set==='1'&&cp.way.mobile?'Du bist gerade im Mobilfunknetz. Dein Handy gibt erst im WLAN wieder ab.':'Dein Handy trägt sich nicht ins LBRY-Netz ein und nimmt keine Verbindungen von außen an.'):noiroh?T('Dieses Programm wurde ohne iroh gebaut: Seeder und Brücke gibt es hier nicht.'):checking?T('Dein Anschluss wird geprüft …'):cp.way&&cp.way.giving==='direct'?T('Dein Gerät ist von außen erreichbar: Du gibst Videos direkt ab, ohne Brücke.'):pub?T(cp.way&&cp.way.reach==='unknown'?'Ob du von außen erreichbar bist, konnte noch niemand prüfen.':'Dein Gerät ist von außen erreichbar.'):cp.way&&cp.way.giving==='closed'?T('Von außen kommt niemand zu dir durch. Dein Node gibt gerade nichts ab, auch deine eigenen Videos nicht. Mit dem Haken bei „Ich gebe Videos ab“ geht es auch ohne offenen Port.'):T('Dein Gerät ist von außen nicht erreichbar. Abgeben geht trotzdem, nur eine Brücke betreiben geht hier nicht.')};
 paint();
 if(checking&&!timer){timer=setTimeout(()=>{timer=0;pull()},3000)}}
/* Rolle am Node umschalten, ohne Neustart (der Node baut die Rolle selbst um) */
window.rlNode=function(st){const b=st.br?{offer_seed:'0',offer_dir:'1',offer_onramp:'1'}:st.se?{offer_seed:'1',offer_dir:'0',offer_onramp:'0'}:{offer_seed:'0',offer_dir:'0',offer_onramp:'0'};
 const m=document.getElementById('rl_msg');if(m)m.textContent=T('Rolle wird umgeschaltet …');
 fetch('/api/settings',{method:'POST',body:JSON.stringify(b)}).then(x=>x.json()).then(()=>{window.BRDIRTY=0;[2500,6000].forEach(t=>setTimeout(async()=>{try{if(window.brLoad)brLoad()}catch(e){}const g=await j('/api/capabilities'),NOW={share:'Andere LBRY Oxide laden direkt bei dir.',direct:'Du gibst direkt ab.',direct_unknown:'Du gibst direkt ab, sofern dein Port offen ist.',bridge:'Du gibst über eine Brücke ab.',mesh:'Andere LBRY Oxide laden direkt bei dir. Für die übrigen LBRY-Apps sucht dein Node noch eine Brücke.',search:'Dein Node sucht eine Brücke.',closed:'Du gibst gerade nichts ab.',phone:'Dein Handy gibt nichts ab.',serve:'Deine Brücke läuft.',serve_closed:'Deine Brücke läuft, aber von außen kommt niemand durch.',viewer:'Zuschauer-Modus.',hidden:'Die Sichtbarkeit ist aus.',off:'Der Node ist ausgeschaltet.'};if(m&&g&&g.way)m.textContent=T(NOW[g.way.giving]||'')},t))}).catch(()=>{if(m)m.textContent=T('nicht erreichbar')})};
setTimeout(pull,1200);setInterval(()=>{if(sec&&!sec.hidden&&document.visibilityState==='visible')pull()},2500);
})();
