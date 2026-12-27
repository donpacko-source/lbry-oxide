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


def zahlen(b):
    """Aus der Antwort (Protobuf „Outputs“): Zahl der Einträge und die genannte Gesamtzahl."""
    i, n, ges = 0, 0, 0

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
            i += vint()
            n += k >> 3 == 1
        elif k & 7 == 0:
            v = vint()
            ges = v if k >> 3 == 3 else ges
        else:
            break
    return n, ges


now = int(time.time())
WOCHE = now + 7 * 86400
BASIS = dict(claim_type="stream", stream_types=["video"], has_source=True, has_channel_signature=True, valid_channel_signature=True, limit_claims_per_channel=2, offset=0, limit=12)
TREND = dict(BASIS, order_by=["trending_group", "trending_mixed"])
ohne = lambda d, *k: {a: b for a, b in d.items() if a not in k}
x = iter(range(1, 10_000))  # macht jede Frage zu einer neuen, damit kein Zwischenspeicher des Servers antwortet
FRAGEN = [
    ("Trends wie bisher (jede Sekunde neu)", lambda: dict(TREND, release_time=f"<{WOCHE + next(x)}")),
    ("Trends wie bisher, noch einmal", lambda: dict(TREND, release_time=f"<{WOCHE + next(x)}")),
    ("Trends, feste Zeit", lambda: dict(TREND, release_time=f"<{WOCHE}")),
    ("  dieselbe Frage noch einmal", lambda: dict(TREND, release_time=f"<{WOCHE}")),
    ("  nächste Seite", lambda: dict(TREND, release_time=f"<{WOCHE}", offset=12)),
    ("  übernächste Seite", lambda: dict(TREND, release_time=f"<{WOCHE}", offset=24)),
    ("Trends ohne „2 je Kanal“", lambda: dict(ohne(TREND, "limit_claims_per_channel"), release_time=f"<{WOCHE + next(x)}")),
    ("Trends ohne Gesamtzahl", lambda: dict(TREND, no_totals=True, release_time=f"<{WOCHE + next(x)}")),
    ("Trends, nur eine Sortierung", lambda: dict(TREND, order_by=["trending_mixed"], release_time=f"<{WOCHE + next(x)}")),
    ("Trends, letztes Jahr", lambda: dict(TREND, release_time=[f">{now - 365 * 86400 + next(x)}", f"<{WOCHE}"])),
    ("Trends, letzte 30 Tage", lambda: dict(TREND, release_time=[f">{now - 30 * 86400 + next(x)}", f"<{WOCHE}"])),
    ("Trends ohne Zeitgrenze", lambda: dict(TREND, timestamp=f"<{WOCHE + next(x)}")),
    ("Neu wie bisher", lambda: dict(BASIS, order_by=["release_time"], release_time=f"<{now + next(x)}")),
    ("Neu, letzte 30 Tage", lambda: dict(BASIS, order_by=["release_time"], release_time=[f">{now - 30 * 86400 + next(x)}", f"<{now}"])),
    ("Beliebt, 30 Tage", lambda: dict(BASIS, order_by=["effective_amount"], release_time=[f">{now - 30 * 86400 + next(x)}", f"<{WOCHE}"])),
    ("Beliebt, alle Zeit", lambda: dict(BASIS, order_by=["effective_amount"], release_time=f"<{WOCHE + next(x)}")),
    ("Trends wie bisher, zum Schluss", lambda: dict(TREND, release_time=f"<{WOCHE + next(x)}")),
]
for a in SERVER:
    try:
        h = Hub(a)
        rtt = min(h.frage("server.ping", [])[0] for _ in range(3))
        print(f"\n{a}: Verbindung {h.auf * 1000:.0f} ms, eine Runde {rtt * 1000:.0f} ms")
        for name, f in FRAGEN:
            z = []
            for _ in range(1 if name.startswith("  ") or "feste" in name else 2):
                t, j = h.frage("blockchain.claimtrie.search", f())
                r = j.get("result")
                z.append((t, *zahlen(base64.b64decode(r)))) if isinstance(r, str) else z.append((t, json.dumps(j.get("error"))[:90], ""))
            print(f"  {name:38s}", "   ".join(f"{t:5.2f} s  {n} von {g}" for t, n, g in z), flush=True)
    except Exception as e:
        print(a, "Fehler", repr(e)[:160])
