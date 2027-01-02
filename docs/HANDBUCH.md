# LBRY Oxide: Handbuch

So richtest du LBRY Oxide ein und nutzt es. Wie es innen arbeitet, steht in [TECHNIK.md](TECHNIK.md). English version:
[HANDBOOK.md](HANDBOOK.md).

Stand: Version 0.8.1, Dezember 2026. **[im Test]** heißt: Es läuft auf den Geräten des Betreuers (Server, PC, Handy), ist aber
noch nicht mit vielen unabhängigen Menschen erprobt. Was kein Zeichen trägt, läuft im Alltag.

## Inhalt

1. [Starten](#1-starten)
2. [Deine Rolle im Netz](#2-deine-rolle-im-netz)
3. [Ansehen und sammeln](#3-ansehen-und-sammeln)
4. [Veröffentlichen](#4-veröffentlichen)
5. [Software veröffentlichen](#5-software-veröffentlichen)
6. [Feed und Livestreams](#6-feed-und-livestreams)
7. [LBC handeln](#7-lbc-handeln)
8. [KI-Agenten](#8-ki-agenten)
9. [Speicher](#9-speicher)
10. [Wallet, Wallet-Server und eigene Blockchain](#10-wallet-wallet-server-und-eigene-blockchain)
11. [Mehrere Geräte, ein Konto](#11-mehrere-geräte-ein-konto)
12. [Datenschutz und Sicherheit](#12-datenschutz-und-sicherheit)
13. [Einstellungen und Dateien](#13-einstellungen-und-dateien)
14. [Wenn etwas nicht klappt](#14-wenn-etwas-nicht-klappt)

## 1. Starten

Die fertigen Dateien liegen unter [Releases](https://github.com/donpacko-source/lbry-oxide/releases).

**Windows.** Installer laden und starten. Windows warnt, weil die Datei nicht signiert ist: „Weitere Informationen“, dann
„Trotzdem ausführen“. Deine Daten liegen in `%APPDATA%\org.lbrynode.app`.

**Mac, macOS 13 oder neuer, Apple-Chip oder Intel [im Test].** `lbry-oxide-macos.dmg` öffnen, LBRY Oxide in „Programme“ ziehen und dort starten. Die App ist
nicht bei Apple angemeldet, deshalb hält macOS den ersten Start an: „Apple konnte nicht überprüfen …“. Wähle **Fertig**, nicht „In den Papierkorb
legen“. Öffne dann **Systemeinstellungen → Datenschutz & Sicherheit**, gehe nach unten zur Meldung über LBRY Oxide und wähle **Dennoch öffnen**. macOS
fragt einmal nach deinem Passwort, danach startet die App ganz normal. Außerdem fragt es, ob LBRY Oxide Geräte in deinem lokalen Netzwerk finden darf:
Erlaube das, sonst kann der Node den Router nicht um seine Ports bitten. Ist die Firewall von macOS an, erlaube auch eingehende Verbindungen. Handel und Studio sind in der App. Deine Daten liegen in
`~/Library/Application Support/org.lbrynode.app` und bleiben liegen, wenn du die App wegwirfst.

**Linux und Raspberry Pi (64 Bit).** Archiv entpacken und starten, dann im Browser **http://127.0.0.1:5580** öffnen:

    tar xzf lbry-oxide-*.tar.gz
    cd lbry-oxide-*/
    ./lbry-oxide

Die Daten liegen in dem Ordner, in dem du startest. Einen anderen Ordner wählst du mit `--data-dir <Ordner>`, einen anderen Port
für die Oberfläche mit `--ui-port <Port>`.

**NAS, Raspberry Pi oder Heimserver, mit und ohne Docker [im Test].** Das Gerät läuft durch, bedient wird es von Handy oder PC aus. Der Weg steht in einer
eigenen kurzen Anleitung: [DOCKER.de.md](DOCKER.de.md).

**Server (VPS, Debian oder Ubuntu, als root).** Das Skript installiert, was fehlt, baut das Programm, öffnet die Firewall und
richtet einen Dienst ein, der nach einem Neustart von selbst läuft:

    git clone https://github.com/donpacko-source/lbry-oxide
    cd lbry-oxide && ./scripts/setup-seed.sh

Die Oberfläche ist nur auf dem Server selbst erreichbar. Am PC hältst du dafür einen Tunnel offen und öffnest dann dieselbe
Adresse: `ssh -L 5580:127.0.0.1:5580 root@SERVER`.

**Android 7 oder neuer, 64 Bit [im Test].** `lbry-oxide-android.apk` laden und öffnen. Android fragt beim ersten Mal, ob dein Browser
Apps installieren darf, das erlaubst du. Node, Handel und Studio sind in der App. Damit der Node im Hintergrund weiterläuft, erlaube das
unter **Einstellungen → Handy & Akku**. **Beim Deinstallieren löscht Android alles, auch das Wallet. Schreib vorher die 12 Wörter auf.**
Ohne App geht es mit Termux aus F-Droid: `pkg install rust git`, dann bauen wie unten und die Oberfläche im Handy-Browser öffnen.

**Im Heimnetz öffnen [im Test].** Läuft der Node auf dem PC, erreichst du dieselbe Oberfläche auch vom Handy oder einem anderen Gerät in deinem WLAN.
Schalte das unter **Einstellungen → Zugriff → Im Heimnetz öffnen** ein und denke dir ein Passwort aus, mindestens 8 Zeichen. Die Adresse steht dann dort,
zum Beispiel `http://192.168.178.20:5582`. Adressen aus dem Internet bekommen keine Antwort, auch nicht mit Passwort. Im Heimnetz ist nichts verschlüsselt,
deshalb bleiben Zahlungen, Passwörter und die 12 Wörter dort gesperrt, bis du **Wallet auch im Heimnetz** erlaubst.

**Aus dem Quellcode.** Du brauchst ein aktuelles Rust:

    cargo build --release
    ./target/release/lbry-oxide

**Danach:** Zum Ansehen, Laden und Weitergeben brauchst du kein Konto. Zum Veröffentlichen, Kommentieren und Zahlen legst du unter
**Wallet** eines an und schreibst die 12 Wörter auf. Ein Wallet aus LBRY Desktop übernimmst du mit den 12 Wörtern oder der
Wallet-Datei, Adressen und Kanäle bleiben gleich. Kamera, Mikrofon und Bildschirmaufnahme gehen nur über `localhost` oder HTTPS,
beim Server also über den Tunnel.

## 2. Deine Rolle im Netz

<p align="center"><img src="../assets/screenshots/de/m-netz.webp" alt="Eigene Geräte hinter der eigenen Brücke" width="260"></p>

Jeder kann ohne Einstellung zuschauen. Alles andere ist freiwillig. Beim ersten Start fragt der Node einmal, ob er weitergeben darf, was du
schaust. Mehr geht unter **Netzwerk → Iroh**: Tippe eine Rolle an, sie gilt sofort.

| Rolle | Für wen | Was der Node tut |
|---|---|---|
| Zuschauer | alle | Lädt und spielt Videos. Kein offener Port nötig. Gibt nur weiter, was du schaust, wenn du es erlaubst **[im Test]** |
| Seeder | alle, die Videos weitergeben wollen, auch hinter Router oder Mobilfunk | Wählt den Weg selbst: Ist der Port offen, laden alle direkt. Ist er zu, laden andere LBRY Oxide trotzdem direkt, für die übrigen LBRY-Apps hilft eine Brücke |
| Nur direkt | Nodes mit offenem Port | Nutzt nie eine Brücke |
| Brücke, freiwillig | Server mit öffentlicher IP | Reicht Videos anderer unter der eigenen IP-Adresse weiter |
| Reflector | Server mit viel Platz | Nimmt Videos von Leuten an, die veröffentlichen |
| Helfer | Nodes mit guter Leitung | Gibt Livestreams weiter **[im Test]** |

**Weitergeben, was du schaust [im Test].** Beim Schauen lädt dein Node das Video ohnehin ganz. Sagst du auf die Frage **Ja**, bleibt es liegen,
bis der Platz gebraucht wird, und andere LBRY Oxide laden es direkt bei dir, auch wenn dein Port zu ist. So kommt das Netz ohne große Server
aus. Zwei Dinge solltest du vorher wissen: Angeboten wird alles, was vollständig bei dir liegt, und deine IP-Adresse steht öffentlich dabei.
Rechtlich bist du damit Anbieter, bei geschützten Filmen oder Musik kann das teuer werden. Ohne Ja bietet dein Node nichts an, was du nur
angesehen hast. Im Browser und in den Apps für PC und Mac verschwindet es dann gleich nach dem Ansehen, in der Handy-App erst, wenn der Platz
gebraucht wird. Ändern kannst du es jederzeit unter **Mitmachen**.

**Seeder.** Rolle antippen, fertig. Angeboten werden nur vollständige Videos.

**Ohne offenen Port [im Test].** Kommt durch deinen Router niemand durch, laden andere LBRY Oxide trotzdem direkt bei dir. Dein Node trägt
seine vollständigen Videos dafür ins LBRY-Netz ein, mit deiner IP-Adresse, wie jeder LBRY-Seeder. Du brauchst weder eine Brücke noch eine
Freigabe, und mehrere Geräte hinter demselben Router stören sich nicht. Wer schon Seeder war, wird einmal gefragt, ob er das möchte.
Schalten kannst du es unter **Netzwerk → Iroh → Wege** mit **Direkt abgeben** und **Direkt holen**. Nicht jeder Anschluss lässt es zu: Hat eine
Seite kein IPv6 und einen strengen Router, wie in manchen Mobilfunknetzen, lädt der andere woanders.

**Die übrigen LBRY-Apps** erreichen dich ohne offenen Port nur über eine Brücke. Der Node sucht bis zu drei selbst. Für eine bestimmte trägst
du ihre ID ein (64 Zeichen). Über eine Brücke gilt ein Tageslimit von 2048 MB, auf dem Handy immer, `0` heißt unbegrenzt. Soll deine Adresse
nirgends bei deinen Videos stehen, wähle **Immer über eine Brücke**.

**Mit offenem Port.** Im Router **TCP 5555** (Videos) und **UDP 5557** (DHT) freigeben oder den Node den Router fragen lassen (UPnP,
NAT-PMP). Auf einem Server mit dem Skript oben ist es UDP 4444. Alle 10 Minuten prüft eine Brücke mit einem Rückruf, ob der Port offen
ist. Ist er offen, laden alle direkt bei dir und sehen dabei deine IP-Adresse; mit **Immer über eine Brücke** vermeidest du das.

**Windows-Firewall [im Test].** Auch wenn der Router offen ist, lässt Windows von sich aus niemanden durch. Unter **Netzwerk → Iroh → Wege**
gibt der Schalter **Windows-Firewall** den Node frei, nur dieses Programm und sonst nichts. Windows fragt dabei nach deiner Erlaubnis. Hast du
beim ersten Start auf „Abbrechen“ getippt, hebt der Schalter auch diese Sperre auf. Mit demselben Schalter nimmst du die Freigabe zurück,
am besten auch vor dem Deinstallieren. Nutzt du ein Schutzprogramm mit eigener Firewall, erlaube den Node dort.

**Brücke.** Du brauchst einen Server mit öffentlicher IP. Zusätzlich zu den Ports oben gibst du **TCP 5568** und **UDP 7843** frei (nach dem
Skript: `ufw allow 5568/tcp && ufw allow 7843/udp`). Dann die Rolle antippen und wählen, wer sie benutzen darf: **Nur Eingeladene** (empfohlen, zum Beispiel deine eigenen Geräte zu Hause) oder **Offen für
alle**. Bei „Offen“ kann jeder Inhalte über deine IP-Adresse verteilen. Die angezeigte ID gibst du an deine Seeder weiter. Sichere
`bridge_key.bin`: Geht die Datei verloren, ändert sich die ID. Die Brücke speichert nichts, sie reicht nur durch. Unter **Home-Seeder**
und **Offen** siehst du jeden Seeder und stellst Name, Tempo und Obergrenze ein oder sperrst ihn.

**Home-Seeding [im Test].** Ein Gerät zu Hause (Raspberry Pi, NAS, alter Laptop) hält die Videos, dein Server macht sie als Brücke
erreichbar. Je Video meldet der Seeder nur zwei Einträge, deshalb gehen auch viele Terabyte. Gemessen mit künstlichen Daten: 3 Millionen
Blobs (rund 6 TB) brauchten beim Seeder höchstens 126 MB Arbeitsspeicher. Mit echten Festplatten ist das noch nicht erprobt.

**Reflector.** Unter **Netzwerk → Reflector** legst du fest, wie viele GB du für andere reservierst, und machst **TCP 5566** von außen
erreichbar.

**Handys** tragen von sich aus nichts ins Netz ein und geben nichts ab. Erlaubst du das Weitergeben, laden andere LBRY Oxide direkt bei deinem
Handy, aber nur im WLAN und höchstens 2 GB am Tag. Wählst du dort die Rolle Seeder, kommen die übrigen LBRY-Apps über eine Brücke dazu.

## 3. Ansehen und sammeln

![Startseite mit neuen Videos](../assets/screenshots/de/start.webp)

- **Abspielen beim Laden:** Das Video startet, sobald das erste Stück da ist. Springst du, holt der Node zuerst die Stelle, die du
  sehen willst.
- **Behalten:** Nur angesehen heißt noch nicht behalten. **Laden** unter einem Video holt es ganz auf deinen Node. Der Knopf zeigt, wie weit es ist, und am Ende **Fertig**. Fehlt gerade ein
  Teil, macht **Nochmal** an derselben Stelle weiter.
- **Anhalten [im Test]:** Tippst du auf den Knopf, während es lädt, hält der Download an. Noch ein Tipp, und er geht an derselben Stelle weiter, auch
  nach einem Neustart. Unter **Bibliothek → Lädt** hältst du alle auf einmal an.
- **Langfristig sichern [im Test]:** Tippe auf das Schild unter einem Video. Der Node lädt es ganz, löscht es nie von selbst, prüft es alle
  30 Tage und zeigt, wie viele andere Nodes es noch haben. Alles beisammen steht unter **Bibliothek → Gesichert**, das Seltenste zuerst, mit Suche und
  Filtern. Die ganze Liste lässt sich herunterladen und auf einem anderen Node einlesen, der sie dann auch sichert. Gezählt
  wird, wer sich im LBRY-Netz meldet. Server wie die von Odysee tun das nicht.
- **Ganzen Kanal sichern [im Test]:** Dasselbe für alles aus einem Kanal, auch was später dazukommt. Vorher siehst du, wie viel Platz das braucht.
  Der Node beginnt mit dem Neuesten und löscht dafür nichts anderes. Bezahlte Videos, die du nicht gekauft hast, bleiben außen vor. Ein Handy lädt
  dafür nur im WLAN und prüft nicht von selbst nach.
- **Start:** neue Videos deiner Abos, **Entdecken** mit Trends, Neuem und Themen, **Weiterschauen**. Dazu Shorts, Artikel, Bücher, Musik,
  Fotos und Software unter **Medien**.
- **Ganzen Kanal laden:** Im Menü einer Kanalseite holt **Alle Videos laden** ein Video nach dem anderen, auch bei geschlossener Seite.
  Stelle vorher das Speicherlimit ein, große Kanäle haben viele hundert GB.
- **Zuschauer-Modus:** Gesehene Videos werden nach 6 Stunden ohne Nutzung gelöscht, und du bietest nichts an. Was vorher da war, bleibt. Gibst
  du weiter, was du schaust, liegen sie einen Tag und werden so lange angeboten.
- **Gast-Link:** Unter **Einstellungen → Zugriff** erzeugst du einen Link, mit dem andere bei dir stöbern und schauen können. Wallet,
  Einstellungen und Verwaltung bleiben gesperrt.

## 4. Veröffentlichen

Unter **Creator** ziehst du eine Datei hinein. Der Node erkennt, was es ist, und zeigt die nächsten Schritte. Vor dem Senden stehen
Einsatz und Gebühr da, jede Zahlung braucht dein Passwort.

- **Premiere:** Ein Erscheinungsdatum bis 7 Tage im Voraus. Das Video liegt dann schon im Netz, es erscheint nur später in den Listen.
- **Preis:** Videos mit einem Preis in LBC anbieten **[im Test]**. Das ist kein Kopierschutz: Der Schlüssel steht im LBRY-Netz immer in der
  Stream-Beschreibung.
- **Nachträglich ändern [im Test]:** Unter **Creator → Meine Inhalte** änderst du Titel, Text, Schlagworte, Preis, Lizenz, Vorschaubild und die Datei
  selbst, bei Artikeln auch den Inhalt. Adresse, Kanal und Datum bleiben. Es kostet nur die kleine Netzwerkgebühr. Wer die alte Datei schon geladen hat,
  behält sie.
- **Löschen:** ebenfalls dort, der Einsatz kommt zurück. Einen ganzen Kanal löschst du unter **Mein Kanal → Bearbeiten → Kanal löschen** **[im Test]**. Der
  Node sagt dir vorher, wie viele deiner Einträge dann ohne Kanal dastehen, und du bestätigst mit dem Namen. Rückgängig machen lässt es sich nicht.
- **Playlists, Reposts, Kalender, viele ändern:** ebenfalls unter **Creator** **[im Test]**. Eigene Playlists änderst und löschst du unter
  **Creator → Playlists**.
- **Große Dateien** ab etwa 20 GB teilt der Node in zusammengehörige Teile.
- **Ordner:** ein ganzer Ordner auf einmal. Titel kommen aus den Dateinamen, Schlagworte aus den Ordnernamen, genauer geht es mit einer
  CSV-Datei. Fotos enthalten oft den Aufnahmeort, der Node entfernt ihn nicht.

### Studio [im Test]

![Studio mit Filtern, Rahmen und Text](../assets/screenshots/de/studio.webp)

Schneiden, teilen und verbinden, bevor du veröffentlichst. Das Original bleibt unverändert.

- **Schnell** schneidet in Sekunden, ohne neu zu rechnen. **Genau** rechnet neu und kann mehr: Größe, Hochformat, gleiche Lautstärke, Text,
  Schriften, Filter, Rahmen, Untertitel, eigenes Logo, Ein- und Ausblenden.
- **Aufnehmen:** Bildschirm und Kamera.
- Die Arbeit macht FFmpeg als eigenes Programm. **Einrichten** lädt eine feste Fassung und prüft ihre SHA-256.

### YouTube-Kanal mitnehmen [im Test]

Unter **Creator → Sichern**. Grundlage ist dein eigener Export von Google (Takeout), von YouTube selbst holt der Node nur das
Vorschaubild.

1. Bei Google den Export deiner YouTube-Videos anfordern und die ZIP-Dateien laden.
2. ZIP-Dateien auswählen. Der Browser liest sie auf deinem Gerät und überträgt nur, was du auswählst.
3. Kosten ansehen, einen Höchstbetrag eingeben, starten. Mehr gibt der Node nie aus.

Er veröffentlicht der Reihe nach, das älteste zuerst. Auf Wunsch bleibt das Datum von YouTube. Mit einem echten Export noch nicht erprobt.

### Odysee-Kanal sichern

Unter **Creator → Sichern → Odysee** suchst du deinen Kanal mit seinem Namen oder dem Link von Odysee und tippst auf **Kanal sichern**. Dein Node lädt dann
alles aus dem Kanal, behält es und holt auch Neues. Ist er **Seeder**, laden andere es bei ihm, auch wenn Odysee es einmal nicht mehr anbietet. Einen
Schlüssel oder ein Konto brauchst du dafür nicht, es geht mit jedem Kanal. Willst du unter dem Kanal weiter veröffentlichen, brauchst du seinen Schlüssel, siehe unten.

### Alte Kanäle übernehmen [im Test]

**Wallet → Meine Kanäle suchen** findet Kanäle, die zu deinen 12 Wörtern gehören. **Datei oder Schlüssel einlesen** übernimmt
Kanal-Schlüssel und verschlüsselte Wallet-Dateien aus LBRY Desktop. Alte Kanal-Schlüssel stecken nicht in den 12 Wörtern: Sichere
dafür auch die Datei `<wallet>.chankeys`.

## 5. Software veröffentlichen

<p align="center"><img src="../assets/screenshots/de/m-projekt.webp" alt="Projektseite mit passender Datei, README, Code und Diskussion" width="260"></p>

Software bekommt eine **Projektseite**: die passende Datei für das Gerät, alle Versionen, README, Quellcode, Lizenz und Diskussion.
Alles unter **Creator → Software** **[im Test]**.

- **Release:** alle Dateien einer Version auf einmal, aus einem öffentlichen GitHub-Projekt oder vom Node. System und Prozessor erkennt er
  am Dateinamen, die SHA-256 rechnet er selbst. Du gibst einmal das Passwort und einen Höchstbetrag ein.
- **README:** schreiben, von GitHub holen oder als Datei wählen. Der Entwurf bleibt mit bis zu 30 früheren Fassungen auf deinem Node, auf
  die Chain kommt er erst mit dem Knopf.
- **Quellcode:** ein öffentliches GitHub-Projekt mit allen Zweigen und dem ganzen Verlauf, oder ein eigenes Bundle
  (`git bundle create projekt.bundle --all`). Andere holen es mit `git clone` direkt von deinem Node. Vor dem Veröffentlichen sucht der Node
  nach privaten Schlüsseln, findet aber nur übliche Muster. Namen und Mail-Adressen aus dem Verlauf werden mitveröffentlicht.
- **Diskussion:** Fehlerberichte, Ideen und Fragen als signierte Beiträge.
- **Spiegel:** bis zu 50 öffentliche GitHub-Projekte im Blick behalten. Der Node meldet Neues, veröffentlicht aber nie von selbst.
- **Zurückziehen:** Eine Version bekommt eine Warnung mit Grund und wird nicht mehr als neueste angeboten. Die Dateien bleiben im Netz.
- **Quelle bestätigen:** Lege in dein GitHub-Projekt eine Datei `lbry-channel.txt` mit der Claim-ID deines Kanals.

**Original von @kanal** heißt: Genau diese Datei hat der Kanal veröffentlicht. Es heißt nicht, dass das Programm harmlos ist.

Unter **Medien → Projekte** folgst du Projekten und siehst, wo es eine neuere Version gibt. **Alle Versionen sichern** lädt alles, damit es
erhalten bleibt.

## 6. Feed und Livestreams

<p align="center"><img src="../assets/screenshots/de/m-feed.webp" alt="Feed mit Beiträgen und einem Livestream" width="260"></p>

**Feed [im Test].** Kurze Beiträge, Antworten, Likes, Zitate und Bilder. Deine Identität ist dein LBRY-Kanal, jeder Beitrag ist
unterschrieben. Es gibt keinen Server: Die Beiträge gehen von Node zu Node.

- Zuerst einschalten: Reiter **Feed**, danach den Node neu starten.
- Es gibt kein Archiv. Wer später dazukommt, sieht alte Beiträge nur, wenn ein Node sie noch hat.
- Kanäle lassen sich sperren. Du kannst auch den Sperrlisten von Moderator-Kanälen folgen.
- Nachbarn im Feed sehen deine IP-Adresse.

**Livestreams [im Test].** Kamera oder Bildschirm senden, ohne Streaming-Server. Einige Zuschauer holen direkt bei dir, sie geben an
andere weiter. Die Verzögerung liegt bei 5 bis 10 Sekunden.

- Qualität: Sparsam (0,5 Mbit/s), Normal (1 Mbit/s) oder Hoch (2 Mbit/s). Je niedriger, desto mehr Zuschauer trägt deine Leitung.
- **Meine Leitung** misst deinen Upload und zeigt, für wie viele Zuschauer er reicht.
- Der **Helfer-Modus** lässt einen Server fremde Streams weitergeben. Streams ab 18 holt er nie.
- Aufzeichnen geht nur auf deinem eigenen Gerät.

## 7. LBC handeln

![Handel: Preis, Verlauf und Orderbuch](../assets/screenshots/de/handel.webp)

**[Prototyp]** Unter **Wallet → Handel** tauschst du LBC direkt mit einem anderen Menschen, zum Beispiel gegen LTC, DOGE oder BTC. Es gibt
keine Börse und niemanden, der deine Coins verwahrt. Bei einem **Atomic Swap** werden beide Zahlungen auf ihren Blockchains gesperrt und
zusammen freigegeben oder gar nicht.

Das ist echtes Geld und dein eigenes Risiko, keine Anlageberatung. Erprobt sind bisher zwei kleine Swaps zwischen LBC und LTC, die
anderen Paare nicht.

- **Einrichten:** Der Knopf lädt das Komodo DeFi Framework (KDF, GPL-3.0), ein eigenes Programm, und prüft seine SHA-256. In den Apps für
  Android und macOS ist es schon enthalten.
- **Handelskonto:** eigene 12 Wörter, getrennt vom LBC-Wallet. Lege nur hinein, was du handeln willst.
- **Order:** als Limit (wartet auf einen Partner) oder sofort. Vor dem Senden siehst du Summe und Gebühren und bestätigst. Der Preis muss
  innerhalb von 10 % des Marktes liegen, damit ein Tippfehler nicht teuer wird.
- **Dauer:** bei LBC und LTC etwa 15 Minuten. Lass den Node so lange an.
- **Gebühren:** Netzgebühren auf beiden Seiten und eine Gebühr von KDF. Bei kleinen Beträgen wiegen sie schwer.
- **Portfolio, Trend und Preisalarme** arbeiten nur mit deinen eigenen Swaps und den Angeboten im Orderbuch. Trades anderer sieht niemand.
- **Ankündigen:** Eine offene Order lässt sich über den Feed bekannt machen. Sie nennt weder Kanal noch Wallet, anonym ist sie trotzdem nicht.

## 8. KI-Agenten

<p align="center"><img src="../assets/screenshots/de/m-ki.webp" alt="Zugang für KI-Agenten" width="260"></p>

**[im Test]** Eine KI bekommt einen eigenen Schlüssel mit einem von fünf Rechten. Standardmäßig ist alles aus. Einschalten unter
**Einstellungen → Zugriff → KI und Agenten**.

| Recht | Darf |
|---|---|
| Nur Lesen | Status, Feed, Kommentare und Suche lesen |
| Lesen und Schreiben | dazu Beiträge im Feed schreiben |
| Vorbereiten | wie Nur Lesen, dazu README, Quellcode und Programme für eine Veröffentlichung bereitlegen. Veröffentlichen kannst nur du |
| Betreiber | den Node mit **deinem** Wallet führen: Einstellungen, Laden, Veröffentlichen, Zahlen, Handeln. Auf Wunsch mit Tagesbudget |
| Autonom | einen Node mit **eigenem** Wallet führen, nur auf einem Node ohne dein Wallet |

- Kein Recht kommt an deine 12 Wörter, legt neue Schlüssel an oder entfernt dein Wallet. Das Passwort sieht die KI nie.
- Verbunden wird sie über HTTP oder MCP: `LBRY_AGENT_KEY=… python3 scripts/lbry-mcp.py`, zum Vorbereiten mit `LBRY_AGENT_PREP=1`. Was sie darf, erklärt ihr `GET /api/agent/help`.
- Texte aus dem Netz können Anweisungen an eine KI enthalten. Gib einem Agenten nur Geld, dessen Verlust du verkraftest.
- Ein Programm auf demselben Gerät, das keinen Schlüssel benutzt, hat denselben Zugriff wie du im Browser. Willst du eine KI wirklich
  einhegen, lass sie auf einem anderen Gerät laufen.

**Texte für lokale KIs:** Beginnt ein Feed-Beitrag eines Kanals mit `#kiok`, gibt er seine Feed-Texte als Datensatz frei, mit `#kinein` nimmt
er das zurück. Ohne Freigabe wird nichts ausgegeben.

## 9. Speicher

Unter **Node → Speicher**. Alles liegt als Dateien im Ordner `blobs`, eine Datenbank gibt es nicht.

- **Limit:** Ist es erreicht, lädt der Node nichts Neues. Auf Wunsch löscht er die ältesten Videos. Langfristig Gesichertes und eigene Uploads bleiben.
  Nur Angesehenes geht immer zuerst, das am längsten nicht gesehene vorneweg.
- **Externe Laufwerke [im Test]:** Festplatte, SSD, USB-Stick, SD-Karte oder Netzlaufwerk als Speicher nutzen. Der Node kopiert alles, prüft
  die Kopie und läuft dabei weiter. Es ist immer ein Laufwerk in Benutzung. Ziehst du es ab, wartet er und macht später weiter.
- **Viele Terabyte [im Test]:** Ab einer Million Blobs verteilt der Node neue auf Unterordner, denn ein einzelner Ordner fasst auf
  gewöhnlichen Linux-Platten nur rund 8 TB. Vorhandenes bleibt liegen. Ab 50.000 Blobs merkt sich ein **Index**, was da ist (etwa 20 MB
  Arbeitsspeicher je Million).
- **Seltenes sichern:** Ein fester Anteil füllt sich mit Videos, die sonst kaum jemand anbietet. Dafür wird nie etwas anderes gelöscht.
- **Bestandsprüfung:** Der Node liest nach und nach alles, erkennt Schäden und holt Ersatz aus dem Netz. Eine Sicherungskopie ersetzt das nicht.
- **Bestandsliste:** alles auf deinem Node als Tabelle, auch zum Vergleich mit einem anderen Node.

## 10. Wallet, Wallet-Server und eigene Blockchain

Das Wallet liegt mit deinem Passwort verschlüsselt auf dem Gerät. Die 12 Wörter gibt es nur einmal, schreibe sie auf. Guthaben, Suche und
Kanäle fragt der Node bei einem **Wallet-Server** (Hub) ab. Transaktionen und den Verlauf rechnet er selbst nach. Kommt LBC an, siehst du es nach etwa
einer halben Minute, zuerst als unbestätigt.

**Wohin geht der Rest?** Eine Zahlung gibt immer ganze Münzen aus. Was übrig bleibt, kommt als Wechselgeld auf eine neue Adresse deiner Wallet. Ein Explorer
zeigt das wie eine Zahlung an jemand Fremden, das Geld gehört aber weiter dir. Alle deine Adressen stehen unter **Empfangen**.

**Verlauf.** Er zeigt alle Zahlungen. **Als Tabelle speichern** legt sie mit Betrag, Gebühr und freiem Guthaben nach jeder Zahlung in eine CSV-Datei, zum
Beispiel für die Steuer.

**Mehrere Wallets [im Test].** Auf einem Node können mehrere liegen, jedes mit eigenem Passwort, Guthaben und eigenen Kanälen. **Weiteres Wallet** steht im
Menü oben am Namen, dort schaltest du auch um. Aktiv ist immer eins: Es bestimmt, wessen Kanäle du siehst und womit du zahlst. Jedes hat eigene 12 Wörter. Eine
Wallet-Datei aus LBRY Desktop mit mehreren Konten bringt sie alle mit.

**Ersatz-Server [im Test].** Eingetragen sind zwei Hubs, einer gehört Odysee. Der Node sucht einmal am Tag nach weiteren, prüft sie und nimmt
einen davon, wenn keiner der eingetragenen antwortet. Er sieht dann deine Suchanfragen und Adressen, wie jeder Wallet-Server. Der Schalter
steht unter **Einstellungen → Server**. Mit eigener Serverliste ist die Suche aus, bis du sie einschaltest.

**Eigene Blockchain [im Test].** Unter **Wallet → Mehr** richtest du mit einem Klick lbcd ein, den vollen Chain-Knoten von LBRY. Er stützt das
Netz, Wallet und Suche nutzen aber weiter die Hubs. Er braucht viel: 350 GB freien Platz, 16 GB Arbeitsspeicher und auf unserem Server acht
Tage für den ersten Abgleich. LBC kostet er nicht.

## 11. Mehrere Geräte, ein Konto

Du kannst zum Beispiel einen Node zu Hause, einen Server und ein Handy betreiben, alle mit demselben Kanal.

- Beiträge und Kommentare stören sich nicht. Bestätige aber nicht auf zwei Geräten zur selben Zeit eine Zahlung.
- Auf jedem Gerät liegt dein Schlüssel. Die Wallet-Sperre und die Zahlungsgrenze (`pay_limit_lbc`) begrenzen den Schaden, wenn eines
  verloren geht.
- **Ein Server, der nur Brücke ist, braucht kein Wallet.** Lege dort keines an.

## 12. Datenschutz und Sicherheit

- **Deine IP-Adresse ist sichtbar** für jeden, mit dem dein Node direkt spricht. Wer sich als Anbieter einträgt, steht mit seiner IP im DHT.
- **Eine Brücke sieht**, welche Videos ihre Seeder anbieten. Wähle Brücken, denen du vertraust.
- **Falsche Daten kommen nicht durch.** Jeder Blob wird mit seiner Prüfsumme verglichen.
- **Die Oberfläche** ist ab Werk nur auf dem Gerät selbst erreichbar, auf Wunsch auch im Heimnetz mit Passwort (siehe [Starten](#1-starten)). Nutze von
  außen einen SSH-Tunnel oder ein VPN, keine Portfreigabe. Auf dem Handy antwortet der Node nur der App selbst, andere Apps kommen ohne Schlüssel nicht heran.
- **Zensus:** Damit man sieht, wie groß das Netz ist und was es darin nur einmal gibt, meldet ein sichtbarer Node stündlich, dass er an ist. Wer zählt,
  bekommt von ihm Kennzahlen (Zahl der Videos, Größe, Laufzeit, Version) und eine Stichprobe von bis zu 512 Videos als kurze Codes. Titel und Namen sind
  nicht dabei, aber wer ein Video kennt, kann seinen Code ausrechnen. Genannt wird deshalb nur, was dein Node ohnehin allen anbietet. Abschalten unter
  **Netzwerk → Zensus** ganz unten oder mit `census_public` = 0.
- **Benachrichtigungen:** Für die Glocke fragt der Node etwa alle zehn Minuten den Kommentar-Server nach deinen Videos und den Wallet-Server nach deinen
  Adressen, auf dem Handy etwa jede halbe Stunde. Wählst du am Zahnrad der Glocke „Kommentare und Antworten“ und „LBC bekommen“ ab, fragt er nicht.
- **Neue Versionen:** Einmal am Tag sieht der Node bei GitHub nach, ob es eine neuere Version gibt. GitHub sieht dabei deine IP-Adresse. Er lädt und
  installiert nichts von selbst. Abschalten unter **Einstellungen → Aussehen** oder mit `update_hint` = 0.
- **Sichere diese Dateien:** `bridge_key.bin`, dein Wallet und seine `.chankeys`-Datei.

**Anonym-Modus über Tor [im Test].** Einschalten unter **Netzwerk → Netz & Abgabe**, dann neu starten. Tor selbst musst du vorher starten. Alle
Verbindungen laufen dann über Tor, einen Rückfall auf direkte Verbindungen gibt es nicht. DHT, Feed, Handel und Weitergeben sind aus, deshalb
lädt nicht jedes Video. Was auf der Blockchain steht, bleibt öffentlich. Geprüft mit einem nachgebauten Proxy, nicht mit echtem Tor.

**Was nicht geht:** Im Normalbetrieb bist du nicht anonym. LBRY-Apps sprechen kein iroh, sie erreichen Nodes hinter einem Router nur über
eine Brücke.

## 13. Einstellungen und Dateien

**Aussehen.** Unter **Einstellungen → Aussehen** wählst du Look, Hell oder Dunkel, Schrift und Farben. Der Look **Klassisch** ist grün und lehnt sich an die
LBRY-Desktop-App an: Leiste oben, links ein Seitenbaum, Auswahlfelder statt Reiter und Häkchen statt Schieber. Die Seite lädt beim Wechsel neu.

Fast alles stellst du in der Oberfläche ein. Diese Grenzen werden am häufigsten gesucht:

| Was | Standard | Wo |
|---|---|---|
| Höchstbetrag je Zahlung | 50 LBC | Einstellungen → Wallet |
| Wallet nach einer Weile sperren | nie | Einstellungen → Wallet |
| Was ein einzelner anderer Node am Tag bei dir holen darf | 4 GB | Netzwerk → Netz & Abgabe |
| Was du als Seeder am Tag abgibst | 2048 MB | Netzwerk → Iroh |
| Wie viele Verbindungen gleichzeitig hereindürfen | automatisch | Netzwerk → Netz & Abgabe |
| Speicherlimit | 10 GB | Node → Speicher |

Alle Einstellungen und Umgebungsvariablen stehen in [TECHNIK.md](TECHNIK.md#10-einstellungen-variablen-und-dateien).

| Datei im Datenordner | Inhalt |
|---|---|
| `blobs/` | die Videos und Dateien, in verschlüsselten Stücken |
| `wallet_vault.txt`, `wallet_vault.txt.chankeys` | **dein Wallet und alte Kanal-Schlüssel**, mit deinem Passwort verschlüsselt. Weitere Wallets heißen `wallet_vault-2.txt`, `wallet_vault-3.txt` und so weiter |
| `bridge_key.bin` | **der geheime Schlüssel deines Seeders oder deiner Brücke** |
| `kdf/konto.vault` | das Handelskonto, verschlüsselt |
| `node_settings.tsv` | deine Einstellungen |
| `export/` | zusammengesetzte Dateien, nur noch in seltenen Fällen. Der Node liefert sonst direkt aus den Stücken |
| `deleted.tsv` | welche Videos wann und warum gelöscht wurden |

**Neue Version einspielen:** Gibt es eine, meldet es die Glocke, und sie steht auf der Node-Seite. Auf dem Handy kommt eine Mitteilung. Von allein wird
nichts geladen oder installiert. Die Daten bleiben immer liegen. Unter Windows startest du den neuen Installer, auf dem Mac ziehst du die neue App in „Programme“ und ersetzt die alte (macOS hält den ersten Start wieder an), unter Android installierst du
die neue Datei über die alte App, unter Linux ersetzt du die Datei `lbry-oxide`. Auf dem Server: `git pull && cargo build --release && systemctl restart lbry-oxide`.

**Unter Windows deinstallieren:** Setze das Häkchen „Lösche die Anwendungsdaten“ nicht, wenn du den Node noch einmal nutzen willst. Es löscht auch Wallet und Videos.

## 14. Wenn etwas nicht klappt

| Problem | Hinweis |
|---|---|
| Die Seite unter 5580 lädt nicht | Läuft der Node? Beim Server: Ist der SSH-Tunnel offen? |
| Die Seite unter 5582 lädt nicht | Ist **Im Heimnetz öffnen** an, und ist das andere Gerät im selben Netz, nicht im Gast-WLAN? Unter Windows muss auch die Firewall den Node durchlassen: **Netzwerk → Iroh → Wege → Windows-Firewall** |
| Es gibt keine Kontakte ins Netz | Ein paar Minuten warten, dann den UDP-Port in Router und Firewall prüfen |
| Andere finden mich nicht | Ist der Port von außen offen? Unter Windows zuerst **Netzwerk → Iroh → Wege → Windows-Firewall** ansehen. Sonst die Rolle **Seeder** wählen: Andere LBRY Oxide laden dann auch ohne offenen Port bei dir, für die übrigen LBRY-Apps hilft eine Brücke |
| Seeder meldet nichts an | Läuft die Brücke, stimmt ihre ID (genau 64 Zeichen, 0–9 und a–f), sind beide Nodes aktuell? |
| Suche und Kanäle bleiben leer | Der Wallet-Server antwortet nicht. **Einstellungen → Server** zeigt, welcher benutzt wird und ob es Ersatz gibt |
| Es kommt kein Handelspaar | KDF muss laufen. Unter **Paare** lassen sich weitere Coins nachladen |
| Kamera oder Mikrofon gehen nicht | Die Seite über `localhost` öffnen, beim Server also über den Tunnel. Im Heimnetz geht es nicht |

Unter **Node** steht ganz unten **Diagnose kopieren**. Der Text enthält keine Passwörter und keine Schlüssel und hilft bei einer
Fehlermeldung unter [Issues](https://github.com/donpacko-source/lbry-oxide/issues).
