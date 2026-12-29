#!/usr/bin/env python3
"""Misst, wie schnell die festen Blob-Server liefern und wovon das abhängt: Wartezeit je Stück, Zahl der Verbindungen, Vorausbestellen.
Gefragt wird wie in src/net/network.rs (siehe .github/workflows/direkt.yml, Eingabe „laden“). Je Stufe höchstens 4 Sekunden und 120 MB,
gespeichert wird nichts.  laden-messen.py [Server … | vergleich]"""
import json, re, socket, statistics, sys, threading, time

SERVER = sys.argv[1:] or ["51.210.0.109:5567", "51.81.57.64:5567"]
HUBS = ["a-hub1.odysee.com:50001", "hub.lbry.grin.io:50001"]
DAUER, MENGE = 4.0, 120 << 20


def hub(a, fragen):
    """Stellt einem Wallet-Server mehrere Fragen nacheinander."""
    h, p = a.rsplit(":", 1)
    s = socket.create_connection((h, int(p)), 10)
    s.settimeout(30)
    f, out = s.makefile("rb"), []
    for n, (m, q) in enumerate([("server.version", ["0.107.0", "0.107.0"])] + fragen):
        s.sendall(json.dumps({"jsonrpc": "2.0", "id": n, "method": m, "params": q}).encode() + b"\n")
        while True:
            j = json.loads(f.readline())
            if j.get("id") == n:
                break
        out.append(j.get("result"))
    s.close()
    return out[1:]


def videos(suche):
    """SD-Hashes zu einer Suche. Sie stehen im Eintrag auf der Blockchain als Feld 6 (48 Byte) der Quelle."""
    import base64

    for a in HUBS:
        try:
            (r,) = hub(a, [("blockchain.claimtrie.search", dict(claim_type="stream", stream_types=["video"], has_source=True, limit=20, offset=0, **suche))])
            ids = [m[::-1].hex() for m in dict.fromkeys(re.findall(rb"\x0a[\x01-\xff]{1,2}\x0a\x20(.{32})", base64.b64decode(r), re.S))]
            t = hub(a, [("blockchain.transaction.get", [i]) for i in ids[:20]])
            sds = [m.hex() for x in t for m in re.findall(rb"\x32\x30(.{48})", bytes.fromhex(x), re.S)]
            if sds:
                return list(dict.fromkeys(sds))
        except Exception as e:
            print(" ", a, repr(e)[:160])
    return []


class Leitung:
    def __init__(self, a):
        h, p = a.rsplit(":", 1)
        t = time.perf_counter()
        self.s = socket.create_connection((h, int(p)), 6)
        self.auf, self.rest = time.perf_counter() - t, b""
        self.s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
        self.s.settimeout(12)
        self.buf = bytearray(1 << 18)

    def bestelle(self, h):
        self.s.sendall(json.dumps({"requested_blobs": [h], "lbrycrd_address": True, "blob_data_payment_rate": 0.0, "requested_blob": h}).encode())

    def nimm(self, dazu=lambda n: None, behalten=False):
        """Eine Antwort: (Sekunden bis zum Kopf, Länge, Inhalt oder None). Länge 0: Der Server hat das Stück nicht."""
        t, b = time.perf_counter(), self.rest
        while True:
            try:
                j, i = json.JSONDecoder().raw_decode(b[:4096].decode("latin-1"))
                break
            except ValueError:
                n = self.s.recv(65536)
                if not n:
                    raise ConnectionError("Verbindung zu")
                b += n
        t, self.kopf = time.perf_counter() - t, json.dumps(j)[:300]
        n = (j.get("incoming_blob") or {}).get("length") or 0
        da, self.rest = b[i : i + n], b[i + n :]
        dazu(len(da))
        teile, fehlt = [da], n - len(da)
        while fehlt:
            k = self.s.recv_into(self.buf, min(fehlt, len(self.buf)))
            if not k:
                raise ConnectionError("Verbindung zu")
            fehlt -= k
            dazu(k)
            if behalten:
                teile.append(bytes(self.buf[:k]))
        return t, n, b"".join(teile) if behalten else None


