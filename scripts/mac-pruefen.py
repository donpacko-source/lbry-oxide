#!/usr/bin/env python3
"""Prüft die Mac-App auf einem echten Mac: einhängen, kopieren, starten wie ein Nutzer, bedienen, neu starten, beenden.
Aufruf: mac-pruefen.py <datei.dmg> [ordner für Bilder]      Braucht nur, was macOS mitbringt. Gedacht für die Macs von GitHub."""
import base64, glob, http.server, itertools, json, os, plistlib, shutil, subprocess, sys, threading, time, urllib.request

DMG, OUT = sys.argv[1], (sys.argv[2:] or ["bilder"])[0]
NAME, ID, API = "LBRY Oxide", "org.lbrynode.app", "http://127.0.0.1:5580"
APP, HOME = f"/Applications/{NAME}.app", os.path.expanduser("~")
DATA, DOWN = f"{HOME}/Library/Application Support/{ID}", f"{HOME}/Downloads"
LOG, PROBE = "/tmp/lbry-node.log", "/tmp/lbry-probe.js"
bad, hits, antwort, zahl = [], [], {}, itertools.count(1)


def sh(*a, t=60, ok=True):
    try:
        r = subprocess.run(a, capture_output=True, text=True, timeout=t)
    except subprocess.TimeoutExpired:
        return "(keine Antwort)"
    return (r.stdout + ("" if r.returncode == 0 and ok else r.stderr)).strip()


def zeig(was, text):
    print(f"--- {was}\n{text}", flush=True)


def pruef(was, gut, mehr=""):
    print(("ok     " if gut else "FEHLER ") + was + (f": {mehr}" if mehr != "" else ""), flush=True)
    if not gut:
        bad.append(was)
    return gut


def api(p, body=None, t=20):
    r = urllib.request.Request(API + p, data=None if body is None else body.encode(), method="GET" if body is None else "POST")
    with urllib.request.urlopen(r, timeout=t) as f:
        return json.loads(f.read() or b"{}")


def warte(sek, f, takt=0.5):
    ende = time.time() + sek
    while time.time() < ende:
        try:
            if x := f():
                return x
        except Exception:
            pass
        time.sleep(takt)
    return None


def bild(name, breit=1300):
    """Bildschirmfoto, dazu als Text ins Protokoll: So kommt man auch ohne Herunterladen des Artefakts daran."""
    os.makedirs(OUT, exist_ok=True)
    png, jpg = f"/tmp/{name}.png", f"{OUT}/{name}.jpg"
    sh("screencapture", "-x", png)
    if not os.path.exists(png):
        return print(f"kein Bild {name}")
    sh("sips", "-s", "format", "jpeg", "-s", "formatOptions", "55", "-Z", str(breit), png, "--out", jpg)
    b = base64.b64encode(open(jpg, "rb").read()).decode()
    print(f"BILD-ANFANG {name} {len(b)}")
    for i in range(0, len(b), 2000):
        print("B64:" + b[i:i + 2000])
    print("BILD-ENDE", flush=True)


def skript(text, t=60):
    return sh("osascript", "-e", text, t=t)


def knopf(prozess, *namen, sek=0):
    """Drückt in einem Fenster des Programms den ersten Knopf mit einem dieser Namen. Rückgabe: Text des Fensters."""
    liste = ", ".join(f'"{n}"' for n in namen)
    s = f'''tell application "System Events"
 if not (exists process "{prozess}") then return ""
 tell process "{prozess}"
  repeat with w in windows
   repeat with n in {{{liste}}}
    if exists button (n as text) of w then
     set t to value of every static text of w
     click button (n as text) of w
     set AppleScript's text item delimiters to " | "
     return "[" & n & "] " & (t as text)
    end if
   end repeat
  end repeat
 end tell
end tell
return ""'''
    return warte(sek, lambda: skript(s)) or "" if sek else skript(s)


def nachfragen():
    """Nachfragen des Systems (lokales Netz, Ordner Downloads, Kamera) wie ein Nutzer erlauben."""
    for p in ("UserNotificationCenter", "universalAccessAuthWarn"):
        while a := knopf(p, "Allow", "OK"):
            print("  Nachfrage erlaubt:", a, flush=True)
            time.sleep(1.5)
            if a.startswith("("):
                break


