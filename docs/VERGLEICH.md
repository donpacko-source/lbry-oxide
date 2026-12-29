# Was ist neu gegenüber dem lbry-sdk?

> Stand: LBRY Oxide 0.8.1, Dezember 2026. Verglichen mit dem lbry-sdk 0.113.0 (`lbrynet`, letzter Stand auf GitHub: 2. August 2024). Das ist der Dienst,
> der auch in LBRY Desktop die Arbeit macht. [English](COMPARISON.md)

LBRY Oxide ist neu geschrieben und spricht dieselben Protokolle: Wallets, Kanäle und Videos bleiben dieselben, und beide Programme laden voneinander.
Diese Seite geht Bereich für Bereich durch, was dazugekommen ist, was anders läuft und [was das lbry-sdk kann und LBRY Oxide nicht](#15-was-das-lbry-sdk-kann-und-lbry-oxide-nicht).

**[im Test]** heißt: gebaut und geprüft, aber noch von wenigen Menschen benutzt. **[Prototyp]** heißt: kaum erprobt.

## Inhalt

1. [Das Wichtigste zuerst](#1-das-wichtigste-zuerst)
2. [Aufbau und Bedienung](#2-aufbau-und-bedienung)
3. [Weitergeben](#3-weitergeben)
4. [Im Netz gefunden werden](#4-im-netz-gefunden-werden)
5. [Laden und Abspielen](#5-laden-und-abspielen)
6. [Speichern und erhalten](#6-speichern-und-erhalten)
7. [Veröffentlichen](#7-veröffentlichen)
8. [Software und Quellcode](#8-software-und-quellcode)
9. [Feed, Kommentare und Livestreams](#9-feed-kommentare-und-livestreams)
10. [Wallet und Blockchain](#10-wallet-und-blockchain)
11. [Handel und KI-Agenten](#11-handel-und-ki-agenten)
12. [Sicherheit und Privatsphäre](#12-sicherheit-und-privatsphäre)
13. [Gemessen](#13-gemessen)
14. [Was gleich bleibt](#14-was-gleich-bleibt)
15. [Was das lbry-sdk kann und LBRY Oxide nicht](#15-was-das-lbry-sdk-kann-und-lbry-oxide-nicht)
16. [Alle 94 Befehle im Abgleich](#16-alle-94-befehle-im-abgleich)
17. [So wurde verglichen](#17-so-wurde-verglichen)

## 1. Das Wichtigste zuerst

- **Weitergeben geht von jedem Anschluss aus,** auch wenn der Router niemanden hereinlässt.
- **Alles steckt in einem Programm:** Node, Oberfläche, Wallet, Studio, Feed und Handel.
- **Videos und ganze Kanäle lassen sich auf Dauer sichern.** Der Node prüft sie regelmäßig und zeigt, wie viele andere sie noch haben.
- **Feed und Livestreams** laufen von Node zu Node, ohne Server dazwischen.
- **Software** bekommt Projektseiten mit Versionen, README und Quellcode zum Klonen.
- **LBC lassen sich tauschen,** ohne Börse und ohne Verwahrer.
- **Es braucht weniger:** 300 langsame Lader kosten 26 statt 75 MB Arbeitsspeicher, 16 schnelle bekommen ihre Daten rund fünfmal so früh.

## 2. Aufbau und Bedienung

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Bedienung | ein Dienst, den andere Programme mit Befehlen steuern. Eine Oberfläche bringt erst LBRY Desktop mit | eigene Oberfläche im Browser oder als App, deutsch und englisch |
| Fertige Programme | Windows, Mac und Linux für Intel und AMD | dazu Mac mit Apple-Chip, Raspberry Pi und andere ARM64-Geräte, Android und Docker |
| Von anderen Geräten aus | ohne Passwort, also nur auf dem eigenen Gerät sinnvoll | im Heimnetz mit Passwort **[im Test]**, dazu ein Link für Gäste, die nur ansehen dürfen |
| Daten | Dateien und eine Datenbank | nur Dateien |
| Läuft alles? | Befehl `status` | eine Seite, die es in einem Satz sagt, samt Grund, wenn etwas nicht stimmt |
| Aussehen | – | zwei Looks, je hell und dunkel, Schrift und Farben einstellbar |
| Neue Version | – | der Node sieht einmal am Tag bei GitHub nach und sagt Bescheid. Er installiert nichts von selbst, und das Nachsehen lässt sich abschalten |

## 3. Weitergeben

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Der Router lässt niemanden herein | niemand kann bei dir laden | andere LBRY Oxide laden trotzdem direkt bei dir, auch wenn beide hinter einem Router sitzen. Den übrigen LBRY-Apps hilft eine Brücke **[im Test]** |
| Freigabe im Router | UPnP | UPnP oder NAT-PMP, dazu alle 10 Minuten eine Probe von außen |
| Windows-Firewall | selbst einrichten | ein Schalter **[im Test]** |
| IPv6 | nein | ja, zwischen LBRY Oxide |
| Mehrere Geräte an einem Anschluss | jedes braucht einen eigenen offenen Port | stören sich nicht |
| Was du nur ansiehst | wird gespeichert und von selbst angeboten | der Node fragt einmal. Ohne Ja bietet er nichts davon an **[im Test]** |
| Grenzen | nicht einstellbar | Menge am Tag, insgesamt und je Node, dazu Tempo und wie viele zugleich laden dürfen |
| Fertiges an einen Server schicken | jedes fertige Video geht an einen festen Reflector | nur, was du schickst, an den Reflector deiner Wahl |
| Selbst Reflector sein | keine Einstellung dafür | einschalten und festlegen, wie viele GB andere belegen dürfen |

**Neue Rollen:** Eine **Brücke** ist ein Server, der Videos anderer durchreicht, ohne sie zu speichern, zum Beispiel für deine eigenen Geräte zu Hause. Ein
**Helfer** gibt Livestreams weiter. Welche Rollen dein Gerät ausfüllen kann, prüft der Node selbst.

## 4. Im Netz gefunden werden

Beide tragen je Video zwei Einträge ins Verzeichnis des Netzes ein (DHT): einen für die Beschreibung, einen für das erste Stück.

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Viele Einträge | höchstens zehn zugleich, für jeden eine eigene Suche | gesammelt: 5.016 Einträge in 96 Sekunden (gemessen am 22. Dezember) |
| Erneuern | alle 12 Stunden | alle 6 Stunden |
| Wo sie liegen | auch bei Nodes, zu denen Fremde gar nicht durchkommen | nur bei Nodes, die für alle erreichbar sind |
| Kontrolle | zählt, wie viele Nodes zugesagt haben | sucht alle 5 Minuten ein eigenes Video, wie es ein Fremder tun würde. Findet es niemand, trägt er es neu ein |
| Neue Internet-Adresse | die Einträge ziehen erst bei der nächsten Erneuerung nach | der Node merkt es in Minuten und trägt alles sofort neu ein |
| Nodes ohne offenen Port | tragen sich ein, sind aber nicht erreichbar | haben einen eigenen Eintrag, mit dem andere LBRY Oxide sie direkt erreichen **[im Test]** |
| Wie groß ist das Netz? | – | Zensus: wie viele LBRY Oxide es gibt, wer wann lief, was es nur einmal gibt **[im Test]** |

## 5. Laden und Abspielen

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Stücke eines Videos | eines nach dem anderen. Bis zu vier Anbieter liefern dasselbe Stück um die Wette | jeder Anbieter liefert zur selben Zeit ein anderes Stück |
| Beginn | das erste Stück | das erste Stück allein über die Leitung, dann das letzte, das viele Player vor dem Start brauchen, dann der Rest |
| Springen | lädt ab der neuen Stelle | ebenso, die Stelle hat Vorrang vor allem anderen |
| Feste Server | nach 2 Sekunden | sofort, gleichzeitig mit der Suche im Netz |
| Langsame Anbieter | nach 30 Sekunden je Stück ist Schluss, auch wenn noch Daten kommen | Schluss ist erst, wenn in 20 Sekunden keine 64 KB ankommen |
| Datei speichern | legt eine zweite, lesbare Kopie an | liefert sie direkt aus den Stücken, ohne zweite Kopie |
| Ganzer Kanal | – | ein Video nach dem anderen, auch wenn die Seite zu ist und der Kanal 30.000 Videos hat |

Dazu gekommen sind Shorts, Artikel, Bücher, Musik und Fotos als eigene Bereiche, eigene Listen, Weiterschauen und eine Karte, von wo die Stücke kommen.

## 6. Speichern und erhalten

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Auf Dauer sichern | – | ein Video oder ein ganzer Kanal, auch was später dazukommt. Wird nie von selbst gelöscht, alle 30 Tage geprüft, und du siehst, wie viele andere es noch haben **[im Test]** |
| Defekte Dateien | sieht nur nach, ob eine Datei da ist und wie groß sie ist | liest nach und nach alles, vergleicht die Prüfsummen und holt Ersatz aus dem Netz |
| Limit erreicht | löscht die ältesten einzelnen Stücke. Videos bleiben dabei halb liegen | lädt nichts Neues mehr oder löscht, wenn du willst, ganze Videos: zuerst nur Gesehenes, nie Gesichertes oder eigene Uploads |
| Dem Netz helfen, wenn du willst | lädt Stücke, die zufällig zur eigenen Kennung passen | lädt gezielt Videos, die kaum noch jemand anbietet |
| Sehr große Bestände | alle Stücke in einem Ordner. Auf üblichen Linux-Platten ist er bei rund 8 TB voll | verteilt sie auf Unterordner. Mit künstlichen Daten geprüft: 6 TB mit höchstens 126 MB RAM **[im Test]** |
| Anderes Laufwerk | Ordner ändern und neu starten | umziehen im laufenden Betrieb, mit geprüfter Kopie **[im Test]** |
| Absturz beim Schreiben | schreibt gleich unter dem richtigen Namen | schreibt daneben, prüft und benennt dann um |
| Was wurde gelöscht? | – | eine Liste: was, wann und warum |

## 7. Veröffentlichen

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Eine Datei | ein Befehl mit allen Angaben | hineinziehen. Der Node erkennt, was es ist, und zeigt die nächsten Schritte |
| Viele Dateien | je Datei ein Befehl | ein ganzer Ordner auf einmal, Angaben aus Dateinamen oder einer CSV-Datei |
| Bearbeiten | rechnet ein Video um, wenn FFmpeg installiert ist | Studio: schneiden, teilen, verbinden, Hochformat, Text, Filter, Rahmen, Untertitel, Logo, Bildschirm und Kamera aufnehmen. FFmpeg richtet der Node ein **[im Test]** |
| Von YouTube | – | der ganze Kanal aus deinem Export von Google, das älteste zuerst, auf Wunsch mit dem alten Datum, nie teurer als deine Grenze **[im Test]** |
| Kosten | Vorschau auf Wunsch | stehen immer vor dem Senden da |
| Vorschau&shy;bild | die Adresse eines Bildes, das schon im Netz liegt | ebenso, oder ein eigenes Bild, das dein Node ausliefert, wenn er von außen erreichbar ist |
| Sehr große Dateien | bis rund 22 GB, mehr fasst das Format nicht | ab 20 GB teilt der Node sie auf, die Teile gehören sichtbar zusammen |
| Später ändern | jede Angabe, je Eintrag ein Befehl | Titel, Text, Schlagworte, Preis, Lizenz, Vorschaubild und Datei, auch viele Einträge auf einmal. Playlists und Kanäle ebenso **[im Test]** |
| Überblick | Befehle zum Auflisten | Kalender, Playlists, Aufrufe über deinen Node **[im Test]** |

## 8. Software und Quellcode

Das lbry-sdk kennt nur einzelne Dateien. LBRY Oxide macht aus zusammengehörigen Dateien eine Projektseite **[im Test]**:

- **Release:** alle Dateien einer Version auf einmal, die passende Datei für das Gerät vorn, mit SHA-256.
- **README** in beliebiger Länge, mit früheren Fassungen und Entwurf.
- **Quellcode** mit allen Zweigen und dem ganzen Verlauf. Andere holen ihn mit `git clone` direkt von deinem Node.
- **Diskussion** mit Fehlerberichten, Ideen und Fragen.
- **Spiegel** für GitHub-Projekte, **Warnung** vor einer zurückgezogenen Version, **Hinweis**, wenn es eine neuere gibt.

Die Einträge sind gewöhnliche LBRY-Einträge. Andere LBRY-Apps zeigen sie als einzelne Dateien.

## 9. Feed, Kommentare und Livestreams

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Kommentare | signiert sie nur, den Rest macht LBRY Desktop | lesen, schreiben, bewerten und löschen, über den Kommentar-Server von Odysee oder einen anderen |
| Feed | – | kurze Beiträge, Antworten, Likes, Zitate und Bilder, signiert mit deinem LBRY-Kanal. Sie gehen von Node zu Node, ein Archiv gibt es nicht **[im Test]** |
| Livestreams | – | Kamera oder Bildschirm senden. Zuschauer geben den Stream weiter und sehen ihn 5 bis 10 Sekunden später **[im Test]** |
| Sperren | – | Kanäle sperren und den Sperrlisten anderer folgen |

## 10. Wallet und Blockchain

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Datei auf der Platte | offen lesbar, bis du ein Passwort setzt | immer mit deinem Passwort verschlüsselt |
| Zahlen | ist das Wallet offen, zahlt jeder Befehl ohne Rückfrage | jede Zahlung zeigt Betrag und Gebühr und braucht das Passwort. Obergrenze je Zahlung: 50 LBC, einstellbar |
| Umziehen | liest seine eigenen Dateien | übernimmt die 12 Wörter, Wallet-Dateien und Kanal-Schlüssel aus LBRY Desktop |
| Wallet-Server fällt aus | nimmt den schnellsten aus einer Liste | sucht einmal am Tag Ersatz und prüft ihn vorher: richtige Blockchain, aktueller Block, richtige Treffer **[im Test]** |
| Eigene Blockchain | von Hand einrichten | lbcd, der volle Knoten, mit einem Klick **[im Test]** |
| Mehrere Wallets | in einem Node, dazu mehrere Konten je Wallet | in einem Node, jedes mit eigenem Passwort. Umschalten oben am Namen **[im Test]** |
| Verlauf | als Befehl, seitenweise | alle Zahlungen, auch als Tabelle (CSV) mit dem Guthaben nach jeder Zahlung |
| Supports | ein Befehl | eine Liste, du holst sie mit einem Knopf zurück |

Beide rechnen die Blockchain-Beweise selbst nach und glauben dem Server nicht blind. Nur die Handy-App von LBRY Oxide lässt das aus, weil sie dafür rund
480 MB laden müsste.

## 11. Handel und KI-Agenten

Beides gibt es im lbry-sdk nicht.

- **Handel [Prototyp]:** LBC direkt mit einem anderen Menschen tauschen, zum Beispiel gegen LTC, DOGE oder BTC. Beide Zahlungen werden auf ihren Blockchains
  gesperrt und zusammen freigegeben oder gar nicht (Atomic Swap). Dazu Orderbuch, Verlauf, Portfolio und Preisalarme. Das ist echtes Geld und dein eigenes
  Risiko. Erprobt sind bisher zwei kleine Swaps zwischen LBC und LTC.
- **KI-Agenten [im Test]:** Eine KI bekommt einen eigenen Schlüssel mit einem von vier Rechten, vom bloßen Lesen bis zum eigenen Node mit eigenem Wallet. An deine
  12 Wörter kommt sie nie. Ab Werk ist alles aus.

## 12. Sicherheit und Privatsphäre

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Statistik an den Hersteller | möglich, ab Werk aus | nicht eingebaut |
| Wer lädt zu viel oder blockiert? | keine Grenze, wie viele sich verbinden | Grenzen je Sitzung, je Adresse und je Tag, einzelne Seeder lassen sich sperren |
| Anonym | nicht einstellbar | Anonym-Modus über Tor, mit weniger Funktionen **[im Test]** |

**In beiden Programmen gilt:** Wer weitergibt, steht mit seiner IP-Adresse im Netz und ist rechtlich Anbieter.

## 13. Gemessen

In einer Testumgebung mit zwei Kernen und nachgebildeten Leitungen, gegen den Blob-Server aus lbry-sdk 0.113.0. Es sind Hinweise, keine Benchmarks.

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Antwort nach einer Ruhepause | 0,90 ms | 0,62 ms |
| 2 MB, wiederholt | 0,52 ms | 0,45 ms |
| 16 Lader gleichzeitig | 8,0 bis 8,5 ms | 1,3 bis 1,7 ms |
| 48 Lader gleichzeitig | 29 bis 30 ms | 5,3 bis 6,2 ms |
| Arbeitsspeicher bei 300 langsamen Ladern | 75 MB | 23 bis 26 MB |
| Rechenzeit je GB | 115 bis 129 ms | 109 bis 117 ms |

**Langsamer** ist LBRY Oxide, wenn es ein Stück zum ersten Mal ausliefert: 3,7 statt 0,55 ms für 2 MB, weil es vorher die Prüfsumme nachrechnet. Auf
einer Leitung mit 300 Mbit/s macht das 0,2 von 88 ms aus.

**Nicht gegen das lbry-sdk gemessen** ist der Rest: das Laden ganzer Videos, der Start und das Verhalten mit fremden Nodes im Internet. Alle Zahlen und was noch
nicht belegt ist: [Technik, Abschnitt 11](TECHNIK.md#11-messungen).

## 14. Was gleich bleibt

- Das Format der Videos, ihre Verschlüsselung und alle Prüfsummen.
- Das Protokoll, mit dem Nodes Stücke austauschen, und das Verzeichnis (DHT).
- Einträge auf der Blockchain: Kanäle, Videos, Reposts, Unterstützungen und Playlists.
- Die 12 Wörter und die Adressen daraus.

Ein Video von LBRY Oxide läuft in jeder LBRY-App, und umgekehrt.

## 15. Was das lbry-sdk kann und LBRY Oxide nicht

- **Programme, die `lbrynet` steuern,** laufen nicht mit LBRY Oxide. Es hat eine eigene Schnittstelle, die 94 Befehle des lbry-sdk versteht es nicht.
- **Mehrere Konten in einem Wallet.** In LBRY Oxide ist jedes Konto ein eigenes Wallet, und aktiv ist immer eins.
- **Wallet und Einstellungen zwischen Geräten abgleichen.**
- **Preise in US-Dollar oder Bitcoin** beim Veröffentlichen. LBRY Oxide verkauft nur in LBC. Kaufen kann es in LBC und US-Dollar, nicht in Bitcoin.
- **Orte** in Einträgen angeben. **Sprache, Autor und Datum** eines Eintrags stehen in LBRY Oxide nach dem Veröffentlichen fest.
- **Kanal-Schlüssel ausgeben,** damit ein anderes Programm sie einliest.
- **Einzelne Münzen verwalten** und Buchungen im Programm auswerten. Dafür gibt es in LBRY Oxide die Tabelle.
- **Die Suche mit allen Filtern.** LBRY Oxide bietet eine feste Auswahl.
- **BitTorrent,** UDP-Tracker und Messwerte für Prometheus.

Das lbry-sdk ist außerdem seit Jahren im Einsatz. LBRY Oxide ist jung, und vieles darin haben erst wenige Menschen benutzt.

## 16. Alle 94 Befehle im Abgleich

**Ja** heißt: Die Funktion gibt es, bedient über die Oberfläche. Der Befehl selbst wird nicht verstanden.

| Befehle des lbry-sdk | In LBRY Oxide |
|---|---|
| `status`, `version`, `resolve`, `get`, `stop`, `ffmpeg_find` | ja |
| `settings_get`, `settings_set`, `settings_clear` | ja |
| `preference_get`, `preference_set`, `sync_hash`, `sync_apply` | nein, es gibt keinen Abgleich zwischen Geräten |
| `wallet_create`, `wallet_import`, `wallet_balance`, `wallet_status`, `wallet_lock`, `wallet_unlock`, `wallet_encrypt`, `wallet_send`, `wallet_remove`, `wallet_reconnect` | ja |
| `wallet_list`, `wallet_add` | ja **[im Test]** |
| `wallet_export`, `wallet_decrypt` | nein. Ein Wallet hat immer ein Passwort |
| `account_balance`, `account_send` | ja, für das aktive Wallet |
| `account_list`, `account_create`, `account_add`, `account_remove` | ja, jedes Konto als eigenes Wallet **[im Test]** |
| `account_set`, `account_max_address_gap`, `account_fund`, `account_deposit` | nein |
| `address_list`, `address_unused` | ja |
| `address_is_mine` | nein |
| `file_list`, `file_delete`, `file_save` | ja, unter Bibliothek |
| `file_set_status` | ja: anhalten und fortsetzen **[im Test]** |
| `file_reflect` | ja, unter Netzwerk → Reflector |
| `blob_reflect`, `blob_reflect_all` | nein, nur ganze Videos |
| `purchase_list`, `purchase_create` | ja, bei Preisen in LBC und US-Dollar |
| `claim_list`, `channel_list`, `stream_list` | ja, unter Mein Kanal und Creator |
| `claim_search` | teilweise, mit fester Auswahl an Filtern |
| `support_sum` | nein |
| `channel_create`, `channel_update`, `channel_import` | ja |
| `channel_abandon` | ja **[im Test]** |
| `channel_export`, `channel_sign` | nein |
| `channel_new` | dort veraltet und ohne Funktion |
| `publish`, `stream_create`, `stream_repost`, `stream_abandon`, `stream_cost_estimate` | ja |
| `stream_update` | ja, außer Sprache, Autor, Datum und Ort **[im Test]** |
| `collection_create`, `collection_list`, `collection_resolve` | ja, als Playlists **[im Test]** |
| `collection_update`, `collection_abandon` | ja **[im Test]** |
| `support_create`, `support_list`, `support_abandon` | ja |
| `transaction_list` | ja |
| `transaction_show`, `txo_list`, `txo_spend`, `txo_sum`, `txo_plot`, `utxo_list`, `utxo_release` | nein |
| `blob_get`, `blob_delete`, `blob_list`, `blob_clean` | ja, als ganze Videos |
| `blob_announce` | geschieht von selbst |
| `peer_list` | ja, je Video |
| `peer_ping`, `routing_table_get` | nein. Die Zahl der Kontakte steht unter Netzwerk |
| `tracemalloc_enable`, `tracemalloc_disable`, `tracemalloc_top` | nein. Den Speicher zeigt die Diagnose |

## 17. So wurde verglichen

Am 28. Dezember 2026 wurde der Quellcode des lbry-sdk Bereich für Bereich gelesen (Stand `e7666f4`): alle Befehle, alle Einstellungen, DHT, Austausch der
Stücke, Speicher, Wallet, Veröffentlichen und die Hintergrunddienste. Die Aussagen über das lbry-sdk stammen daraus und gelten für seine Voreinstellungen. Davor wurden
alle 1.806 Issues und 626 ältere Commits durchgesehen, um alte Fehler nicht zu wiederholen: [Technik, Abschnitt 12](TECHNIK.md#12-abgleich-mit-dem-lbry-daemon).

Stimmt etwas nicht? Dann sag es bitte unter [Issues](https://github.com/donpacko-source/lbry-oxide/issues).