def stuecke(server, sds):
    """Die Stücke (Hashes) zu mehreren Videos, je Video der Reihe nach."""
    out = []
    try:
        l = Leitung(server)
        for i, h in enumerate(sds):
            l.bestelle(h)
            _, n, b = l.nimm(behalten=True)
            if not n and not i:
                print("  Antwort auf das erste Video:", l.kopf)
            if n:
                out.append([x["blob_hash"] for x in json.loads(b)["blobs"] if x.get("length")])
    except Exception as e:
        print("  Beschreibungen:", repr(e)[:120])
    return out


def wartezeit(server, hashes):
    l, z, tempo = Leitung(server), [], []
    for h in hashes:
        t = time.perf_counter()
        l.bestelle(h)
        k, n, _ = l.nimm()
        if n:
            z.append(k * 1000)
            tempo.append(n * 8 / 1e6 / max(time.perf_counter() - t - k, 1e-6))
    return l.auf * 1000, z, tempo


def stufe(servers, vorrat, hashes):
    """Lädt mit einer Verbindung je Eintrag in `servers`, jede hält `vorrat` Bestellungen offen. Zurück: Mbit/s ab der zweiten Sekunde."""
    lock, reihe, summe, ende = threading.Lock(), list(reversed(hashes)), [0], threading.Event()

    def dazu(n):
        with lock:
            summe[0] += n
        if ende.is_set():
            raise TimeoutError

    def lauf(a):
        try:
            l, offen = Leitung(a), 0
            while not ende.is_set():
                while offen < vorrat:
                    with lock:
                        if not reihe:
                            break
                        h = reihe.pop()
                    l.bestelle(h)
                    offen += 1
                if not offen:
                    return
                l.nimm(dazu)
                offen -= 1
        except (OSError, TimeoutError):
            pass

    t0, fs = time.perf_counter(), [threading.Thread(target=lauf, args=(a,), daemon=True) for a in servers]
    for f in fs:
        f.start()
    kurve = []
    while time.perf_counter() - t0 < DAUER and summe[0] < MENGE and any(f.is_alive() for f in fs):
        time.sleep(0.05)
        kurve.append((time.perf_counter() - t0, summe[0]))
    ende.set()
    for f in fs:
        f.join(3)
    spaet = [x for x in kurve if x[0] >= 1.0]
    a, b = (spaet[0], spaet[-1]) if len(spaet) > 10 else ((0, 0), kurve[-1])
    return (b[1] - a[1]) * 8 / 1e6 / (b[0] - a[0]), kurve[-1]