def pid():
    p = sh("pgrep", "-x", NAME).split()
    return int(p[-1]) if p else 0


def da():
    return warte(120, lambda: api("/api/resources"))


# ---------------------------------------------------------------- In der Oberfläche der App etwas ausführen (LBRY_APP_PROBE)
class H(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        b = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        antwort[int(self.path.split("/")[-1])] = (json.loads(b),)
        self.do_GET()

    def do_GET(self):
        hits.append((self.path, self.headers.get("User-Agent", "")))
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"ok")

    def log_message(self, *a):
        pass


srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
SRV = f"http://127.0.0.1:{srv.server_port}"


def js_los(code):
    nr = next(zahl)
    with open(PROBE + ".neu", "w") as f:
        f.write(f"(async()=>{{let r;try{{r=await(async()=>{{{code}}})()}}catch(e){{r='!'+(e&&e.name)+': '+(e&&e.message||e)}}"
                f"fetch('{SRV}/js/{nr}',{{method:'POST',mode:'no-cors',body:JSON.stringify(r===undefined?null:r)}})}})()")
    os.rename(PROBE + ".neu", PROBE)
    return nr


def js_da(nr, t=30):
    a = warte(t, lambda: antwort.get(nr), 0.2)
    return a[0] if a else "(keine Antwort)"


def js(code, t=30):
    return js_da(js_los(code), t)


if DMG == "fenster":
    print(sh("clang", "-fobjc-arc", "-framework", "Cocoa", "-framework", "WebKit", "-o", "/tmp/fenster", "scripts/mac-fenster.m", t=300, ok=False), sh("sw_vers", "-productVersion"))
    print(sh("/tmp/fenster", t=200, ok=False))
    sys.exit()

# ================================================================ Paket
zeig("System", sh("sw_vers") + "\n" + sh("uname", "-m") + "\n" + sh("sysctl", "-n", "machdep.cpu.brand_string", "hw.memsize", "kern.maxfilesperproc") + "\n" + sh("spctl", "--status"))
print(f"{DMG}: {os.path.getsize(DMG) / 1e6:.1f} MB")
m = plistlib.loads(subprocess.run(["hdiutil", "attach", "-plist", DMG], capture_output=True, check=True).stdout)
vol = [e["mount-point"] for e in m["system-entities"] if e.get("mount-point")][0]
zeig("Inhalt der DMG", sh("ls", "-laR", vol)[:3000])
sh("open", vol)
time.sleep(4)
bild("mac-01-dmg")
skript('tell application "System Events" to tell appearance preferences to set dark mode to true')
time.sleep(3)
bild("mac-01-dmg-dunkel")
skript('tell application "System Events" to tell appearance preferences to set dark mode to false')
shutil.rmtree(APP, ignore_errors=True)
sh("ditto", f"{vol}/{NAME}.app", APP, t=120)
skript('tell application "Finder" to close every window')
sh("hdiutil", "detach", vol)
info = plistlib.load(open(f"{APP}/Contents/Info.plist", "rb"))
exe = f"{APP}/Contents/MacOS/{info['CFBundleExecutable']}"
zeig("Info.plist", json.dumps(info, ensure_ascii=False))
zeig("Dateien", sh("find", APP, "-type", "f", "-size", "+0", "-exec", "ls", "-la", "{}", "+"))
for p in glob.glob(f"{APP}/Contents/MacOS/*"):
    a = sh("lipo", "-archs", p)
    pruef(f"{os.path.basename(p)} für beide Prozessorarten", set(a.split()) == {"x86_64", "arm64"}, a)
pruef("Unterschrift stimmt", subprocess.run(["codesign", "--verify", "--deep", "--strict", APP]).returncode == 0, sh("codesign", "-dv", APP, ok=False).replace("\n", " | "))
print("Gatekeeper sagt:", sh("spctl", "-a", "-vv", APP, ok=False).replace("\n", " | "))
print("Größe der App:", sh("du", "-sh", APP).split("\t")[0])

# ================================================================ erster Start wie nach einem Download: Was sieht der Nutzer?
sh("xattr", "-w", "com.apple.quarantine", f"0083;{int(time.time()):x};Safari;", APP)
subprocess.Popen(["open", APP], stderr=subprocess.DEVNULL)
time.sleep(10)
bild("mac-02-erster-start")
t = knopf("CoreServicesUIAgent", "Done", "Cancel", "OK", sek=10)
pruef("macOS hält die App an, meldet sie aber nicht als beschädigt", "verif" in t and "damaged" not in t, t)
sh("killall", NAME)
time.sleep(2)
sh("xattr", "-dr", "com.apple.quarantine", APP)

