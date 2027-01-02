#!/usr/bin/env python3
"""Startet die App auf einem Android-Emulator, bedient sie und gibt verkleinerte Bilder und Messwerte im Protokoll aus."""
import base64, calendar, html, http.server, io, json, os, re, subprocess, sys, threading, time, urllib.parse, urllib.request
import pruef_daten
from PIL import Image, ImageDraw, ImageFilter

PKG = "org.lbryoxide.app"
PORT = "5780"
# Der Prüflauf ist auf drei Rechner verteilt (siehe android.yml). NUR: von Hand gewählte Teile, dann nur auf einem
TEILE = {"eins": ("wallet", "handel", "bild", "software", "kanal", "melden"), "zwei": ("tempo", "bereiche", "studio", "kdf", "laden", "sichern", "klassisch"), "drei": ("system", "creator", "artikel", "live", "passwort", "konten", "zeichen")}
NUR = os.environ.get("NUR", "").strip()
MEINE = tuple(NUR.split()) if NUR else TEILE.get(os.environ.get("TEIL", ""), sum(TEILE.values(), ()))


def adb(*a, raw=False, t=60):
    try:
        r = subprocess.run(["adb", *a], capture_output=True, timeout=t)
    except subprocess.TimeoutExpired:
        return b"" if raw else ""
    return r.stdout if raw else r.stdout.decode("utf-8", "replace")


