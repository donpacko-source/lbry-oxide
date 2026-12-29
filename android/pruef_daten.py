"""Erdachte Antworten des Nodes für den Prüflauf: So lassen sich Seiten ansehen, die sonst Guthaben, Orders oder Swaps bräuchten. Kein echtes Geld, keine echten Adressen."""
import json,time,math,random
random.seed(4)
now=int(time.time())
def book(rel):
    m={'LTC':2.4e-5,'KMD':.072,'DOGE':.0135}.get(rel,1e-3)
    A=[dict(price=dict(decimal=str(m*(1.04+.03*i))),base_max_volume=dict(decimal=str(round(random.uniform(120,4200),2))),base_min_volume=dict(decimal='1'),uuid=f'a{i}-{rel}',pubkey=f'02{i%4}ab',is_mine=i==2) for i in range(11)]
    B=[dict(price=dict(decimal=str(m*(.95-.03*i))),base_max_volume=dict(decimal=str(round(random.uniform(100,3000),2))),base_min_volume=dict(decimal='1'),uuid=f'b{i}-{rel}',pubkey=f'03{i%5}cd',is_mine=False) for i in range(9)]
    return dict(ok=True,book=dict(asks=A,bids=B))
BK={}
def pts(rel,h):
    m={'LTC':2.4e-5,'KMD':.072,'DOGE':.0135}.get(rel,1e-3); n=min(int(h*30),160); out=[]; b=m*.95;a=m*1.04
    for i in range(n):
        if i%9==0: b=m*(.95+.02*math.sin(i/14)); 
        if i%13==0: a=m*(1.05+.02*math.cos(i/17))
        out.append([now-int(h*3600*(n-1-i)/(n-1)) if h<40 else now-int(40*3600*(n-1-i)/(n-1)),b,a,3000+900*math.sin(i/20),1800+700*math.cos(i/15)])
    return dict(ok=True,points=out,count=n)
def swap(i,fin,buy,rel,lbc,rl,ago,ev,bad=False):
    return dict(uuid=f'{i}7c1e2aa-1111-2222-3333-44445555666{i}',type='Taker',is_finished=fin,error_events=['StartFailed','NegotiateFailed','TakerFeeSendFailed'],my_info=dict(my_coin=rel if buy else 'LBC',my_amount=str(rl if buy else lbc),other_coin='LBC' if buy else rel,other_amount=str(lbc if buy else rl),started_at=now-ago),
      events=[dict(timestamp=(now-ago+60*k)*1000,event=dict(type=t,data=dict(tx_hash='ab'*32) if 'Sent' in t or 'Spent' in t else {})) for k,t in enumerate(ev)])
T=['Started','Negotiated','TakerFeeSent','MakerPaymentReceived','MakerPaymentWaitConfirmStarted','MakerPaymentValidatedAndConfirmed','TakerPaymentSent','TakerPaymentSpent','MakerPaymentSpent','Finished']
SW=[swap(1,False,True,'LTC',500,.0125,900,T[:5]),swap(2,True,True,'LTC',1200,.0291,90000,T),swap(3,True,False,'LTC',300,.0081,50000,T),swap(4,True,True,'DOGE',800,11.2,200000,['Started','NegotiateFailed'])]
C=['LBC','LTC','KMD','DOGE','DGB','FIRO','DASH','BCH','QTUM','BTC']