# ================================================================ starten
# Eigene Treffpunkte: Der Prüflauf soll fremde Nodes und Brücken in Ruhe lassen. Gilt auch nach dem Neustart der App
for k, v in {"LBRY_TEST_NET": "1", "LBRY_BRIDGE_HELLO_PORT": "5998", "LBRY_APP_PROBE": PROBE}.items():
    sh("launchctl", "setenv", k, v)
t0 = time.time()
sh("open", "--stdout", LOG, "--stderr", LOG, APP)
if not pruef("App startet, der Node antwortet", bool(da()), f"{time.time() - t0:.1f} s"):
    bild("mac-fehler")
    zeig("Protokoll", open(LOG).read()[-6000:] if os.path.exists(LOG) else "keins")
    sys.exit(1)
time.sleep(6)
bild("mac-03-start")
nachfragen()
p1 = pid()
print("Prozess", p1, sh("ps", "-o", "pid,rss,etime,comm", "-p", str(p1)))
r, s = api("/api/resources"), api("/api/sysinfo")
zeig("/api/resources", json.dumps(r)[:1500])
zeig("/api/sysinfo", json.dumps(s)[:1500])
pruef("Messwerte des Nodes", r["rss"] > 1e7 and r["threads"] > 5 and r["mem_total"] > r["mem_avail"] > 0 and r["disk_total"] > 0 and r["conns"] > 0 and s["os"].startswith("macOS 1") | s["os"].startswith("macOS 2"),
      f"{r['rss'] / 1e6:.0f} MB, {r['threads']} Threads, {r['cpu']} % CPU, {r['conns']} Verbindungen, {s['os']}, {s['cpu']}")
pruef("Genug offene Dateien erlaubt", s["fds_limit"] >= 10240, f"{s['fds_limit']}, macht {s['max_sessions']} Verbindungen")
zeig("Router", json.dumps(api("/api/portmap"))[:700])
zeig("Datenordner", sh("ls", "-la", DATA))

# ================================================================ Laufwerke
for fs in ("ExFAT", "APFS"):
    sh("hdiutil", "create", "-size", "300m", "-fs", fs, "-volname", f"PRUEF{fs}", f"/tmp/{fs}.dmg", t=120)
    sh("hdiutil", "attach", f"/tmp/{fs}.dmg")
zeig("Eingehängt", sh("mount"))
v = [d for d in api("/api/volumes").get("devices", []) if "PRUEF" in d.get("mount", "")]
pruef("Angeschlossene Laufwerke werden erkannt", {d["mount"] for d in v} == {"/Volumes/PRUEFExFAT", "/Volumes/PRUEFAPFS"}, json.dumps(v)[:900])
skript('tell application "Finder" to close every window')

# ================================================================ Oberfläche
js("window.__f=[];addEventListener('error',e=>__f.push(e.message+' '+(e.filename||'').split('/').pop()+':'+e.lineno));addEventListener('unhandledrejection',e=>__f.push('P '+(e.reason&&e.reason.message||e.reason)));return 1")
kann = js('''const v=document.createElement('video'),c=t=>v.canPlayType(t)||'-',md=navigator.mediaDevices,mr=t=>window.MediaRecorder&&MediaRecorder.isTypeSupported(t);
return{ua:navigator.userAgent,sicher:isSecureContext,mass:[innerWidth,innerHeight,devicePixelRatio],sprache:navigator.language,kamera:!!(md&&md.getUserMedia),bildschirm:!!(md&&md.getDisplayMedia),
 aufnahme:['video/mp4;codecs=avc1.640028,mp4a.40.2','video/webm;codecs=vp9,opus','video/webm;codecs=vp8,opus'].map(mr),stueckweise:['video/webm;codecs=vp8,opus','video/webm;codecs=vp9,opus'].map(t=>window.MediaSource&&MediaSource.isTypeSupported(t)),vollbild:document.fullscreenEnabled,zwischenablage:!!navigator.clipboard,entpacken:!!window.DecompressionStream,
 spielt:{mp4:c('video/mp4;codecs="avc1.640028,mp4a.40.2"'),hevc:c('video/mp4;codecs="hvc1.1.6.L93.B0"'),av1:c('video/mp4;codecs="av01.0.05M.08"'),webm:c('video/webm;codecs="vp9,opus"'),mkv:c('video/x-matroska'),mp3:c('audio/mpeg'),ogg:c('audio/ogg;codecs=vorbis'),flac:c('audio/flac')},
 speicher:!!localStorage,rekonstruktion:CSS.supports('color','color-mix(in srgb,red,blue)')}''')
