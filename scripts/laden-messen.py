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


def ganz(servers, vorrat, hashes):
    """Lädt alle Stücke. Zurück: Sekunden, bis 90 % da sind, bis alles da ist, und die Menge in MB."""
    lock, reihe, zeiten, menge = threading.Lock(), list(reversed(hashes)), [], [0]
    t0 = time.perf_counter()

    def lauf(a):
        offen = []
        try:
            l = Leitung(a)
            while True:
                while len(offen) < vorrat:
                    with lock:
                        if not reihe:
                            break
                        h = reihe.pop()
                    l.bestelle(h)
                    offen.append(h)
                if not offen:
                    return
                n = l.nimm()[1]
                offen.pop(0)
                with lock:
                    if n:
                        zeiten.append(time.perf_counter() - t0)
                        menge[0] += n
        except (OSError, TimeoutError):
            with lock:
                reihe.extend(offen)

    fs = [threading.Thread(target=lauf, args=(a,), daemon=True) for a in servers]
    for f in fs:
        f.start()
    for f in fs:
        f.join(60)
    z = sorted(zeiten)
    return (z[int(len(z) * .9) - 1], z[-1], menge[0] / 1e6) if len(z) > 9 else (0, 0, 0)


def vergleich(runden=5, je=32):
    """Heute gegen andere Zahlen von Verbindungen, reihum und jedes Mal mit Stücken, die in diesem Lauf noch niemand geholt hat."""
    jahr, jetzt = 365 * 86400, int(time.time())
    art = [("wie heute: je Server 2", 2, 1), ("je Server 4", 4, 1), ("je Server 4, eins voraus", 4, 2), ("je Server 8", 8, 1), ("je Server 2, eins voraus", 2, 2)]
    for name, spannen in (("neue Videos", [(0, .02), (.02, .04), (.04, .06), (.06, .08), (.08, .1), (.1, .12)]), ("alte Videos", [(3 + k * .15, 3.15 + k * .15) for k in range(6)])):
        v = []
        for a, b in spannen:
            sds = videos(dict(order_by=["effective_amount"], release_time=[f">{int(jetzt - b * jahr)}", f"<{int(jetzt - a * jahr)}"]))
            v += [x for x in stuecke(SERVER[1], sds) if len(x) > 7]
        # Von jedem Video höchstens 16 Stücke, damit in jedem Durchgang mehrere vorkommen
        h = [y for x in v for y in x[:16]]
        print(f"\n== {name}: {len(v)} Videos, {len(h)} Stücke, je Durchgang {je} Stücke von beiden Servern")
        erg = {}
        for r in range(runden):
            for k in range(len(art)):
                n, c, voraus = art[(k + r) % len(art)]
                teil, h = h[:je], h[je:]
                if len(teil) == je:
                    erg.setdefault(n, []).append(ganz(SERVER * c, voraus, teil))
        for n, _, _ in art:
            e = [x for x in erg.get(n, []) if x[2]]
            if e:
                m = lambda i: statistics.median(x[i] for x in e)
                print(f"  {n:26} alles da nach {m(1):5.1f} s, 90 % nach {m(0):5.1f} s, {statistics.median(x[2] * 8 / x[1] for x in e):4.0f} Mbit/s   einzeln: {' '.join('%.1f' % x[1] for x in e)}", flush=True)


if sys.argv[1:] == ["vergleich"]:
    SERVER = ["51.210.0.109:5567", "51.81.57.64:5567"]
    vergleich()
else:
    main()