def shot(name, hide=None):
    """hide: Bereich (oben, unten), der unkenntlich gemacht wird."""
    b = adb("exec-out", "screencap", "-p", raw=True)
    try:
        im = Image.open(io.BytesIO(b)).convert("RGB")
        if hide:
            k = (0, max(0, hide[0]), im.width, min(im.height, hide[1]))
            im.paste(im.crop(k).filter(ImageFilter.GaussianBlur(22)), k)
    except Exception as e:
        print("kein Bild", name, e)
        return
    show(name, im.resize((im.width * 6 // 10, im.height * 6 // 10), Image.LANCZOS))
    return im


def show(name, im):
    o = io.BytesIO()
    im.save(o, "JPEG", quality=72)
    s = base64.b64encode(o.getvalue()).decode()
    print("\nBILD-ANFANG", name, len(s), flush=True)
    for i in range(0, len(s), 2000):
        print("B64:" + s[i:i + 2000])
    print("BILD-ENDE", name, flush=True)


BAUM = [""]


def nodes():
    x = ""
    for _ in range(4):
        adb("shell", "rm", "-f", "/sdcard/u.xml")
        m = adb("shell", "uiautomator", "dump", "/sdcard/u.xml", t=40)
        x = adb("exec-out", "cat", "/sdcard/u.xml")
        if "<node" in x:
            break
        print("   Bildschirm nicht lesbar:", m.strip()[:160])
        time.sleep(2)
    BAUM[0] = x
    out = []
    for m in re.finditer(r'text="([^"]*)"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', x):
        a, b, c, d = map(int, m.groups()[1:])
        out.append((html.unescape(m.group(1)), (a + c) // 2, (b + d) // 2))
    w = [n for n in out if n[0] == "Wait"]
    if w:
        print("   Meldung des Testsystems weggetippt:", out[0][0])
        tap(w[0][1], w[0][2])
        time.sleep(2)
        return nodes()
    return out


def tap(x, y):
    adb("shell", "input", "tap", str(x), str(y))


def find(pat, ns=None):
    for t, x, y in ns or nodes():
        if re.fullmatch(pat, t):
            return x, y
    return None


def mem(name):
    pid = adb("shell", "pidof", PKG).strip()
    st = adb("shell", "cat", f"/proc/{pid}/status") if pid else ""
    g = lambda k: (re.search(k + r":\s+(\d+)", st) or [0, "0"])[1]
    m = adb("shell", "dumpsys", "meminfo", PKG)
    tot = re.search(r"TOTAL PSS:\s+(\d+)\s+TOTAL RSS:\s+(\d+)", m)
    ps = adb("shell", "ps", "-A", "-o", "RSS,NAME")
    web = [l.strip() for l in ps.splitlines() if "webview" in l.lower() or "sandboxed" in l]
    print(f"SPEICHER {name}: VmRSS {int(g('VmRSS'))//1024} MB, anonym {int(g('RssAnon'))//1024}, Datei {int(g('RssFile'))//1024}, Threads {g('Threads')}, "
          f"PSS {int(tot[1])//1024 if tot else '?'} MB | Webprozesse: {web}", flush=True)
    if name in ("start", "web"):
        for l in m.splitlines():
            if re.search(r"Native Heap|Dalvik Heap|\.so mmap|\.jar mmap|\.apk mmap|\.dex mmap|\.oat mmap|\.art mmap|EGL|GL mtrack|Unknown|Code:|Graphics:", l):
                print("   ", l.strip()[:90])


def front(step):
    """Steht die App noch vorn? Wenn nicht: melden, warum, und wieder öffnen."""
    r = adb("shell", "dumpsys", "activity", "activities")
    l = [z.strip() for z in r.splitlines() if "ResumedActivity" in z]
    if any(PKG in z for z in l):
        return
    print("NICHT VORN nach", step, l[:2], "| Prozess", adb("shell", "pidof", PKG).strip())
    ended()
    crash()
    v = adb("logcat", "-d", "-b", "events", "-v", "time")
    print("\n".join(z[:230] for z in v.splitlines() if "lbrynode" in z and re.search(r"am_(proc|kill|anr|crash|finish|destroy)", z))[-2500:])
    e = adb("logcat", "-d", "-v", "time")
    print("\n".join(z[:230] for z in e.splitlines() if re.search(r"ActivityTaskManager|ActivityManager|am_|FATAL|AndroidRuntime|lowmemory|Force", z))[-3500:])
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
    time.sleep(4)


def ended():
    """Womit Android den Prozess zuletzt beendet hat (Absturz, keine Antwort, Speicher, selbst beendet)."""
    x = adb("shell", "dumpsys", "activity", "exit-info", PKG)
    k = [z.strip()[:260] for z in x.splitlines() if re.search(r"timestamp|reason|description|importance|trace", z)]
    print("BEENDET", "\n   ".join(k[:14]), flush=True)


def crash():
    c = adb("logcat", "-d", "-b", "crash")
    if c.strip():
        k = [z[:300] for z in c.splitlines() if re.search(r"Abort message|signal \d|>>> |Cmdline|FATAL|Exception|at org\.lbrynode|Caused by", z)]
        print("ABSTURZ\n" + "\n".join(k[:25]) + "\n" + c[-1500:])
    e = adb("logcat", "-d", "AndroidRuntime:E", "RustStdoutStderr:V", "*:S")
    if "FATAL" in e:
        print(e[-3000:])


def bitte(path, data=None, **h):
    """Anfrage an den Node der App. Er antwortet nur mit dem Schlüssel, den die App bei jedem Start neu in ihren privaten Ordner legt (lesen kann ihn hier nur Root)."""
    k = adb("shell", "cat", f"/data/data/{PKG}/files/app.key").split()
    if k[:1] != [PORT]:
        print("   SCHLÜSSEL", k[:1])
    return urllib.request.Request(f"http://127.0.0.1:{PORT}{path}", data=data, headers={"Authorization": "Bearer " + "".join(k[1:2]), **h})


def api(path, post=None, t=90):
    r = bitte(path, None if post is None else post.encode())
    try:
        return json.loads(urllib.request.urlopen(r, timeout=t).read().decode())
    except Exception as e:
        return {"fehler": str(e)}


def kdf():
    """Handel: Coin-Liste laden, KDF ohne Konto starten (Wegwerf-Schlüssel, kein Guthaben), Orderbuch lesen, beenden."""
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    print("KDF vorher", json.dumps(api("/api/kdf/status"))[:400])
    print("KDF einrichten", api("/api/kdf/install", ""))
    for _ in range(40):
        time.sleep(3)
        s = api("/api/kdf/status")
        if not (s.get("job") or {}).get("running"):
            break
    print("KDF eingerichtet", json.dumps(s)[:400])
    print("KDF start", api("/api/kdf/start", "{}"))
    for i in range(30):
        time.sleep(4)
        s = api("/api/kdf/status")
        if s.get("version") or not s.get("running"):
            break
    print("KDF Zustand nach", i * 4 + 4, "s:", json.dumps(s)[:500])
    if s.get("version"):
        time.sleep(25)
        print("KDF Orderbuch", json.dumps(api("/api/kdf/orderbook?base=LBC&rel=LTC"))[:500])
        print("KDF Speicher", [l.strip() for l in adb("shell", "ps", "-A", "-o", "RSS,NAME").splitlines() if "kdf" in l])
        print("KDF stop", api("/api/kdf/stop", '{"force":false}'))
    print(adb("root"))
    time.sleep(3)
    print("KDF Protokoll\n" + adb("shell", "tail", "-n", "25", f"/data/data/{PKG}/files/node/kdf/kdf-out.log")[-3500:])


def roll(pat, n=9, up=True):
    """So lange wischen, bis der Text zu sehen ist (nicht unter Kopf oder Leiste)."""
    for _ in range(n):
        for t, x, y in nodes():
            if re.fullmatch(pat, t) and 380 < y < 2120:
                return x, y
        a, b = (1700, 1150) if up else (900, 1450)
        adb("shell", "input", "swipe", "1050", str(a), "1050", str(b), "450")
        time.sleep(1.2)
    print("   nicht gefunden:", pat, [z[0] for z in nodes() if z[0]][:40])
    return None


def press(pat, wait=1.5, **k):
    p = roll(pat, **k)
    if p:
        tap(*p)
        time.sleep(wait)
    return p


def direkt(pat, wait=2):
    """Auf einen sichtbaren Text tippen, auch ganz oben oder unten."""
    g = [z for z in nodes() if re.fullmatch(pat, z[0])]
    if not g:
        print("   nicht zu sehen:", pat, [z[0][:30] for z in nodes() if z[0]][:30])
        return False
    tap(*g[-1][1:3])
    time.sleep(wait)
    return True


def result(old, secs):
    """Auf das Ergebnis des Studios warten, holen und mit ffprobe prüfen."""
    t0 = time.time()
    while time.time() - t0 < secs:
        new = [f["name"] for f in api("/api/upload").get("files", []) if f["name"] not in old]
        if new:
            break
        time.sleep(3)
    else:
        print("   KEIN ERGEBNIS", [n[0] for n in nodes() if n[0]][-14:])
        shot("s_fehler")
        return None
    print("   fertig nach", round(time.time() - t0), "s:", new)
    b = urllib.request.urlopen(bitte("/api/studio/src?name=" + urllib.parse.quote(new[0])), timeout=120).read()
    open("out/erg.mp4", "wb").write(b)
    print("   Verzeichnis vorn:", 0 < b.find(b"moov") < b.find(b"mdat"), "Größe", len(b))
    r = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration,bit_rate:stream=codec_name,width,height,r_frame_rate,nb_frames,duration,sample_rate,channels:stream_side_data=rotation", "-of", "compact", "out/erg.mp4"], capture_output=True, text=True)
    print("   " + (r.stdout + r.stderr).strip().replace("\n", "\n   "))
    e = subprocess.run(["ffmpeg", "-v", "error", "-i", "out/erg.mp4", "-f", "null", "-"], capture_output=True, text=True).stderr
    print("   Dekodierfehler:", e.strip()[:300] or "keine")
    return new[0]


def frame(name, t):
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-ss", str(t), "-i", "out/erg.mp4", "-frames:v", "1", "out/f.png"])
    try:
        im = Image.open("out/f.png").convert("RGB")
        im.thumbnail((640, 640))
        show(name, im)
    except Exception as e:
        print("kein Bild", name, e)


def area(k, wait=6):
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "area", k)
    time.sleep(wait)


def pages(name, n):
    """Ein Bild je Bildschirmhöhe, von oben nach unten."""
    for i in range(n):
        if i:
            adb("shell", "input", "swipe", "1040", "1950", "1040", "520", "700")
            time.sleep(1.8)
        shot(f"{name}{i or ''}")


def texts(k=60):
    return [n[0][:70] for n in nodes() if n[0]][:k]


def type_in(pat, s):
    """In ein Feld tippen (gefunden über seinen Hinweis) und die Tastatur wieder schließen."""
    if not press(pat, 1.5):
        return False
    adb("shell", "input", "text", s)
    time.sleep(1.5)
    if "mInputShown=true" in adb("shell", "dumpsys", "input_method"):
        adb("shell", "input", "keyevent", "4")
        time.sleep(1.5)
    return True


class Strom:
    """Verhält sich bei Live-Streams wie der Node: teilt an jedem Cluster, Kopf ist Stück 0, dahinter die Stücke der Reihe nach."""
    C = b"\x1f\x43\xb6\x75"

    def __init__(self, name):
        self.name, self.kopf, self.st, self.t0, self.takt, self.roh, self.zu = name, None, [], 0, 0, b"", False

    def nimm(self, d):
        self.roh += d
        if self.kopf is None:
            i = d.find(self.C)
            self.kopf, d = (d[:i], d[i:]) if i > 0 else (d, b"")
        k = 0
        while d:
            k = d.find(self.C, 1)
            self.st.append(d if k < 0 else d[:k])
            d = b"" if k < 0 else d[k:]

    def da(self):
        """So viele Stücke gibt es schon"""
        return len(self.st) if not self.takt else min(len(self.st), 3 + int((time.time() - self.t0) / self.takt))

    def join(self):
        n = self.da()
        return max([i + 1 for i in range(n) if self.st[i].startswith(self.C)] or [0])


LIVE, GESENDET, GEFRAGT = {}, [], []


def plive(pfad, q, body):
    """Antwort wie src/social/plive.rs. None: nicht zuständig."""
    p = pfad.rsplit("/", 1)[1]
    s = LIVE.get(q.get("sess", ""))
    if p == "list":
        l = [dict(sess=k, name="@" + v.name, ch=("cc" * 20 if k[0] == "f" else "aa" * 20), title="Werkstatt am Abend" if k[0] == "f" else "Mein Test", follow=True, mature=False, mine=k[0] == "e", viewers=2, watching=4) for k, v in LIVE.items() if not v.zu]
        return dict(ok=True, items=l)
    if p == "start":
        j = json.loads(body)
        GESENDET.append(j)
        k = "e%063d" % len(GESENDET)
        LIVE[k] = Strom(j["channel"].lstrip("@"))
        return dict(ok=True, sess=k)
    if p == "room":
        a = int(q.get("after") or 0)
        m = [("@garten", "cc" * 20, "Guten Abend zusammen"), ("@probe", "aa" * 20, "Schön, dass ihr da seid")]
        return dict(ok=True, last=len(m), watching=4, msgs=[dict(name=n, ch=c, t=t) for n, c, t in m[a:]])
    if p == "chat":
        return dict(ok=True)
    if s is None or s.zu:
        e = dict(ok=False, error="Sitzung unbekannt oder beendet")
        return ("weg", json.dumps(e).encode(), "application/json") if p == "seg" else e
    if p == "chunk":
        s.nimm(body)
        r = dict(ok=True, seq=len(s.st))
        if GESENDET[-1].get("record"):
            r.update(rec=len(s.roh), full=False)
        return r
    if p == "stop":
        s.zu = True
        if not GESENDET[-1].get("record"):
            return dict(ok=True)
        open("out/live_auf.webm", "wb").write(s.roh)
        d = f"/data/data/{PKG}/files/node/uploads"
        # Gibt es den Ordner noch nicht, gehört er sonst dem falschen Nutzer
        o = d.rsplit("/", 1)[0]
        adb("shell", f"[ -d {d} ] || (mkdir {d}; chown $(stat -c %u:%g {o}) {d}; chmod 700 {d}; chcon $(stat -c %C {o}) {d})")
        adb("push", "out/live_auf.webm", d + "/live-aufnahme.webm")
        adb("shell", f"chown $(stat -c %u:%g {d}) {d}/live-aufnahme.webm; chcon $(stat -c %C {d}) {d}/live-aufnahme.webm")
        return dict(ok=True, file="live-aufnahme.webm", size=len(s.roh))
    if p == "info":
        return dict(ok=True, latest=s.da(), init=s.kopf is not None, join=s.join(), via="sender", depth=1)
    if p == "seg":
        n = int(q["seq"])
        if n == 0 and s.kopf:
            return ("roh", s.kopf, "application/octet-stream")
        for _ in range(6):
            if 0 < n <= s.da():
                return ("roh", s.st[n - 1], "application/octet-stream")
            time.sleep(.25)
        return ("leer", b"noch nicht da", "text/plain")
    return None


def odysee(pfad, q):
    if pfad == "/api/live":
        return dict(ok=True, live=True, url="https://beispiel.invalid/live.m3u8", viewers=3200, thumb="", claim="ab" * 20)
    if pfad == "/api/livehls":
        n = q["u"].rsplit("/", 1)[1]
        b = open("out/hls/" + n, "rb").read()
        if n.endswith("m3u8"):
            b = re.sub(rb"(?m)^(?!#)(\S+)$", rb"/api/livehls?u=https%3A%2F%2Fbeispiel.invalid%2F\1", b)
            return ("roh", b, "application/vnd.apple.mpegurl")
        return ("roh", b, "video/mp2t")
    if pfad == "/api/comments" and q.get("claim_id") == "ab" * 20:
        return dict(ok=True, items=[dict(id=str(i), channel_name=n, channel_id="cc" * 20, text=t) for i, (n, t) in enumerate((("@garten", "Tolle Sendung"), ("@werk", "Moin")))])
    return None


def leitung(pfad, b):
    if pfad == "/api/lcap":
        return dict(ok=True, up=18.4, usable=9.2, share=50, source="measured", measured_age=5400, auto=False, recommend_direct=8, recommend_relay=3,
                    tiers=[dict(name=n, mbit=m, viewers=v) for n, m, v in (("sparsam", .5, 16), ("normal", 1, 9), ("hoch", 2, 4))])
    if pfad == "/api/mod/list":
        return dict(ok=True, mods="", items=[dict(ch="bb" * 20, name="@spamkanal", reason="Werbung", source="me"), dict(ch="dd" * 20, name="@troll", reason="", source="cc" * 20)])
    if pfad == "/api/feed/status":
        return dict(ok=True, enabled=True, running=True, nb_total=4, nb=["1a2b3c4d", "9f8e7d6c", "44aa55bb", "c0ffee12"], topics=["x"] * 3, videos=[], entries=2, listed=False)
    if pfad == "/api/settings" and b:
        GEFRAGT.append(b)
    return None


# Antworten, die Vorrang haben: Pfad -> Antwort
MELD = {}


class Falsch(http.server.BaseHTTPRequestHandler):
    """Antwortet mit erdachten Daten aus pruef_daten.py, alles andere geht an den echten Node."""
    an = ()
    wer = ""

    def log_message(self, *a):
        pass

    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        a = None
        n = int(self.headers.get("Content-Length") or 0)
        body = self.rfile.read(n) if n else None
        if u.path in MELD:
            a = MELD[u.path]
            if callable(a):
                a = a(dict(urllib.parse.parse_qsl(u.query)), body)
        elif any(u.path.startswith(k) for k in self.an):
            try:
                b = json.loads(body or b"{}")
            except ValueError:
                b = {}
            q = dict(urllib.parse.parse_qsl(u.query))
            if LIVE:
                a = plive(u.path, q, body) if u.path.startswith("/api/plive/") else odysee(u.path, q) or leitung(u.path, b)
            if a is None:
                a = pruef_daten.answer(u.path, q, b=b, wer=self.wer)
        code, typ, weg = 200, "application/json", self.path
        if isinstance(a, tuple) and a[0] == "weiter":
            a, weg = None, a[1]
        if isinstance(a, tuple):
            b, typ = a[1], a[2]
            code = {"leer": 404, "weg": 503}.get(a[0], 200)
        elif a is not None:
            b = json.dumps(a).encode()
        else:
            h = {k: v for k, v in self.headers.items() if k.lower() in ("content-type", "range", "x-trade", "authorization")}
            r = urllib.request.Request(f"http://127.0.0.1:{PORT}" + weg, data=body if self.command == "POST" else None, method=self.command, headers=h)
            try:
                with urllib.request.urlopen(r, timeout=90) as z:
                    b, code, typ = z.read(), z.status, z.headers.get("Content-Type", typ)
            except Exception as e:
                b, code = json.dumps({"ok": False, "error": str(e)}).encode(), 502
        try:
            self.send_response(code)
            self.send_header("Content-Type", typ)
            self.send_header("Content-Length", str(len(b)))
            self.end_headers()
            self.wfile.write(b)
        except OSError:
            pass

    do_POST = do_GET


def falsch(an, wer=""):
    """Die Abfragen der App über diesen Rechner leiten (nur im Emulator, die App selbst weiß davon nichts). Leer: wieder direkt."""
    adb("root")
    time.sleep(2)
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    adb("shell", "iptables", "-t", "nat", "-F", "OUTPUT")
    Falsch.an = tuple(an)
    Falsch.wer = wer
    if not an:
        return
    if not getattr(falsch, "s", None):
        falsch.s = http.server.ThreadingHTTPServer(("127.0.0.1", 9999), Falsch)
        threading.Thread(target=falsch.s.serve_forever, daemon=True).start()
    uid = adb("shell", "stat", "-c", "%u", "/data/data/" + PKG).strip()
    adb("shell", "echo 1 > /proc/sys/net/ipv4/conf/all/route_localnet")
    print("UMLEITUNG", uid, adb("shell", "iptables", "-t", "nat", "-A", "OUTPUT", "-p", "tcp", "-d", "127.0.0.1", "--dport", PORT, "-m", "owner", "--uid-owner", uid, "-j", "DNAT", "--to-destination", "10.0.2.2:9999", "2>&1"),
          adb("shell", "iptables", "-t", "nat", "-A", "POSTROUTING", "-p", "tcp", "--dport", "9999", "-j", "MASQUERADE", "2>&1"))


def oben(n=3):
    for _ in range(n):
        adb("shell", "input", "swipe", "1040", "600", "1040", "2000", "200")
        time.sleep(.5)


def blatt_oben(n=3):
    for _ in range(n):
        adb("shell", "input", "swipe", "1000", "1100", "1000", "2150", "200")
        time.sleep(.5)


def blatt_unten(n=3):
    for _ in range(n):
        adb("shell", "input", "swipe", "1000", "2100", "1000", "1100", "200")
        time.sleep(.5)


def handel():
    """Wallet und Handel mit erdachten Daten ansehen, danach das echte KDF über die Oberfläche einschalten."""
    falsch(("/api/kdf/", "/api/price", "/api/market/", "/api/wallet/", "/api/spv", "/api/supports"))
    neu()  # sonst fragt die App über ihre offene Verbindung weiter den echten Node
    area("wallet", 12)
    shot("h0_wallet")
    print("HANDEL", texts(30))
    if not find("Trading"):
        print("  Umleitung wirkt nicht, Teil übersprungen", api("/api/wallet/state"))
        return falsch(())
    for t in ("Receive", "History", "Send"):
        press(t, 3, up=False)
        pages("h0_" + t.lower(), 2 if t != "Send" else 1)
        oben(1)
    # Eine Einzahlung muss erscheinen, ohne dass man die App neu startet
    press("Overview", 2, up=False)
    v, h = pruef_daten.wallet("/api/wallet/view"), pruef_daten.wallet("/api/wallet/history")
    v.update(confirmed=v["confirmed"] + 500000000)
    h["items"].insert(0, dict(h["items"][0], net=500000000, height=1700200, time=int(time.time()) - 60, txid="12" * 32))
    MELD.update({"/api/wallet/view": v, "/api/wallet/history": h})
    da = next((5 * i for i in range(1, 13) if time.sleep(5) or find(r".*17[.,]34567890.*")), None)
    shot("h0_einzahlung")
    press("History", 3, up=False)
    print("EINZAHLUNG", f"steht nach {da} s da" if da else "FEHLT, die App hat nicht nachgesehen", "| im Verlauf:", [t for t in texts(40) if re.search(r"\+?5[.,]0{8}", t)] or "FEHLT")
    MELD.clear()
    oben(1)
    press("Trading", 9, up=False)
    pages("h1_chart", 2)
    print("  Chart", texts(60))
    oben()
    press("More figures.*", 2)
    shot("h1_mehr")
    press("More figures.*", 1)
    for t, n in (("Order book", 2), ("Depth", 2), ("Trend", 2), ("Pairs", 1)):
        press(t, 5)
        pages("h2_" + t.split()[0].lower(), n)
        if t == "Depth" and press("1000", 2):
            shot("h2_rechner")
        oben()
    if press("Markets", 9):
        pages("h2_markets", 1)
    oben()
    press("Trade", 5, up=False)
    pages("h3_handeln", 2)
    if press("Swaps", 2):
        p = find(".*tap for steps.*")
        if p:
            tap(*p)
            time.sleep(2)
        pages("h3_swaps", 2)
    if press("Buy", 3):
        type_in("in LBC", "500")
        pages("h4_formular", 1)
        adb("shell", "input", "swipe", "900", "1700", "900", "700", "500")
        time.sleep(2)
        shot("h4_formular_unten")
        print("  Formular", texts(60))
        press("Buy LBC", 2)
        shot("h4_frage")
        press("Cancel", 1)
        adb("shell", "input", "swipe", "900", "900", "900", "1900", "300")
        time.sleep(1)
        press("Instant", 2, up=False)
        shot("h4_sofort")
        press("✕", 1, up=False)
    oben()
    press("Portfolio", 5, up=False)
    pages("h5_portfolio", 3)
    for t in ("Deposit", "Withdraw"):
        oben()
        press(t, 2)
        shot("h5_" + t.lower())
    oben(4)
    press("Announce", 4, up=False)
    pages("h6_ankuendigen", 1)
    press("Announce an order", 2)
    shot("h6_auswahl")
    oben()
    press("Account", 3, up=False)
    pages("h7_konto", 2)
    for z in ("Bell",):
        tap(int(0.142 * 1080 + 280), 315)
        time.sleep(3)
        shot("h8_glocke")
        print("  Glocke", texts(30))
        adb("shell", "input", "keyevent", "4")
    falsch(())
    mem("handel")
    crash()


def neu(wait=14):
    adb("shell", "am", "force-stop", PKG)
    time.sleep(2)
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
    time.sleep(wait)


def punkte(title):
    """Auf die drei Punkte neben einem Eintrag tippen."""
    p = roll(title)
    if p:
        tap(1003, p[1] + 20)
        time.sleep(1.5)
    return p


def creator():
    """Mein Kanal und Creator mit einem erdachten Kanal, danach das Hochladen einer echten Datei."""
    falsch(("/api/", "/file/"), "creator")
    neu()
    tap(400, 180)
    time.sleep(2)
    shot("m0_namensmenue")
    print("MENÜ AM NAMEN", texts(30))
    adb("shell", "input", "keyevent", "4")
    area("kanal", 9)
    pages("m1_kanal", 1)
    print("KANAL", texts(40))
    for t in ("Posts.*", "Info"):
        if press(t, 2):
            shot("m2_" + t[:4].lower())
    press("✎ Edit", 1.5, up=False)
    pages("m3_bearbeiten", 2)
    oben()
    press("Write post", 2)
    shot("m4_beitrag")
    press("Edit channel", 2)
    pages("m5_profil", 3)
    press("Check cost", 3)
    shot("m5_kosten")
    press("Edit channel", 1, up=False)
    press("Manage channels", 2)
    pages("m6_verwalten", 2)
    press("Manage channels", 1, up=False)
    press("Comments", 4)
    shot("m7_kommentare")
    press("Comments", 1, up=False)
    press("Followers", 3)
    shot("m8_follower")
    press("Followers", 1, up=False)
    if press("Delete channel", 4):
        pages("m9_kanal_loeschen", 2)
        print("  Kanal löschen", texts(60)[-14:])
        press("Delete channel", 1, up=False)
    mem("kanal")
    area("upload", 9)
    print("CREATOR", texts(60))
    pages("n1_creator", 4)
    oben(5)
    punkte("Mein erstes Video.*")
    shot("n2_menue")
    if press("Edit", 2):
        pages("n3_aendern", 2)
        if press("License: not specified", 2):
            shot("n3_lizenz")
            direkt("CC BY 4.0.*", 2)
        if press("Or take a prepared file", 2):
            # Die Datei gibt es nicht wirklich. Nach zehn Sekunden geht es ohne Länge und Größe des Bildes weiter
            direkt("urlaub.mp4.*", 15)
        press("Check cost", 4)
        shot("n3_kosten")
        print("  Ändern", texts(60))
        press("Cancel", 2)
        oben(5)
    punkte("Notizen zum LBRY-Netz")
    if press("Edit", 2) and press("Edit text", 5):
        shot("n3_text")
        print("  Text ändern", texts(60))
        press("Cancel", 2)
    oben(5)
    if roll("Bild vom neuen Aufbau", n=12):
        shot("n3_ohne_kanal")
        print("  Hinweis zur Unterschrift", [x for x in texts(60) if "Other LBRY apps" in x] or "FEHLT")
    oben(8)
    punkte("Mein erstes Video.*") if roll("Mein erstes Video.*", up=False) else None
    punkte("Mein erstes Video.*")
    if press("Delete", 3):
        shot("n4_loeschen")
        press("Cancel", 1)
    oben(5)
    for name, key, n in (("Prepared", "ve", 1), ("Statistics", "sx", 1), ("Planning", "pl", 2), ("Playlists", "pq", 3), ("Bulk edit", "bk", 2), ("Comments", "km", 1), ("Back up", "rt", 3)):
        area("upload", 4)
        if not press(name, 5):
            continue
        if key == "pq":
            shot("o_pq_eigene")
            if press("Edit", 6):
                pages("o_pq_aendern", 2)
                print("  Playlist ändern", texts(60))
                press("Cancel", 2)
            oben(4)
            if press("Delete", 4):
                shot("o_pq_loeschen")
                press("Cancel", 1)
            press("Load my videos", 3)
            oben()
        if key == "bk":
            press("Load my videos", 3)
            press("Mein erstes Video.*", 1)
            press("Bild vom.*", 1)
            type_in("Tags, separated by commas", "neu")
            press("Preview", 3)
            oben()
        pages("o_" + key, n)
        print("  ", key, texts(30))
        if key == "km":
            press("Reply", 2, up=False)
            shot("o_km_antwort")
        if key == "rt":
            oben(4)
            press("Status", 5, up=False)
            pages("o_sg", 2)
        if key == "ve":
            press("Publish", 4)
            pages("p1_formular", 4)
            press("Check", 3)
            shot("p2_kosten")
            print("  Formular", texts(60))
    mem("creator")
    falsch(())
    neu()
    # Eine echte Datei über die Dateiauswahl des Handys holen, zerlegen und bis zum Formular gehen
    adb("push", "out/test.mp4", "/sdcard/Download/urlaub_am_see.mp4")
    adb("shell", "am", "broadcast", "-a", "android.intent.action.MEDIA_SCANNER_SCAN_FILE", "-d", "file:///sdcard/Download/urlaub_am_see.mp4")
    area("upload", 6)
    press("Upload a video or file", 5, up=False)
    print("AUSWAHL", texts(40))
    shot("q0_auswahl")
    if not find("urlaub_am_see.*"):
        for _ in range(2):
            m = find("Show roots") or find("Downloads")
            if m:
                tap(*m)
            else:
                tap(80, 180)
            time.sleep(2.5)
            m = find("Downloads")
            if m:
                tap(*m)
                time.sleep(3)
            if find("urlaub_am_see.*"):
                break
    shot("q1_auswahl")
    if press("urlaub_am_see.*", 6):
        shot("q2_erkannt")
        print("ERKANNT", texts(40))
        press("Upload and continue", 5)
        shot("q3_laeuft")
        if roll("Continue anyway", n=1):
            shot("q3_hinweis")
            press("Continue anyway", 8)
        for _ in range(25):
            if find("Description.*") or find("File: .*"):
                break
            time.sleep(2)
        pages("q4_formular", 2)
        print("HOCHGELADEN", texts(40), json.dumps(api("/api/upload"))[:600])
        oben(4)
        press("Frame from video", 6)
        shot("q5_standbild")
        press("Use this frame", 4)
        press("Vivid", 2)
        roll("Edit thumbnail", up=False)
        shot("q6_editor")
    mem("hochladen")
    crash()


def bundle():
    """Kleines Git-Repo als Bundle, für die Ansicht des Quellcodes."""
    subprocess.run("""rm -rf out/repo && mkdir -p out/repo/src && cd out/repo && printf '# Blob Werkzeug\\n\\nQuellcode zum Werkzeug.\\n' > README.md && printf 'fn main() {\\n    println!("Hallo Blobs");\\n}\\n' > src/main.rs && echo MIT > LICENSE
git init -q -b main . && git config user.email t@example.org && git config user.name Test && git add -A && git commit -qm "Erster Stand" && echo mehr >> README.md && git add -A && git commit -qm "README ergaenzt" && git tag v1.2.0 && git bundle create ../werkzeug.bundle --all""", shell=True, check=True)
    d = open("out/werkzeug.bundle", "rb").read()
    r = bitte("/api/upload/put?name=werkzeug.bundle", d)
    print("BUNDLE", urllib.request.urlopen(r, timeout=60).read()[:200])


def waehle(name):
    """In der Dateiauswahl von Android eine Datei aus „Downloads“ antippen."""
    if not find(name):
        m = find("Show roots")
        tap(*(m or (80, 180)))
        time.sleep(2.5)
        m = find("Downloads")
        if m:
            tap(*m)
            time.sleep(3)
    return press(name, 6)


def software():
    """Software: entdecken, Projektseite, Quellcode, Diskussion und alles zum Veröffentlichen, mit erdachten Daten."""
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    bundle()
    falsch(("/api/", "/file/"), "soft")
    neu()
    area("medien", 6)
    if press("Software", 7, up=False):
        pages("v1_software", 2)
        print("SOFTWARE", texts(60))
        oben()
        for t, n in (("My files.*", "lib"), ("Projects.*", "pro"), ("Collections.*", "col")):
            press(t, 5, up=False)
            shot("v2_" + n)
            print("  ", n, texts(40))
        press("Discover", 2, up=False)
        press("AI", 5, up=False)
        shot("v2_ki")
        if press("mistral.*", 5):
            pages("v2_ki_datei", 2)
            adb("shell", "input", "keyevent", "4")
        oben()
        press("Software", 5, up=False)
    if press("Blob Werkzeug", 7):
        pages("v3_projekt", 3)
        print("PROJEKT", texts(60))
        for t, n in (("README", 2), ("Code", 2), ("Discussion", 1), ("Versions", 2)):
            oben(4)
            if roll(t):
                press(t, 5)
                pages("v4_" + t[:4].lower(), n)
                print("  ", t, texts(40))
            if t == "Code" and press("src", 3):
                press("main.rs", 3)
                shot("v4_code_datei")
            if t == "Discussion" and press("Absturz.*", 3):
                shot("v4_disc_thema")
                press("‹ All topics", 1, up=False)
        press("Windows · x86-64", 5)
        pages("v5_datei", 3)
        print("DATEI", texts(60))
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
    crash()
    area("upload", 6)
    press("Software", 6)
    pages("w1_release", 1)
    print("RELEASE", texts(50))
    press("Show releases", 4)
    pages("w1_release_offen", 4)
    print("   offen", texts(60))
    oben(5)
    if press("README", 5, up=False):
        pages("w2_readme", 2)
        print("README", texts(50))
        press("Preview", 2, up=False)
        shot("w2_vorschau")
        press("Publish …", 3)
        pages("w2_kosten", 2)
    oben(5)
    if press("Source code", 4, up=False):
        shot("w3_quellcode")
        if press("Open", 5):
            pages("w3_offen", 4)
            print("QUELLCODE", texts(60))
    oben(5)
    press("Mirror", 4, up=False)
    pages("w4_spiegel", 2)
    oben(5)
    press("New", 2, up=False)
    shot("w5_neu")
    mem("software")
    crash()
    # Google-Export und viele Dateien, über die Dateiauswahl des Handys
    subprocess.run("""rm -rf out/tk && mkdir -p out/tk && cp out/test.mp4 "out/tk/Mein Garten im Fruehling.mp4" && cd out/tk && printf 'Video ID,Video Title (Original),Video Description (Original),Privacy,Video Publish Timestamp\\nAAAAAAAAAAA,Mein Garten im Fruehling,"Blumen, Bienen",Public,2023-04-05T10:00:00+00:00\\n' > videos.csv && rm -f ../takeout.zip && python3 -c "
import zipfile
z=zipfile.ZipFile('../takeout.zip','w',zipfile.ZIP_DEFLATED)
z.write('videos.csv','Takeout/YouTube/video metadata/videos.csv'); z.write('Mein Garten im Fruehling.mp4','Takeout/YouTube/videos/Mein Garten im Fruehling.mp4')" """, shell=True, check=True)
    adb("push", "out/takeout.zip", "/sdcard/Download/takeout.zip")
    adb("push", "out/test.mp4", "/sdcard/Download/eins_zwei.mp4")
    for f in ("takeout.zip", "eins_zwei.mp4"):
        adb("shell", "am", "broadcast", "-a", "android.intent.action.MEDIA_SCANNER_SCAN_FILE", "-d", "file:///sdcard/Download/" + f)
    area("upload", 5)
    press("Back up", 4)
    press("YouTube", 4, up=False)
    shot("x1_youtube")
    if press("Select export", 5):
        waehle("takeout.zip")
        for z in ("SELECT", "Select", "Open", "OPEN"):
            if find(z):
                press(z, 4, up=False)
                break
        time.sleep(4)
        pages("x2_export", 3)
        print("YOUTUBE", texts(60))
    area("upload", 5)
    press("Folder", 4)
    shot("x3_ordner")
    if press("Choose files", 5):
        waehle("eins_zwei.mp4")
        for z in ("SELECT", "Select", "Open", "OPEN"):
            if find(z):
                press(z, 4, up=False)
                break
        time.sleep(4)
        pages("x4_dateien", 4)
        print("ORDNER", texts(60))
    mem("ordner")
    falsch(())
    crash()


def farben(name, box=None):
    """Bewegt sich das Bild? Zwei Aufnahmen im Abstand vergleichen."""
    from PIL import ImageChops
    a = shot(name)
    time.sleep(1.5)
    b = shot(name + "_b")
    if not a or not b:
        return
    a, b = a.convert("L"), b.convert("L")
    d = ImageChops.difference(a, b).crop(box or (0, 0, *a.size)).point(lambda v: 255 if v > 24 else 0)
    print("  BEWEGUNG", name, round(sum(d.histogram()[255:]) / (d.size[0] * d.size[1]) * 100, 1), "% der Punkte")


def knoten():
    """Node-Seite: Steht die Version da, und stimmt sie in der Diagnose?"""
    area("node", 9)
    pages("u1_node", 2)
    print("NODE", texts(60))
    crash()


def nursenden():
    """Kurz: nur mit der Kamera senden und den Strom Paket für Paket prüfen."""
    live(True)


def pakete(b):
    """Opus-Pakete eines eigenen WebM ansehen: Anzahl, Größen und alles, was kein gültiges Paket ist."""
    def vint(p, keep):
        g = b[p]
        n = 9 - g.bit_length()
        v = g if keep else g & (0xff >> n)
        for x in b[p + 1:p + n]:
            v = v << 8 | x
        return v, n
    p, c, n, bad, gr = 0, 0, 0, [], []
    while p < len(b) - 12:
        i, a = vint(p, True)
        l, k = vint(p + a, False)
        q = p + a + k
        if i in (0x18538067, 0x1F43B675):
            p = q
            continue
        if i == 0xE7:
            c = int.from_bytes(b[q:q + l], "big")
        if i == 0xA3 and b[q] == 0x82:
            d = b[q + 4:q + l]
            n += 1
            gr.append(len(d))
            z = d[0] & 3 if d else 0
            if len(d) < 2 or z == 3 and not 0 < d[1] & 63 <= 48:
                bad.append((n, c + int.from_bytes(b[q + 1:q + 3], "big", signed=True), len(d), d[:8].hex()))
        p = q + l
    print("    OPUS Pakete", n, "Größen", min(gr or [0]), "bis", max(gr or [0]), "ungültig", len(bad), bad[:12])


def datei(name, b):
    print("DATEI-ANFANG", name, len(b))
    x = base64.b64encode(b).decode()
    for i in range(0, len(x), 2000):
        print("B64:" + x[i:i + 2000])
    print("DATEI-ENDE", name, flush=True)


def live(nur=False):
    """Live: ansehen, selbst senden (Kamera, dann Bildschirm mit Kamera), Aufnahme, Leitung, Sperren, Feed-Info, Odysee."""
    subprocess.run("""mkdir -p out/hls && ffmpeg -v error -y -f lavfi -i testsrc2=s=640x360:r=30:d=240 -f lavfi -i sine=f=440:d=240 -c:v libvpx -deadline realtime -cpu-used 8 -b:v 700k -g 60 -c:a libopus -ac 1 -b:a 48k -live 1 -cluster_time_limit 2000 out/live.webm
ffmpeg -v error -y -f lavfi -i testsrc2=s=640x360:r=30:d=40 -f lavfi -i sine=f=440:d=40 -c:v libx264 -preset ultrafast -pix_fmt yuv420p -g 60 -c:a aac -f hls -hls_time 4 -hls_list_size 0 out/hls/live.m3u8""", shell=True, check=True)
    f = Strom("garten")
    f.nimm(open("out/live.webm", "rb").read())
    f.takt, f.t0 = 240 / len(f.st), time.time() - 20
    LIVE["f" * 64] = f
    print("LIVE, Stücke", len(f.st), "je", round(f.takt, 2), "s")
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    api("/api/settings", '{"feed":"1"}')
    for r in ("CAMERA", "RECORD_AUDIO"):
        adb("shell", "pm", "grant", PKG, "android.permission." + r)
    falsch(("/api/", "/file/"), "soft")
    adb("logcat", "-c")
    neu()
    area("feed", 14)
    shot("p1_feed")
    print("FEED", texts(30))
    p = [n for n in nodes() if n[0] == "garten"]
    if p and not nur:
        tap(p[0][1], p[0][2] - 60)
        time.sleep(9)
        farben("p2_ansehen")
        print("ANSEHEN", texts(30))
        pages("p2_unten", 2)
        time.sleep(8)
        print("   später", [t for t in texts(30) if "Live" in t or "Source" in t or "ended" in t])
        f.zu = True
        time.sleep(26)
        print("   nach dem Ende", [t for t in texts(30) if "ended" in t or "Live" in t])
        f.zu = False
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
    mem("live_ansehen")
    crash()

    def senden(bild, name, sek, aufnahme):
        if not press("Live", 5, up=False):
            return
        pages(name + "_einstellen", 3)
        print("SENDEN", bild, texts(60))
        blatt_oben()
        type_in("Stream title|Title of the stream", "Mein%sTest")
        if bild != "Camera":
            press("Camera", 2, up=False)
            press(bild, 2, up=False)
        if aufnahme:
            roll("Record.*")
            press("Record.*", 1)
        blatt_unten()
        shot(name + "_bereit")
        g = [z for z in nodes() if z[0] == "Go live"]
        tap(*g[-1][1:3]) if g else None
        time.sleep(4)
        for _ in range(3):
            b = [z for z in nodes() if re.fullmatch(r"(?i)start( now| recording| sharing)?|share screen|next", z[0])]
            if not b:
                break
            tap(*b[-1][1:3])
            time.sleep(3)
        time.sleep(sek)
        farben(name + "_laeuft")
        print("   läuft", texts(40))
        mem(name)
        s = LIVE.get("e%063d" % len(GESENDET))
        if not s:
            print("   NICHT GESENDET", GESENDET, adb("logcat", "-d", "-v", "time", "*:W")[-3000:])
            return
        if bild != "Camera":
            adb("shell", "input", "keyevent", "3")
            time.sleep(5)
            adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
            time.sleep(3)
        # Einsteigen wie ein Zuschauer: Kopf und ab dem letzten Cluster
        j = s.join()
        open("out/ein.webm", "wb").write(s.kopf + b"".join(s.st[max(0, j - 1):]))
        blatt_unten()
        direkt("End stream", 8)
        shot(name + "_ende")
        print("   ENDE", texts(20))
        open("out/ges.webm", "wb").write(s.roh)
        for d in ("ges", "ein"):
            print("   ", d, subprocess.run(["ffprobe", "-v", "error", "-count_packets", "-show_entries", "stream=codec_name,width,height,nb_read_packets,channels,sample_rate", "-of", "compact=nk=1:p=0", f"out/{d}.webm"], capture_output=True, text=True).stdout.replace("\n", " | "),
                  "Fehler:", subprocess.run(["ffmpeg", "-v", "error", "-i", f"out/{d}.webm", "-f", "null", "-"], capture_output=True, text=True).stderr[:300])
        z = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "packet=stream_index,pts_time", "-of", "csv=p=0", "out/ges.webm"], capture_output=True, text=True).stdout.split()
        for i in "01":
            v = [float(x.split(",")[1]) for x in z if x.startswith(i + ",")]
            if len(v) > 2:
                print("    Spur", i, "von", v[0], "bis", v[-1], "Pakete", len(v), "größte Lücke", round(max(b - a for a, b in zip(v, v[1:])), 3))
        print("    Bytes", len(s.roh), "Stücke", len(s.st))
        pakete(s.roh)
        if nur:
            datei("strom", s.roh[:900000])
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-sseof", "-3", "-i", "out/ges.webm", "-frames:v", "1", "out/f.png"])
        try:
            subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", "out/ges.webm", "-vf", "select=gte(n\\,60)", "-frames:v", "1", "out/f.png"])
            show(name + "_bild", Image.open("out/f.png"))
        except Exception as e:
            print("    kein Bild", e)
        crash()

    senden("Camera", "p4_kamera", 14, True)
    if nur:
        LIVE.clear()
        falsch(())
        return
    t = [t for t in texts(20) if "Recording saved" in t]
    if t:
        r = subprocess.run(["adb", "pull", f"/data/data/{PKG}/files/node/uploads/live-aufnahme.webm", "out/fertig.webm"], capture_output=True, text=True)
        print("   AUFNAHME", t, subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration,size", "-of", "compact", "out/fertig.webm"], capture_output=True, text=True).stdout.strip())
        direkt("Publish now", 14)
        shot("p5_veroeffentlichen")
        print("   ", texts(30))
    direkt("Discard", 2)
    direkt("Delete", 3)
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)
    area("feed", 6)
    senden("Screen with camera in the corner", "p6_beides", 14, False)
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)
    print("LOG", "\n".join(z for z in adb("logcat", "-d", "-v", "time", "*:W").splitlines() if re.search(r"(?i)webm|vpx|opus|egl|camera|projection|matroska", z))[-2500:])
    # Info und Sperren
    area("feed", 6)
    if press("i", 3, up=False):
        shot("p7_info")
        press("Send post", 5, up=False)
        shot("p7_info_gesendet")
        print("INFO", texts(40))
        press("Switch entry off", 2, up=False)
        press("New node joins", 2, up=False)
        shot("p7_info_neu")
        press("Your node", 9, up=False)
        pages("p7_info_eigen", 2)
        print("   eigener", texts(30))
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
    g = find("i")
    if g:
        tap(g[0] + 95, g[1])
        time.sleep(4)
        pages("p8_sperren", 4)
        print("SPERREN", texts(60))
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
    # Odysee
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "chan", "cc" * 20, "--es", "title", "@garten")
    time.sleep(8)
    y = [n for n in nodes() if n[0] == "Discussion"]
    if y:
        adb("shell", "input", "swipe", "900", str(y[0][2]), "100", str(y[0][2]), "300")
        time.sleep(1)
    if press("Info", 4, up=False):
        roll("Live from Odysee")
        press("Live from Odysee", 6)
        pages("p9_schalter", 1)
        oben(3)
        shot("p9_leiste")
        print("ODYSEE", texts(40))
        if press("Watch", 5, up=False):
            shot("p9_blatt")
            tap(540, 1247)  # Abspielen in der Mitte des Bildes
            time.sleep(4)
            farben("p9_laeuft")
            print("   ", texts(30))
            pages("p9_unten", 2)
    mem("live")
    print("EINSTELLUNGEN", GEFRAGT[-6:])
    LIVE.clear()
    falsch(())
    crash()


