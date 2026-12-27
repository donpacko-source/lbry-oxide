#!/usr/bin/env python3
"""Der direkte Weg im echten Netz (siehe .github/workflows/direkt.yml): Zwei Rechner ohne offenen Port bieten je ein erfundenes Video an, ein
dritter kennt nur dessen Kennung, findet sie über das LBRY-DHT und lädt direkt bei ihnen, ohne Brücke.

  direkt-pruefen.py <Programm> seeder|schauen|holen <Kennwort> [Minuten] [Zahl der Ladenden]

seeder: Rolle Seeder. schauen: ohne Rolle, gibt weiter, was geschaut wurde. Mit LBRY_TEST_NET=1 liegen die Einträge an eigenen Stellen: Echte
Nodes sehen sie nicht, und der Lauf sieht keine echten. Adressen kommen nicht ins Protokoll. DIREKT_VORLAGE: ein Ordner, dessen Dateien vorher
in den Datenordner sollen (dht_seeds.txt für ein nachgebautes Netz)."""
import hashlib, json, os, random, re, shutil, subprocess, sys, tempfile, time, urllib.request

PROG, ROLLE, WORT = os.path.abspath(sys.argv[1]), sys.argv[2], sys.argv[3]
ENDE = time.time() + 60 * float(sys.argv[4] if len(sys.argv) > 4 else 20)
LADENDE = int(sys.argv[5]) if len(sys.argv) > 5 else 1
STUECKE, GROSS = 20, 2_000_000
D = tempfile.mkdtemp(prefix="direkt-")
os.makedirs(D + "/blobs")
for f in os.listdir(os.environ["DIREKT_VORLAGE"]) if os.environ.get("DIREKT_VORLAGE") else ():
    shutil.copy(os.path.join(os.environ["DIREKT_VORLAGE"], f), D)
hexa = lambda s: s.encode().hex()
hash_ = lambda b: hashlib.sha384(b).hexdigest()


def video(rolle, legen):
    """Aus dem Kennwort entsteht auf jedem Rechner dasselbe Video. Wer es anbietet, legt die Stücke in seinen Ordner."""
    name, teile = f"{WORT}-{rolle}", []
    for i in range(STUECKE):
        b = random.Random(f"{name}-{i}").randbytes(GROSS)
        teile.append({"blob_num": i, "length": GROSS, "iv": "00" * 16, "blob_hash": hash_(b)})
        if legen:
            open(f"{D}/blobs/{teile[-1]['blob_hash']}", "wb").write(b)
    ende = {"blob_num": STUECKE, "length": 0, "iv": "00" * 16}
    j = json.dumps({"stream_name": hexa(name + ".mp4"), "blobs": teile + [ende], "stream_type": "lbryfile", "key": "00" * 16, "suggested_file_name": hexa(name + ".mp4"), "stream_hash": "0" * 96}).encode()
    if legen:
        open(f"{D}/blobs/{hash_(j)}", "wb").write(j)
    return hash_(j), [t["blob_hash"] for t in teile]


def api(p, d=None):
    try:
        r = urllib.request.Request("http://127.0.0.1:5580" + p, None if d is None else json.dumps(d).encode(), {"Origin": "http://127.0.0.1:5580"})
        return json.loads(urllib.request.urlopen(r, timeout=20).read())
    except Exception as e:
        return {"error": str(e)[:80]}


def log():
    return open(D + "/log.txt", encoding="utf-8", errors="replace").read()


def zeigen(muster, n=14):
    """Zeilen aus dem Protokoll des Nodes, ohne Adressen."""
    l = [re.sub(r"\[?(?:[0-9a-f]{0,4}:){3,}[0-9a-f]{0,4}\]?|\d+\.\d+\.\d+\.\d+", "<Adresse>", z)[:200] for z in log().splitlines() if re.search(muster, z)]
    print("\n".join("   " + z for z in l[-n:]), flush=True)


def warte(muster, sek):
    t = time.time()
    while time.time() - t < sek and time.time() < ENDE:
        m = re.search(muster, log())
        if m:
            return m.group(0), time.time() - t
        time.sleep(1)
    return None, sek


sets = {"seeder": {"offer_seed": "1", "seed_direct": "1"}, "schauen": {"share_watched": "1"}, "holen": {"share_watched": "0"}}[ROLLE]
open(D + "/node_settings.tsv", "w").write("".join(f"{k}\t{v}\n" for k, v in sets.items()))
eigene = video(ROLLE, True) if ROLLE != "holen" else None
env = dict(os.environ, LBRY_TEST_NET="1", LBRY_HUBS="127.0.0.1:1", LBRY_PRICE="off", LBRY_NO_BROWSER="1", LBRY_BRIDGE_HELLO_PORT="5998", RUST_LOG="info")
p = subprocess.Popen([PROG, "--data-dir", D, "--ui-port", "5580", "4444"], stdout=open(D + "/log.txt", "w"), stderr=subprocess.STDOUT, env=env, cwd=D)
gut = True
try:
    m, t = warte(r"dht: Liste aller Nodes: \d+", 240)
    print(ROLLE, sys.platform, "|", m, "%.0f s" % t, flush=True)
    if eigene:
        m, t = warte(r"mesh: \d+ von \d+ Videos eingetragen[^\n]*", 600)
        print("eingetragen:", m, "%.0f s" % t, flush=True)
        gut = bool(m)
        while time.time() < ENDE and p.poll() is None:
            n = len(re.findall(r"Blob gesendet: .*\(iroh\)", log()))
            if n >= LADENDE * STUECKE:  # die letzte Bestätigung geht verloren, wenn der andere danach sofort endet
                time.sleep(15)
                break
            time.sleep(5)
        print("abgegeben:", len(re.findall(r"Blob gesendet: .*\(iroh\)", log())), "Stücke, erwartet etwa", LADENDE * (STUECKE + 1))
    else:
        # Beide zugleich, damit der eine dem anderen keine Zeit nimmt
        V = {r: dict(sd=video(r, False)[0], teile=video(r, False)[1], erst=None, voll=None) for r in ("seeder", "schauen")}
        da = lambda v: sum(os.path.exists(f"{D}/blobs/{h}") for h in v["teile"])
        t0, frage = time.time(), 0
        while time.time() < ENDE and p.poll() is None and not all(v["voll"] for v in V.values()):
            if time.time() - frage > 45:
                frage = time.time()
                for v in V.values():
                    if not da(v):
                        api("/api/get/" + v["sd"], {})
            for v in V.values():
                n = da(v)
                v["erst"] = v["erst"] or (time.time() if n else None)
                v["voll"] = v["voll"] or (time.time() if n == STUECKE else None)
            time.sleep(.1)
        for r, v in V.items():
            if v["voll"]:
                print(f"ok     {r}: gefunden nach {v['erst'] - t0:.0f} s, dann {STUECKE * GROSS / 1e6:.0f} MB in {v['voll'] - v['erst']:.1f} s")
            else:
                gut = False
                print(f"FALSCH {r}: {da(v)} von {STUECKE} Stücken nach {time.time() - t0:.0f} s, Beschreibung da: {os.path.exists(f'{D}/blobs/' + v['sd'])}")
        sys.stdout.flush()
    zeigen(r"mesh")
finally:
    print("Programm lief bis zum Ende:", p.poll() is None)
    p.terminate()
sys.exit(0 if gut else 1)
