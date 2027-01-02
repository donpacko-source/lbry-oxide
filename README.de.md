<h1 align="center">LBRY Oxide</h1>

<p align="center">
  <b>Dein eigener LBRY-Node, alles in einem Programm.</b><br>
  Videos ansehen, sichern, weitergeben und veröffentlichen. Auch von zu Hause, ohne offene Ports.
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="docs/HANDBUCH.md">Handbuch</a> ·
  <a href="docs/TECHNIK.md">Technik</a> ·
  <a href="README.md">English</a>
</p>

<p align="center"><img src="assets/screenshots/de/titel.webp" alt="LBRY Oxide am PC und am Handy" width="900"></p>

Geschrieben in Rust, bedient im Browser oder als App. LBRY Oxide spricht die Protokolle des LBRY-Netzes. Vorhandene Wallets, Kanäle und Videos
bleiben nutzbar, und LBRY-Apps können bei dir laden.

> **Frühe Version (0.8.4).** Der Node läuft täglich auf Server, PC und Handy des Betreuers. Was hier `im Test` heißt, haben noch nicht viele
> Menschen ausprobiert. Halte Wallet-Beträge klein und hebe die 12 Wörter auf.

**Neu in 0.8.4:** weniger Prozessorlast beim Laden · eine Brücke auf „Durchreichen“ behält nichts auf der Platte · das geöffnete Video ist wieder da, wenn du zurückkommst<br>
**Kurz davor:** schneller laden, vor allem alte Videos und ganze Kanäle · [alles Gesicherte in einer Liste, zum Suchen, Mitnehmen und Weitergeben](#langfristig-sichern) · [KI bereitet Veröffentlichungen vor](docs/HANDBUCH.md#8-ki-agenten) · Brücken sehen, was ihre Seeder anbieten · [Einträge, Playlists und Kanäle ändern oder löschen](docs/HANDBUCH.md#4-veröffentlichen) · [mehrere Wallets](docs/HANDBUCH.md#10-wallet-wallet-server-und-eigene-blockchain) · [NAS, Raspberry Pi und Docker, bedient vom Handy](#nas-raspberry-pi-und-heimserver) · [Zensus: Wie groß ist das Netz?](#wie-groß-ist-das-netz) · [Klassischer Look](#auch-im-klassischen-look) · [Weitergeben, was du schaust](#weitergeben-was-du-schaust)

## Sichern und weitergeben

### Langfristig sichern

`im Test`

Ein Video bleibt nur im Netz, solange es jemand anbietet. Tippe auf das Schild unter einem Video, und dein Node behält es dauerhaft: Er lädt es ganz,
löscht es nie von selbst, prüft es alle 30 Tage und zeigt, wie viele andere Nodes es noch haben.

<p align="center">
  <img src="assets/screenshots/de/sichern.webp" alt="Bibliothek mit gesicherten Videos und Kanälen, bei jedem Video steht, wie viele andere Nodes es haben" width="900"><br>
  <sub>Alles Gesicherte beisammen, das Seltenste steht oben</sub>
</p>

- **Ein Video:** Schild antippen, fertig.
- **Ein ganzer Kanal,** zum Beispiel dein eigener von Odysee (**Creator → Sichern**): alles daraus, auch was später dazukommt. Vorher siehst du, wie viel Platz das braucht.
  Gelöscht wird dafür nichts.
- **Alles in einer Liste:** suchen, sortieren, filtern. Die Liste lässt sich herunterladen und auf einem anderen Node einlesen, zum Beispiel bei einem Freund. Der sichert dann dasselbe.
- **Seltenes von selbst:** Auf Wunsch füllt sich ein fester Teil deines Speichers mit Videos, die sonst kaum jemand anbietet.

<p align="center">
  <img src="assets/screenshots/de/m-sichern.webp" alt="Ein gesichertes Video" width="31%">
  <img src="assets/screenshots/de/m-kanal-sichern.webp" alt="Einen ganzen Kanal sichern" width="31%">
  <img src="assets/screenshots/de/m-selten.webp" alt="Seltenes sichern" width="31%"><br>
  <sub>Ein Video · ein ganzer Kanal · Seltenes von selbst</sub>
</p>

Ein Handy lädt dafür nur im WLAN und prüft nicht von selbst nach.

### Weitergeben, was du schaust

`im Test`

Wer ein Video schaut, hat es ohnehin geladen. Mit deinem Ja holen es andere LBRY Oxide direkt bei dir, auch wenn dein Port zu ist. So kommt das Netz
ohne große Server aus. Der Node fragt beim ersten Start einmal, ändern kannst du es jederzeit unter **Mitmachen**.

<p align="center">
  <img src="assets/screenshots/de/m-frage.webp" alt="Die Frage beim ersten Start" width="31%">
  <img src="assets/screenshots/de/m-teilen.webp" alt="Andere laden direkt vom Handy" width="31%">
  <img src="assets/screenshots/de/m-mitmachen.webp" alt="Auswahl unter Mitmachen" width="31%"><br>
  <sub>Die Frage beim ersten Start · andere laden direkt bei dir · später ändern</sub>
</p>

- **Vorher wissen:** Angeboten wird dann alles, was vollständig bei dir liegt, und deine IP-Adresse steht öffentlich dabei.
- **Ohne Ja** bietet der Node nichts an, was du nur angesehen hast.
- **Das Handy** gibt nur im WLAN ab, höchstens 2 GB am Tag.

### Von zu Hause, ohne offenen Port

`im Test`

PC, Laptop, NAS oder Raspberry Pi: Tippe unter **Netzwerk** auf **Seeder**, den Weg findet der Node selbst.

<p align="center">
  <img src="assets/screenshots/de/netz.webp" alt="Netzwerk: eigene Geräte hinter der eigenen Brücke" width="900"><br>
  <sub>Eigene Geräte zu Hause, verbunden mit der eigenen Brücke</sub>
</p>

- **Andere LBRY Oxide** laden direkt bei dir, auch wenn beide Router zu sind und mehrere Geräte hinter einem Router stehen. Lässt ein Anschluss das
  nicht zu, wie manche Mobilfunknetze, lädt der andere woanders.
- **Die übrigen LBRY-Apps** erreichen dich über eine Brücke. Der Node sucht sie selbst.
- **Home-Seeding:** Nimm deinen eigenen kleinen Server als Brücke. Er reicht nur durch, die Videos bleiben zu Hause. Gebaut ist das für viele
  Terabyte, mit so großen Platten aber noch nicht erprobt.

### NAS, Raspberry Pi und Heimserver

`neu in 0.8.1` `im Test`

Ein Gerät, das immer läuft, behält deine Videos und gibt sie weiter. Einen Bildschirm braucht es nicht: Du bedienst es im Heimnetz vom Handy oder PC aus,
mit einem Passwort. Einrichten mit Docker oder ohne: **[Anleitung](docs/DOCKER.de.md)**.

<p align="center">
  <img src="assets/screenshots/de/m-heimnetz.webp" alt="Einstellungen: Im Heimnetz öffnen, mit Adresse und Code zum Scannen" width="31%">
  <img src="assets/screenshots/de/m-anmelden.webp" alt="Anmeldung auf dem Handy" width="31%"><br>
  <sub>Adresse und Code zum Scannen · Anmelden auf dem Handy</sub>
</p>

- **Auch mit dem Node auf deinem PC:** Einschalten unter **Einstellungen → Zugriff**, Code scannen, anmelden.
- **Aus dem Internet** kommt niemand herein, auch nicht mit Passwort.
- **Zahlungen, Passwörter und die 12 Wörter** bleiben gesperrt, bis du sie erlaubst, denn im Heimnetz ist die Übertragung nicht verschlüsselt.

## Veröffentlichen

Wähle eine Datei: Der Node erkennt, was es ist, und zeigt die nächsten Schritte. Vor dem Senden stehen Einsatz und Gebühr da, jede Zahlung braucht
dein Passwort.

<p align="center">
  <img src="assets/screenshots/de/m-hochladen.webp" alt="Hochladen: Video erkannt, die nächsten Schritte" width="31%">
  <img src="assets/screenshots/de/m-youtube.webp" alt="YouTube-Videos mit Kosten und Höchstbetrag" width="31%">
  <img src="assets/screenshots/de/m-code.webp" alt="Quellcode auf der Projektseite" width="31%"><br>
  <sub>Hochladen · YouTube-Kanal mitnehmen · Quellcode</sub>
</p>

- **YouTube-Kanal mitnehmen** `im Test`: Du wählst deinen eigenen Export von Google aus und siehst vorher, was es kostet. Mehr als deinen
  Höchstbetrag gibt der Node nie aus. Mit einem echten Export noch nicht erprobt.
- **Software und Quellcode** `im Test`: Projektseiten mit Versionen, README und Diskussion. Andere holen den Code mit `git clone` direkt von deinem
  Node.
- **Später ändern** `im Test`: Titel, Text, Preis, Lizenz, Vorschaubild und sogar die Datei. Playlists und Kanäle lassen sich ebenso ändern und löschen.
- **Und sonst** `im Test`: Preise in LBC, Reposts, Kalender und ganze Ordner auf einmal.

### Studio

`im Test`

Schneiden, Filter, Rahmen, Text und Untertitel, dazu Bildschirm und Kamera aufnehmen. Gerechnet wird auf deinem eigenen Node, das Original bleibt
unverändert.

<p align="center">
  <img src="assets/screenshots/de/studio.webp" alt="Studio mit Filtern, Rahmen und Text" width="900"><br>
  <sub>Filter, Rahmen und Text mit Vorschau</sub>
</p>

## Feed, Handel und KI-Agenten

<p align="center">
  <img src="assets/screenshots/de/m-feed.webp" alt="Feed mit Beiträgen und einem Livestream" width="31%">
  <img src="assets/screenshots/de/m-handel.webp" alt="Handel mit Preis und Verlauf" width="31%">
  <img src="assets/screenshots/de/m-ki.webp" alt="Zugang für KI-Agenten" width="31%"><br>
  <sub>Feed · Handel · KI-Agenten</sub>
</p>

- **Feed und Livestreams** `im Test`: Beiträge, Antworten und Live-Video gehen von Node zu Node, ohne Server. Deine Identität ist dein LBRY-Kanal.
- **LBC handeln** `Prototyp`: Atomic Swaps direkt mit einem anderen Menschen. Keine Börse, niemand verwahrt deine Coins.
- **KI-Agenten** `im Test`: Eigene Schlüssel mit fünf Rechten, vom Lesen bis zum selbstständigen Node, auf Wunsch mit Tagesbudget. An deine 12 Wörter
  kommt keiner.

## Der Node auf einen Blick

Oben steht in einem Satz, ob alles in Ordnung ist, und wenn nicht, warum. Darunter gibt es eine Zeile je Thema, die Einzelheiten klappen auf. Erscheint
eine neue Version, sagt der Node Bescheid. Er installiert nie etwas von selbst.

<p align="center">
  <img src="assets/screenshots/de/node.webp" alt="Node-Seite: Alles in Ordnung, darunter eine Zeile je Thema" width="900"><br>
  <sub>Alle Bilder stammen aus einem Testnode mit erfundenen Kanälen, Videos und Beträgen</sub>
</p>

### Wie groß ist das Netz?

`neu in 0.8.1` `im Test`

Der Zensus zeigt, wie viele LBRY Oxide es gibt, wer in den letzten 24 Stunden wann lief, was alle zusammen halten und wie viele Kopien es davon gibt.
Einen Zählserver gibt es nicht: Alle sechs Stunden fragt dein Node die anderen selbst.

<p align="center">
  <img src="assets/screenshots/de/zensus.webp" alt="Zensus: Kurve über 30 Tage, darunter je Node 24 Striche für die letzten Stunden" width="900"><br>
  <sub>Beispiel mit erfundenen Zahlen</sub>
</p>

Dein Node macht dabei mit, wenn er im LBRY-Netz sichtbar ist: Er meldet stündlich, dass er an ist, und nennt auf Nachfrage Kennzahlen, aber keine Titel
und keine Namen. [Was genau](docs/HANDBUCH.md#12-datenschutz-und-sicherheit), steht im Handbuch, dort auch, wie du es abschaltest.

## Auch im klassischen Look

`neu in 0.8.1`

Unter **Einstellungen → Aussehen → Look** gibt es „Klassisch“, angelehnt an die LBRY-Desktop-App: grün, mit einer Leiste oben und einem Seitenbaum statt
Reitern, hell oder dunkel. Auf dem PC, dem Mac, im Browser und in der Handy-App. Standard bleibt der bisherige Look.

<p align="center">
  <img src="assets/screenshots/de/klassisch-start.webp" alt="Startseite im klassischen Look: grüne Leiste oben, links der Seitenbaum" width="900"><br>
  <img src="assets/screenshots/de/klassisch-bibliothek.webp" alt="Bibliothek im klassischen Look" width="49%">
  <img src="assets/screenshots/de/klassisch-node.webp" alt="Node-Seite im klassischen Look" width="49%"><br>
  <sub>Start · Bibliothek · Node</sub>
</p>

## Download

| Gerät | Datei |
|---|---|
| Windows 10 und 11 (64 Bit) | [Installer (.exe)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-windows-setup.exe) |
| Mac mit macOS 13 oder neuer (Apple-Chip oder Intel), *im Test* | [App (.dmg)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-macos.dmg) |
| Linux (64 Bit) | [Archiv (.tar.gz)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-linux-x86_64.tar.gz) |
| Raspberry Pi und andere ARM64-Geräte | [Archiv (.tar.gz)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-linux-arm64.tar.gz) |
| NAS, Raspberry Pi und Heimserver mit Docker, *im Test* | [Anleitung](docs/DOCKER.de.md) |
| Server | [Einrichtung mit einem Skript](docs/HANDBUCH.md#1-starten) |
| Android 7 oder neuer (64 Bit), *im Test* | [App (.apk)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-android.apk) |

Die Dateien kommen nicht aus einem Store, deshalb fragen Windows, macOS und Android vor dem Start oder der Installation nach. Prüfsummen und ältere Versionen: [Releases](https://github.com/donpacko-source/lbry-oxide/releases).

## Loslegen

1. **Starten.** Unter Windows den Installer ausführen. Auf dem Mac die Datei öffnen, LBRY Oxide in „Programme“ ziehen und dort starten; beim ersten
   Mal hält macOS die App an, [so erlaubst du sie](docs/HANDBUCH.md#1-starten). Unter Linux das Archiv entpacken und `./lbry-oxide` starten. Unter Android die Datei öffnen
   und dem Browser erlauben, Apps zu installieren.
2. **Öffnen.** Die Apps für Windows, macOS und Android zeigen die Oberfläche selbst, sonst im Browser **http://127.0.0.1:5580** aufrufen.
3. **Ansehen.** Dafür brauchst du kein Konto. Der Node fragt einmal, ob er weitergeben darf, was du schaust. Willst du mehr mithelfen, tippe unter
   **Netzwerk** auf **Seeder**, er findet den Weg selbst.

Zum Veröffentlichen und Kommentieren legst du unter **Wallet** ein Konto an oder übernimmst dein altes mit den 12 Wörtern.

Aus dem Quellcode: `cargo build --release`, danach `./target/release/lbry-oxide`.

## Im Vergleich

| | LBRY Desktop (SDK) | LBRY Oxide |
|---|---|---|
| Aufbau | Dienst, App und Datenbank | ein Programm |
| Hinter dem Router | nur laden | laden und weitergeben |
| 16 Downloads zugleich | 8,0 bis 8,5 ms | 1,3 bis 1,7 ms |
| 300 langsame Lader | 75 MB RAM | 26 MB RAM |

Wallet, Kanäle und Videos bleiben dieselben. Gemessen in einer Testumgebung, nicht im Internet. Alle Messungen und was noch nicht belegt ist: [Technik, Abschnitt 11](docs/TECHNIK.md#11-messungen).

**Ausführlich, Bereich für Bereich: [Was ist neu gegenüber dem lbry-sdk?](docs/VERGLEICH.md)** Dort steht auch, was das lbry-sdk kann und LBRY Oxide nicht.

## Gut zu wissen

- **Deine IP-Adresse ist sichtbar** für alle, mit denen dein Node direkt spricht. Ein Anonym-Modus über Tor ist im Test und kann weniger.
- **Wer weitergibt, ist Anbieter.** Bei geschützten Filmen oder Musik kann das teuer werden.
- **Eine Brücke reicht Daten anderer unter deiner IP-Adresse weiter.** Sie ist freiwillig. Für deine eigenen Videos brauchst du sie nicht.
- **Suche und Guthaben** kommen von Wallet-Servern. Fällt der eingetragene aus, sucht der Node Ersatz. Ein eigener Suchindex ist geplant.
- **Handel ist echtes Geld und eigenes Risiko.** Bisher sind nur zwei kleine Swaps zwischen LBC und LTC erprobt.

## Mehr

- [Handbuch](docs/HANDBUCH.md): einrichten, Rollen, veröffentlichen, Studio, Feed, Handel, KI, Speicher, Datenschutz, Hilfe
- [NAS, Raspberry Pi, Docker](docs/DOCKER.de.md): kurze Anleitung
- [Technik](docs/TECHNIK.md): Aufbau, Protokolle, Einstellungen, Messungen, selbst bauen, Fahrplan
- Fehler und Ideen: [Issues](https://github.com/donpacko-source/lbry-oxide/issues)

## Lizenz und Name

MIT, siehe [LICENSE](LICENSE). Copyright (c) 2026 donpacko. FFmpeg, das Komodo DeFi Framework und lbcd sind eigene Programme mit eigener Lizenz.
Am Rechner lädt der Node sie nur auf Knopfdruck. In den Apps für Android und macOS ist das Komodo DeFi Framework 3.0.0-beta schon enthalten, unverändert und unter der
GPL-3.0: [Quelltext](https://github.com/KomodoPlatform/komodo-defi-framework/tree/v3.0.0-beta),
[Lizenztext, Startprogramm und Bauskript für Android](android/kdf), [Bauskript für macOS](app/kdf).

„LBRY“ und das Logo gehören LBRY Inc. Dieses Projekt ist unabhängig und weder von LBRY Inc. noch von Odysee.