def artikel():
    """Artikel öffnen, darunter müssen die Kommentare stehen."""
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    falsch(("/api/", "/file/"), "text")
    neu()
    area("medien", 8)
    if press("Mein Artikel", 8):
        shot("q1_artikel")
        pages("q2_kommentare", 2)
        print("ARTIKEL", texts(60))
    falsch(())
    crash()


def stand():
    """Stand der Brücke ohne Kennungen, das Protokoll ist öffentlich"""
    b = api("/api/bridge") or {}
    return {k: b.get(k) for k in ("mode", "connected")}


def setze(**k):
    """Einstellungen der Oberfläche von außen setzen, die App ist dabei zu."""
    adb("shell", "am", "force-stop", PKG)
    time.sleep(1)
    v = json.dumps({a.replace("__", ":"): str(b) for a, b in k.items()}).replace('"', "\\&quot;")
    f = f"/data/data/{PKG}/shared_prefs/app.xml"
    adb("shell", f"sed -i '/name=\"prefs\"/d; s#<map>#<map><string name=\"prefs\">{v}</string>#' {f}")
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
    time.sleep(12)


def klassisch():
    """Der zweite Look: jede Seite ansehen, Auswahlfeld, Menü und Suche bedienen, zum Schluss zurück zum Standard"""
    setze(look="klassisch", theme="dark")
    shot("kl_start")
    press("Trends", 2)
    shot("kl_auswahl")
    press("New", 6)
    print("  Auswahl gewechselt:", bool(find("^New$")), flush=True)
    adb("shell", "input", "tap", "1010", "208")  # Menü oben rechts
    time.sleep(2)
    print("  Menü offen:", bool(find("All sections")), flush=True)
    shot("kl_menue")
    # Wallet und Handel mit erdachten Daten, wie im Teil handel
    erdacht = ("/api/kdf/", "/api/price", "/api/market/", "/api/wallet/", "/api/spv", "/api/supports")

    def handeln(n):
        press("Trading", 12)
        # Die App merkt sich den zuletzt offenen Teil, deshalb jeden über das Auswahlfeld wählen, das gerade irgendeinen nennt
        for t in ("Market", "Trade", "Portfolio"):
            oben()
            press("Account|Market|Trade|Portfolio|Announce", 2, up=False)
            if t == "Trade":
                shot(n + "_liste")
            direkt(t, 6)
            print("  Handel", t, texts(16), flush=True)
            pages(n + "_" + t.lower(), 1 if t == "Portfolio" else 2)
            if t == "Trade" and press("Buy", 3):
                shot(n + "_kaufen")
                press("✕", 1, up=False)
        oben()

    falsch(erdacht)
    setze(look="klassisch", theme="dark")  # Neustart, sonst fragt die App über ihre offene Verbindung weiter den echten Node
    adb("shell", "input", "tap", "1010", "208")
    time.sleep(2)
    handeln("kl_handel")
    area("wallet", 8)
    pages("kl_wallet_voll", 2)
    falsch(())
    for k in ("videos", "medien", "feed", "wallet", "node", "netz", "upload"):
        area(k, 5)
        front("Klassisch " + k)
        shot("kl_" + k)
    area("shorts", 7)
    shot("kl_shorts")
    falsch(erdacht)
    setze(look="klassisch", theme="light")
    shot("kl_hell_start")
    adb("shell", "input", "tap", "1010", "208")
    time.sleep(2)
    shot("kl_hell_menue")
    handeln("kl_hell_handel")
    area("wallet", 8)
    shot("kl_hell_wallet")
    falsch(())
    for k in ("videos", "medien", "feed", "subs", "upload", "netz", "node", "settings"):
        area(k, 5)
        shot("kl_hell_" + k)
    press("Appearance", 3)
    shot("kl_hell_aussehen")
    press("Classic", 2)
    shot("kl_hell_auswahl")
    direkt("Standard|Default", 4)
    shot("kl_zurueck")
    print("  zurück zum Standard:", bool(find("Accent color")), flush=True)
    setze()