zeig("Was das Fenster kann", json.dumps(kann, ensure_ascii=False))
pruef("Die Oberfläche läuft im Fenster der App", isinstance(kann, dict) and kann["sicher"])
for i, tab in enumerate(("abos", "suchen", "feed", "videos", "upload", "medien", "node", "speicher", "netz", "settings")):
    js(f"showTab('{tab}')")
    time.sleep(6 if tab in ("abos", "medien") else 3)
    nachfragen()
    bild(f"mac-1{i}-{tab}", 1024)
f = js("return __f")
pruef("Keine Fehler in der Oberfläche", f == [], f)

# Rückfragen: WebKit zeigt sie nur, weil die App sie zeichnet (app/src-tauri/src/mac.rs)
nr = js_los("return confirm('Den Kanal nicht mehr sichern?\\nDie Videos bleiben liegen.')")
time.sleep(2)
bild("mac-20-frage", 1024)
t = knopf(NAME, "OK", sek=10)
pruef("Rückfrage bestätigen", js_da(nr) is True, t)
nr = js_los("return confirm('Wirklich löschen?')")
t = knopf(NAME, "Cancel", "Abbrechen", sek=10)
pruef("Rückfrage abbrechen", js_da(nr) is False, t)
nr = js_los("return prompt('Neuer Name','Alt')")
time.sleep(2)
bild("mac-21-eingabe", 1024)
skript('tell application "System Events" to keystroke "Neu 1"')
t = knopf(NAME, "OK", sek=10)
a = js_da(nr)
pruef("Eingabe", a == "Neu 1", f"{a!r} {t}")
nr = js_los("return prompt('Neuer Name','Alt')")
t = knopf(NAME, "Cancel", "Abbrechen", sek=10)
pruef("Eingabe abbrechen", js_da(nr) is None, t)
nr = js_los("alert('Hinweis');return 'weiter'")
t = knopf(NAME, "OK", sek=10)
pruef("Hinweis", js_da(nr) == "weiter", t)

# Herunterladen: vom Node (der nennt den Dateinamen selbst), aus dem Speicher der Seite, zweimal derselbe Name
geladen = lambda: {os.path.basename(f): os.path.getsize(f) for f in glob.glob(f"{DOWN}/lbry-bestand*") + glob.glob(f"{DOWN}/pruefung*")}
lade = "const a=document.createElement('a');a.href=%s;a.download='%s';document.body.append(a);a.click();a.remove()"
js(lade % ("'/api/inventory.csv'", "liste.csv"))
time.sleep(3)
bild("mac-22-download", 1024)
nachfragen()
warte(20, geladen)
js(lade % ("URL.createObjectURL(new Blob(['Hallo Mac'],{type:'text/plain'}))", "pruefung.txt"))
js(lade % ("'/api/inventory.csv'", "liste.csv"))
warte(20, lambda: len(geladen()) >= 3)
time.sleep(2)
g = geladen()
pruef("Herunterladen", sorted(g) == ["lbry-bestand (1).csv", "lbry-bestand.csv", "pruefung.txt"] and g["pruefung.txt"] == 9, g)
bild("mac-23-finder", 1024)
skript('tell application "Finder" to close every window')
skript(f'tell application "{NAME}" to activate')

# Datei auswählen
open("/tmp/bild zum hochladen.txt", "w").write("12345")
js("showTab('upload')")
time.sleep(2)
nr = js_los("return await new Promise(ok=>{const i=document.getElementById('upf');i.addEventListener('change',()=>ok([...i.files].map(f=>[f.name,f.size])),{once:true,capture:true});document.getElementById('up_pick').click()})")
time.sleep(3)
skript('tell application "System Events" to keystroke "g" using {command down, shift down}')
time.sleep(2)
skript('tell application "System Events" to keystroke "/tmp/bild zum hochladen.txt"')
time.sleep(2)
bild("mac-24-datei", 1024)
for _ in range(2):   # Pfad bestätigen, dann „Öffnen“
    skript('tell application "System Events" to key code 36')
    time.sleep(2)
