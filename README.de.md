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

<p align="center"><img src="assets/screenshots/de/start.webp" alt="Startseite mit neuen Videos" width="900"></p>

Geschrieben in Rust, bedient im Browser oder als App. LBRY Oxide spricht die Protokolle des LBRY-Netzes. Vorhandene Wallets, Kanäle und Videos
bleiben nutzbar, und LBRY-Apps können bei dir laden.

> **Frühe Version (0.8.0).** Der Node läuft täglich auf Server, PC und Handy des Betreuers. Was unten **im Test** heißt, haben noch nicht viele
> Menschen ausprobiert. Halte Wallet-Beträge klein und hebe die 12 Wörter auf.

## Was neu ist

**Das Netz mittragen**

- **Weitergeben, was du schaust** *(im Test)*: Wer ein Video schaut, hat es ohnehin geladen. Mit deinem Ja holen es andere LBRY Oxide direkt bei dir, ohne großen Server dazwischen. Ohne Ja passiert nichts.
- **Ohne offenen Port:** Handy, Laptop oder NAS hinter jedem Router helfen mit. Andere LBRY Oxide laden direkt bei ihnen **[im Test]**, für die übrigen LBRY-Apps macht eine Brücke sie erreichbar.
- **Home-Seeding** *(im Test)*: Viele Terabyte zu Hause anbieten, über den eigenen kleinen Server.
- **Langfristig sichern** *(im Test)*: Ein Tipp auf das Schild, und der Node behält ein Video oder einen ganzen Kanal dauerhaft, prüft ihn und zeigt, wie viele andere ihn noch haben. Auf Wunsch sucht er selbst nach seltenen Videos.

**Veröffentlichen**

- **Studio** *(im Test)*: Schneiden, Filter, Text, Untertitel, Bildschirm aufnehmen, dann direkt veröffentlichen.
- **YouTube-Import** *(im Test)*: Den eigenen Kanal aus dem Google-Export mitnehmen, mit festem Höchstbetrag.
- **Software und Quellcode** *(im Test)*: Projektseiten mit Versionen, README und Diskussion, `git clone` direkt vom Node.

**Von Mensch zu Mensch, ohne Server**

- **Feed und Livestreams** *(im Test)*: Beiträge, Antworten und Live-Video von Node zu Node.
- **LBC handeln** *(Prototyp)*: Atomic Swaps direkt mit einem anderen Menschen, ohne Börse.
- **KI-Agenten** *(im Test)*: Eigene Schlüssel mit vier Rechten, vom Lesen bis zum selbstständigen Node.

<p align="center">
  <img src="assets/screenshots/de/m-feed.webp" alt="Feed" width="24%">
  <img src="assets/screenshots/de/m-netz.webp" alt="Eigene Geräte hinter der eigenen Brücke" width="24%">
  <img src="assets/screenshots/de/m-handel.webp" alt="Handel" width="24%">
  <img src="assets/screenshots/de/m-ki.webp" alt="Zugang für KI-Agenten" width="24%">
</p>

## Download

| Gerät | Datei |
|---|---|
| Windows 10 und 11 (64 Bit) | [Installer (.exe)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-windows-setup.exe) |
| Mac mit macOS 13 oder neuer (Apple-Chip oder Intel), *im Test* | [App (.dmg)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-macos.dmg) |
| Linux (64 Bit) | [Archiv (.tar.gz)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-linux-x86_64.tar.gz) |
| Raspberry Pi und andere ARM64-Geräte | [Archiv (.tar.gz)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-linux-arm64.tar.gz) |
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

## Bilder

<table>
<tr>
<td width="50%"><img src="assets/screenshots/de/video.webp" alt="Abspielen beim Laden"><br><sub>Abspielen, während das Video noch lädt</sub></td>
<td width="50%"><img src="assets/screenshots/de/studio.webp" alt="Studio"><br><sub>Studio: Filter, Rahmen und Text</sub></td>
</tr>
<tr>
<td width="50%"><img src="assets/screenshots/de/handel.webp" alt="Handel"><br><sub>Handel: Preis, Verlauf und Orderbuch</sub></td>
<td width="50%"><img src="assets/screenshots/de/netz.webp" alt="Netzwerk"><br><sub>Netzwerk: eigene Geräte hinter der eigenen Brücke</sub></td>
</tr>
</table>

<p align="center">
  <img src="assets/screenshots/de/m-start.webp" alt="Startseite" width="24%">
  <img src="assets/screenshots/de/m-video.webp" alt="Video" width="24%">
  <img src="assets/screenshots/de/m-studio.webp" alt="Studio" width="24%">
  <img src="assets/screenshots/de/m-projekt.webp" alt="Projektseite" width="24%">
</p>

<sub>Alle Bilder stammen aus einem Testnode mit erfundenen Kanälen, Videos und Beträgen.</sub>

## Im Vergleich

| | LBRY Desktop (SDK) | LBRY Oxide |
|---|---|---|
| Aufbau | Dienst, App und Datenbank | ein Programm |
| Hinter dem Router | nur laden | laden und weitergeben |
| 16 Downloads zugleich | 8,0 bis 8,5 ms | 1,3 bis 1,7 ms |
| 300 langsame Lader | 75 MB RAM | 26 MB RAM |

Wallet, Kanäle und Videos bleiben dieselben. Gemessen in einer Testumgebung, nicht im Internet. Alle Messungen und was noch nicht belegt ist: [Technik, Abschnitt 11](docs/TECHNIK.md#11-messungen).

## Gut zu wissen

- **Deine IP-Adresse ist sichtbar** für alle, mit denen dein Node direkt spricht. Ein Anonym-Modus über Tor ist im Test und kann weniger.
- **Eine Brücke reicht Daten anderer unter deiner IP-Adresse weiter.** Sie ist freiwillig. Für deine eigenen Videos brauchst du sie nicht.
- **Suche und Guthaben** kommen von Wallet-Servern. Fällt der eingetragene aus, sucht der Node Ersatz. Ein eigener Suchindex ist geplant.
- **Handel ist echtes Geld und eigenes Risiko.** Bisher sind nur zwei kleine Swaps zwischen LBC und LTC erprobt.

## Mehr

- [Handbuch](docs/HANDBUCH.md): einrichten, Rollen, veröffentlichen, Studio, Feed, Handel, KI, Speicher, Datenschutz, Hilfe
- [Technik](docs/TECHNIK.md): Aufbau, Protokolle, Einstellungen, Messungen, selbst bauen, Fahrplan
- Fehler und Ideen: [Issues](https://github.com/donpacko-source/lbry-oxide/issues)

## Lizenz und Name

MIT, siehe [LICENSE](LICENSE). Copyright (c) 2026 donpacko. FFmpeg, das Komodo DeFi Framework und lbcd sind eigene Programme mit eigener Lizenz.
Am Rechner lädt der Node sie nur auf Knopfdruck. In den Apps für Android und macOS ist das Komodo DeFi Framework 3.0.0-beta schon enthalten, unverändert und unter der
GPL-3.0: [Quelltext](https://github.com/KomodoPlatform/komodo-defi-framework/tree/v3.0.0-beta),
[Lizenztext, Startprogramm und Bauskript für Android](android/kdf), [Bauskript für macOS](app/kdf).

„LBRY“ und das Logo gehören LBRY Inc. Dieses Projekt ist unabhängig und weder von LBRY Inc. noch von Odysee.