def kopf(name):
    """Nur die obere linke Ecke, dafür in voller Größe"""
    b = adb("exec-out", "screencap", "-p", raw=True)
    try:
        show(name, Image.open(io.BytesIO(b)).convert("RGB").crop((0, 60, 620, 430)))
    except OSError:
        print("kein Bild", name, "Emulator:", adb("get-state").strip() or "weg")


def zeichen():
    """Das Logo in allen Stilen: stehend, drehend, hell und in der Seitenleiste."""
    adb("root")
    time.sleep(3)
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    neu()
    kopf("w1_steht")
    for st in ("klass",):
        setze(anim="voll", lgst=st, lgs=6)
        for i in range(3):
            kopf(f"w2_{st}_{i}")
            time.sleep(.6)
        if st == "klass":
            mem("logo_dreht")
            t = adb("shell", "top", "-b", "-n", "3", "-d", "4", "-p", adb("shell", "pidof", PKG).strip())
            print("  CPU", re.findall(r"\d+\.\d+(?=\s+\d+\.\d+\s+\d+:\d+)", t))
    setze(anim="voll", lgst="klass", theme="light", lgg=200)
    kopf("w3_hell")
    setze(anim="voll", lgst="klass")
    adb("shell", "input", "swipe", "5", "1200", "700", "1200", "250")
    time.sleep(2)
    shot("w4_seitenleiste")
    adb("shell", "input", "keyevent", "4")
    area("wallet", 6)
    shot("w5_betraege")
    area("settings", 4)
    if press("Animations?|Animationen", 3):
        press("Used less often|Seltener gebraucht", 2)
        for _ in range(3):
            adb("shell", "input", "swipe", "540", "1700", "540", "700", "300")
        time.sleep(1)
        shot("w6_einstellung")
        print("EINSTELLUNG", [z for z in texts(60) if "ogo" in z or "em" in z])
    setze(anim="dezent", lgst="gemc")
    kopf("w7_steht_stein")
    for st in ("gemc", "gemb"):
        setze(anim="voll", lgst=st, lgs=6)
        for i in range(3):
            kopf(f"w2_{st}_{i}")
            time.sleep(.6)
        if st == "klass":
            mem("logo_dreht")
            t = adb("shell", "top", "-b", "-n", "3", "-d", "4", "-p", adb("shell", "pidof", PKG).strip())
            print("  CPU", re.findall(r"\d+\.\d+(?=\s+\d+\.\d+\s+\d+:\d+)", t))
    crash()


def meldungen(was):
    t = adb("shell", "dumpsys", "notification", "--noredact")
    l = [(re.sub(r"^String \(|\)$", "", a), re.sub(r"^String \(|\)$", "", b)) for p, a, b in re.findall(r"NotificationRecord\([^\n]*pkg=(\S+)[\s\S]*?android\.title=([^\n]*)[\s\S]*?android\.text=([^\n]*)", t.split("Notification attention")[0]) if p == PKG]
    print("MITTEILUNGEN", was, len(l))
    for z in l:
        print("   ", " | ".join(z))
    return l


def laden():
    """Laden-Knopf der Startseite: Prozent, dann „Done“, und „Try again“ mit Grund, wenn ein Stück fehlt."""
    sd = lambda i: "a%d" % i * 48
    v = lambda i, t: dict(kind="stream", claim_id="c%d" % i * 20, name="v%d" % i, title=t, url="lbry://@garten#d/v%d" % i, channel_id="d1" * 20, sd_hash=sd(i), size=222822400, duration=900, media_type="video/mp4",
                          file_name="v.mp4", local=False, release_time=int(time.time()) - 5000, amount=100000, effective_amount=100000, thumbnail="", description="", tags=[])
    st = api("/api/status")
    job = lambda i, state, run, have=0, total=0: st.update(jobs=[dict(hash=sd(i), state=state, running=run, have=have, total=total, ago=0)])
    st["jobs"] = []
    MELD.update({"/api/discover": dict(ok=True, total=2, offset=0, items=[v(1, "Garten im Winter"), v(2, "Werkstatt am Abend")]), "/api/status": st, "/api/get/" + sd(1): dict(ok=True), "/api/get/" + sd(2): dict(ok=True)})
    falsch(("/api/nichts",))
    neu(20)
    da = lambda w: [t for t in texts() if re.fullmatch(w, t)]

    def hin(title):
        """So weit blättern, dass auch die Knöpfe unter dem Titel zu sehen sind."""
        for _ in range(8):
            y = [n[2] for n in nodes() if n[0] == title]
            if y and y[0] < 1500:
                return
            adb("shell", "input", "swipe", "1050", "1700", "1050", "1250", "450")
            time.sleep(1.2)

    def los():
        direkt("Load", 2)
        if da("The video is loaded.*"):
            direkt("Load", 2)

    hin("Garten im Winter")
    print("LADEN vorher (erwartet Load)", da("Load"))
    job(1, "gestartet", True)
    los()
    print("LADEN gestartet (erwartet 0 %)", da(r"\d+ %"))
    shot("y0_gestartet")
    job(1, "3 Peers gefunden, lade", True, 45, 106)
    time.sleep(4)
    shot("y1_laeuft")
    print("LADEN läuft (erwartet 42 %)", da(r"\d+ %"))
    job(1, "fertig", False, 106, 106)
    time.sleep(3)
    shot("y2_fertig")
    print("LADEN fertig (erwartet Done)", da("Done"))
    hin("Werkstatt am Abend")
    job(2, "gestartet", True)
    los()
    job(2, "unvollständig: 29 von 30 Blobs", False, 29, 30)
    time.sleep(2.5)
    shot("y3_nochmal")
    print("LADEN mit Lücke (erwartet Try again und den Grund)", da("Try again|Part of the video.*"))
    MELD.clear()
    falsch(())


def knopf(name, n=4):
    """Mitte eines Knopfes ohne Text, gefunden über seine Beschreibung."""
    for _ in range(n):
        nodes()
        m = re.search(r'content-desc="%s"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"' % re.escape(name), BAUM[0])
        if m:
            return (int(m[1]) + int(m[3])) // 2, (int(m[2]) + int(m[4])) // 2
        time.sleep(2)
    print("   kein Knopf:", name, "| da sind", re.findall(r'content-desc="([^"]+)"', BAUM[0])[:20], "| Baum", len(BAUM[0]))