a = js_da(nr, 15)
time.sleep(2)
bild("mac-24-datei-danach", 1024)
pruef("Datei auswählen", a == [["bild zum hochladen.txt", 5]] and "bild zum hochladen" in js("return document.getElementById('up_box').textContent"), a)

# Link nach draußen, Zwischenablage, Vollbild
js(f"const a=document.createElement('a');a.href='{SRV}/draussen';a.target='_blank';a.rel='noopener noreferrer';document.body.append(a);a.click();a.remove()")
pruef("Link nach draußen geht im Browser auf", bool(warte(60, lambda: [h for h in hits if h[0] == "/draussen"])))
time.sleep(2)
sh("killall", "Safari")
skript(f'tell application "{NAME}" to activate')
time.sleep(1)
print("Zwischenablage:", js("await navigator.clipboard.writeText('lbry://pruefung');return 'geschrieben'"), sh("pbpaste"))
lage = lambda: skript(f'''tell application "System Events" to tell process "{NAME}"
 set t to ""
 repeat with w in windows
  set {{x, y}} to position of w
  set {{b, h}} to size of w
  set t to t & x & "," & y & " " & b & "x" & h & (" voll:" & (value of attribute "AXFullScreen" of w)) & "; "
 end repeat
 return t
end tell''')


def aufloesung(breite=0):
    """Bildschirmgröße der Prüfrechner ändern, 0 = nur anzeigen. Gilt, solange dieses Programm läuft."""
    import ctypes as c
    q = c.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")
    f = c.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
    for n in ("CGDisplayCopyAllDisplayModes", "CGDisplayCopyDisplayMode"):
        getattr(q, n).restype = c.c_void_p
    f.CFArrayGetValueAtIndex.restype = c.c_void_p
    f.CFArrayGetCount.restype = c.c_long
    for n in ("CGDisplayModeGetWidth", "CGDisplayModeGetHeight"):
        getattr(q, n).restype = c.c_size_t
        getattr(q, n).argtypes = [c.c_void_p]
    d = q.CGMainDisplayID()
    mass = lambda m: (q.CGDisplayModeGetWidth(m), q.CGDisplayModeGetHeight(m))
    if breite:
        l = c.c_void_p(q.CGDisplayCopyAllDisplayModes(d, None))
        ms = [f.CFArrayGetValueAtIndex(l, c.c_long(i)) for i in range(f.CFArrayGetCount(l))]
        print("Mögliche Größen:", sorted({mass(m) for m in ms}))
        m = min(ms, key=lambda m: abs(mass(m)[0] - breite))
        q.CGDisplaySetDisplayMode(d, c.c_void_p(m), None)
        time.sleep(3)
    return mass(q.CGDisplayCopyDisplayMode(d))


for versuch in ("", "größerer Bildschirm "):
    if versuch:
        print("Bildschirm jetzt:", aufloesung(1920))
        print("  Fenster:", lage())
    else:
        print("Bildschirm:", aufloesung())
    v = lage()
    nr = js_los("await document.documentElement.requestFullscreen();await new Promise(r=>setTimeout(r,5000));const v=!!document.fullscreenElement;await document.exitFullscreen();return v")
    for _ in range(7):
        time.sleep(1.2)
        print("  ", lage(), flush=True)
    a = js_da(nr)
    print("   nach dem Vollbild:", lage())
    time.sleep(3)
    pruef(versuch + "Vollbild und zurück", a is True and lage() == v, f"{a}, Fenster vorher {v}, danach {lage()}")
bild("mac-26-vollbild-danach", 1024)

# Kamera, Mikrofon, Bildschirm: Diese Rechner haben nichts davon. Zu sehen ist nur, was das System fragt und die Oberfläche meldet
for was, code in {"Mikrofon": "getUserMedia({audio:true})", "Kamera": "getUserMedia({video:true})", "Bildschirm": "getDisplayMedia({video:true})"}.items():
    nr = js_los(f"const s=await navigator.mediaDevices.{code};const t=s.getTracks().map(x=>x.kind+' '+x.label);s.getTracks().forEach(x=>x.stop());return t")
    time.sleep(3)
    bild(f"mac-25-{was.lower()}", 1024)
    nachfragen()
    print(f"{was}:", js_da(nr, 8), flush=True)
    skript('tell application "System Events" to key code 53')
    time.sleep(1)

