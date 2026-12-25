"""Schreibt die englischen Texte der Webseite nach android/app/src/main/assets/en.json, damit App und Webseite dieselben Übersetzungen nutzen. Aufruf im Hauptordner: python3 android/woerter.py"""
import re,json
from playwright.sync_api import sync_playwright
s=open('ui/js/sprache/03-sprache-en.js',encoding='utf-8').read()
s=s.replace('if(window.LANG===\'de\')return;','').replace('var D={','var D=window.__D={',1)
open('/tmp/woerter.html','w',encoding='utf-8').write('<meta charset=utf-8><body><script>window.LANG="en"</script><script>'+s.replace('</script>','<\\/script>')+'</script>')
with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path='/usr/bin/google-chrome',args=['--no-sandbox']); p=b.new_page(); er=[]; p.on('pageerror',lambda e:er.append(str(e))); p.goto('file:///tmp/woerter.html'); d=p.evaluate("Object.fromEntries(Object.entries(window.__D).map(([k,v])=>[k,Array.isArray(v)?v.length:(v&&typeof v==='object'?Object.keys(v).length:typeof v)]))"); print(d,er)
    ph=p.evaluate("Object.assign({},window.__D.w||{},window.__D.WH||{},window.__D.wh||{},window.__D.ph||{})"); pt=p.evaluate("window.__D.pt.map(x=>[typeof x[0]==='string'?x[0]:x[0].source,x[1]])"); b.close()
ph={k:v for k,v in ph.items() if isinstance(v,str) and k!=v and len(k)>1}
print(len(ph),sum(len(k)+len(v) for k,v in ph.items())//1024,'KB')
ph['~']=[x for x in pt if isinstance(x[1],str) and re.search('[a-zäöüß]',x[0])]; print(len(ph['~']),'Muster')
json.dump(ph,open('android/app/src/main/assets/en.json','w',encoding='utf-8'),ensure_ascii=False,separators=(',',':'))

# Erklärung „So funktioniert der Feed“: steht in beiden Sprachen in der Webseite
f=open('ui/js/feed/49-feed-v1.js',encoding='utf-8').read(); i=f.index('const sec=EN?[')+len('const sec=EN?'); m=f.index("]:[\n",i)+1; e=f.index(']];',m)+2
with sync_playwright() as pw:
    b=pw.chromium.launch(executable_path='/usr/bin/google-chrome',args=['--no-sandbox']); p=b.new_page(); r=p.evaluate('({en:'+f[i:m]+',de:'+f[m+1:e]+'})'); b.close()
print({k:len(v) for k,v in r.items()})
json.dump(r,open('android/app/src/main/assets/feedinfo.json','w',encoding='utf-8'),ensure_ascii=False,separators=(',',':'))