def sichern():
    """Langfristig sichern: Schild am Player, Karte, Reiter „Preserved“, ganzer Kanal, löschen. Erst mit erdachten Antworten, dann ein echtes Video."""
    sd = lambda i: "a%d" % i * 48
    kan = "d1" * 20
    namen = ("Garten im Winter", "Werkstatt am Abend", "Drei Tage am See", "Ein Dach aus Holz")
    v = lambda i: dict(kind="stream", claim_id="c%d" % i * 20, name="v%d" % i, title=namen[i], url="lbry://@garten#d/v%d" % i, channel_id=kan, sd_hash=sd(i), size=222822400, duration=900, media_type="video/mp4",
                       file_name="v.mp4", local=False, release_time=int(time.time()) - 5000, amount=100000, effective_amount=100000, thumbnail="", description="", tags=[])
    da, gut, kanal, rufe = {2: 0, 3: 0}, {3: 0}, [], []  # auf dem Node, davon gesichert (Nummer -> seit wann)
    fertig = lambda i: time.time() - da.get(i, 9e9) > 9

    def zeile(i):
        k = fertig(i)
        return dict(sd=sd(i), pin=True, hand=True, chan=i == 2 and bool(kanal), done=k, have=106 if k else 45, total=106, size=222822400, rt=0, claim="c%d" % i * 20, cid=kan, ch="garten", title=namen[i],
                    checked=int(time.time()) - 600 if k else 0, others=(3, 1, 7, 0)[i] if k else -1, asked=0, tries=0, next=0)

    def eins(q, b):
        i = [k for k in gut if sd(k) == q.get("sd")]
        return dict(zeile(i[0]), ok=True, now=int(time.time()), wait="") if i else dict(ok=True, pin=False)

    def liste(q, b):
        a = [zeile(i) for i in gut]
        l = sorted([z for z in a if z["done"]], key=lambda z: z["others"])
        o = [z for z in a if not z["done"]]
        return dict(ok=True, now=int(time.time()), count=len(l), bytes=222822400 * len(l), open=len(o), open_bytes=130000000 * len(o), wait="", viewer=False, items=l, loading=o,
                    channels=[dict(id=kan, name="garten", looked=1, wait=0, count=4, bytes=891289600, have=len(l), have_bytes=222822400 * len(l))] if kanal else [])

    def ruf(name, f):
        def g(q, b):
            rufe.append((name, q, (b or b"").decode()[:90]))
            f(q, b)
            return dict(ok=True, bytes=222822400)
        return g

    def add(q, b):
        for x in json.loads(b)["items"]:
            i = next(k for k in range(4) if sd(k) == x["sd"])
            gut[i] = time.time()
            da.setdefault(i, time.time())

    weg = lambda d: lambda q, b: [d.pop(k) for k in list(d) if sd(k) == q.get("sd")]
    MELD.update({
        "/api/discover": dict(ok=True, total=4, offset=0, items=[v(i) for i in range(4)]), "/api/pins/one": eins, "/api/pins": liste, "/api/pins/add": ruf("sichern", add), "/api/pins/del": ruf("aufheben", weg(gut)),
        "/api/pins/channel/add": ruf("Kanal sichern", lambda q, b: (kanal.append(1), gut.update({0: 0, 1: 0, 2: 0}), da.update({0: 0, 1: 0}))), "/api/pins/channel/del": ruf("Kanal aufheben", lambda q, b: kanal.clear()),
        "/api/streams": lambda q, b: [dict(sd=sd(i), title="v.mp4", size=222822400, have=106 if fertig(i) else 45, total=106, complete=fertig(i), offer=True, **(dict(pin=True) if i in gut else {})) for i in da],
        "/api/meta": dict(ok=True, meta={sd(i): dict(t=namen[i], th="", ch="@garten", cid=kan, rt=int(time.time()) - 5000, id="c%d" % i * 20) for i in range(4)}),
        "/api/subs": dict(ok=True, now=int(time.time()), subs=[dict(id=kan, name="@garten", auto=True, announce=True, last_check=0, last_new=0)]),
        "/api/chansize": dict(ok=True, now=0, sizes={kan: dict(cnt=4, bytes=891289600, local=222822400, upd=1, full_at=1, approx=0, zero=0, counting=False, part=None)}), "/api/get/" + sd(0): dict(ok=True),
    })
    for i in range(4):
        MELD["/api/streams/del/" + sd(i)] = ruf("löschen", lambda q, b, i=i: (da.pop(i, 0), gut.pop(i, 0)))
    falsch(("/api/nichts",))
    neu(20)
    for _ in range(8):
        y = [n for n in nodes() if n[0] == namen[0]]
        if y and y[0][2] < 1500:
            break
        adb("shell", "input", "swipe", "1050", "1700", "1050", "1250", "450")
        time.sleep(1.2)
    tap(y[0][1], y[0][2])
    time.sleep(5)
    if find("Play"):  # Rückfrage vor dem ersten Abspielen
        direkt("Play", 5)
    s = knopf("Preserve long-term")
    print("SICHERN Schild", s, texts(24))
    shot("z0_schild")
    tap(*(s or (171, 1095)))
    time.sleep(3)
    print("SICHERN läuft (erwartet Being preserved und 42 %)", texts(24))
    shot("z1_laeuft")
    time.sleep(10)
    print("SICHERN fertig (erwartet Preserved long-term, 3 other nodes have it too, Last checked: today)", texts(24))
    shot("z2_fertig")
    area("videos", 6)
    if find("▶|❚❚"):
        print("  Player liegt klein unten")
    print("SICHERN Reiter", [n[0] for n in nodes() if n[0]][:26])
    shot("z2_reiter")
    y = [n[2] for n in nodes() if n[0].strip() == "Channels"]
    adb("shell", "input", "swipe", "950", str(y[0]), "250", str(y[0]), "400")
    time.sleep(1.5)
    direkt(" ?Preserved ?", 0)
    time.sleep(6)
    print("SICHERN Liste (erwartet: zuerst Ein Dach aus Holz, nur hier)", texts(40))
    shot("z3_liste")
    press("Preserve a whole channel", 5)
    print("SICHERN Auswahl", texts(60)[-8:])
    shot("z4_wahl")
    g = [n for n in nodes() if n[0] == "garten"]
    tap(*g[-1][1:])
    time.sleep(5)
    print("SICHERN Rückfrage (erwartet 4 entries, 850.0 MB)", texts(60)[-14:])
    shot("z5_frage")
    direkt("Preserve channel", 7)
    print("SICHERN mit Kanal", texts(40))
    shot("z6_kanal")
    roll("Preserved channels")
    shot("z7_unten")
    oben(2)
    # aufheben und löschen über die drei Punkte
    for wahl, i in (("Stop preserving", 3), ("Delete", 1)):
        y = [n for n in nodes() if n[0] == namen[i]]
        if not y:
            print("  Zeile fehlt", texts(30))
            break
        tap(1010, y[0][2])
        time.sleep(2)
        shot("z8_menue") if wahl == "Delete" else None
        direkt(wahl, 2)
        print("SICHERN", wahl, texts(60)[-6:])
        shot("z9_" + wahl[:4].lower())
        direkt(wahl, 6)
        print("  danach", [n[0] for n in nodes() if n[0] in namen or n[0].endswith("MB") and "entr" in n[0]])
    print("SICHERN Rufe (erwartet sichern, Kanal sichern, aufheben, löschen mit pinned=1)", rufe)
    crash()
    MELD.clear()
    falsch(())
    # Jetzt der echte Node im echten Netz: ein kleines Video ganz sichern und zählen lassen, wer es noch hat
    l = []
    for o in range(0, 100, 20):
        l += [x for x in (api(f"/api/discover?order=trending&n=20&offset={o}").get("items") or []) if x.get("sd_hash") and not x.get("fee") and 0 < (x.get("size") or 0) < 90e6]
    l.sort(key=lambda x: x["size"])
    print("ECHT Auswahl", [x["size"] for x in l])
    for x in l[:3]:
        print("ECHT sichern", x["size"], api("/api/pins/add", json.dumps(dict(items=[dict(sd=x["sd_hash"], size=x["size"], claim=x["claim_id"], title="Probe", rt=x.get("release_time") or 0)]))))
        j = {}
        for i in range(30):
            time.sleep(4)
            j = api("/api/pins/one?sd=" + x["sd_hash"])
            if j.get("done") and j.get("others", -1) >= 0:
                break
        print("ECHT nach", i * 4 + 4, "s:", {k: j.get(k) for k in ("done", "have", "total", "size", "others", "checked", "tries", "wait")}, "| Anbieter insgesamt laut Suche", api("/api/holders?sd=" + x["sd_hash"]))
        print("ECHT Löschen ohne Bestätigung (erwartet pinned)", api("/api/streams/del/" + x["sd_hash"], ""))
        if j.get("done"):
            break
    print("ECHT Übersicht", {k: z for k, z in api("/api/pins").items() if k not in ("items", "loading")})
    # Mehrere auf einmal: im Mobilnetz warten sie auf WLAN
    stand = lambda: {k: z for k, z in api("/api/pins").items() if k in ("count", "open", "wait")}
    adb("shell", "svc", "wifi", "disable")
    time.sleep(12)
    da = {z["sd"] for z in api("/api/streams")}
    zwei = [x for x in l if x["sd_hash"] not in da][:2]
    print("ECHT", len(zwei), "im Mobilnetz", [x["size"] for x in zwei], api("/api/pins/add", json.dumps(dict(items=[dict(sd=x["sd_hash"], size=x["size"], claim=x["claim_id"], title="Probe", rt=x.get("release_time") or 0) for x in zwei]))))
    time.sleep(15)
    print("ECHT Mobilnetz (erwartet open 2, wait wifi)", stand())
    area("videos", 6)
    direkt("Loading|Preserved", 4)
    print("  Text dazu", [n[0] for n in nodes() if "Wi" in n[0]])
    shot("z10_mobil")
    adb("shell", "svc", "wifi", "enable")
    for i in range(40):
        time.sleep(4)
        if not api("/api/pins").get("open"):
            break
    print("ECHT mit WLAN nach", i * 4 + 4, "s (erwartet open 0)", stand())


def glocke(l):
    """Antwortet wie die Glocke des Nodes. `l`: Nachrichten, die neueste zuletzt. Was gesehen und gelesen ist, merkt sie sich wie der Node."""
    s = dict(rev=1, seen=0, off="")
    art = {"mention": "reply", "repost": "like", "quote": "like", "alarm": "swap"}

    def stand(q=None, b=None):
        rev = s["rev"] * 1000 + len(l)
        if q and q.get("rev") == str(rev):
            return dict(ok=True, same=True, rev=rev)
        if q and q.get("look"):
            s["seen"] = len(l)
        return dict(ok=True, n=len(l), seen=s["seen"], new=sum(i >= s["seen"] and not x.get("read") for i, x in enumerate(l)), off=[], version=True, rev=rev,
                    items=[dict(dict(about="", to="", thumb="", num=0, read=False, on=False), **x, g=art.get(x["k"], x["k"]), n=i + 1, new=i >= s["seen"]) for i, x in reversed(list(enumerate(l)))])

    def seen(q, b):
        s["seen"], s["rev"] = max(s["seen"], json.loads(b)["n"]), s["rev"] + 1
        return stand()

    def read(q, b):
        j = json.loads(b)
        for i, x in enumerate(l):
            if x["id"] == j.get("id") or i < j.get("n", 0):
                x["read"] = True
        s["rev"] += 1
        return stand()
    MELD.update({"/api/notes": stand, "/api/notes/seen": seen, "/api/notes/read": read})


def melden():
    """Benachrichtigungen: nur wenn die App nicht zu sehen ist, von allen Arten, und ein Tipp führt an die richtige Stelle."""
    adb("root")
    time.sleep(3)
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    adb("shell", "pm", "grant", PKG, "android.permission.POST_NOTIFICATIONS")
    falsch(("/api/",), "creator")
    l = []
    glocke(l)
    neu(20)
    t = int(time.time())
    note = lambda i, k, n, x, **z: dict(id=i, t=t + 5, ch="d1" * 20, name=n, text=x, k=k, **z)
    MELD["/api/channel"] = dict(ok=True, total=2, items=[dict(kind="stream", claim_id="c%d" % i * 20, name="v%d" % i, title=x, url="lbry://@technikkanal#d/v%d" % i, channel_id="d5" * 20, sd_hash="ab" * 48, size=9 ** 8, media_type="video/mp4", duration=300, release_time=t - i * 86400 * 9) for i, x in enumerate(("Neuer Akku im Test", "Älteres Video"))])
    l.append(note("a0", "reply", "@anna", "Kam schon an, während die App offen ist"))
    time.sleep(65)
    meldungen("App offen, etwas Neues ist da (erwartet: keine)")
    shot("x0_offen")
    adb("shell", "input", "keyevent", "3")
    time.sleep(3)
    print("WECKER", [z.strip()[:200] for z in adb("shell", "dumpsys", "alarm").splitlines() if "TICK" in z][:4])
    m = pruef_daten.CL[0]["claim_id"]
    l += [note("a1", "reply", "@ben", "Bei mir läuft es seit gestern ohne Probleme.", about="Neue Version", to="51" * 32), note("a2", "mention", "@werk", "Frag am besten @donpacko", to="52" * 32),
          note("a3", "like", "@anna", "", about="Neue Version", to="51" * 32), note("a4", "repost", "@ben", "", about="Neue Version", to="51" * 32),
          note("a5", "comment", "@ben", "Läuft das auch auf dem Pi 5?", about="Mein erstes Video über den Node", to=m, on=True), note("a6", "lbc", "", "tip", num=500000000, about="Mein erstes Video über den Node", to="ab" * 32),
          note("a7", "lbc", "", "", num=100000000000, to="ac" * 32), note("a8", "video", "@technikkanal", "Neuer Akku im Test", to="c0" * 20, on=True), note("a9", "live", "@garten", "Werkstatt am Abend", to="s1"),
          note("b1", "swap", "LTC", "1840.50000000 LBC", num=0, about="0.04400000 LTC", to="u1")]
    # Bildschirm aus, Handy in Ruhe, dann der Wecker, den sonst Android alle 15 Minuten schickt
    adb("shell", "input", "keyevent", "223")
    adb("shell", "dumpsys", "deviceidle", "force-idle")
    time.sleep(62)
    print("WECKEN", adb("shell", "am", "broadcast", "-a", "org.lbrynode.TICK", "-p", PKG).strip()[-120:])
    time.sleep(25)
    n = meldungen("App im Hintergrund, Bildschirm aus (erwartet: Antwort, Erwähnung, Kommentar, zweimal LBC, Video, live, Swap, zwei Reaktionen in einer)")
    adb("shell", "dumpsys", "deviceidle", "unforce")
    adb("shell", "input", "keyevent", "224")
    adb("shell", "wm", "dismiss-keyguard")
    time.sleep(2)
    adb("shell", "cmd", "statusbar", "expand-notifications")
    time.sleep(3)
    shot("x1_leiste")
    if len(n) > 3:
        press("technikkanal.*|LBRY Oxide", 5)
        shot("x2_gruppe")
        print("NACH TIPP", texts(16))
        adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "bell", "video", "--es", "chan", "d5" * 20, "--es", "title", "technikkanal")
        time.sleep(6)
        shot("x2_video")
        adb("shell", "input", "keyevent", "3")
        time.sleep(1)
    # Dasselbe noch einmal: nichts darf doppelt kommen
    adb("shell", "cmd", "notification", "cancel-all")
    time.sleep(190)
    meldungen("nach weiteren drei Minuten (erwartet: keine)")
    for k, w in (("comment", "km"), ("swap", "handel"), ("lbc", "verlauf"), ("reply", "feed")):
        adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "bell", k)
        time.sleep(5)
        shot("x3_" + w)
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "area", "abos")
    time.sleep(3)
    b = find("LBRY OXIDE")
    print("GLOCKE", b)
    if b:
        tap(b[0] + 160, b[1])
        time.sleep(3)
        pages("x4_glocke", 2)
        print("IN DER GLOCKE", texts(60))
        meldungen("Glocke gelesen (erwartet: keine)")
        oben(2)
        k = re.search(r'content-desc="Choose what appears here"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', BAUM[0]) or (nodes() and re.search(r'content-desc="Choose what appears here"[^>]*?bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', BAUM[0]))
        if k:
            a, b, c, d = map(int, k.groups())
            tap((a + c) // 2, (b + d) // 2)
            time.sleep(2)
            shot("x5_auswahl")
            print("AUSWAHL", texts(40))
        else:
            print("AUSWAHL: Zahnrad nicht gefunden")
    MELD.clear()
    falsch(())
    crash()


def kanal():
    """Kanal mit Zehntausenden Einträgen an den echten Suchservern: Stimmen die Zahlen, fehlt beim Blättern nichts? Dazu die Seite in der App
    und der Hinweis auf eine neue Version (erdachte Antwort)."""
    adb("root")
    time.sleep(2)
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    r = next((x for x in api("/api/resolve?u=" + urllib.parse.quote("lbry://@RT")).get("items", []) if x.get("kind") == "channel"), None)
    if not r:
        return print("KANAL nicht gefunden")
    i = r["claim_id"]
    print("KANAL", r["name"], i, "| laut Eintrag im Kanal:", r.get("videos"))
    seite = lambda off, n=12, **k: api("/api/channel?" + urllib.parse.urlencode(dict(id=i, offset=off, n=n, order="release_time", type="media") | k))
    for a in ("", "media", "video", "document"):
        j = seite(0, type=a)
        print("  Liste %-9s" % (a or "alles"), "gesamt", j.get("total"), "| auf der Seite", len(j.get("items", [])), "|", j.get("server"), j.get("error", ""))
    for w, p in (("ARTEN", "/api/chantypes?id=" + i), ("JAHRE", "/api/chanyears?type=media&id=" + i)):
        t = time.time()
        j = api(p)
        print(w, "%.1f s" % (time.time() - t), json.dumps(j)[:700])
    jahre = j.get("years", [])
    print("  Summe der Jahre", sum(x[1] for x in jahre))
    # Wie weit reicht eine Liste am Stück? Unmittelbar davor und danach darf nichts fehlen und nichts doppelt kommen
    alle = 0
    for a in (960, 1000, 9600, 10000, 19200):
        l = [x for off in range(a - 48, a + 48, 12) for x in seite(off).get("items", [])]
        z = [x["release_time"] for x in l]
        print("  um %5d:" % a, len(l), "Einträge,", len({x["claim_id"] for x in l}), "verschiedene, Zeiten in Ordnung:", z == sorted(z, reverse=True), z[:1], z[-1:])
    for off in (12000, 20000, 28000, 30000, 32000, 40000):
        t = time.time()
        j = seite(off)
        l = j.get("items", [])
        print("  ab %5d:" % off, len(l), "Einträge, gesamt", j.get("total"), "|", time.strftime("%d.%m.%Y", time.gmtime(l[0]["release_time"])) if l else "-", "| %.1f s" % (time.time() - t), j.get("error", ""))
    if jahre:
        y, n = jahre[-1]
        j = seite(0, before=calendar.timegm((y + 1, 1, 1, 0, 0, 0)))
        print("  ältestes Jahr", y, n, "| gesamt bis dahin", j.get("total"), "|", [time.strftime("%d.%m.%Y", time.gmtime(x["release_time"])) for x in j.get("items", [])][:4])
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "bell", "video", "--es", "chan", i, "--es", "title", "RT")
    time.sleep(25)
    shot("w1_kanal")
    print("KANALSEITE", texts(26))
    if press("Filter", 2):
        shot("w2_jahre")
        print("  JAHRE", [x for x in texts(60) if re.match(r"\d{4} \(", x)])
    if press("Info", 6):
        shot("w3_info")
        print("  INFO", texts(40)[-26:])
    # Artikel: das Vorschaubild steht nicht noch einmal über dem Text
    b = next((x for x in api("/api/resolve?u=" + urllib.parse.quote("lbry://@Bitcoin#291b81b4fc4a6495ed9661825612965f54b1541f")).get("items", []) if x.get("kind") == "channel"), None)
    if b:
        adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "bell", "video", "--es", "chan", b["claim_id"], "--es", "title", "Bitcoin")
        time.sleep(20)
        shot("w4_bitcoin")
        print("BITCOIN", texts(20))
        if press("Articles.*|Artikel.*", 8):
            shot("w5_artikel")
    # Neue Version: Glocke, Mitteilung, Node-Seite
    falsch(("/api/nichts",))
    own = re.search(r'versionName = "([0-9.]+)"', open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "app/build.gradle.kts"), encoding="utf-8").read()).group(1)
    nxt = own.rsplit(".", 1)[0] + "." + str(int(own.rsplit(".", 1)[1]) + 1)
    l = []
    glocke(l)
    MELD["/api/update"] = dict(ok=True, on=True, own=own, version=nxt, newer=True, via="github", checked=int(time.time()), project="LBRY Oxide", channel="", url="https://github.com/donpacko-source/lbry-oxide/releases/latest")
    adb("shell", "pm", "grant", PKG, "android.permission.POST_NOTIFICATIONS")
    neu(16)
    adb("shell", "input", "keyevent", "3")
    time.sleep(3)
    l.append(dict(id="u" + nxt, k="update", t=int(time.time()), ch="", name=nxt, text=own, to=""))
    time.sleep(75)
    print("MITTEILUNG", [z.strip() for z in adb("shell", "dumpsys", "notification", "--noredact").splitlines() if "android.title=" in z or "android.text=" in z][:8])
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
    time.sleep(4)
    b = find("LBRY OXIDE")
    if b:
        tap(b[0] + 160, b[1])
        time.sleep(3)
        shot("w6_glocke")
        print("IN DER GLOCKE", texts(20))
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
    area("node", 6)
    for _ in range(5):
        if find("New version|Neue Version"):
            break
        adb("shell", "input", "swipe", "1000", "1900", "1000", "1000", "300")
        time.sleep(1)
    shot("w7_node")
    print("AUF DER NODE-SEITE", [x for x in texts(60) if re.search(r"ersion|0\.\d+\.\d", x)])
    MELD.clear()
    falsch(())
    crash()


