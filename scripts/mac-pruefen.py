#!/usr/bin/env python3
"""Prüft die Mac-App auf einem echten Mac: einhängen, kopieren, starten wie ein Nutzer, bedienen, neu starten, beenden.
Aufruf: mac-pruefen.py <datei.dmg> [ordner für Bilder]      Braucht nur, was macOS mitbringt. Gedacht für die Macs von GitHub."""
import base64, glob, http.server, json, os, plistlib, re, shutil, subprocess, sys, threading, time, urllib.request

DMG, OUT = sys.argv[1], (sys.argv[2:] or ["bilder"])[0]
NAME, ID, API = "LBRY Oxide", "org.lbrynode.app", "http://127.0.0.1:5580"
APP = f"/Applications/{NAME}.app"
DATA = os.path.expanduser(f"~/Library/Application Support/{ID}")
LOG = "/tmp/lbry-node.log"
bad = []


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


def bild(name):
    """Bildschirmfoto, dazu als Text ins Protokoll: So kommt man auch ohne Herunterladen des Artefakts daran."""
    os.makedirs(OUT, exist_ok=True)
    png, jpg = f"/tmp/{name}.png", f"{OUT}/{name}.jpg"
    sh("screencapture", "-x", png)
    if not os.path.exists(png):
        return print(f"kein Bild {name}")
    sh("sips", "-s", "format", "jpeg", "-s", "formatOptions", "55", "-Z", "1500", png, "--out", jpg)
    b = base64.b64encode(open(jpg, "rb").read()).decode()
    print(f"BILD-ANFANG {name} {len(b)}")
    for i in range(0, len(b), 2000):
        print("B64:" + b[i:i + 2000])
    print("BILD-ENDE", flush=True)


def skript(text, t=60):
    return sh("osascript", "-e", text, t=t)


def pid():
    p = sh("pgrep", "-x", NAME).split()
    return int(p[-1]) if p else 0


def da():
    return warte(120, lambda: api("/api/resources"))


# --------------------------------------------------------------- Paket
zeig("System", sh("sw_vers") + "\n" + sh("uname", "-m") + "\n" + sh("sysctl", "-n", "machdep.cpu.brand_string", "hw.memsize") + "\n" + sh("spctl", "--status"))
print(f"{DMG}: {os.path.getsize(DMG) / 1e6:.1f} MB")
m = plistlib.loads(subprocess.run(["hdiutil", "attach", "-plist", "-nobrowse", DMG], capture_output=True, check=True).stdout)
vol = [e["mount-point"] for e in m["system-entities"] if e.get("mount-point")][0]
zeig("Inhalt der DMG", sh("ls", "-la", vol))
sh("open", vol)
time.sleep(4)
bild("mac-01-dmg")
shutil.rmtree(APP, ignore_errors=True)
sh("ditto", f"{vol}/{NAME}.app", APP, t=120)
skript('tell application "Finder" to close every window')
sh("hdiutil", "detach", vol)
info = plistlib.load(open(f"{APP}/Contents/Info.plist", "rb"))
exe = f"{APP}/Contents/MacOS/{info['CFBundleExecutable']}"
zeig("Info.plist", json.dumps(info, indent=1, ensure_ascii=False))
zeig("Dateien", sh("find", APP, "-type", "f", "-size", "+0"))
pruef("Programm für beide Prozessorarten", set(sh("lipo", "-archs", exe).split()) == {"x86_64", "arm64"}, sh("lipo", "-archs", exe))
pruef("Unterschrift stimmt", subprocess.run(["codesign", "--verify", "--deep", "--strict", APP]).returncode == 0, sh("codesign", "-dv", APP, ok=False).replace("\n", " | "))
print("Gatekeeper sagt:", sh("spctl", "-a", "-vv", APP, ok=False).replace("\n", " | "))
print("Größe der App:", sh("du", "-sh", APP).split("\t")[0])

# --------------------------------------------------------------- erster Start wie nach einem Download: Was sieht der Nutzer?
sh("xattr", "-w", "com.apple.quarantine", f"0083;{int(time.time()):x};Safari;", APP)
subprocess.Popen(["open", APP], stderr=subprocess.DEVNULL)
time.sleep(12)
bild("mac-02-erster-start")
zeig("Fenster des Systems beim ersten Start", skript('''set t to ""
tell application "System Events"
 repeat with n in {"CoreServicesUIAgent", "SecurityAgent", "UserNotificationCenter"}
  if exists process n then
   repeat with w in windows of process n
    set t to t & n & ": " & (value of every static text of w as text) & " / " & (name of every button of w as text) & linefeed
   end repeat
  end if
 end repeat
end tell
t'''))
sh("killall", "CoreServicesUIAgent")
if pid():
    print("Der Mac hat die App trotz Kennzeichnung gestartet (Gatekeeper ist auf diesem Rechner aus)")
    sh("killall", NAME)
    time.sleep(3)
