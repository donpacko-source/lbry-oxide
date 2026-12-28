/*HEIMNETZ: Die Seite ist über den Port im Heimnetz geöffnet (src/net/homeui.rs). Dort läuft alles unverschlüsselt.
Ohne Freigabe schickt die Seite deshalb nichts ab, was ein Passwort oder die 12 Wörter enthält oder Geld bewegt. Der Node lehnt es ebenfalls ab*/
(function(){
const H=window.HOME_MODE;if(!H)return;
const F=window.fetch.bind(window),S=['pw','password','oldpw','old','new','words','src','kdf'],P=['/api/wallet/create','/api/wallet/restore','/api/wallet/reset','/api/wallet/reveal','/api/wallet/remove','/api/wallet/password','/api/kdf/account/','/api/agent/','/api/wallet/send','/api/wallet/channels/import','/api/tip/send','/api/unsupport/send','/api/update/send','/api/abandon/send','/api/buy/send','/api/repost/send','/api/channel/create','/api/channel/edit/send','/api/publish/create','/api/playlist/create','/api/yt/start','/api/kdf/start','/api/kdf/stop','/api/kdf/trade/order','/api/kdf/trade/cancel','/api/kdf/trade/unlock','/api/kdf/trade/recover','/api/kdf/trade/withdraw','/api/market/announce'];
const NO='Im Heimnetz gesperrt: Zahlungen, Passwörter und die 12 Wörter gingen hier unverschlüsselt durchs WLAN. Öffne dafür die Oberfläche auf dem Gerät selbst oder erlaube es unter Einstellungen, Zugriff.';
const secret=(p,b)=>{if(P.some(x=>p.startsWith(x)))return true;if(typeof b!=='string'||b.trim()[0]!=='{')return false;try{const j=JSON.parse(b);return S.some(k=>typeof j[k]==='string'&&j[k]!=='')}catch(e){return false}};
let gone=false;
window.fetch=async(u,o)=>{const p=String(u&&u.url||u).replace(location.origin,'').split('?')[0];
 if(o&&o.method==='POST'&&!H.money&&p!=='/api/home'&&secret(p,o.body))return new Response(JSON.stringify({ok:false,error:window.tr?window.tr(NO):NO}),{status:200,headers:{'Content-Type':'application/json'}});
 const r=await F(u,o);
 /*Abgemeldet oder Passwort geändert: zurück zur Anmeldung*/
 if(r.status===401&&p.startsWith('/api/')&&!gone){gone=true;location.reload()}
 return r};
/*Die Zwischenablage gibt der Browser nur auf dem Gerät selbst oder bei https her*/
if(!navigator.clipboard)try{Object.defineProperty(navigator,'clipboard',{value:{writeText:t=>new Promise((ok,no)=>{const i=document.createElement('textarea');i.value=t;i.style.cssText='position:fixed;opacity:0';document.body.appendChild(i);i.select();let y=false;try{y=document.execCommand('copy')}catch(e){}i.remove();y?ok():no()})}})}catch(e){}
})();