def ecke():
    """Studio: Bildschirm mit der Kamera in der Ecke aufnehmen und das Ergebnis ansehen."""
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    for r in ("CAMERA", "RECORD_AUDIO"):
        adb("shell", "pm", "grant", PKG, "android.permission." + r)
    neu()
    area("studio", 5)
    alt = [f["name"] for f in api("/api/upload").get("files", [])]
    direkt("Record screen", 2)
    direkt("Screen with camera in the corner", 1)
    shot("r1_ecke")
    direkt("Start recording", 4)
    for _ in range(2):
        b = [z for z in nodes() if re.fullmatch(r"(?i)start( now| recording)?|next", z[0]) and z[2] < 2200]
        if b:
            tap(*b[-1][1:3])
            time.sleep(4)
    time.sleep(8)
    shot("r2_laeuft")
    print("ECKE", texts(20))
    direkt("Stop recording", 6)
    if result(alt, 40):
        frame("r3_bild", 3)
    crash()


def langsam(t):
    """Einzeln tippen: Der langsame Emulator verschluckt sonst Tasten (eine echte Tastatur schreibt über einen anderen Weg)"""
    for z in t:
        adb("shell", "input", "text", "%s" if z == " " else z)


def feld(pat, s):
    """Wie type_in, nur langsam. Für Passwörter, bei denen kein Zeichen fehlen darf"""
    if not press(pat, 1.5):
        return False
    langsam(s)
    adb("shell", "input", "keyevent", "4")
    time.sleep(1.5)
    return True


def konten():
    """Mehrere Wallets am echten Node: ein zweites in der App anlegen, umbenennen, umschalten, am anderen anmelden. Nur leere Wegwerf-Wallets,
    die Wörter kommen in kein Bild und in keine Ausgabe."""
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    stand = lambda: [(w["nr"], w["name"], "aktiv" if w["active"] else "-", "offen" if w["unlocked"] else "zu") for w in api("/api/wallet/list").get("wallets", [])]
    alt = "zweites.passwort.2"
    if not api("/api/wallet/state").get("exists"):
        api("/api/wallet/create", json.dumps(dict(pw=alt)))
    print("KONTEN vorher", stand(), api("/api/wallet/unlock", json.dumps(dict(pw=alt))).get("unlocked"))
    neu()
    tap(400, 180)
    time.sleep(2)
    direkt("Another wallet", 4)
    shot("k1_weiteres")
    print("  Formular", texts(30))
    if feld("Password \\(at least 12 characters\\)", "wallet.nummer.zwei") and feld("Repeat password", "wallet.nummer.zwei"):
        press("Create wallet", 9)
        print("  Wörter zu sehen:", bool(find("Your words.*|YOUR WORDS.*")), stand())
        # Der Status des Nodes meldet inzwischen das neue Wallet. Die Wörter müssen trotzdem stehen bleiben
        time.sleep(15)
        print("  nach 15 s noch da:", bool(find("Your words.*|YOUR WORDS.*")))
        press("I have written the words.*", 1.5)
        press("Continue", 6)
    area("wallet", 6)
    roll("WALLETS ON THIS NODE|Wallets on this node")
    shot("k2_liste")
    print("  Liste", texts(60))
    if press("Rename", 1.5) and direkt("Wallet 1", 1.5):
        langsam("Zweitkonto")
        adb("shell", "input", "keyevent", "4")
        time.sleep(1.5)
        shot("k2_umbenennen")
        press("Save", 4)
        print("  umbenannt", stand())
    if press("Switch", 6):
        print("  umgeschaltet", stand())
        oben(3)
        shot("k3_umgeschaltet")
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "area", "abos")
    time.sleep(4)
    tap(400, 180)
    time.sleep(2)
    shot("k4_menue")
    print("  Menü", texts(24))
    direkt("Log out", 3)
    print("  abgemeldet", stand())
    tap(400, 180)
    time.sleep(2)
    direkt("Log in", 3)
    shot("k5_anmelden")
    # Das andere Wallet wählen und mit dessen Passwort anmelden
    n = [w["name"] for w in api("/api/wallet/list")["wallets"] if not w["active"]]
    a = [w["name"] for w in api("/api/wallet/list")["wallets"] if w["active"]]
    if direkt(re.escape(a[0]), 2) and direkt(re.escape(n[0]), 2):
        direkt("Wallet password", 1.5)
        langsam("wallet.nummer.zwei")
        adb("shell", "input", "keyevent", "4")
        time.sleep(1.5)
        direkt("Log in", 9)
    print("  angemeldet", stand())
    shot("k6_angemeldet")
    crash()


def passwort():
    """Passwort vergessen: Wegwerf-Wallet anlegen, mit den Wörtern ein neues Passwort setzen."""
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    if api("/api/wallet/state").get("exists"):
        return print("PASSWORT: Es gibt schon ein Wallet, übersprungen")
    w = api("/api/wallet/create", '{"pw":"erstes passwort 1"}')["phrase"]
    api("/api/wallet/lock", "{}")
    neu()
    tap(400, 180)
    time.sleep(2)
    print("PASSWORT", texts(30))
    direkt("Log out", 3)
    tap(400, 180)
    time.sleep(2)
    direkt("Log in", 3)
    shot("y1_anmelden")
    if direkt("Forgot your password.*", 3):
        shot("y2_neu")
        g = [z for z in nodes() if z[0].startswith("12 words, sep")]
        tap(*g[0][1:3])
        time.sleep(1.5)
        langsam(w)
        adb("shell", "input", "keyevent", "4")
        time.sleep(1.5)
        type_wort = lambda: len(next((z[0] for z in nodes() if z[0].count(" ") > 6 and z[0].split()[0] == w.split()[0]), "").split())
        print("  Wörter im Feld:", type_wort())
        for h in ("New password \\(at least 12 characters\\)", "Repeat new password"):
            direkt(h, 1)
            langsam("zweites.passwort.2")
            adb("shell", "input", "keyevent", "4")
            time.sleep(1.5)
        direkt("Set password", 9)
        shot("y3_danach", hide=(700, 1500))
        print("  danach", texts(30), api("/api/wallet/unlock", '{"pw":"zweites.passwort.2"}').get("unlocked"), api("/api/wallet/unlock", '{"pw":"erstes passwort 1"}').get("error"))
    crash()


def starts():
    """Kaltstart messen und nachsehen, womit der Hauptfaden dabei beschäftigt ist."""
    adb("root")
    time.sleep(3)
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    for i in range(3):
        adb("shell", "am", "force-stop", PKG)
        time.sleep(3)
        adb("shell", "rm", "-f", "/data/anr/*")
        adb("logcat", "-c")
        adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
        if i == 1:
            for _ in range(5):
                time.sleep(.7)
                adb("shell", "kill", "-3", adb("shell", "pidof", PKG).strip())
        time.sleep(12)
        l = adb("logcat", "-d", "-v", "time")
        print("KALTSTART", i, [z[6:18] + z[z.find(":", 20):][:170] for z in l.splitlines() if re.search(r"(Displayed|Fully drawn).*lbrynode|Choreographer.*Skipped|START u0.*lbrynode|Davey", z)][:12])
        if i == 1:
            t = adb("shell", "cat /data/anr/trace* 2>/dev/null || cat /data/anr/*")
            for m in re.findall(r'"main" prio.*?\n\n', t, re.S)[:6]:
                print("   HAUPTFADEN", "\n      ".join(z.strip()[:150] for z in m.splitlines() if z.strip().startswith(("at ", '"main"', "native:")))[:1700])


def wallet():
    """Eine leere Wegwerf-Wallet anlegen, alle Seiten ansehen und sie wieder entfernen."""
    pw = "probe-wallet-1234"
    area("wallet", 6)
    pages("z1_leer", 3)
    print("WALLET", texts())
    top = lambda: adb("shell", "input", "swipe", "1040", "600", "1040", "2000", "200")
    for _ in range(3):
        top()
        time.sleep(.6)
    type_in(r"Password \(at least 12 characters\)", "kurz")
    press("Create wallet", 2)
    shot("z1_zu_kurz")
    print("  zu kurz:", [t for t in texts() if "12 characters" in t])
    area("abos", 2)
    area("wallet", 4)
    type_in(r"Password \(at least 12 characters\)", pw)
    type_in("Repeat password", pw)
    press("Create wallet", 12)
    ns = nodes()
    w = [n for n in ns if re.fullmatch(r"\d+\. [a-z]+", n[0])]
    print("  Wörter:", len(w))
    if w:
        shot("z2_woerter", (min(n[2] for n in w) - 50, max(n[2] for n in w) + 50))
    press("I have written the words down on paper", 1)
    press("Continue", 30, up=False)
    shot("z3_uebersicht")
    print("  Übersicht", texts())
    type_in("Password", "falsches-passwort")
    press("Unlock", 6)
    print("  falsches Passwort:", [t for t in texts() if "ass" in t][:4])
    type_in("Password", pw)
    press("Unlock", 8)
    shot("z4_offen")
    print("  Zustand", {k: v for k, v in api("/api/wallet/state").items() if k in ("exists", "unlocked", "expires")})
    if press("Load", 20):
        print("  Unterstützungen", [t for t in texts() if "found" in t or "none" in t])
    if press("Find my channels", 25):
        shot("z5_kanaele")
        press("Close", 1)
    if press("Import file or key", 3):
        shot("z5_schluessel")
        press("Close", 1)
    for t, n in (("Send", 1), ("Receive", 1), ("History", 1), ("More", 4)):
        for _ in range(3):
            top()
            time.sleep(.5)
        if press(t, 8, up=False):
            if t == "Send":
                type_in(r"Receiving address \(starts with b\)", "abc")
                type_in("Amount in LBC", "0.01")
                press("Check", 12)
                print("  Senden an abc:", texts()[8:26])
            pages("z6_" + t.lower(), n)
    area("settings", 3)
    if press("Wallet", 3):
        shot("z7_einstellung")
    area("wallet", 5)
    if press("More", 3, up=False):
        press("Remove wallet from this node", 1, n=14)
        roll("Remove wallet")
        type_in("Wallet password", pw)
        type_in("Type REMOVE to confirm", "REMOVE")
        press("Remove wallet", 8)
        shot("z8_entfernt")
        print("  danach", {k: v for k, v in api("/api/wallet/state").items() if k in ("exists", "unlocked")})
    mem("wallet")
    crash()


def frage():
    return [z["value"] for z in api("/api/settings").get("settings", []) if z["key"] == "share_watched"]