# ================================================================ ein Video aus dem LBRY-Netz abspielen
js("showTab('abos')")
KURZ = '''const l=[...document.querySelectorAll('#discgrid .vc')].map(e=>({e,d:((e.querySelector('.dur')||{}).textContent||'').trim()})).filter(x=>/^\\d+:\\d\\d$/.test(x.d))
 .map(x=>({e:x.e,d:x.d,s:x.d.split(':').reduce((a,b)=>a*60+ +b,0)})).filter(x=>x.s>15).sort((a,b)=>a.s-b.s);'''
warte(40, lambda: js(KURZ + "return l.length") > 3, 2)
STAND = "const v=document.querySelector('#playbox video');return v?{zeit:v.currentTime,dauer:v.duration,bild:[v.videoWidth,v.videoHeight],bereit:v.readyState,fehler:v.error&&(v.error.code+' '+v.error.message),quelle:v.currentSrc.replace(/[0-9a-f]{60,}/,'…')}:null"
gut = None
for i in range(4):
    was = js(KURZ + f"const x=l[{i}];if(!x)return null;x.e.querySelector('.th').click();return x.d+' '+(x.e.innerText||'').split('\\n').find(t=>t.length>8)")
    if not was:
        break
    t0 = time.time()
    gut = warte(60, lambda: (lambda z: z if z and z["zeit"] > 2 else None)(js(STAND)), 1)
    print(f"Video {was}: {'läuft nach ' + format(time.time() - t0, '.0f') + ' s' if gut else 'läuft nicht'}", js(STAND), flush=True)
    if gut:
        break
bild("mac-30-video", 1024)
if pruef("Video aus dem LBRY-Netz spielt", bool(gut)):
    js("const v=document.querySelector('#playbox video');v.currentTime=v.duration*.6")
    z = warte(60, lambda: (lambda z: z if z["zeit"] > gut["dauer"] * .6 + 1.5 else None)(js(STAND)), 1)
    pruef("Springen im Video", bool(z), z or js(STAND))
js("document.querySelectorAll('video').forEach(v=>v.pause())")

# ================================================================ Wallet zum Wegwerfen
w = api("/api/wallet/create", '{"pw":"nur ein probelauf 1"}', 60)
f = f"{DATA}/wallet_vault.txt"
pruef("Wallet anlegen, sperren, entsperren", len(w.get("phrase", "").split()) == 12 and api("/api/wallet/lock", "{}").get("ok") and not api("/api/wallet/unlock", '{"pw":"falsches passwort"}', 60).get("unlocked")
      and bool(warte(40, lambda: api("/api/wallet/unlock", '{"pw":"nur ein probelauf 1"}', 60).get("ok"), 3)), {k: v for k, v in api("/api/wallet/state").items() if k in ("exists", "unlocked")})
pruef("Wallet-Datei nur für den Besitzer lesbar", os.path.exists(f) and oct(os.stat(f).st_mode)[-3:] == "600", oct(os.stat(f).st_mode)[-3:] if os.path.exists(f) else "fehlt")
del w

# ================================================================ Studio: FFmpeg auf Knopfdruck
print("FFmpeg einrichten:", api("/api/studio/setup", "{}"))
st = warte(400, lambda: (lambda x: x if x.get("ffmpeg") or x["setup"]["error"] else None)(api("/api/studio")), 2) or api("/api/studio")
pruef("FFmpeg lässt sich einrichten", bool(st.get("ffmpeg")), json.dumps(st.get("setup")))
print(sh(f"{DATA}/ffmpeg/ffmpeg", "-hide_banner", "-version").split("\n")[0])
print("Encoder:", [x.split()[1] for x in sh(f"{DATA}/ffmpeg/ffmpeg", "-hide_banner", "-encoders").split("\n") if any(k in x for k in ("libx264 ", "h264_videotoolbox", "libvpx-vp9", "libopus"))])