def main():
    jahr = 365 * 86400
    jetzt = int(time.time())
    gruppen = [
        ("beliebt", videos(dict(order_by=["trending_group", "trending_mixed"], release_time=f"<{jetzt}"))),
        ("alt", videos(dict(order_by=["release_time"], release_time=f"<{jetzt - 4 * jahr}"))),
    ]
    for name, sds in gruppen:
        print(f"{name}: {len(sds)} Videos")
    for server in SERVER:
        print(f"\n== {server}")
        try:
            vorrat = {n: stuecke(server, s) for n, s in gruppen}
        except OSError as e:
            print("  nicht erreichbar", e)
            continue
        for n, v in vorrat.items():
            probe = [h for x in v for h in x[:3]][:24]
            if not probe:
                print(f"  {n}: der Server hat keines")
                continue
            auf, z, tempo = wartezeit(server, probe)
            z.sort()
            print(f"  {n:8} {len(v)} Videos hier, Verbindung {auf:.0f} ms, bis zum ersten Byte je Stück: Mitte {statistics.median(z):.0f} ms, jedes zehnte über {z[int(len(z) * .9)]:.0f} ms, längste {z[-1]:.0f} ms; eine Leitung dann {statistics.median(tempo):.0f} Mbit/s")
        for n, v in vorrat.items():
            rest = [h for x in v for h in x[3:]]
            for k, voraus in [(1, 1), (1, 2), (2, 1), (4, 1), (4, 2), (8, 1), (8, 2), (16, 1)]:
                bedarf = 80
                if len(rest) < k * 2:
                    break
                teil, rest = rest[:bedarf], rest[bedarf:]
                m, (t, b) = stufe([server] * k, voraus, teil)
                print(f"  {n:8} {k:2} Verbindungen{', eins voraus' if voraus > 1 else '             '} {m:6.0f} Mbit/s   ({b / 1e6:.0f} MB in {t:.1f} s)", flush=True)
    print("\n== beide Server zusammen")
    v = [h for x in stuecke(SERVER[0], gruppen[0][1][::-1]) for h in reversed(x)]
    for k, voraus in [(2, 1), (4, 1), (4, 2), (8, 2)]:
        teil, v = v[:80], v[80:]
        if len(teil) < 2 * k:
            break
        m, (t, b) = stufe((SERVER * 16)[: 2 * k], voraus, teil)
        print(f"  je {k} Verbindungen{', eins voraus' if voraus > 1 else '             '} {m:6.0f} Mbit/s   ({b / 1e6:.0f} MB in {t:.1f} s)", flush=True)


def lader(je, hashes, neu=False, sd=None):
    """Lädt alle Stücke von beiden Servern, `je` Verbindungen pro Server, nach denselben Regeln wie `fetch_stream` in src/net/network.rs:
    Wer nichts mehr zu bestellen hat, holt ein Stück zusätzlich, das schon 6 s unterwegs ist. Wer 8 s nichts hört, gibt sein Stück zurück.
    Fertig ist der Auftrag, wenn alle Verbindungen fertig sind. `neu`: zusätzlich geholt wird, was doppelt so lange braucht wie üblich
    (mindestens 0,5 s), und fertig ist er mit dem letzten Stück. Zurück: Sekunden, bis 90 % da sind, bis zum Ende, MB."""
    lock, reihe, da, unterwegs, dauer = threading.Lock(), list(reversed(hashes)), {}, {}, []
    t0, menge, leitungen = time.perf_counter(), [0], []

    def waehle(wer):
        with lock:
            if reihe:
                h = reihe.pop()
                unterwegs[h] = [time.perf_counter(), [wer]]
                return h
            grenze = max(0.5, 2 * statistics.median(dauer)) if neu and dauer else 6.0
            for h, x in unterwegs.items():
                if h not in da and len(x[1]) < 3 and time.perf_counter() - x[0] >= grenze and not (neu and wer in x[1]):
                    x[0] = time.perf_counter()
                    x[1].append(wer)
                    return h
            return None

    def lauf(a):
        h = None
        try:
            l = Leitung(a)
            l.s.settimeout(8)
            leitungen.append(l.s)
            while len(da) < len(hashes):
                h = waehle(a)
                if h is None:
                    time.sleep(0.05 if neu else 0.25)
                    continue
                t = time.perf_counter()
                l.bestelle(h)
                n = l.nimm()[1]
                with lock:
                    if n:
                        da.setdefault(h, time.perf_counter() - t0)
                        dauer.append(time.perf_counter() - t)
                        menge[0] += n
                    elif h not in da:
                        reihe.append(h)
        except (OSError, TimeoutError, ValueError):
            with lock:
                if h and h not in da:
                    reihe.append(h)

    if sd:  # erst die Beschreibung, von beiden um die Wette
        fs = [threading.Thread(target=lambda a=a: stuecke(a, [sd]), daemon=True) for a in SERVER]
        for f in fs:
            f.start()
        while all(f.is_alive() for f in fs):
            time.sleep(0.005)
    fs = [threading.Thread(target=lauf, args=(a,), daemon=True) for a in SERVER * je]
    for f in fs:
        f.start()
    while time.perf_counter() - t0 < 40 and any(f.is_alive() for f in fs) and not (neu and len(da) == len(hashes)):
        time.sleep(0.01)
    ende = time.perf_counter() - t0
    for c in leitungen:
        c.close()
    z = sorted(da.values())
    return z[int(len(z) * .9) - 1] if len(z) > 9 else ende, ende, menge[0] / 1e6, len(z)