def zensus():
    """Die Seite des Zensus. Im Testnetz gibt es keine anderen Nodes, deshalb zuerst eine echte Zählung und dann erfundene Zahlen."""
    d = f"/data/data/{PKG}/files/node"
    area("netz", 6)
    adb("shell", "input", "swipe", "1040", "600", "1040", "2000", "200")
    time.sleep(1)
    if not press("Census", 5, up=False):
        return
    shot("w6_zensus_leer")
    print("ZENSUS leer", texts(30))
    if press("Count now", 3, up=False):
        for _ in range(40):
            j = api("/api/census")
            if not j.get("running"):
                break
            time.sleep(2)
        print("  gezählt", {k: j.get(k) for k in ("error", "seen", "on")})
        time.sleep(3)
        shot("w6_zensus_null")
    # Der Node liest beides nur beim Start
    adb("shell", "am", "force-stop", PKG)
    for n, t in zip(("census.json", "census_days.tsv"), pruef_daten.zensus()):
        open("out/" + n, "w").write(t)
        adb("push", "out/" + n, f"{d}/{n}")
        adb("shell", f"chown $(stat -c %u:%g {d}) {d}/{n}; chcon $(stat -c %C {d}) {d}/{n}")
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
    time.sleep(14)
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    area("netz", 9)
    if not find("The network is growing"):
        press("Census", 5, up=False)
    shot("w6_zensus")
    print("ZENSUS", texts(40))
    # Mit dem Finger auf der Kurve steht der abgelesene Tag darunter
    p = find("30 days")
    if p:
        adb("shell", f"input swipe 700 {p[1] + 300} 420 {p[1] + 300} 4000 & sleep 2; screencap -p /sdcard/k.png; wait")
        im = Image.open(io.BytesIO(adb("exec-out", "cat", "/sdcard/k.png", raw=True))).convert("RGB")
        show("w6_zensus_kurve", im.resize((im.width * 6 // 10, im.height * 6 // 10), Image.LANCZOS))
    for b, w in (("stunden", 900), ("unten", 1500)):
        adb("shell", "input", "swipe", "1050", "1900", "1050", str(1900 - w), "500")
        time.sleep(1.5)
        shot("w6_zensus_" + b)
    print("ZENSUS unten", texts(40))


def system():
    """Node, Speicher, Datenverkehr, Blobs, Netzwerk, Mitmachen und Einstellungen."""
    area("node", 9)
    pages("v1_node", 2)
    print("NODE", texts())
    for t, b in (("Connected|Connection", "v1_verbunden"), ("Storage", "v1_speicher")):
        # „Storage“ heißt auch ein Reiter ganz oben, gemeint ist die Zeile darunter
        g = [n for n in nodes() if re.fullmatch(t, n[0]) and n[2] > 700]
        if g:
            tap(*g[0][1:3])
            time.sleep(2)
            shot(b)
            print("  ", b, texts(40))
            tap(*g[0][1:3])
            time.sleep(1)
    press("This device", 3)
    shot("v1_geraet")
    for t, b, k in (("System analysis.*", "v2_analyse", 1), ("Show working data.*", "v3_arbeit", 3)):
        if press(t, 7):
            pages(b, k)
    if press("Copy diagnostics", 6, n=12):
        shot("v4_diagnose")
        print("  kopiert:", bool(find("copied")))
    for k, n in (("speicher", 3), ("traffic", 3), ("blobs", 1)):
        area(k, 8)
        pages("v5_" + k, n)
        print(k.upper(), texts(30))
    for t in ("Streams", "Index", "Problems.*"):
        p = find(t)
        if p:
            tap(*p)
            time.sleep(4)
            shot("v6_blobs_" + t[:5].lower())
    mem("node")
    area("netz", 9)
    pages("w1_netz", 2)
    print("NETZ", texts())
    for t in ("Paths", "Help"):
        adb("shell", "input", "swipe", "1040", "600", "1040", "2000", "200")
        time.sleep(1)
        if press(t, 3, up=False):
            pages("w2_" + t.lower(), 2)
    area("abos", 2)
    area("netz", 6)
    # Eine feste Brücke, die es nicht gibt: Sonst meldet sich der Prüflauf bei echten Brücken und steht dort im Protokoll wie ein fremder Seeder
    print("  FESTE BRUECKE", str(api("/api/settings", json.dumps({"bridge_id": "f6d98b588c75620de6f24944582489c90f1119a62ff7e565b4f0fd0cf45705e4", "seed_way": "bridge"})))[:80])
    if press("Seeder", 9):
        shot("w3_seeder")
        print("  BRUECKE", stand())
        pages("w3_seeder_unten", 3)
        area("abos", 2)
        area("netz", 6)
        if press("Settings", 3, up=False):
            shot("w4_seeder_einst")
        area("abos", 2)
        area("netz", 6)
        press("Share nothing", 7)
        print("  BRUECKE", stand())
    adb("shell", "input", "swipe", "1040", "600", "1040", "2000", "200")
    time.sleep(1)
    if press("Network & sharing", 7, up=False):
        pages("w5_groesse", 2)
    zensus()
    tap(985, 250)  # Anzeige oben rechts
    time.sleep(9)
    shot("w7_anzeige")
    print("ANZEIGE", texts(30))
    for t in ("Radar", "Constellation", "Map", "Flow"):
        p = find(t)
        if p:
            tap(*p)
            time.sleep(3)
            shot("w8_" + t.lower())
    p = find("Globe") or find("Ring")
    if p:
        tap(*p)
        time.sleep(2)
        tap(540, 1000)
        time.sleep(1)
        shot("w9_globus")
    adb("shell", "input", "keyevent", "4")
    area("mitmachen", 6)
    shot("x1_mitmachen")
    if press("I share what I watch", 2, up=False):  # gleich wieder aus: Der Prüflauf soll im echten Netz nichts anbieten
        print("  WEITERGEBEN an", frage())
        press("I share what I watch", 3, up=False)
        print("  WEITERGEBEN aus", frage())
    if press("Watch only", 5):
        shot("x2_zuschauer")
        print("  ZUSCHAUER", [z for z in api("/api/settings").get("settings", []) if z["key"] == "viewer_mode"])
        press("Watch only", 5)
        print("  WIEDER AUS", [z for z in api("/api/settings").get("settings", []) if z["key"] == "viewer_mode"])
    area("settings", 6)
    shot("y1_einstellungen")
    print("EINSTELLUNGEN", texts())
    for i, (t, n) in enumerate((("Phone & battery", 2), ("Appearance", 1), ("Animations", 1), ("Playback", 2), ("Wallet", 1), ("Access", 1), ("Server", 1))):
        area("settings", 3)
        if not press(t, 4):
            continue
        for d in ("Used less often", "Change password", "Guest link", "AI and agents"):
            p = find(d)
            if p:
                tap(*p)
                time.sleep(3)
        pages(f"y2_{i}_" + re.sub(r"\W+", "", t.lower()), n + (2 if t == "Access" else 0))
        print("  ", t, texts(40))
        if t == "Phone & battery":
            adb("shell", "input", "swipe", "1040", "600", "1040", "2000", "200")
            time.sleep(1)
            press("Performance", 4, up=False)
            print("   STUFE", [(z["key"], z["value"]) for z in api("/api/settings").get("settings", []) if z["key"] in ("max_sessions", "seed_mb_day", "peer_daily_gb", "mobile_data")])
            shot("y3_performance")
            time.sleep(3)
            shot("y3_dreht")
            press("Medium", 3, up=False)
    # Design wechseln und prüfen, ob es auch im Webfenster ankommt
    area("settings", 3)
    press("Appearance", 3)
    press("Like the device", 2)
    press("Light", 3)
    tap(740, 640)
    time.sleep(2)
    shot("y4_hell")
    area("wallet", 40)
    shot("y5_web_hell")
    area("abos", 6)
    shot("y6_start_hell")
    area("settings", 3)
    press("Appearance", 3)
    press("Light", 2)
    press("Dark", 3)
    shot("y7_dunkel")
    area("settings", 3)
    p = find("Search settings …")
    if p:
        tap(*p)
        time.sleep(1)
        adb("shell", "input", "text", "video")
        time.sleep(3)
        shot("y8_suche")
        adb("shell", "input", "keyevent", "4")
        adb("shell", "input", "keyevent", "4")
    mem("einstellungen")
    crash()


def bereiche():
    """Konto-Menü, Shorts, Kommentare, Kanal und der Weg vom Creator ins Studio."""
    adb("shell", "input", "tap", "300", "245")  # Name im Kopf
    time.sleep(2)
    shot("n1_konto")
    print("KONTO", [n[0] for n in nodes() if n[0]][:14])
    p = find("Log in")
    if p:
        tap(*p)
        time.sleep(2)
        shot("n2_anmelden")
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
    p = find("Shorts")
    tap(*p)
    for i in range(6):
        time.sleep(5)
        shot("n3_shorts") if i == 5 else None
    print("SHORTS", [n[0] for n in nodes() if n[0]][:14])
    mem("shorts")
    print("SHORTS EXO", "\n".join(z[:260] for z in adb("logcat", "-d").splitlines() if re.search(r"ExoPlayer|PlaybackExc|HttpDataSource", z))[-1800:])
    adb("shell", "input", "swipe", "540", "1700", "540", "500", "250")
    time.sleep(9)
    shot("n4_shorts2")
    t = [n for n in nodes() if n[0]]
    c = [n for n in t if n[1] < 700 and 1500 < n[2] < 2150]
    print("SHORTS 2", t[:14], "| Zeilen", c)
    adb("shell", "input", "tap", "990", "1378")  # Kommentare
    time.sleep(5)
    shot("n5_kommentare")
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)
    adb("shell", "input", "tap", "990", "1545")  # Mehr
    time.sleep(3)
    shot("n6_mehr")
    print("MEHR", [n[0] for n in nodes() if n[0]][:20])
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)
    if c:
        tap(c[0][1], c[0][2])  # Kanalname
        time.sleep(9)
        shot("n7_kanal")
        print("KANAL", [n[0] for n in nodes() if n[0]][:26])
        for a, b in (("Info", "n8_info"), ("Discussion", "n9_diskussion"), ("Videos", None)):
            p = find(a)
            if p:
                tap(*p)
                time.sleep(4)
                if b:
                    shot(b)
        adb("shell", "input", "swipe", "540", "1900", "540", "500", "400")
        time.sleep(3)
        shot("n10_kanal_unten")
        mem("kanal")
        adb("shell", "input", "keyevent", "4")
        time.sleep(4)
        shot("n11_zurueck_shorts")
    crash()
    bibliothek()
    medien()
    abos()
    feed()
    # Creator ist noch im Webfenster, von dort ins Studio
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "area", "upload")
    time.sleep(40)
    shot("n12_creator")
    for y in range(1210, 1500, 50):
        tap(200, y)
        time.sleep(1.5)
        if find("Get video from phone"):
            print("CREATOR -> STUDIO bei", y)
            break
    else:
        print("CREATOR -> STUDIO NICHT GEFUNDEN", [n[0] for n in nodes() if n[0]][:20])
    shot("n13_studio")


def bibliothek():
    p = find("LBRY")
    tap(*p) if p else adb("shell", "input", "tap", "539", "2297")
    time.sleep(12)
    shot("o1_uebersicht")
    print("BIBLIOTHEK", [n[0] for n in nodes() if n[0]][:34])
    mem("bibliothek")
    for a, b in (("All", "o2_alles"), ("Channels", "o3_kanaele"), ("Loading", "o4_laedt")):
        l = [n for n in nodes() if n[0].strip() == a]
        if not l:
            print("  Reiter fehlt:", a)
            continue
        tap(l[-1][1], l[-1][2]) if a != "All" else tap(*[(n[1], n[2]) for n in l if n[1] < 500 and n[2] < 1000][0])
        time.sleep(5)
        shot(b)
        if a != "All":
            continue
        adb("shell", "input", "swipe", "540", "1900", "540", "900", "400")
        time.sleep(4)
        shot("o5_kachel")
        # Die drei Punkte liegen rechts neben dem Titel unter dem Bild
        g = [n for n in nodes() if n[0] == "Share"]
        if g:
            adb("shell", "input", "tap", "1010", str(g[0][2] - 135))
            time.sleep(2)
            shot("o6_menue")
            print("  MENUE", [n[0] for n in nodes() if n[0]][-14:])
            adb("shell", "input", "keyevent", "4")
            time.sleep(1)
        adb("shell", "input", "swipe", "540", "900", "540", "2000", "300")
        time.sleep(1)
        w = find("Select")
        if w:
            tap(*w)
            time.sleep(2)
            tap(540, 1650)
            time.sleep(2)
            shot("o7_auswahl")
            d = find("Done")
            if d:
                tap(*d)
        time.sleep(1)
    crash()


def medien():
    """Artikel, Fotos, Bücher: Liste, Leser, Bildanzeige und Dateiseite."""
    adb("shell", "input", "tap", "747", "2297")
    time.sleep(14)
    shot("p1_artikel")
    print("MEDIEN", [n[0] for n in nodes() if n[0]][:40])
    mem("medien")
    tap(450, 1250)  # erster Artikel, auf den Titel
    time.sleep(16)
    shot("p2_leser")
    print("  LESER", [n[0][:60] for n in nodes() if n[0]][:16])
    adb("shell", "input", "swipe", "540", "1900", "540", "500", "400")
    time.sleep(3)
    shot("p3_leser_unten")
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)
    for a, b, c in (("Photos", "p4_fotos", "p5_foto"), ("Books", "p6_buecher", "p7_datei")):
        p = find(a)
        if not p:
            print("  fehlt:", a)
            continue
        tap(*p)
        time.sleep(12)
        shot(b)
        tap(*((200, 1330) if a == "Photos" else (600, 1310)))
        time.sleep(18 if a == "Photos" else 9)
        shot(c)
        print("  ", a, [n[0][:50] for n in nodes() if n[0]][:30])
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
    p = find("My media") or next(((n[1], n[2]) for n in nodes() if n[0].startswith("My media")), None)
    if p:
        tap(*p)
        time.sleep(4)
        shot("p8_meine")
    crash()


def tempo():
    """Zweiter Start: Die Liste vom letzten Mal steht gleich da. Ein Kanal, der eben offen war, ist beim zweiten Mal sofort da."""
    def folge(name, *los, n=7):
        t0, b = time.time(), []
        adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", *los)
        for _ in range(n):
            t = time.time() - t0
            b.append((t, adb("exec-out", "screencap", "-p", raw=True)))
            time.sleep(.15)
        ims = [Image.open(io.BytesIO(x)).convert("RGB") for _, x in b if x]
        ims = [im.resize((im.width // 4, im.height // 4), Image.LANCZOS) for im in ims]
        z = Image.new("RGB", (sum(im.width + 6 for im in ims), ims[0].height))
        for i, im in enumerate(ims):
            z.paste(im, (i * (im.width + 6), 0))
        print("FOLGE", name, "Sekunden nach dem Antippen:", ["%.1f" % t for t, _ in b])
        show(name, z)

    area("abos", 12)
    adb("shell", "am", "force-stop", PKG)
    time.sleep(3)
    folge("t1_neustart", n=9)
    time.sleep(25)
    r = next((x for x in api("/api/resolve?u=" + urllib.parse.quote("lbry://@RT")).get("items", []) if x.get("kind") == "channel"), None)
    if r:
        auf = ("--es", "bell", "video", "--es", "chan", r["claim_id"], "--es", "title", "RT")
        folge("t2_kanal", *auf)
        time.sleep(12)
        adb("shell", "input", "keyevent", "4")
        time.sleep(3)
        folge("t3_kanal_noch_einmal", *auf)
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
    for w in ("/api/discover?order=trend&days=30&lang=&tags=&kind=video&offset=%d", "/api/resolve?u=lbry%%3A%%2F%%2F%%40Bitcoin&x=%d"):
        for i in (0, 0, 12, 24):
            t = time.time()
            j = api(w % i)
            print("SUCHSERVER %5.2f s" % (time.time() - t), len(j.get("items", [])), "Einträge", w.split("?")[0], i, j.get("error", ""))
    crash()


def abos():
    """Ein Kanal wird abonniert, dann Abos, Menü, Listen und das Fenster „Tip“."""
    c = api("/api/discover?order=trend&days=30&lang=&tags=&kind=video&offset=0").get("items", [])
    c = next((x for x in c if x.get("channel_id")), None)
    if c:
        print("ABO", str(api("/api/subs/add?id=%s&name=%s&auto=0&announce=0&backfill=0" % (c["channel_id"], urllib.parse.quote("@" + c["url"].split("@")[-1].split("#")[0].split("/")[0])), ""))[:200])
        print("LISTE", str(api("/api/lists/add?id=later&claim=%s&name=%s&title=%s&author=x&thumb=%s" % (c["claim_id"], urllib.parse.quote(c["name"]), urllib.parse.quote(c.get("title") or c["name"]), urllib.parse.quote(c.get("thumbnail") or "")), ""))[:200])
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "area", "subs")
    time.sleep(12)
    shot("q1_abos")
    print("ABOS", [n[0] for n in nodes() if n[0]][:24])
    tap(1003, 672)
    time.sleep(2)
    shot("q2_menue")
    print("  MENUE", [n[0] for n in nodes() if n[0]][-12:])
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "area", "lists")
    time.sleep(4)
    shot("q3_listen")
    p = find("Watch later")
    if p:
        tap(*p)
        time.sleep(3)
        shot("q4_liste")
        print("  LISTE", [n[0] for n in nodes() if n[0]][-10:])
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)
    crash()


def feed():
    """Feed: ausgeschaltet mit Karten aus der Blockchain, Video in der Karte, dann eingeschaltet mit Handel und Welt."""
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "area", "feed")
    time.sleep(18)
    shot("t1_feed_aus")
    print("FEED AUS", [n[0][:60] for n in nodes() if n[0]][:26])
    adb("shell", "input", "swipe", "540", "1900", "540", "700", "400")
    time.sleep(4)
    shot("t2_karten")
    g = [n for n in nodes() if re.fullmatch(r"(\d+:)?\d+:\d\d", n[0]) and 600 < n[2] < 1900]
    if g:
        tap(max(120, g[0][1] - 120), g[0][2] - 60)
        time.sleep(14)
        shot("t3_video_in_karte")
        print("  VIDEO IN KARTE", [n[0][:40] for n in nodes() if n[0]][:20])
    print("  EIN", str(api("/api/settings", '{"feed":"1"}'))[:80])
    time.sleep(12)
    for a, b in (("Following", "t4_folge"), ("Trading", "t5_handel"), ("World", "t6_welt"), ("Saved", "t7_gespeichert"), ("Discover", "t8_entdecken")):
        p = find(a)
        if not p:
            adb("shell", "input", "swipe", "540", "700", "540", "1900", "200")
            time.sleep(1)
            p = find(a)
        if p:
            tap(*p)
            time.sleep(7)
            shot(b)
            print("  ", a, [n[0][:50] for n in nodes() if n[0]][6:24])
    p = find("Discussion")
    if p:
        tap(*p)
        time.sleep(7)
        shot("t9_diskussion")
        adb("shell", "input", "keyevent", "4")
        time.sleep(1)
    mem("feed")
    crash()


