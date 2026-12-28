#!/usr/bin/env python3
"""Setzt src/ui.html aus den Teilen in ui/ zusammen (Reihenfolge: ui/teile.txt).

  python3 ui/bauen.py            schreibt src/ui.html
  python3 ui/bauen.py --pruefen  vergleicht nur (Exit-Code 1 bei Abweichung)

Zeilenformat in teile.txt:  <art> <datei> [<abstand>]
  art: html (roh), css (in <style>), js (in <script>),
       js+ (Fortsetzung des vorigen js-Teils im selben <script>-Block, nahtlos angehaengt),
       js@<name> (wie js, der ganze Block kommt aber als eigene Datei nach src/assets/ui-<name>.js und wird an dieser Stelle geladen.
       Der Browser kann die Seite davor schon zeigen und behaelt das fertig uebersetzte Skript),
       extern <datei> <ziel> (eigene Datei: wird nach src/<ziel> kopiert, steht nicht in ui.html)
       lazy <datei> <gruppe> (erst bei Bedarf geladen: alle Teile einer Gruppe kommen nach src/assets/ui-<gruppe>.js)
       lazycss <datei> <gruppe> (dasselbe für Regeln: Das Skript der Gruppe fügt sie als <style> ein. "§" steht darin für html.kl.kl.kl,
       damit die Regeln eines Looks ohne !important vor den allgemeinen gelten)
  abstand: 0 = nichts, n = ein Zeilenumbruch nach dem Teil (Standard: n bei css/js)
"""
import json, os, re, sys
ROOT = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(ROOT, '..', 'src', 'ui.html')

def bauen():
    zeilen = []
    for z in open(os.path.join(ROOT, 'teile.txt'), encoding='utf-8'):
        z = z.split('#')[0].strip()
        if z:
            zeilen.append(z.split())

    def lesen(datei):
        with open(os.path.join(ROOT, datei), encoding='utf-8', newline='') as h:
            return h.read()

    out = []
    extern = {}
    i = 0
    while i < len(zeilen):
        f = zeilen[i]
        art, datei = f[0], f[1]
        if art == 'extern':
            extern[f[2]] = lesen(datei)
            i += 1
            continue
        if art == 'lazy':
            z = 'assets/ui-%s.js' % f[2]
            extern[z] = extern.get(z, '') + lesen(datei).rstrip('\n') + '\n'
            i += 1
            continue
        if art == 'lazycss':
            z = 'assets/ui-%s.js' % f[2]
            c = re.sub(r'\s*\n\s*', '\n', re.sub(r'/\*.*?\*/', '', lesen(datei), flags=re.S)).strip().replace('§', 'html.kl.kl.kl')
            extern[z] = extern.get(z, '') + "(function(){var s=document.createElement('style');s.textContent=" + json.dumps(c, ensure_ascii=False) + ";document.head.appendChild(s)})();\n"
            i += 1
            continue
        t = lesen(datei)
        sep = f[2] if len(f) > 2 else ('n' if art != 'html' else '0')
        i += 1
        # js+ : Fortsetzung des vorigen Skript-Blocks (kein eigener <script>-Block, Inhalt wird nahtlos angehaengt)
        while art.startswith('js') and i < len(zeilen) and zeilen[i][0] == 'js+':
            t += lesen(zeilen[i][1])
            sep = zeilen[i][2] if len(zeilen[i]) > 2 else 'n'
            i += 1
        if art == 'css':
            t = '<style>' + t + '</style>'
        elif art.startswith('js@'):
            extern['assets/ui-%s.js' % art[3:]] = t
            t = '<script src="/ui/%s.js?v={{UIV}}"></script>' % art[3:]
        elif art == 'js':
            t = '<script>' + t + '</script>'
        out.append(t + ('\n' if sep == 'n' else ''))
    return ''.join(out), extern

def lies(pfad):
    try:
        return open(pfad, encoding='utf-8', newline='').read()
    except OSError:
        return None

if __name__ == '__main__':
    neu, extern = bauen()
    src = os.path.join(ROOT, '..', 'src')
    if '--pruefen' in sys.argv:
        ok = lies(OUT) == neu and all(lies(os.path.join(src, z)) == t for z, t in extern.items())
        if not ok:
            print('ui.html oder eine Zusatzdatei weicht von den Teilen ab - bitte "python3 ui/bauen.py" ausfuehren')
            sys.exit(1)
        print('ui.html passt zu den Teilen (%d Bytes, %d Zusatzdatei)' % (len(neu.encode('utf-8')), len(extern)))
    else:
        for z, t in [('ui.html', neu)] + list(extern.items()):
            with open(os.path.join(src, z), 'w', encoding='utf-8', newline='') as h:
                h.write(t)
            print('src/%s geschrieben (%d Bytes)' % (z, len(t.encode('utf-8'))))