def vergleich(runden=5, je=32):
    """Reihum und jedes Mal mit Stücken, die in diesem Lauf noch niemand geholt hat: sonst antwortet der Zwischenspeicher der Server."""
    jahr, jetzt = 365 * 86400, int(time.time())
    art = [("heute (je Server 2)", lambda t: lader(2, t)), ("je Server 4", lambda t: lader(4, t)), ("je Server 2, neues Ende", lambda t: lader(2, t, True)),
           ("je Server 4, neues Ende", lambda t: lader(4, t, True)), ("je Server 8, neues Ende", lambda t: lader(8, t, True))]
    for name, spannen in (("neue Videos", [k * .02 for k in range(8)]), ("alte Videos", [3 + k * .15 for k in range(8)])):
        v = []
        for a in spannen:
            b = a + (.02 if a < 1 else .15)
            sds = videos(dict(order_by=["effective_amount"], release_time=[f">{int(jetzt - b * jahr)}", f"<{int(jetzt - a * jahr)}"]))
            v += [(sd, x) for sd in sds for x in stuecke(SERVER[1], [sd]) if len(x) > 7]
        kurz, lang = v[: 6 * runden], v[6 * runden :]
        h = [y for _, x in lang for y in x[:16]]  # höchstens 16 je Video, damit in jedem Durchgang mehrere vorkommen
        print(f"\n== {name}: {len(v)} Videos, je Durchgang {je} Stücke (64 MB) von beiden Servern")
        erg = {}
        for r in range(runden):
            for k in range(len(art)):
                n, f = art[(k + r) % len(art)]
                teil, h = h[:je], h[je:]
                if len(teil) == je:
                    erg.setdefault(n, []).append(f(teil))
        for n, _ in art:
            if n in erg:
                m = lambda i: statistics.median(x[i] for x in erg[n])
                print(f"  {n:26} fertig nach {m(1):5.1f} s, 90 % nach {m(0):5.1f} s, {64 * 8.39 / m(1):4.0f} Mbit/s   einzeln: {' '.join('%.1f' % x[1] for x in erg[n])}   geladen {m(2):.0f} MB, da {min(x[3] for x in erg[n])} von {je}", flush=True)
        # Ein Kanal: drei Videos zu je höchstens 8 Stücken, eins nach dem anderen oder aus einer gemeinsamen Schlange
        erg = {}
        for r in range(runden):
            for k in range(2):
                drei, kurz = kurz[:3], kurz[3:]
                if len(drei) < 3:
                    continue
                art2 = (k + r) % 2
                if art2:
                    t = sum(lader(2, x[:8], sd=sd)[1] for sd, x in drei)
                else:
                    t = lader(4, [y for _, x in drei for y in x[:8]], True, sd=drei[0][0])[1]
                erg.setdefault(art2, []).append(t)
        for k, n in ((1, "Kanal heute, nacheinander"), (0, "Kanal, je Server 4, gemeinsam")):
            if k in erg:
                print(f"  {n:30} 3 Videos, 48 MB: {statistics.median(erg[k]):5.1f} s   einzeln: {' '.join('%.1f' % x for x in erg[k])}", flush=True)


if sys.argv[1:] == ["vergleich"]:
    SERVER = ["51.210.0.109:5567", "51.81.57.64:5567"]
    vergleich()
else:
    main()