# ================================================================ Handel
kdf = lambda: sh("pgrep", "-lf", "/kdf").split("\n") if sh("pgrep", "-lf", "/kdf") else []
st = api("/api/kdf/status")
zeig("/api/kdf/status", json.dumps(st)[:900])
if os.path.exists(f"{APP}/Contents/MacOS/kdf"):
    print("KDF einrichten:", api("/api/kdf/install", "{}"))
    st = warte(300, lambda: (lambda x: x if (x["bin"] and x["coins"] and x["electrums"]) or (not x["job"]["running"] and x["job"]["err"]) else None)(api("/api/kdf/status")), 1) or api("/api/kdf/status")
    pruef("KDF ist bereit", st["bin"] and st["coins"] and st["electrums"], json.dumps(st.get("job")))
    print("KDF starten:", api("/api/kdf/start", "{}", 60))
    st = warte(90, lambda: (lambda x: x if x.get("running") and x.get("version") else None)(api("/api/kdf/status")), 1) or api("/api/kdf/status")
    pruef("KDF läuft", bool(st.get("running")), f"{st.get('version')} {st.get('err')} {kdf()}")
    time.sleep(20)
    print("Orderbuch LBC/LTC:", json.dumps(api("/api/kdf/orderbook?base=LBC&rel=LTC", t=60))[:400])
    js("[...document.querySelectorAll('#side button')].filter(b=>/^(Dark|Dunkel)$/.test(b.textContent.trim())).forEach(b=>b.click());showTab('wallet')")
    time.sleep(3)
    js("document.querySelector('#ntb_wal .fc[data-k=trade]').click()")
    time.sleep(12)
    bild("mac-31-handel", 1024)
    pruef("Auch danach keine Fehler in der Oberfläche", js("return __f") == [], js("return __f"))

# ================================================================ Verbrauch
time.sleep(20)
r = api("/api/resources")
print(f"Node: {r['rss'] / 1e6:.0f} MB, {r['cpu']} % CPU, {r['threads']} Threads, {r['conns']} Verbindungen, {r['blobs']} Blobs, seit {r['uptime']} s")
print(sh("ps", "-axo", "pid,rss,%cpu,comm", "-r").split("\n")[0])
print("\n".join(x for x in sh("ps", "-axo", "pid,rss,%cpu,comm").split("\n") if "LBRY" in x or "WebKit" in x))

# ================================================================ neu starten, beenden
alt = pid()
print("Neustart:", api("/api/restart", "{}"))
if not pruef("Node neu starten", bool(warte(60, lambda: pid() not in (0, alt) and api("/api/resources"))), f"{alt} -> {pid()}"):
    sh("open", APP)
    da()
pruef("KDF endet mit der App", not kdf(), kdf())
time.sleep(6)
bild("mac-40-neustart", 1024)
pruef("Nach dem Neustart läuft die App genau einmal", len(sh("pgrep", "-x", NAME).split()) == 1, sh("pgrep", "-x", NAME).replace("\n", " "))
if st.get("bin"):
    api("/api/kdf/start", "{}", 60)
    warte(30, lambda: kdf())
print("Kindprozesse vor dem Beenden:", kdf())
skript(f'tell application "{NAME}" to quit')
pruef("Beenden über das Menü", bool(warte(30, lambda: not pid())))
pruef("Danach läuft nichts weiter", bool(warte(15, lambda: not kdf() or None)) or not kdf(), kdf())
sh("open", "--stdout", LOG + "2", "--stderr", LOG + "2", APP)
pruef("Startet wieder", bool(da()))
time.sleep(4)
skript(f'tell application "System Events" to tell process "{NAME}" to click button 1 of window 1')
pruef("Fenster schließen beendet die App", bool(warte(30, lambda: not pid())))

zeig("Protokoll", "\n".join(z for z in open(LOG).read().split("\n") if " bestelle " not in z and " gespeichert " not in z)[-5000:])
zeig("Abstürze", "\n".join(glob.glob(f"{HOME}/Library/Logs/DiagnosticReports/*.ips")) + "\n" + (open(DATA + "/panic.log").read() if os.path.exists(DATA + "/panic.log") else ""))
sh("killall", NAME)
print("BESTANDEN" if not bad else "::error::Mac-Prüfung nicht bestanden: " + ", ".join(bad))
sys.exit(1 if bad else 0)