sh("xattr", "-d", "com.apple.quarantine", APP)

# --------------------------------------------------------------- starten
hits = []


class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        hits.append((self.path, self.headers.get("User-Agent", "")))
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"ok")

    def log_message(self, *a):
        pass


srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
# Eigene Treffpunkte: Der Prüflauf soll fremde Nodes und Brücken in Ruhe lassen. Gilt auch nach dem Neustart der App
for k, v in {"LBRY_TEST_NET": "1", "LBRY_BRIDGE_HELLO_PORT": "5998", "LBRY_LINK_PROBE": f"http://127.0.0.1:{srv.server_port}/draussen"}.items():
    sh("launchctl", "setenv", k, v)
t0 = time.time()
sh("open", "--stdout", LOG, "--stderr", LOG, APP)
if not pruef("App startet, der Node antwortet", bool(da()), f"{time.time() - t0:.1f} s"):
    bild("mac-fehler")
    zeig("Protokoll", open(LOG).read()[-6000:] if os.path.exists(LOG) else "keins")
    sys.exit(1)
time.sleep(8)
bild("mac-03-start")
p1 = pid()
print("Prozess", p1, sh("ps", "-o", "pid,rss,etime,comm", "-p", str(p1)))

r, s, l, v = api("/api/resources"), api("/api/sysinfo"), api("/api/limits"), api("/api/volumes")
zeig("/api/resources", json.dumps(r)[:1500])
zeig("/api/sysinfo", json.dumps(s)[:1500])
zeig("/api/limits", json.dumps(l)[:1500])
zeig("/api/volumes", json.dumps(v)[:2500])
zeig("/api/portmap", json.dumps(api("/api/portmap"))[:1500])
zeig("Datenordner", sh("ls", "-la", DATA))

# --------------------------------------------------------------- Laufwerke
sh("hdiutil", "create", "-size", "300m", "-fs", "ExFAT", "-volname", "PRUEFUNG", "/tmp/pruefung.dmg", t=120)
sh("hdiutil", "attach", "/tmp/pruefung.dmg")
v = api("/api/volumes")
pruef("Angeschlossenes Laufwerk wird erkannt", "/Volumes/PRUEFUNG" in json.dumps(v), json.dumps([x for x in v.get("rows", v.get("list", [])) if "PRUEF" in json.dumps(x)])[:600])

# --------------------------------------------------------------- Link nach draußen
pruef("Link nach draußen geht im Browser auf", bool(warte(60, lambda: [h for h in hits if h[0] == "/draussen"])), str(hits[:2]))
sh("killall", "Safari")

# --------------------------------------------------------------- Bedienung
zeig("Oberfläche für Hilfsprogramme", skript(f'''tell application "System Events" to tell process "{NAME}"
 set frontmost to true
 set w to window 1
 return (name of w) & " " & (size of w as text) & linefeed & (role of UI elements of w as text) & linefeed & (name of menu bar items of menu bar 1 as text)
end tell''', 90))
bild("mac-04-bedienung")

# --------------------------------------------------------------- beenden, wieder starten
alt = pid()
skript(f'tell application "{NAME}" to quit')
pruef("Beenden über das Menü", bool(warte(30, lambda: not pid())))
sh("open", "--stdout", LOG + "2", "--stderr", LOG + "2", APP)
pruef("Startet wieder", bool(da()) and pid() != alt, f"{alt} -> {pid()}")
alt = pid()
try:
    print("Neustart:", api("/api/restart", "{}"))
except Exception as e:
    print("Neustart:", e)
pruef("Node neu starten", bool(warte(60, lambda: pid() not in (0, alt) and api("/api/resources"))), f"{alt} -> {pid()}")
time.sleep(5)
bild("mac-05-neustart")
zeig("Protokoll", open(LOG).read()[-5000:])
zeig("Protokoll nach dem zweiten Start", open(LOG + "2").read()[-2500:])
zeig("Abstürze", "\n".join(glob.glob(os.path.expanduser("~/Library/Logs/DiagnosticReports/*"))) + "\n" + (open(DATA + "/panic.log").read() if os.path.exists(DATA + "/panic.log") else ""))
sh("killall", NAME)
print("BESTANDEN" if not bad else "::error::Mac-Prüfung nicht bestanden: " + ", ".join(bad))
sys.exit(1 if bad else 0)