def studio():
    names = lambda: [f["name"] for f in api("/api/upload").get("files", [])]
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "area", "studio")
    time.sleep(5)
    shot("s1_studio")
    press("Edit", 6)
    shot("s2_offen")
    a = roll("Start here")
    if a:
        tap(540, a[1] - 124)  # Mitte der Zeitleiste
        time.sleep(2)
        press("Split here", 2)
        shot("s3_geteilt")
    old = names()
    print("STUDIO schnell")
    press("Create video", 1)
    result(old, 60)
    if not os.environ.get("ALLES"):
        return
    # Genau: Filter, Rahmen, Text, Blende, kleinere Größe
    press("Exact", 1.5, up=False)
    g = roll("Same as original")
    if g:
        adb("shell", "input", "swipe", "950", str(g[1]), "250", str(g[1]), "300")
        time.sleep(1.5)
        press("At most 480p", 1)
    press("Even out the volume", 1)
    press("Filters, frames, text and logo", 4)
    shot("s4_filter")
    press("Vivid", 1)
    press("Double", 1)
    p = roll("Show text")
    if p:
        tap(p[0] + 200, p[1] - 135)
        time.sleep(2)
        adb("shell", "input", "text", "Hallo%sLBRY")
        time.sleep(1)
        adb("shell", "input", "keyevent", "4")
        time.sleep(2)
    press("Glow", 1)
    shot("s5_text")
    if roll("Preview of the current picture", up=False):
        time.sleep(2)
        shot("s6_vorschau")
    press("Subtitles", 2, n=14)
    p = roll("Insert at this point")
    if p:
        tap(p[0], p[1] - 140)
        time.sleep(1.5)
        adb("shell", "input", "text", "Untertitel%seins")
        time.sleep(1)
        adb("shell", "input", "keyevent", "4")
        time.sleep(1.5)
        press("Insert at this point", 2)
        shot("s7_untertitel")
        if roll("Preview of the current picture", up=False, n=14):
            time.sleep(2)
            shot("s7b_vorschau")
    press("Short in and out \\(0\\.5 s\\)", 1)
    old = names()
    print("STUDIO genau")
    press("Create video", 6)
    shot("s8_rechnet")
    mem("studio")
    n = result(old, 420)
    if n:
        for i, t in enumerate((.15, 5, 21, 39.7)):
            frame(f"t{i}_ergebnis", t)
        time.sleep(3)
        shot("s9_fertig")
        press("Prepare for publishing", 30)
        shot("s10_veroeffentlichen")
        # Den Prozess der Webansicht beenden, wie es Android bei knappem Speicher tut: Die App muss weiterlaufen
        pid = adb("shell", "pidof", PKG).strip()
        w = [z.split() for z in adb("shell", "ps", "-A", "-o", "PID,NAME").splitlines() if "sandboxed" in z]
        print("WEBPROZESS beenden", w)
        for z in w:
            adb("shell", "kill", "-9", z[0])
        time.sleep(12)
        print("   App läuft weiter:", pid == adb("shell", "pidof", PKG).strip() and bool(pid))
        shot("s10b_nach_ende")
        adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "area", "studio")
        time.sleep(4)
        shot("s11_wieder_da")
    # Bildschirmaufnahme
    adb("shell", "pm", "grant", PKG, "android.permission.RECORD_AUDIO")
    print("BILDSCHIRMAUFNAHME")
    press("Record screen", 2, n=14, up=False)
    shot("r1_aufnehmen")
    old = names()
    press("Start recording", 4)
    shot("r2_freigabe")
    b = [z for z in nodes() if re.fullmatch(r"(?i)start( now| recording)?|jetzt starten|starten", z[0])]
    print("   Freigabe", b, [z[0] for z in nodes() if z[0]][:12])
    if b:
        tap(*b[-1][1:])
        time.sleep(9)
        shot("r3_laeuft")
        press("Stop recording", 5, up=False)
        result(old, 25)
        frame("t9_aufnahme", 3)
        shot("r4_danach")
    print(adb("logcat", "-d", "-v", "time", "Transformer:I", "ExportException:V", "AndroidRuntime:E", "MediaRecorder:V", "MPEG4Writer:W", "*:S")[-2500:])
    crash()


# Der Emulator ist langsam: Meldungen "… isn't responding" des Testsystems ausblenden und ihm erst Ruhe geben
adb("shell", "settings", "put", "global", "hide_error_dialogs", "1")
time.sleep(45)
print(adb("shell", "wm", "size"), adb("shell", "wm", "density"))
print(adb("root"))
time.sleep(4)
adb("wait-for-device")
adb("shell", "cmd", "uimode", "night", "yes")
print(adb("install", "-r", sys.argv[1], t=180))
adb("shell", "pm", "grant", PKG, "android.permission.POST_NOTIFICATIONS")
adb("logcat", "-c")
print(adb("shell", "am", "start", "-W", "-n", PKG + "/org.lbrynode.droid.MainActivity"))
time.sleep(5)
nodes()
shot("a_start5s")
front("Start")
time.sleep(35)
shot("b_start40s")
mem("start")
print("TEXTE", [n[0] for n in nodes() if n[0]][:40])
adb("forward", "tcp:" + PORT, "tcp:" + PORT)
for w in ("/api/status", "/api/wallet/state", "/"):
    try:
        print("OHNE SCHLÜSSEL", w, urllib.request.urlopen(f"http://127.0.0.1:{PORT}{w}", timeout=20).status, "!!! OFFEN")
    except Exception as e:
        print("OHNE SCHLÜSSEL", w, e)
print("MIT SCHLÜSSEL", str(api("/api/status"))[:160], flush=True)
# Die eine Frage beim ersten Start. Hier heißt die Antwort Nein: Der Prüflauf soll im echten Netz nichts anbieten
print("FRAGE steht da:", bool(find("Share what you watch, too\\?")), frage())
press("No, just watch", 4)
shot("b2_frage_weg")
print("  nach Nein weg:", not find("Share what you watch, too\\?"), frage(), flush=True)
if NUR:
    # Kurzer Lauf, solange an einem Teil gebaut wird
    adb("root")
    time.sleep(3)
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    for k in NUR.split():
        globals()[k]()
    ended()
    crash()
    sys.exit(0)
adb("shell", "input", "swipe", "540", "1900", "540", "700", "500")
time.sleep(4)
front("Wischen")
shot("c_gescrollt")
# Eine Längenangabe, deren Bild ganz sichtbar ist (nicht unter dem Kopf der Seite), möglichst ein kurzes Video
l = [n for n in nodes() if re.fullmatch(r"\d+:\d\d(:\d\d)?", n[0]) and 800 < n[2] < 2100]
l.sort(key=lambda n: (n[0].count(":"), int(n[0].split(":")[0])))
d = l[0][1:] if l else None
print("Video", l)
if d:
    tap(d[0] + 250, d[1] - 150)
    time.sleep(6)
    shot("d_player6s")
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    for i in range(3):
        time.sleep(8)
        st = api("/api/streams")
        l = st if isinstance(st, list) else st.get("streams") or st.get("items") or []
        ls = [n[0] for n in nodes() if n[0].startswith("Start:") or "playing" in n[0] or "läuft" in n[0].lower()]
        print(f"VIDEO {i * 8 + 14}s", [{k: v for k, v in z.items() if k in ("title", "have", "total", "complete", "blobs", "size", "need", "count")} for z in l][:3] or json.dumps(st)[:300], "Anzeige", ls)
        if any("läuft" in z or "playing" in z for z in ls):
            break
    print("BLOBS", json.dumps(api("/api/blobs"))[:900])
    for e in ("/api/status", "/api/stats", "/api/traffic"):
        j = json.dumps(api(e))
        i = j.find('"jobs"')
        if i >= 0:
            print("AUFTRÄGE", e, j[i:i + 500])
            break
    adb("root")
    time.sleep(3)
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    print("PLATZ", adb("shell", "df", "-h", "/data").strip().splitlines()[-1:])
    print("NODELOG\n" + "\n".join(z for z in adb("shell", "cat", f"/data/data/{PKG}/files/node/node.log").splitlines() if "s_gl" not in z)[-3500:])
    print("GERADE", adb("shell", "nc", "-w", "4", "-z", "51.210.0.109", "5567", "&&", "echo", "offen", "||", "echo", "zu").strip())
    print("EXO", "\n".join(z[:260] for z in adb("logcat", "-d").splitlines() if re.search(r"ExoPlayer|MediaCodec.*rror|HttpDataSource", z))[-2500:])
    shot("e_player36s")
    mem("video")
    n = find("Nächste|Next")
    if n:
        tap(*n)
        time.sleep(3)
        shot("f_naechste")
    adb("shell", "input", "keyevent", "4")
    time.sleep(3)
    front("Zurück")
    shot("g_mini")
    print("TEXTE", [n[0] for n in nodes() if n[0]][:14])
# Player mit einem eigenen Video prüfen, unabhängig davon, ob dieser Rechner die Blob-Server des LBRY-Netzes erreicht
for h in ("51.210.0.109", "51.81.57.64"):
    r = subprocess.run(["nc", "-vz", "-w", "6", h, "5567"], capture_output=True, text=True)
    print("BLOBSERVER von diesem Rechner aus", h, (r.stderr or r.stdout).strip()[-120:])
try:
    b = open("out/test.mp4", "rb").read()
    r = bitte("/api/upload/put?name=test.mp4", b)
    print("EIGENES VIDEO", urllib.request.urlopen(r, timeout=60).read()[:200])
    print("  vorbereiten", json.dumps(api("/api/upload/prepare?name=test.mp4", ""))[:200])
    sd = None
    for _ in range(20):
        time.sleep(3)
        st = api("/api/streams")
        if isinstance(st, list) and st:
            sd = st[0].get("sd")
            break
    print("  Kennung", sd)
    if sd:
        adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "sd", sd, "--es", "title", "Testvideo")
        time.sleep(9)
        print("  Anzeige", [n[0] for n in nodes() if "Start:" in n[0] or "Läuft" in n[0]])
        shot("e2_eigenes")
        mem("eigenes_video")
        tap(540, 560)
        time.sleep(1)
        shot("e3_bedienung")
        print("  EXO", "\n".join(z[:220] for z in adb("logcat", "-d").splitlines() if re.search(r"ExoPlayer|PlaybackException", z))[-900:])
        # Großer Player, anderer Bereich, zurück: Er ist wieder groß. Selbst verkleinert bleibt er klein
        gross, klein = (lambda: bool(find("💬.*"))), (lambda: bool(find("▶|❚❚")) and not find("💬.*"))
        g = [gross()]
        area("settings", 4)
        g.append(klein())
        area("node", 4)
        g.append(klein())
        area("abos", 4)
        g.append(gross())
        shot("e5_wieder_gross")
        adb("shell", "input", "keyevent", "4")
        time.sleep(2)
        front("Zurück aus dem Player")
        shot("g3_mini_laeuft")
        g.append(klein())
        area("settings", 4)
        area("abos", 4)
        g.append(klein())
        print("PLAYER KOMMT WIEDER (erwartet sechsmal True)", g)
    # Ein Logo hinterlegen, so als hätte es jemand ausgewählt, und die App neu starten
    im = Image.new("RGBA", (300, 120), (0, 0, 0, 0))
    ImageDraw.Draw(im).rounded_rectangle((0, 0, 299, 119), 40, fill=(255, 140, 0, 255))
    im.save("out/logo.png")
    adb("root")
    time.sleep(3)
    adb("forward", "tcp:" + PORT, "tcp:" + PORT)
    d = f"/data/data/{PKG}/files"
    adb("shell", "am", "force-stop", PKG)
    adb("push", "out/logo.png", d + "/studio_logo.png")
    adb("shell", f"chown $(stat -c %u:%g {d}) {d}/studio_logo.png; restorecon {d}/studio_logo.png")
    adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
    time.sleep(12)
    # Bild-in-Bild: Video läuft, dann Home. Ohne Animationen bleibt Android dabei hängen, deshalb kurz einschalten
    if sd and "bild" in MEINE:
        art = ("window_animation_scale", "transition_animation_scale", "animator_duration_scale")
        for k in art:
            adb("shell", "settings", "put", "global", k, "1")
        adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "sd", sd, "--es", "title", "Testvideo")
        time.sleep(9)
        adb("shell", "input", "keyevent", "3")
        time.sleep(9)
        shot("e4_bild_in_bild")
        adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
        time.sleep(9)
        shot("e5_zurueck")
        for k in art:
            adb("shell", "settings", "put", "global", k, "0")
        adb("shell", "am", "force-stop", PKG)
        time.sleep(2)
        adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
        time.sleep(10)
    if "start" in MEINE:
        starts()
    if "tempo" in MEINE:
        tempo()
    if "wallet" in MEINE:
        wallet()
    if "creator" in MEINE:
        creator()
    if "handel" in MEINE:
        handel()
    if "system" in MEINE:
        system()
    if "bereiche" in MEINE:
        bereiche()
    if "studio" in MEINE:
        studio()
    for k in ("software", "artikel", "live", "ecke", "passwort", "konten", "zeichen", "melden", "laden", "sichern", "kanal", "klassisch"):
        if k in MEINE:
            globals()[k]()
    adb("shell", "input", "keyevent", "4")
    time.sleep(2)
    front("Studio verlassen")
    adb("shell", "input", "tap", "15", "1100")  # Griff am linken Rand
    time.sleep(2)
    shot("g4_seitenleiste")
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)
except Exception as e:
    print("EIGENES VIDEO Fehler", e)
for _ in range(5):
    adb("shell", "input", "swipe", "540", "700", "540", "1900", "250")
time.sleep(1)
g = find("Beliebt|Popular")
if g:
    tap(879, g[1] + 124)  # Zahnrad in der Suchleiste, links neben dem Pfeil
    time.sleep(2)
    shot("g2_filter")
    adb("shell", "input", "keyevent", "4")
    time.sleep(1)
f = find("Feed")
if f:
    tap(*f)
    time.sleep(8)
    shot("i_feed")
    b = find("Start")
    tap(*(b or (108, 2250)))
    time.sleep(5)
    shot("j_zurueck")
    mem("nach_feed")
adb("shell", "am", "force-stop", PKG)
adb("shell", "cmd", "uimode", "night", "no")
# Deutsch einstellen (sonst Englisch): dieselbe Einstellung, die sonst die Einstellungen setzen
f = f"/data/data/{PKG}/shared_prefs/app.xml"
adb("shell", f"sed -i '/name=\"lang\"/d; s#<map>#<map><string name=\"lang\">de</string>#' {f}")
adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity")
time.sleep(25)
shot("k_hell")
adb("shell", "am", "start", "-n", PKG + "/org.lbrynode.droid.MainActivity", "--es", "area", "studio")
time.sleep(5)
shot("k2_studio_de")
for k in ("node", "settings", "netz"):
    area(k, 7)
    shot("k3_" + k + "_de")
ended()
crash()
if "kdf" in MEINE:
    kdf()
    crash()
