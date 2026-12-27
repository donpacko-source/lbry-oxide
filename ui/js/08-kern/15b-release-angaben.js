/* ---- Release-Angaben: gut lesbarer Block am Ende der Beschreibung (docs/RELEASES) ---- */
const REL_MARK='--- Release ---';
function relParse(desc){const s=String(desc||''),i=s.lastIndexOf(REL_MARK);if(i<0||(i>0&&s[i-1]!=='\n'))return null;
 const r={text:s.slice(0,i).trim(),project:'',version:'',os:'',cpu:'',sha256:'',source:'',type:'',status:'',reason:'',commit:'',mirror:'',changes:''},l=s.slice(i+REL_MARK.length).replace(/^\s*\n/,'').split('\n');
 const K={project:'project',version:'version',os:'os',cpu:'cpu','sha-256':'sha256',source:'source',type:'type',status:'status',reason:'reason',commit:'commit',mirror:'mirror'};
 for(let k=0;k<l.length;k++){if(/^changes:\s*$/i.test(l[k])){r.changes=l.slice(k+1).join('\n').trim();break}
  const m=/^([A-Za-z0-9-]{2,8}):\s*(.*)$/.exec(l[k]),f=m&&K[m[1].toLowerCase()];if(f)r[f]=m[2].trim().slice(0,f==='sha256'?64:f==='source'||f==='reason'?200:60)}
 if(!/^[0-9a-f]{64}$/i.test(r.sha256))r.sha256='';r.sha256=r.sha256.toLowerCase();if(!/^https:\/\/[a-z0-9.-]+\.[a-z]{2,}(\/[^\s"<>]*)?$/i.test(r.source))r.source='';
 return r.project&&(r.version||r.type)?r:null}
function relBuild(text,r){const c=s=>String(s||'').replace(/\s+/g,' ').trim().slice(0,60);
 return [String(text||'').trim(),[REL_MARK,'Project: '+c(r.project),r.version?'Version: '+c(r.version):'',r.type?'Type: '+c(r.type):'',r.os?'OS: '+c(r.os):'',r.cpu?'CPU: '+c(r.cpu):'',r.sha256?'SHA-256: '+r.sha256:'',r.source?'Source: '+String(r.source).trim().slice(0,200):'',r.commit?'Commit: '+c(r.commit):'',r.mirror?'Mirror: '+c(r.mirror):'',r.status?'Status: '+c(r.status):'',r.reason?'Reason: '+String(r.reason).replace(/\s+/g,' ').trim().slice(0,200):'',r.changes?'Changes:\n'+String(r.changes).trim():''].filter(Boolean).join('\n')].filter(Boolean).join('\n\n')}
/* Vom Kanal zurückgezogen? */
const relDead=r=>/^withdrawn$/i.test(r.status||'');
/* Beschreibung mit oder ohne diese Markierung. Passt sie nicht in 1500 Zeichen, werden die Neuerungen gekürzt */
function relMark(desc,on,reason,r0){const r=relParse(desc)||(r0?Object.assign({},r0,{text:String(desc||'').trim()}):null);if(!r)return null;r.status=on?'withdrawn':'';r.reason=on?reason||'':'';let t=relBuild(r.text,r);const over=[...t].length-1500;if(over>0){const c=[...r.changes];if(c.length<over+3)return null;r.changes=c.slice(0,c.length-over-3).join('').trim()+' …';t=relBuild(r.text,r)}return [...t].length<=1500?t:null}
/* Versionen vergleichen: Zahlen als Zahlen, eine Vorabversion (1.0-beta) liegt vor der fertigen (1.0) */
function relCmp(a,b){const sp=v=>{const m=/^v?([0-9.]*)(.*)$/i.exec(String(v).trim());return[m[1].split('.').filter(Boolean).map(Number),m[2].replace(/^[-+_ ]/,'').toLowerCase()]};const[x,p]=sp(a),[y,q]=sp(b);
 for(let i=0;i<Math.max(x.length,y.length);i++){const d=(x[i]||0)-(y[i]||0);if(d)return d<0?-1:1}
 if(p===q)return 0;if(!p)return 1;if(!q)return -1;return p.localeCompare(q,'en',{numeric:true})<0?-1:1}
/* Betriebssystem und Prozessor aus dem Dateinamen */
function relGuess(n){n=String(n||'').toLowerCase();const e=(/\.([a-z0-9]{1,8})$/.exec(n)||[])[1]||'',o={os:'',cpu:'',version:''};
 if(['exe','msi','msix','appx'].includes(e)||/win(dows|32|64)?(?![a-z])/.test(n)&&!/darwin/.test(n))o.os='Windows';else if(e==='apk'||/android/.test(n))o.os='Android';else if(['dmg','pkg'].includes(e)||/mac ?os|darwin|osx/.test(n))o.os='macOS';else if(['deb','rpm','appimage','run'].includes(e)||/linux|debian|ubuntu|raspberry/.test(n))o.os='Linux';
 if(/aarch64|arm64/.test(n))o.cpu='ARM64';else if(/armv7|armhf/.test(n))o.cpu='ARM';else if(/x86[_-]?64|amd64|x64|win64/.test(n))o.cpu='x86-64';else if(/i[36]86|x86|win32/.test(n))o.cpu='x86';
 const v=/(?:^|[^0-9a-z])v?(\d+(?:\.\d+){1,3}(?:-(?:alpha|beta|rc)[.0-9]*\d|-(?:alpha|beta|rc))?)(?![0-9])/.exec(n.replace(/x86[_-]64/g,''));if(v)o.version=v[1];return o}
/* Gerät, auf dem diese Seite offen ist */
function relDevice(){const d=pcDev(),u=navigator.userAgent||'';return{os:d?d[0]:'',cpu:/aarch64|arm64/i.test(u)?'arm64':/x86_64|x86-64|win64|x64|amd64/i.test(u)?'x86-64':d&&d[0]==='android'?'arm64':''}}
function relFits(r){const d=relDevice(),o=r.os.toLowerCase(),c=r.cpu.toLowerCase();if(!d.os||!o||o!==d.os)return 0;return !c?2:c===d.cpu?3:d.cpu?0:1}
/* Gleiches Projekt, auch wenn Groß- und Kleinschreibung, Leer- und Bindestriche abweichen */
const relKey=p=>String(p||'').toLowerCase().replace(/[-_\s]+/g,' ').trim();
/* Ältere Software ohne Angaben: Projekt, Version und System aus dem Dateinamen, nur wenn eine Version zu erkennen ist */
function relAuto(x){const n=x.file_name||'',e=(/\.([a-z0-9]{1,10})$/i.exec(n)||[])[1]||'',prog=/^(exe|msi|msix|appx|apk|dmg|pkg|deb|rpm|appimage|flatpak|run|jar)$/i.test(e),arch=/^(zip|7z|rar|gz|xz|bz2|zst|tgz)$/i.test(e);if(!prog&&!arch)return null;
 const g=relGuess(n),gt=relGuess(x.title||''),v=g.version||gt.version;if(!v||(arch&&!g.os&&!gt.os))return null;const cut=s=>String(s||'').split(/(?:^|[\s_.(-]+)v?\d+\.\d|[-_ .(](?:win(?:dows|32|64)?|linux|mac(?:os)?|osx|android|darwin|x86|x64|amd64|arm\w*|i[36]86|setup|installer|portable|version)(?![a-z])/i)[0].replace(/[-_\s]+/g,' ').replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}+#]+$/gu,'').trim();
 const p=[cut(n),cut(x.title)].find(s=>s.length>1&&s.length<=60&&/\p{L}/u.test(s));if(!p)return null;
 return{text:String(x.description||'').trim(),project:p,version:v,os:g.os||gt.os,cpu:g.cpu||gt.cpu,sha256:'',source:'',type:'',status:'',reason:'',changes:'',auto:true}}
const relOf=x=>relParse(x.description)||relAuto(x);
/* Alle Dateien desselben Projekts im selben Kanal, neueste Version zuerst */
const relMem={};
/* Alle Software-Einträge eines Kanals (die 100 neuesten Dateien), 5 Minuten gemerkt. Gleichzeitige Anfragen teilen sich eine Antwort */
function relChan(cid,age){const m=relMem[cid];if(m&&Date.now()-m.t<(age||300000))return m.p;
 const p=(async()=>{const out=[],seen=new Set();for(let o=0;o<100;o+=20){const j=await (await fetch('/api/channel?id='+cid+'&type=files&n=20&offset='+o)).json();if(!j.ok)throw new Error(j.error||'');const it=j.items||[];
  it.forEach(x=>{const r=relOf(x);if(r&&x.sig!==0&&!seen.has(x.claim_id)){seen.add(x.claim_id);out.push({x,r})}});if(it.length<20)break}return out})();
 relMem[cid]={t:Date.now(),p};p.catch(()=>{if(relMem[cid]&&relMem[cid].p===p)delete relMem[cid]});return p}
async function relList(cid,project){const out=(await relChan(cid)).filter(z=>!z.r.type&&relKey(z.r.project)===relKey(project));
 return out.sort((a,b)=>relCmp(b.r.version,a.r.version)||relFits(b.r)-relFits(a.r)||(b.x.release_time||0)-(a.x.release_time||0))}
/* READMEs eines Projekts, neueste zuerst */
async function relReadmes(cid,project){return(await relChan(cid)).filter(z=>/^readme$/i.test(z.r.type)&&z.x.sd_hash&&relKey(z.r.project)===relKey(project)).sort((a,b)=>(b.x.release_time||0)-(a.x.release_time||0))}
/* Quellcode eines Projekts, neuester Stand zuerst */
async function relSources(cid,project){return(await relChan(cid)).filter(z=>/^source$/i.test(z.r.type)&&z.x.sd_hash&&relKey(z.r.project)===relKey(project)).sort((a,b)=>(b.x.release_time||0)-(a.x.release_time||0))}
/* Zählt dieser Eintrag als Projekt? READMEs allein nicht */
const relShow=z=>!z.r.type||/^source$/i.test(z.r.type);
/* Text einer Datei holen, der Node lädt ihn vorher */
async function relText(x){if((x.size||0)>8388608)throw new Error('big');await pcPrep(x);try{await fetch('/api/get/'+x.sd_hash+'?watch=1',{method:'POST'})}catch(e){}const ac=new AbortController(),t=setTimeout(()=>ac.abort(),120000);try{const r=await fetch('/file/'+x.sd_hash+'?live=1'+(x.size>0?'&size='+Math.round(x.size):''),{signal:ac.signal});if(!r.ok)throw new Error('laden');return await r.text()}finally{clearTimeout(t)}}
/* Neuere Version zu einer geladenen Datei: gleiches Projekt, gleicher Kanal, gleiches System. null = keine */
async function relNewer(cid,claim){try{const all=await relChan(cid,1800000),me=all.find(z=>z.x.claim_id===claim);if(!me||me.r.type)return null;
  const l=all.filter(z=>!z.r.type&&!relDead(z.r)&&relKey(z.r.project)===relKey(me.r.project)&&z.r.os===me.r.os&&z.r.cpu===me.r.cpu&&relCmp(z.r.version,me.r.version)>0&&(/-/.test(me.r.version)||!/-/.test(z.r.version))).sort((a,b)=>relCmp(b.r.version,a.r.version));
  return{newer:l[0]||null,gone:relDead(me.r)?me.r:null}}catch(e){return null}}
/*CSV mit Anführungszeichen*/
window.csvRows=t=>{const rows=[];let r=[],c='',q=false;t=String(t).replace(/^\ufeff/,'');const d=(t.split('\n')[0].match(/;/g)||[]).length>(t.split('\n')[0].match(/,/g)||[]).length?';':/\t/.test(t.split('\n')[0])&&!/,/.test(t.split('\n')[0])?'\t':',';
 for(let i=0;i<t.length;i++){const x=t[i];if(q){if(x==='"'){if(t[i+1]==='"'){c+='"';i++}else q=false}else c+=x}else if(x==='"'&&!c)q=true;else if(x===d){r.push(c);c=''}else if(x==='\n'){r.push(c.replace(/\r$/,''));rows.push(r);r=[];c=''}else c+=x}
 if(c||r.length){r.push(c);rows.push(r)}return rows};