def zensus():
    """Eine Zählung und ihr Verlauf mit erfundenen Zahlen, wie sie census.json und census_days.tsv im Node haben."""
    G = 2 ** 30
    ein = '1' * 24
    r = lambda how, on, gb=0, videos=0, up=4 * 86400, h=ein: dict(how=how, on=on, me=False, h=h, **(dict(up=up, videos=videos, bytes=int(gb * G)) if gb else {}))
    l = [r('o', True, 343.3, 3371), r('o', True, 86, 912, 12 * 86400), r('o', True, 41, 530, 62000, '000000111111111111111111'), r('d', True, 28, 340), r('o', True, 19, 210), r('d', True, 11, 170, 18000, '111110000000000000111111'), r('d', True, 9, 120, 6000, '000000011111110000000011'), r('o', True, 6, 80), r('d', True, 4, 55, 15000, '110000000000000000011111'), r('s', False, h='111111100000000000000000'), r('s', False, h='000000001111110000000000'), r('s', False, h='000111000000000000000000')]
    c = dict(nodes=9, one=466, two=29, three=12, more=5)
    j = dict(ok=True, v=2, at=now - 7200, seen=12, on=9, open=5, direct=4, silent=3, videos=5172, copies_all=5788, bytes=int(547.3 * G), bytes_once=int(489 * G), sure=True, about=True, copies=c, hours=[sum(x['h'][i] == '1' for x in l) for i in range(24)], list=l)
    seen = [1, 1, 2, 2, 2, 3, 3, 4, 4, 4, 5, 5, 5, 6, 5, 6, 6, 7, 7, 7, 7, 7, 7, 8, 9, 10, 10, 11, 11]
    tage = [(now // 86400 - 29 + i) * 86400 + 43200 for i in range(29)]
    zeilen = [f'{a}\t{n}\t{max(1, n - 1 - i // 10)}\t{"f" if i < 12 else "o"}' for i, (a, n) in enumerate(zip(tage, seen))]
    return json.dumps(j, separators=(',', ':')), '\n'.join(zeilen + [f'{now - 7200}\t12\t10\to']) + '\n'


XP = 'xpub' + '6' * 107


def konto(nr, name, kan=(), an=True, own=''):
    return dict(nr=nr, name=name, own=own, xpub=XP, active=an, unlocked=an, channels=[dict(name=n, claim_id=c) for n, c in kan])


def wallet(path):
    if path == '/api/wallet/list':
        return dict(ok=True, active=1, wallets=[konto(1, 'Wallet 1')])
    if path == '/api/wallet/state':
        return dict(ok=True, exists=True, unlocked=True, expires=99999999999, wait=0, xpub=XP, explorer='https://explorer.lbry.com')
    if path == '/api/wallet/view':
        return dict(ok=True, confirmed=1234567890, unconfirmed=5000000, next_receive='bJ8wFsn3Vq9mLzT2xQp7RkYc4uHd6eAgXy', scanned=40, server='hub.example:50001',
                    addresses=[dict(chain=0, index=0, confirmed=1000000000, unconfirmed=0, address='bQxT7mPd3kLs9VnYw2RzHc8uJe5fAg4KtN'), dict(chain=1, index=3, confirmed=234567890, unconfirmed=0, address='bUxT7mPd3kLs9VnYw2RzHc8uJe5fAg4KtM')])
    if path == '/api/wallet/history':
        return dict(ok=True, server='hub', items=[
            dict(kind='Empfangen', net=1000000000, fee=None, height=1700000, time=now - 86400, conf=540, proof='nohdr', txid='ab' * 32),
            dict(kind='Tip gesendet', net=-5012300, fee=12300, height=1700100, time=now - 40000, conf=250, proof='nohdr', txid='cd' * 32),
            dict(kind='Gesendet', net=-200012300, fee=12300, height=0, time=0, conf=0, proof='', txid='ef' * 32)])
    if path == '/api/wallet/sent':
        return dict(ok=True, sent=[dict(time=now - 90000, amount=200000000, fee=12300, to='bQxT7mPd3kLs9VnYw2RzHc8uJe5fAg4KtN', txid='ef' * 32)])
    if path == '/api/spv':
        return dict(enabled=False, syncing=False, height=-1, tip_age=-1, checkpointed_until=1600000)
    if path == '/api/supports':
        return dict(ok=True, supports=[dict(name='mein-video', value=150000000, claim_id='9f' * 20, height=1699000, txid='aa' * 32, vout=0)])
    return None


# ---------- Eigener Kanal und Creator ----------
CH = 'c1' * 20
CH2 = 'c2' * 20


def sha(i):
    return ('%02x' % (16 + i)) * 48


_T = [('Mein erstes Video über den Node', 'video/mp4', 'node.mp4', 214e6, 754, 2), ('Wie der Pi zuhause Blobs verteilt', 'video/mp4', 'pi.mp4', 512e6, 1810, 9),
      ('Bild vom neuen Aufbau', 'image/jpeg', 'aufbau.jpg', 2.4e6, 0, 14), ('Notizen zum LBRY-Netz', 'text/markdown', 'notizen.md', 9e3, 0, 21),
      ('LBRY Oxide 0.3.0 Windows', 'application/octet-stream', 'lbry-node-0.3.0-windows-x64.exe', 31e6, 0, 40), ('Abendlied', 'audio/mpeg', 'abendlied.mp3', 7.1e6, 201, 47),
      ('Handbuch', 'application/pdf', 'handbuch.pdf', 3.3e6, 0, 75), ('Rückblick auf das Jahr', 'video/mp4', 'rueckblick.mp4', 805e6, 2411, 76), ('Kurzer Test', 'video/mp4', 'test.mp4', 13e6, 55, 400)]


def _claims():
    out = []
    for i, (t, m, f, z, d, ago) in enumerate(_T):
        out.append(dict(thumbnail='', channel_id=CH, unsigned=i == 2, license='Creative Commons Attribution 4.0 International' if i == 1 else 'Eigene Worte' if i == 3 else '', lic='by' if i == 1 else '',
                        name=f.rsplit('.', 1)[0], claim_id=('%02x' % (160 + i)) * 20, txid=('%02x' % (80 + i)) * 32, vout=0, bid=100000 if i else 5000000, height=1700000 - 300 * i, title=t, description='Beschreibung zu ' + t,
                        tags='lbry, node', media_type=m, size=int(z), release_time=now - 86400 * ago, fee=dict(cur='LBC', amount=250000000) if i == 6 else None))
    return out


CL = _claims()
_BY = {c['claim_id']: (i, c) for i, c in enumerate(CL)}


def _item(i, c):
    return dict(kind='stream', claim_id=c['claim_id'], name=c['name'], title=c['title'], description=c['description'], url='lbry://@donpacko#c1/' + c['name'], channel_id=CH, sd_hash=sha(i), size=c['size'], media_type=c['media_type'],
                file_name=_T[i][2], duration=_T[i][4], release_time=c['release_time'], thumbnail='', fee=c['fee'], local=i != 1, amount=c['bid'], effective_amount=c['bid'])


LISTE = dict(name='node-selbst-gebaut', claim_id='5a' * 20, txid='5b' * 32, vout=0, bid=100000, height=1699500, title='Node selbst gebaut', description='Alle Teile in Reihenfolge', tags='lbry', thumbnail='', channel_id=CH, unsigned=False,
             ids=','.join((CL[0]['claim_id'], CL[1]['claim_id'], 'a7' * 20)))
SENT = dict(ok=True, txid='be' * 32)


def maker(path, q, b):
    if path == '/api/wallet/list':
        return dict(ok=True, active=1, wallets=[konto(1, '@donpacko', (('@donpacko', CH), ('@werkstatt', CH2))), konto(2, 'Für die KI', an=False, own='Für die KI')])
    if path == '/file/' + sha(3):
        return ('roh', '# Notizen zum LBRY-Netz\n\nErster Absatz mit etwas Text.\n'.encode(), 'text/markdown')
    if path == '/api/get/' + sha(3):
        return dict(ok=True)
    if path == '/api/wallet/state':
        return dict(ok=True, exists=True, unlocked=True, expires=99999999999, wait=0, xpub=XP)
    if path == '/api/channel/list':
        return dict(ok=True, channels=[dict(name='@donpacko', claim_id=CH, bid=10000000, time=now - 86400 * 500, txid='ce' * 32), dict(name='@werkstatt', claim_id=CH2, bid=1000000, time=now - 86400 * 90, txid='cf' * 32)])
    if path == '/api/resolve' and 'donpacko' in q.get('u', ''):
        return dict(ok=True, items=[dict(kind='channel', claim_id=CH, name='@donpacko', title='donpacko', description='Alles rund um den eigenen LBRY Oxide: bauen, betreiben und verteilen.', website='https://example.org/', email='', cover='', thumbnail='', tags=['lbry', 'node'], amount=10000000, effective_amount=35000000)])
    if path == '/api/channel' and q.get('id') in (CH, CH2):
        l = [_item(i, c) for i, c in enumerate(CL)] if q['id'] == CH else []
        return dict(ok=True, total=len(l), items=l if q.get('offset', '0') == '0' else [])
    if path == '/api/chansize':
        return dict(ok=True, sizes={CH: dict(cnt=9, bytes=1588000000, local=1076000000, upd=now, approx=False, counting=False)})
    if path == '/api/followers':
        return dict(ok=True, vis=2, count=3, items=[dict(id='d1' * 20, name='@anna'), dict(id='d2' * 20, name='@ben')])
    if path == '/api/followers/vis':
        return dict(ok=True, vis=1, count=3, items=[])
    if path == '/api/claims/mine':
        return dict(ok=True, claims=CL, reposts=[dict(name='fremdes-video', claim_id='b7' * 20, txid='b8' * 32, vout=0, bid=100000, height=1699000, of='a7' * 20)], lists=[LISTE],
                    pending=[dict(name='neu', claim_id='ee' * 20, txid='ed' * 32, vout=0, bid=100000, height=0, title='Gerade veröffentlicht', description='', tags='', media_type='video/mp4', size=42000000, release_time=now - 60, fee=None, of='', update=False, sent=now, sd_hash='ec' * 48, file_name='neu.mp4', duration=125, thumbnail='', channel_id=CH)],
                    age=0, note='', stale=False)
    if path == '/api/claims':
        ids = q.get('ids', '').split(',')
        if all(x in _BY or x in ('a7' * 20, 'ee' * 20) for x in ids):
            return dict(ok=True, items=[_item(*_BY[x]) for x in ids if x in _BY] + ([dict(kind='stream', claim_id='a7' * 20, name='fremdes-video', title='Video von jemand anderem', description='', url='lbry://@anna#d1/fremdes-video', channel_id='d1' * 20, sd_hash='a6' * 48, size=99000000, media_type='video/mp4', file_name='f.mp4', duration=300, release_time=now - 86400 * 30, thumbnail='', fee=None)] if 'a7' * 20 in ids else []))
        return None
    if path == '/api/streams':
        return [dict(sd=sha(i), title=_T[i][2], size=c['size'], complete=i != 7, offer=True, have=1, total=2) for i, c in enumerate(CL) if i != 1]
    if path == '/api/views':
        w = lambda k: [(i * k) % 9 for i in range(14)]
        return dict(ok=True, since=now - 86400 * 60, public=False, items={sha(0): dict(t=128, d7=21, d30=77, s=w(3)), sha(7): dict(t=54, d7=2, d30=11, s=w(5)), 'f0' * 48: dict(t=9, d7=1, d30=3, s=w(2))})
    if path == '/api/views/public':
        return dict(ok=True, public=False)
    if path == '/api/upload/open':
        o = dict(n=0, first=[])
        z = dict(n=0, done=0, fail=0, on=False, msg='')
        return dict(ok=True, ready=dict(n=1, first=[dict(sd='e1' * 48, name='urlaub.mp4', size=88000000)]), old=dict(n=1, first=[dict(sd='e2' * 48, name='alt.sh', size=10)]), files=dict(n=1, first=[dict(name='rohschnitt.mp4', size=640000000)]), vids=1, job=None,
                    queue=dict(yt=dict(n=12, done=5, fail=1, on=True, msg='Das Guthaben reicht nicht für den nächsten Eintrag'), ord=z, rel=z), studio=dict(job=None), readme=[])
    if path == '/api/upload':
        return dict(ok=True, max_bytes=64 * 2**30, files=[dict(name='rohschnitt.mp4', size=640000000, time=now - 4000), dict(name='anleitung.pdf', size=2100000, time=now - 9000)], jobs=[dict(name='urlaub.mp4', state='fertig', total=100, done=100, sd_hash='e1' * 48, blobs=43, error='', parts=1)],
                    mine=[dict(sd_hash='e1' * 48, name='urlaub.mp4', size=88000000, time=now - 300, publishable=True, pub=False, queued=False, ptitle='', hint=''), dict(sd_hash='e2' * 48, name='alt.sh', size=10, time=now - 900000, publishable=False, pub=False, queued=False, ptitle='', hint=''),
                          dict(sd_hash=sha(0), name='node.mp4', size=214000000, time=now - 200000, publishable=True, pub=True, queued=False, ptitle='', hint='')])
    if path == '/api/studio/info':
        return dict(ok=True, name=q.get('name'), v='h264', a='aac', w=1920, h=1080, dur=812, mbit=14.2, late=True)
    if path == '/api/publish/list':
        return dict(ok=True, published=[dict(channel='@donpacko', name='node', time=now - 200000, txid='50' * 32, sd_hash=sha(0))])
    if path == '/api/publish/preview':
        return dict(ok=True, url='lbry://@donpacko/' + b.get('name', ''), size=88000000, media_type='video/mp4', bid=100000, fee=41200, rate=50, fee_source='Wallet-Server', change=1234426090, inputs=1)
    if path == '/api/update/preview':
        return dict(ok=True, name='node', bid=5000000, fee=39800, rate=50, fee_source='Wallet-Server')
    if path == '/api/abandon/preview' and b.get('channel'):
        return dict(ok=True, kind='channel', entries=9, txid='ce' * 32, vout=0, name='@donpacko' if b['channel'] == CH else '@werkstatt', title='', amount=9987700, fee=12300, rate=50, fee_source='Wallet-Server')
    if path == '/api/abandon/preview':
        return dict(ok=True, kind='collection' if b.get('txid') == LISTE['txid'] else 'stream', entries=0, txid=b.get('txid', ''), vout=0, name='node', title=CL[0]['title'], amount=5000000, fee=12300, rate=50, fee_source='Wallet-Server')
    if path == '/api/channel/edit/preview':
        return dict(ok=True, name='@donpacko', bid=10000000, fee=40100, rate=50, fee_source='Wallet-Server')
    if path == '/api/channel/preview':
        return dict(ok=True, name=b.get('name', ''), taken=False, bid=1000000, fee=30100, rate=50, fee_source='Wallet-Server', change=1233537790, inputs=1)
    if path == '/api/playlist/preview':
        return dict(ok=True, url='lbry://@donpacko/' + b.get('name', ''), count=2, bid=100000, fee=33000)
    if path == '/api/comments':
        if q.get('claim_id') != CL[0]['claim_id']:
            return dict(ok=True, items=[], total=0)
        return dict(ok=True, total=3, items=[dict(id='k1', channel_id='d1' * 20, channel_name='@anna', text='Sehr hilfreich, danke!', time=now - 5400, parent_id=''), dict(id='k2', channel_id=CH, channel_name='@donpacko', text='Gerne.', time=now - 3000, parent_id='k1'),
                                             dict(id='k3', channel_id='d2' * 20, channel_name='@ben', text='Läuft das auch auf dem Pi 4?', time=now - 90000, parent_id='')])
    if path == '/api/sysinfo':
        return dict(ok=True, disk_free=7800000000, disk_total=9500000000)
    if path == '/api/lists':
        return dict(ok=True, lists=[dict(id='later', title='Später ansehen', items=[]), dict(id='l1', title='Technik', items=[])])
    return None


# ---- Software: ein Projekt mit mehreren Versionen, README, Quellcode, Diskussion ----

def _rel(typ='', **k):
    t = ['--- Release ---', 'Project: ' + k.get('p', 'Blob Werkzeug')]
    for a, b in (('Version', 'v'), ('OS', 'os'), ('CPU', 'cpu')):
        if k.get(b):
            t.append(a + ': ' + k[b])
    if typ:
        t.insert(2, 'Type: ' + typ)
    if k.get('sha'):
        t.append('SHA-256: ' + k['sha'])
    t.append('Source: https://github.com/donpacko-source/blob-werkzeug')
    if k.get('commit'):
        t.append('Commit: ' + k['commit'])
    if k.get('weg'):
        t += ['Status: withdrawn', 'Reason: ' + k['weg']]
    if k.get('neu'):
        t.append('Changes:\n' + k['neu'])
    return (k.get('text', 'Zählt Blobs, prüft sie und räumt auf. Läuft auf jedem Rechner ohne Installation.') + '\n\n' + '\n'.join(t)).strip()


_NEU = '- Prüft Blobs jetzt doppelt so schnell\n- Neue Übersicht der fehlenden Teile\n- Fehler beim Aufräumen behoben'
_S = [('blob-werkzeug-1.2.0-windows-x64.exe', 8.1e6, 4, _rel(v='1.2.0', os='Windows', cpu='x86-64', sha='a1' * 32, neu=_NEU)),
      ('blob-werkzeug-1.2.0-linux-x64.AppImage', 9.4e6, 4, _rel(v='1.2.0', os='Linux', cpu='x86-64', sha='a2' * 32, neu=_NEU)),
      ('blob-werkzeug-1.2.0-linux-arm64.deb', 7.7e6, 4, _rel(v='1.2.0', os='Linux', cpu='ARM64', sha='a3' * 32, neu=_NEU)),
      ('blob-werkzeug-1.2.0.apk', 12.2e6, 4, _rel(v='1.2.0', os='Android', neu=_NEU)),
      ('blob-werkzeug-1.3.0-beta1-linux-x64.AppImage', 9.6e6, 1, _rel(v='1.3.0-beta1', os='Linux', cpu='x86-64')),
      ('blob-werkzeug-1.1.0-windows-x64.exe', 7.9e6, 60, _rel(v='1.1.0', os='Windows', cpu='x86-64', weg='Löscht manchmal zu viel, bitte 1.2.0 nehmen')),
      ('README.md', 31000, 3, _rel('README', text='README zum Projekt Blob Werkzeug')),
      ('blob-werkzeug.bundle', 21000, 3, _rel('Source', text='', commit='00' * 20))]
_SW = [dict(kind='stream', claim_id=('%02x' % (200 + i)) * 20, name=f.lower().replace('.', '-'), title='Blob Werkzeug ' + f.split('-')[2] if i < 6 else 'Blob Werkzeug README', description=d, url='lbry://@donpacko#c1/' + f.lower().replace('.', '-'),
            channel_id=CH, sd_hash=('%02x' % (200 + i)) * 48, size=int(z), media_type='application/octet-stream', file_name=f, duration=0, release_time=now - 86400 * a, thumbnail='', fee=None, local=i in (3, 7), amount=100000,
            effective_amount=100000, license='MIT', sig=1, file_hash='ab' * 48) for i, (f, z, a, d) in enumerate(_S)]
README = """# Blob Werkzeug

Zählt die Blobs auf deinem Node, prüft sie und räumt auf.

![Übersicht][bild1]

## Installieren

1. Datei für dein System laden
2. Starten, mehr ist nicht nötig

| System | Datei |
|---|---|
| Windows | `.exe` |
| Raspberry Pi | `linux-arm64.deb` |

```
blob-werkzeug --pruefen /var/lbry
```

![Bauzustand](https://img.shields.io/badge/build-ok-green.svg)

[bild1]: data:image/png;base64,%s
"""


def _png():
    import struct, zlib
    w, h = 360, 200
    raw = b''.join(b'\0' + b''.join(bytes((20 + x // 3, 60 + y // 2, 90 + (x * y) % 60)) for x in range(w)) for y in range(h))
    c = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    return b'\x89PNG\r\n\x1a\n' + c(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + c(b'IDAT', zlib.compress(raw)) + c(b'IEND', b'')


def _post(i, name, ch, ago, text):
    return dict(post=dict(id=('%02x' % i) * 32, ch=ch, name=name, ts=int(now - ago), k='post', t=text), likes=0, replies=0, reposts=0)


_DISK = [_post(1, '@anna', 'd1' * 20, 90000, 'Absturz beim Prüfen großer Ordner\n\nBei mehr als 100000 Blobs beendet sich das Programm.\n\nVersion: 1.2.0\nTopic: bug'),
         _post(2, '@donpacko', CH, 40000, 'Danke, ich sehe es mir an.\n\nRe: ' + '01' * 32), _post(3, '@ben', 'd2' * 20, 200000, 'Ausgabe als Tabelle\n\nWäre praktisch für die Buchführung.\n\nTopic: idea'),
         _post(4, '@donpacko', CH, 100000, 'Ist in 1.2.0 drin.\n\nRe: ' + '03' * 32 + '\nTopic: closed')]
_REL = dict(ok=True, repo='donpacko-source/blob-werkzeug', name='blob-werkzeug', about='Zählt Blobs, prüft sie und räumt auf.', license='MIT', releases=[
    dict(tag='v1.4.0-rc1', name='', pre=True, at='2026-12-20', body='Vorab', files=[dict(name='blob-werkzeug-1.4.0-rc1-linux-x64.AppImage', size=9900000, url='https://github.com/x/y/releases/download/a/b', sha='')]),
    dict(tag='v1.3.0', name='', pre=False, at='2026-12-18', body='## Neu\n* **Schneller** beim Prüfen\n* Übersicht als [Tabelle](https://example.org)\n\n\n\nDanke an alle!', files=[
        dict(name=f'blob-werkzeug-1.3.0-{x}', size=int(z), url='https://github.com/x/y/releases/download/a/' + x, sha='b1' * 32) for x, z in (('windows-x64.exe', 8.4e6), ('linux-x64.AppImage', 9.7e6), ('linux-arm64.deb', 7.9e6), ('SHA256SUMS.txt', 300))])])


def soft(path, q, b):
    if path == '/api/channel' and q.get('id') == CH and q.get('type') == 'files':
        return dict(ok=True, total=len(_SW), items=_SW if q.get('offset', '0') == '0' else [])
    if path == '/api/discover' and q.get('kind') in ('software', 'ai', 'other'):
        if q.get('offset', '0') != '0':
            return dict(ok=True, items=[])
        ai = lambda n, f, z, t: dict(_SW[0], claim_id=n * 20, name=f, title=f.rsplit('.', 1)[0], file_name=f, size=int(z), description='', tags=t, sd_hash=n * 48)
        if q['kind'] == 'ai':
            return dict(ok=True, items=[ai('9a', 'mistral-7b-instruct.Q4_K_M.gguf', 4.4e9, ['llm', 'gguf']), ai('9b', 'alt-modell-1.5b.ckpt', 2.1e9, ['stable-diffusion'])])
        return dict(ok=True, items=_SW + [ai('9c', 'werkzeugkasten.zip', 3.2e6, ['tool', 'linux'])] if q['kind'] == 'software' else [ai('9d', 'daten.csv', 2.2e4, ['data'])])
    if path == '/api/streams':
        return [dict(sd=x['sd_hash'], title=x['file_name'], size=x['size'], complete=x['local'], offer=True, have=4, total=4) for x in _SW if x['local'] or x['file_name'].endswith('x64.exe')]
    if path == '/api/meta' and not b:
        return dict(ok=True, meta={x['sd_hash']: dict(t=x['title'], th='', ch='@donpacko', cid=CH, rt=x['release_time'], id=x['claim_id']) for x in _SW})
    if path == '/api/projects':
        return dict(ok=True, items=[dict(cid=CH, project='Blob Werkzeug', channel='donpacko', seen='1.1.0')], left=0, current='', note='', failed=0)
    if path.startswith('/api/projects/'):
        return dict(ok=True, items=[dict(cid=CH, project='Blob Werkzeug', channel='donpacko', seen='1.2.0')], left=2 if path.endswith('keep') else 0, current='Blob Werkzeug 1.2.0', note='Lädt', failed=0)
    if path == '/api/upload':
        z = maker(path, q, b)
        z['files'] += [dict(name='werkzeug.bundle', size=1195, time=now), dict(name='blob-werkzeug-1.2.0-windows-x64.exe', size=8100000, time=now)]
        return z
    if path == '/api/holders':
        return dict(ok=True, n=3 if q.get('sd', '')[:2] in ('c8', 'c9') else 1)
    if path == '/api/filehash':
        return dict(ok=True, running=False, sha384='ab' * 48, sha256='a4' * 32)
    if path == '/api/feed':
        if q.get('vid') == _SW[3]['claim_id'] and False:
            return dict(ok=True, posts=[])
        return dict(ok=True, posts=_DISK if q.get('vid') in (_SW[5]['claim_id'], _SW[0]['claim_id']) else [])
    if path == '/api/release/github':
        return _REL
    if path == '/api/release/source':
        return dict(ok=True, confirmed=False)
    if path in ('/api/release', '/api/folder', '/api/yt'):
        n = dict(ok=True, other=False, on=False, stopping=False, msg='', spent=0, limit=0, items=[])
        if path == '/api/release':
            n.update(on=True, msg='Das Guthaben reicht nicht für den nächsten Eintrag', spent=2200000, limit=9000000, items=[dict(id='rel-1', title='Blob Werkzeug 1.2.0 (Windows, x86-64)', size=8100000, have=8100000, state='fertig', claim='', err='', cost=0),
                                                                                                    dict(id='rel-2', title='Blob Werkzeug 1.2.0 (Linux, x86-64)', size=9400000, have=3100000, state='holen', claim='', err='', cost=0)])
        return n
    if path == '/api/yt/cost':
        return dict(ok=True, balance=1234567890, fees={x['id']: 41000 + 900 * i for i, x in enumerate(b.get('items', []))})
    if path == '/api/mirror':
        return dict(ok=True, on=False, items=[dict(repo='donpacko-source/blob-werkzeug', tag='v1.3.0', commit='aa' * 20, checked=int(now) - 4000, err=''), dict(repo='lbryio/lbcd', tag='', commit='', checked=0, err=''), dict(repo='weg/fort', tag='', commit='', checked=int(now), err='Projekt nicht gefunden')])
    if path == '/api/git/name':
        return dict(ok=True, path='/git/donpacko/blob-werkzeug')
    if path.startswith('/api/git/') and q.get('sd'):
        return ('weiter', path + '?' + '&'.join('%s=%s' % (k, __import__('urllib.parse').parse.quote(v)) for k, v in q.items() if k != 'sd') + '&file=werkzeug.bundle')
    if path.startswith('/api/get/') or path == '/api/offer':
        return dict(ok=True)
    if path == '/file/' + _SW[6]['sd_hash']:
        return ('roh', (README % __import__('base64').b64encode(_png()).decode()).encode(), 'text/markdown')
    return maker(path, q, b)


def text(path, q, b):
    A = '7c' * 20
    if path == '/api/discover':
        return dict(ok=True, items=[] if q.get('offset', '0') != '0' else [dict(_SW[0], claim_id=A, name='mein-artikel', title='Mein Artikel', file_name='artikel.md', media_type='text/markdown', size=700, description='Kurz gesagt', tags=[], sd_hash='7c' * 48, local=True)])
    if path.startswith('/file/' + '7c' * 48):
        return ('roh', ('# Mein Artikel\n\n' + 'Ein Absatz mit etwas Text darin. ' * 12 + '\n\nZweiter Absatz.\n').encode(), 'text/markdown')
    if path.startswith('/api/get/') or path == '/api/offer':
        return dict(ok=True)
    if path == '/api/comments' and q.get('claim_id') == A:
        return dict(ok=True, total_items=3, total_pages=1, items=[dict(id=str(i), channel_name=n, channel_id='11' * 20, text=t, time=now - 3600 * i - 60, likes=i, dislikes=0, parent_id='') for i, (n, t) in enumerate((('@anna', 'Sehr guter Text'), ('@werk', 'Danke'), ('@garten', 'Mehr davon')))])
    return maker(path, q, b)


def answer(path,q,konto=True,run=True,b=None,wer=''):
    if wer=='text': return text(path,q,b or {})
    if wer=='soft': return soft(path,q,b or {})
    if wer=='creator': return maker(path,q,b or {})
    if path.startswith('/api/wallet/') or path in ('/api/spv', '/api/supports'):
        return wallet(path)
    if path=='/api/kdf/status': return dict(ok=True,bin=True,coins=True,electrums=True,running=run,secs=4800,version='3.0.0-beta',err='',job=dict(supported=True,running=False,err=''),tag='v3',mode='konto' if konto else 'nur',account=True)
    if path=='/api/kdf/orderbook': r=q.get('rel','LTC'); return BK.setdefault(r,book(r))
    if path=='/api/kdf/chart': return pts(q.get('rel','LTC'),float(q.get('hours','24')))
    if path=='/api/kdf/overview': return dict(ok=True,rows=[dict(rel=c,bid=m*.95,ask=m*(1.04+.2*i),ask_vol=9000-900*i,bid_vol=5200-700*i) for i,(c,m) in enumerate([('LTC',2.4e-5),('KMD',.072),('DOGE',.0135),('DGB',.31)])]+[dict(rel='FIRO',error='kein Orderbuch')])
    if path=='/api/kdf/balances': return dict(ok=True,coins=[dict(coin=c,balance=str(b),address='bTestAdresse'+c+'xYz1234567890') for c,b in zip(C,[1520.5,.42,33.1,120,0,0,0,0,0,.0012])])
    if path=='/api/kdf/trade': return dict(ok=True,unlocked=konto,max_lbc=0)
    if path=='/api/kdf/trade/list':
        k=q.get('kind')
        if k=='orders': return dict(ok=True,result=dict(result=dict(maker_orders={'9f8e7d6c-aaaa':dict(base='LBC',rel='LTC',price=dict(decimal='0.0000265'),max_base_vol=dict(decimal='750'),available_amount=dict(decimal='500'),created_at=now-7200,started_swaps=['x'])},taker_orders={})))
        return dict(ok=True,result=dict(result=dict(swaps=SW)))
    if path=='/api/kdf/trade/maxvol': return dict(ok=True,result=dict(result=dict(decimal='.41')))
    if path=='/api/kdf/minvol': return dict(ok=True,raw=dict(result=dict(volume='0.0001' if q.get('coin')!='LBC' else '1')))
    if path=='/api/kdf/partners': return dict(ok=True,partners=['LTC','KMD','DOGE','DGB','FIRO','DASH','BCH','QTUM','BTC','PPC'])
    if path=='/api/kdf/alarms': return dict(ok=True,alarms=[dict(id=4,rel='LTC',dir='>',price='0.00003',fired=0)])
    if path=='/api/kdf/scan': return dict(ok=True,status='ok',kdf='ok',age=900,rows=[dict(other='USDT',ex='CoinEx',vol=1520,chg=2.1),dict(other='LTC',ex='-',vol=640,chg=-12,partner=True,thin=True),dict(other='PPC',ex='-',vol=90,chg=44,jump=True,can=True)],own=[])
    if path=='/api/kdf/trend':
        r=[[now-3600*i,2.4e-5*(.95+.01*math.sin(i)),2.4e-5*(1.05+.02*math.cos(i/3)),3000+800*math.sin(i/4),1900+500*math.cos(i/6),10+i%4,8+i%3] for i in range(160,-1,-1)]
        return dict(ok=True,rows=r,market=[[now-3600,1520]])
    if path=='/api/price': return dict(ok=True,usd=.00213,src='uniswap',chg24=-3.4,liq=48000)
    if path=='/api/market/list': return dict(ok=True,enabled=True,feed=True,neighbors=3,kdf=True,items=[dict(age=300,sell=True,vol=750,rel='LTC',px=2.65e-5,ok=True,mine=True),dict(age=9000,sell=False,vol=3000,rel='DOGE',px=.0121,ok=False)])
    return None
