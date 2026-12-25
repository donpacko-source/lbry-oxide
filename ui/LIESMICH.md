# Oberfläche (ui/)

`src/ui.html` ist die **fertige** Seite, die der Node ausliefert. Sie wird aus den Teilen
in diesem Ordner zusammengesetzt, damit man nicht in einer 1,4-MB-Datei suchen muss.

- `teile.txt` legt die Reihenfolge fest (eine Zeile je Teil).
- `css/` Gestaltung, `js/` Skripte (je Funktionsblock eine Datei), `html/` Gerüst und sichtbare Elemente.
- `js/sprache/03-sprache-en.js` ist das englische Wörterbuch (rund 300 KB).
- `js/08-kern/` ist der große Hauptblock, nach Themen in 68 Dateien geteilt (`js+` in `teile.txt`: Fortsetzung desselben
  Skript-Blocks, damit Gültigkeitsbereiche und Reihenfolge exakt wie vorher bleiben).

Ordner in `js/`: `08-kern` (Hauptblock), `start`, `sprache` (Wörterbuch und Umschalter), `creator`, `feed`, `bruecke`,
`wallet`, `einstellungen`, `player` und `schichten` (alles Weitere). Die Dateien sind **Schichten**: spätere ändern oder
ergänzen frühere. Die Nummer vor dem Namen ist die Reihenfolge, maßgeblich ist aber nur `teile.txt`. Ein Teil in einen
anderen Ordner zu schieben ändert die fertige Seite nicht, solange die Reihenfolge in `teile.txt` gleich bleibt.

Ändern:
1. Teil bearbeiten (z. B. `js/schichten/46-bell-v1.js` oder `js/08-kern/54-energie.js`).
2. `python3 ui/bauen.py` ausführen, das schreibt `src/ui.html` neu.
3. Beides committen (Teil **und** `src/ui.html`).

Prüfen, ob beides zusammenpasst: `python3 ui/bauen.py --pruefen`
(läuft auch als Test bei `cargo test`).

Test für das Ladezeichen: Adresse mit `#ladetest` öffnen, es erscheint 6 Sekunden lang.
