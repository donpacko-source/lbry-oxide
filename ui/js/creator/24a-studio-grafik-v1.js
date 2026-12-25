/*STUDIO-GRAFIK-V1: Schriften, Farbfilter, Rahmen und Text für Vorschaubild und Video. Gemeinsamer Zeichenteil, lädt nichts von fremden Servern.*/
window.StArt=(function(){
/*Mitgelieferte Schriften (freie Lizenzen, siehe assets/FONTS-LICENSE.txt), erst bei Gebrauch geladen*/
const FONTS=[['std','Standard','"Plus Jakarta Sans",JakartaUI,InterUI,system-ui,sans-serif','800'],['anton','Anton','"St Anton",Impact,sans-serif','400','anton.woff'],['bebas','Bebas Neue','"St Bebas",Impact,sans-serif','400','bebas-neue.woff'],['bangers','Bangers','"St Bangers",Impact,sans-serif','400','bangers.woff'],['marker','Permanent Marker','"St Marker",cursive','400','permanent-marker.woff'],['pacifico','Pacifico','"St Pacifico",cursive','400','pacifico.woff'],['playfair','Playfair Display','"St Playfair",Georgia,serif','700','playfair-700.woff'],['mono','Mono','ui-monospace,Menlo,Consolas,monospace','700']];
const got={};
function font(k){const f=FONTS.find(x=>x[0]===k)||FONTS[0];if(!f[4])return Promise.resolve();return got[k]=got[k]||(async()=>{try{const x=new FontFace(f[2].split('"')[1],'url(/f/'+f[4]+')',{weight:f[3]});await x.load();document.fonts.add(x)}catch(e){delete got[k]}})()}
const css=(k,px)=>{const f=FONTS.find(x=>x[0]===k)||FONTS[0];return f[3]+' '+px+'px '+f[2]};
/*Dieselben Werte wie look() in src/content/studio.rs*/
const ID=[0,.25,.5,.75,1],sat=s=>{const r=.2126*(1-s),g=.7152*(1-s),b=.0722*(1-s);return[r+s,g,b,r,g+s,b,r,g,b+s]};
const LOOKS=[['','Original'],['vivid','Kräftig',sat(1.35),[0,.21,.5,.8,1]],['pop','Bunt',sat(1.8),[0,.22,.53,.83,1]],['warm','Warm',[1.08,0,0,0,1,0,0,0,.86],ID],['cool','Kühl',[.88,0,0,0,1,0,0,0,1.1],ID],['film','Film',sat(.75),[.08,.29,.51,.72,.92]],['sepia','Sepia',[.393,.769,.189,.349,.686,.168,.272,.534,.131],ID],['bw','Schwarzweiß',sat(0),[0,.22,.5,.79,1]],['drama','Dramatisch',sat(.8),[0,.16,.5,.84,1],1],['noir','Noir',sat(0),[0,.1,.45,.85,1],1]];
function look(cx,W,H,k){const f=LOOKS.find(x=>x[0]===k);if(!f||!f[2])return;const d=cx.getImageData(0,0,W,H),p=d.data,m=f[2],c=f[3],lut=new Uint8ClampedArray(256);for(let i=0;i<256;i++){const x=i/255*4,j=Math.min(3,Math.floor(x));lut[i]=Math.round(255*(c[j]+(c[j+1]-c[j])*(x-j)))}
 const q=x=>lut[x<0?0:x>255?255:x|0];for(let i=0;i<p.length;i+=4){const r=p[i],g=p[i+1],b=p[i+2];p[i]=q(r*m[0]+g*m[1]+b*m[2]+.5);p[i+1]=q(r*m[3]+g*m[4]+b*m[5]+.5);p[i+2]=q(r*m[6]+g*m[7]+b*m[8]+.5)}cx.putImageData(d,0,0);
 if(f[4]){const g=cx.createRadialGradient(W/2,H/2,Math.min(W,H)*.3,W/2,H/2,Math.hypot(W,H)/2);g.addColorStop(0,'rgba(0,0,0,0)');g.addColorStop(1,'rgba(0,0,0,.62)');cx.fillStyle=g;cx.fillRect(0,0,W,H)}}
const FRAMES=[['','Keiner'],['line','Schlicht'],['double','Doppelt'],['round','Rund'],['corner','Ecken'],['shade','Schatten unten'],['cine','Kino'],['film','Filmstreifen'],['polaroid','Polaroid'],['neon','Neon'],['tape','Klebestreifen']];
function rr(cx,x,y,w,h,r){cx.beginPath();cx.moveTo(x+r,y);cx.arcTo(x+w,y,x+w,y+h,r);cx.arcTo(x+w,y+h,x,y+h,r);cx.arcTo(x,y+h,x,y,r);cx.arcTo(x,y,x+w,y,r);cx.closePath()}
function frame(cx,W,H,k,col){if(!k)return;const u=Math.min(W,H)/720;cx.save();cx.strokeStyle=cx.fillStyle=col;const box=(d,w)=>{cx.lineWidth=w*u;cx.strokeRect(d*u,d*u,W-2*d*u,H-2*d*u)};
 if(k==='line')box(8,16);
 if(k==='double'){box(10,8);box(28,5)}
 if(k==='round'){cx.beginPath();cx.rect(0,0,W,H);const r=70*u,d=20*u;cx.moveTo(d+r,d);cx.arcTo(d,d,d,d+r,r);cx.arcTo(d,H-d,d+r,H-d,r);cx.arcTo(W-d,H-d,W-d,H-d-r,r);cx.arcTo(W-d,d,W-d-r,d,r);cx.closePath();cx.fill('evenodd')}
 if(k==='corner'){const d=34*u,l=130*u;cx.lineWidth=12*u;cx.lineCap='square';[[d,d,1,1],[W-d,d,-1,1],[d,H-d,1,-1],[W-d,H-d,-1,-1]].forEach(([x,y,a,b])=>{cx.beginPath();cx.moveTo(x+a*l,y);cx.lineTo(x,y);cx.lineTo(x,y+b*l);cx.stroke()})}
 if(k==='shade'){const g=cx.createLinearGradient(0,H*.4,0,H);g.addColorStop(0,'rgba(0,0,0,0)');g.addColorStop(1,'rgba(0,0,0,.85)');cx.fillStyle=g;cx.fillRect(0,H*.4,W,H*.6)}
 if(k==='cine'){cx.fillStyle='#000';const h=H*.115;cx.fillRect(0,0,W,h);cx.fillRect(0,H-h,W,h)}
 if(k==='film'){const h=76*u;cx.fillStyle='#0b0b0b';cx.fillRect(0,0,W,h);cx.fillRect(0,H-h,W,h);cx.fillStyle='#f3f0e6';const n=Math.max(4,Math.round(W/(80*u))),s=W/n;for(let i=0;i<n;i++)[17*u,H-h+17*u].forEach(y=>{rr(cx,i*s+s*.24,y,s*.52,42*u,8*u);cx.fill()})}
 if(k==='polaroid'){cx.fillStyle='#f7f5ef';const d=30*u,b=120*u;cx.fillRect(0,0,W,d);cx.fillRect(0,0,d,H);cx.fillRect(W-d,0,d,H);cx.fillRect(0,H-b,W,b)}
 if(k==='neon'){cx.shadowColor=col;cx.lineWidth=7*u;rr(cx,30*u,30*u,W-60*u,H-60*u,36*u);[46,24,12].forEach(b=>{cx.shadowBlur=b*u;cx.stroke()});cx.shadowBlur=0;cx.strokeStyle='rgba(255,255,255,.9)';cx.lineWidth=2.5*u;cx.stroke()}
 if(k==='tape'){box(6,12);cx.globalAlpha=.82;cx.fillStyle='#ead9a0';[[0,0,-.785],[W,0,.785],[0,H,.785],[W,H,-.785]].forEach(([x,y,a])=>{cx.save();cx.translate(x,y);cx.rotate(a);cx.fillRect(-130*u,-32*u,260*u,64*u);cx.restore()})}
 cx.restore()}
const STYLES=[['out','Umriss'],['box','Kasten'],['shadow','Schatten'],['glow','Leuchten'],['plain','Schlicht']];
/*Umbrechen auf die Breite; eigene Zeilen bleiben, überlange Wörter werden geteilt*/
function wrap(cx,text,max){const out=[];String(text).split('\n').forEach(l=>{let cur='';l.split(/\s+/).filter(Boolean).forEach(w=>{const t=cur?cur+' '+w:w;if(cx.measureText(t).width<=max){cur=t;return}if(cur)out.push(cur);while(w.length>1&&cx.measureText(w).width>max){let n=w.length-1;while(n>1&&cx.measureText(w.slice(0,n)).width>max)n--;out.push(w.slice(0,n));w=w.slice(n)}cur=w});out.push(cur)});while(out.length&&!out[out.length-1])out.pop();return out}
/*o: text,font,size (bezogen auf 720er Höhe),color,style,ax,ay*/
function text(cx,W,H,o){if(!String(o.text||'').trim())return;const u=Math.min(W,H)/720,sz=o.size*u;cx.save();cx.font=css(o.font,sz);cx.textBaseline='alphabetic';cx.textAlign=o.ax;cx.lineJoin='round';
 const pad=56*u,ls=wrap(cx,o.text,W-2*pad),lh=sz*1.16,th=ls.length*lh,x=o.ax==='left'?pad:o.ax==='right'?W-pad:W/2,y0=(o.ay==='top'?pad:o.ay==='bottom'?H-pad-th:(H-th)/2)+sz*.9;
 const dark=/^#(0|1|2)/.test(o.color);
 ls.forEach((l,i)=>{if(!l)return;const y=y0+i*lh;
  if(o.style==='box'){const tw=cx.measureText(l).width,b=18*u,bx=(o.ax==='left'?x:o.ax==='right'?x-tw:x-tw/2)-b;cx.fillStyle=dark?'rgba(255,255,255,.85)':'rgba(0,0,0,.68)';cx.fillRect(bx,y-sz*.92,tw+2*b,lh+1)}
  if(o.style==='out'){cx.strokeStyle=dark?'#fff':'#000';cx.lineWidth=Math.max(4*u,sz*.15);cx.strokeText(l,x,y)}
  cx.fillStyle=o.color;
  if(o.style==='shadow'){cx.shadowColor='rgba(0,0,0,.85)';cx.shadowBlur=sz*.12;cx.shadowOffsetX=cx.shadowOffsetY=sz*.06}
  if(o.style==='glow'){cx.shadowColor=o.color;[.5,.28].forEach(b=>{cx.shadowBlur=sz*b;cx.fillText(l,x,y)});cx.shadowBlur=0;cx.fillStyle='#fff'}
  cx.fillText(l,x,y);cx.shadowColor='transparent';cx.shadowBlur=cx.shadowOffsetX=cx.shadowOffsetY=0});cx.restore()}
const COLORS=['#ffffff','#ffd84d','#5be08c','#6cc5ff','#ff6b5e','#c792ff','#111111'];
/* ---------- Bedienteile ---------- */
const tr=x=>(window.tr?window.tr(x):x);
function el(t,c,x,cs){const e=document.createElement(t);if(c)e.className=c;if(x!=null)e.textContent=x;if(cs)e.style.cssText=cs;return e}
function row(lab){const r=el('div','sm',null,'margin-top:10px');r.appendChild(el('div','mut',tr(lab),'margin-bottom:5px'));const g=el('div',null,null,'display:flex;gap:7px;overflow-x:auto;padding:3px 2px 5px');r.appendChild(g);return[r,g]}
function mark(g,v){[...g.children].forEach(b=>{const on=b.dataset.v===v;b.style.outline=on?'2px solid var(--ac,#2e9e5b)':'none';b.setAttribute('aria-pressed',on)})}
function chip(g,v,fn){const b=el('button','alt',null,'flex:none;padding:7px 12px;font-size:13px');b.type='button';b.dataset.v=v;b.onclick=()=>{mark(g,v);fn(v)};g.appendChild(b);return b}
/*arr: [[wert,name]…]*/
function choice(lab,arr,cur,fn){const[r,g]=row(lab);arr.forEach(a=>{chip(g,a[0],fn).textContent=tr(a[1])});mark(g,cur);return r}
function fonts(cur,fn){const[r,g]=row('Schrift');FONTS.forEach(f=>{const b=chip(g,f[0],fn);b.style.font=css(f[0],17);const c=document.createElement('code');c.textContent=f[1];c.style.cssText='font:inherit;background:none;padding:0;border:0;color:inherit';b.appendChild(c);font(f[0])});mark(g,cur);return r}
function colors(lab,cur,fn){const[r,g]=row(lab);COLORS.forEach(c=>{const b=chip(g,c,fn);b.style.cssText+=';width:32px;height:32px;min-width:32px;padding:0;border:1px solid var(--bd);border-radius:50%;background:'+c;b.setAttribute('aria-label',c)});mark(g,cur);return r}
/*Kleine Vorschau je Filter oder Rahmen; draw(cx,w,h,wert)*/
function tiles(lab,arr,cur,fn,draw){const[r,g]=row(lab);arr.forEach(a=>{const b=chip(g,a[0],fn);b.style.cssText+=';padding:4px;display:flex;flex-direction:column;gap:3px;align-items:center;font-size:11px';const c=document.createElement('canvas');c.width=128;c.height=72;c.style.cssText='width:80px;height:45px;border-radius:6px;display:block';b.appendChild(c);b.appendChild(el('span',null,tr(a[1])))});mark(g,cur);r.redraw=()=>[...g.children].forEach(b=>{const c=b.firstChild,x=c.getContext('2d');x.setTransform(1,0,0,1,0,0);x.clearRect(0,0,128,72);try{draw(x,128,72,b.dataset.v)}catch(e){}});r.redraw();return r}
return{FONTS,LOOKS,FRAMES,STYLES,COLORS,font,look,frame,text,choice,fonts,colors,tiles,el}})();
