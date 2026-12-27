#!/usr/bin/env python3
"""Misst, wie schnell die Wallet-Server auf die Fragen der Startseite antworten (siehe .github/workflows/direkt.yml, Eingabe „suchserver“).
Gefragt wird genau wie in src/net/hub.rs, dazu Abwandlungen, um zu sehen, was die Zeit kostet.  suchserver-messen.py [Server …]"""
import base64, json, socket, sys, time

SERVER = sys.argv[1:] or ["a-hub1.odysee.com:50001", "hub.lbry.grin.io:50001"]


class Hub:
    def __init__(self, a):
        t = time.time()
        h, p = a.rsplit(":", 1)
        self.s = socket.create_connection((h, int(p)), 10)
        self.s.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
        self.s.settimeout(30)
        self.f, self.n = self.s.makefile("rb"), 0
        self.auf = time.time() - t
        self.frage("server.version", ["0.107.0", "0.107.0"])

    def frage(self, m, p):
        self.n += 1
        t = time.time()
        self.s.sendall(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": m, "params": p}).encode() + b"\n")
        while True:
            j = json.loads(self.f.readline())
            if j.get("id") == self.n:
                return time.time() - t, j


def felder(b):
    """Felder einer Protobuf-Nachricht: (Nummer, Wert), Wert ist eine Zahl oder Bytes."""
    i, o = 0, []

    def vint():
        nonlocal i
        v = s = 0
        while True:
            c = b[i]
            i += 1
            v |= (c & 127) << s
            s += 7
            if c < 128:
                return v

    while i < len(b):
        k = vint()
        if k & 7 == 2:
            n = vint()
            o.append((k >> 3, b[i:i + n]))
            i += n
        elif k & 7 == 0:
            o.append((k >> 3, vint()))
        else:
            i += {1: 8, 5: 4}[k & 7]
    return o


def eintraege(j):
    """Die Einträge einer Antwort („Outputs“) als „Transaktion:Ausgang“, dazu die genannte Gesamtzahl."""
    f = felder(base64.b64decode(j["result"]))
    ids = []
    for n, v in f:
        if n == 1:
            t = dict(felder(v))
            ids.append(t.get(1, b"")[::-1].hex() + ":" + str(t.get(2, 0)))
    return ids, next((v for n, v in f if n == 3), 0)


now = int(time.time())
WOCHE = now + 7 * 86400
BASIS = dict(claim_type="stream", stream_types=["video"], has_source=True, has_channel_signature=True, valid_channel_signature=True, limit_claims_per_channel=2, offset=0, limit=12)
TREND = dict(BASIS, order_by=["trending_group", "trending_mixed"])
ohne = lambda d, *k: {a: b for a, b in d.items() if a not in k}
x = iter(range(1, 10_000))
neu = lambda: 360 * next(x)  # der Server rundet Zeiten auf 6 Minuten: So ist jede Frage neu, und kein Zwischenspeicher antwortet
jahre = lambda n: [f">{now - n * 365 * 86400 + neu()}", f"<{WOCHE}"]
bis = lambda: f"<{WOCHE + neu()}"
FRAGEN = [
    ("Trends wie bisher", lambda: dict(TREND, release_time=bis())),
    ("Trends, sortiert wie der Index", lambda: dict(BASIS, order_by=["trending_score", "release_time"], release_time=bis())),
    ("Trends, trending_mixed + release_time", lambda: dict(BASIS, order_by=["trending_mixed", "release_time"], release_time=bis())),
    ("Trends, nur trending_score", lambda: dict(BASIS, order_by=["trending_score"], release_time=bis())),
    ("  wie Index, ohne „2 je Kanal“", lambda: dict(ohne(BASIS, "limit_claims_per_channel"), order_by=["trending_score", "release_time"], release_time=bis())),
    ("  wie Index, ohne has_source", lambda: dict(ohne(BASIS, "has_source"), order_by=["trending_score", "release_time"], release_time=bis())),
    ("  wie Index, ohne Signatur", lambda: dict(ohne(BASIS, "has_channel_signature", "valid_channel_signature"), order_by=["trending_score", "release_time"], release_time=bis())),
    ("  wie Index, ohne claim_type", lambda: dict(ohne(BASIS, "claim_type"), order_by=["trending_score", "release_time"], release_time=bis())),
    ("Trends, letzte 5 Jahre", lambda: dict(TREND, release_time=jahre(5))),
    ("Trends, letzte 2 Jahre", lambda: dict(TREND, release_time=jahre(2))),
    ("Trends, letztes Jahr", lambda: dict(TREND, release_time=jahre(1))),
    ("Trends, letzte 90 Tage", lambda: dict(TREND, release_time=jahre(.25))),
    ("Neu wie bisher", lambda: dict(BASIS, order_by=["release_time"], release_time=f"<{now - neu()}")),
    ("Neu, letzte 7 Tage", lambda: dict(BASIS, order_by=["release_time"], release_time=[f">{now - 7 * 86400 + neu()}", f"<{now}"])),
    ("Neu, letzte 30 Tage", lambda: dict(BASIS, order_by=["release_time"], release_time=[f">{now - 30 * 86400 + neu()}", f"<{now}"])),
    ("Beliebt, 30 Tage, wie bisher", lambda: dict(BASIS, order_by=["effective_amount"], release_time=[f">{now - 30 * 86400 + neu()}", f"<{WOCHE}"])),
    ("Beliebt, alle Zeit, wie bisher", lambda: dict(BASIS, order_by=["effective_amount"], release_time=bis())),
]
for a in SERVER:
    try:
        h = Hub(a)
        rtt = min(h.frage("server.ping", [])[0] for _ in range(3))
        print(f"\n{a}: Verbindung {h.auf * 1000:.0f} ms, eine Runde {rtt * 1000:.0f} ms")
        erste = {}
        for name, f in FRAGEN:
            z = []
            for _ in range(2):
                d = f()
                t, j = h.frage("blockchain.claimtrie.search", d)
                z.append(f"{t:5.2f} s" if isinstance(j.get("result"), str) else json.dumps(j.get("error"))[:80])
            # Dieselben ersten 60 Einträge wie die Frage, die der Node bisher stellt? Weitere Seiten beantwortet der Zwischenspeicher
            l = []
            for off in range(0, 60, 12):
                j = h.frage("blockchain.claimtrie.search", dict(d, offset=off))[1]
                l += eintraege(j)[0] if isinstance(j.get("result"), str) else []
            art = name.split(",")[0].split()[0] if not name.startswith(" ") else "Trends"
            erste.setdefault(art, l)
            gleich = len(set(l) & set(erste[art]))
            print(f"  {name:40s}", "  ".join(z), f"  {len(l)} Einträge, {gleich} wie bisher, Reihenfolge {'gleich' if l == erste[art] else 'anders'}", flush=True)
    except Exception as e:
        print(a, "Fehler", repr(e)[:200])
