# LBRY Oxide: Technik

Für alle, die den Node verstehen, mit ihm sprechen oder an ihm bauen wollen. Die Bedienung steht im [HANDBUCH.md](HANDBUCH.md). English
version: [TECHNICAL.md](TECHNICAL.md).

Stand: Version 0.8.1, Dezember 2026. **[im Test]** heißt: gebaut und auf den Geräten des Betreuers in Betrieb, aber noch nicht mit vielen
unabhängigen Nodes erprobt. Was gemessen ist und was nicht, steht in Abschnitt 11.

## Inhalt

1. [Aufbau auf einer Seite](#1-aufbau-auf-einer-seite)
2. [Brückenprotokoll](#2-brückenprotokoll)
3. [Streams: Format und Abspielen](#3-streams-format-und-abspielen)
4. [Speichern und Ausliefern](#4-speichern-und-ausliefern)
5. [Ankündigen und Suchen im DHT](#5-ankündigen-und-suchen-im-dht)
6. [Wallet-Server](#6-wallet-server)
7. [Feed und Livestreams](#7-feed-und-livestreams)
8. [Einträge für Software](#8-einträge-für-software)
9. [Zensus](#9-zensus)
10. [Einstellungen, Variablen und Dateien](#10-einstellungen-variablen-und-dateien)
11. [Messungen](#11-messungen)
12. [Abgleich mit dem LBRY-Daemon](#12-abgleich-mit-dem-lbry-daemon)
13. [Selbst bauen](#13-selbst-bauen)
14. [Fahrplan](#14-fahrplan)

## 1. Aufbau auf einer Seite

**Problem.** Das LBRY-Netz trägt nur, wer von außen erreichbar ist. Handys, Laptops und alles hinter einem Router oder im Mobilfunk (CGNAT)
kann zuschauen, aber nicht mithelfen. An den LBRY-Apps lässt sich das nicht ändern.

**Idee.** Das LBRY-Netz bleibt, wie es ist. Daneben kommt eine dünne Schicht über [iroh](https://github.com/n0-computer/iroh) (QUIC), mit der auch
nicht erreichbare Nodes mitmachen.

```mermaid
flowchart LR
  A["LBRY-App"] -- "1 sucht im DHT" --> D(("LBRY-DHT"))
  D -- "2 Adresse der Brücke" --> A
  A -- "3 fragt per TCP" --> B["Brücke<br/>öffentliche IP"]
  S["Seeder<br/>Handy oder PC hinter Router"] -- "baut die Verbindung auf (iroh)" --> B
  B -- "4 holt den Blob" --> S
  B -- "kündigt die Videos an" --> D
```

| Baustein | Was es ist | Wo |
|---|---|---|
| Node | ein Programm: DHT, Blob-Server, Reflector, Wallet, Veröffentlichen, Oberfläche | `src/`, `lbry-dht/` |
| Oberfläche | eine eingebettete Seite, Deutsch und Englisch, gebaut aus kleinen Teilen | `ui/`, `src/ui.rs` |
| Seeder und Brücke | Verbindung über iroh, Verzeichnis und Auslieferung | `src/net/bridge_core.rs`, `src/net/bridge_iroh.rs` |
| Feed und Live | signierte Beiträge und Livestreams zwischen Nodes | `src/social/` |
| Software | Projektseiten, Releases, Quellcode mit `git clone` | `src/content/` |
| Handel | Bedienung des Komodo DeFi Framework, eines eigenen Programms | `src/trade/` |
| Apps | Windows und macOS (Tauri), Android (Kotlin), der Node läuft jeweils in der App | `app/`, `android/` |
| Docker | ein Image für x86-64 und ARM64, gebaut aus den fertigen Programmen des Releases | `docker/`, `compose.yaml` |

**Regeln**

1. Das LBRY-Protokoll wird nicht verändert. Alles Neue hat einen eigenen Port oder Protokollnamen.
2. Weder Brücke noch Seeder wird geglaubt. Jeder Blob wird mit SHA-384 geprüft.
3. Eine Brücke speichert ohne ausdrückliche Einstellung nichts.
4. Jede Rolle ist freiwillig und hat Tageslimits. Zum Zuschauen braucht niemand einen offenen Port.
5. Die Dateien im Ordner `blobs` sind der Zustand. Eine Datenbank gibt es nicht.

**Welchen Weg ein Node nimmt,** entscheidet eine Stelle (`src/net/way.rs`):

| Rolle | erreichbar | nicht erreichbar | nicht prüfbar |
|---|---|---|---|
| Nur direkt | direkt | gar nicht, mit `share_watched` von Node zu Node | direkt, mit `share_watched` auch von Node zu Node |
| Seeder | direkt, ohne Brücke | von Node zu Node (2.7, Punkt 4) und über eine Brücke | direkt, wenn der Router den Port bestätigt hat, sonst wie nicht erreichbar |
| Seeder, „Immer über eine Brücke“ | Brücke | Brücke | Brücke |
| Brücke | direkt | direkt, mit Warnung | direkt |
| Zuschauer-Modus, Handy ohne Rolle | gar nicht, mit `share_watched` von Node zu Node | ebenso | ebenso |

Erreichbar heißt: Eine Brücke konnte zurückrufen (alle 10 Minuten), oder in der letzten halben Stunde kam wirklich eine Verbindung aus dem
Internet an. Erst drei Fehlproben in Folge schalten um. Wer nicht erreichbar ist, trägt sich nicht als gewöhnlicher Anbieter ins DHT ein. Ein Handy
tut das nie; für ein altes Handy, das zu Hause als Server läuft, hebt `LBRY_DHT_ANNOUNCE=1` das auf.

**Verträglichkeit.** DHT, Blob-Austausch und Reflector sprechen dasselbe Protokoll wie das LBRY-SDK. Ein vorhandenes Wallet (12 Wörter oder Datei)
behält Adressen, Guthaben und Kanäle.

## 2. Brückenprotokoll

So sprechen Nodes über iroh miteinander. Andere Programme dürfen sich daran anschließen. Quelle: `src/net/bridge_core.rs` (Nachrichten, Register, Grenzen)
und `src/net/bridge_iroh.rs` (Anbindung an iroh). Die Protokollnamen mit `lbry-node` bleiben, auch wenn das Programm anders heißt.

### 2.1 Grundlagen

| Eigenschaft | Wert |
|---|---|
| Transport | iroh (QUIC), Verbindung über die Endpunkt-ID (öffentlicher Schlüssel, Ed25519), Hole-Punching, sonst Relay |
| ALPN | `lbry-node/bridge/0` |
| Aufbau | Je Anfrage ein bidirektionaler QUIC-Stream: eine Textzeile Anfrage, eine Textzeile Antwort, danach ggf. Daten |
| Zeichensatz | UTF-8, Zeilenende `\n` (ein `\r` davor wird ignoriert) |
| Hashes | SHA-384 als 96 Zeichen Hex, nur Kleinbuchstaben |
| Größte Zeile | 64 KiB, ohne Blob-Daten |
| Hashes je Nachricht | höchstens 500 |
| Größter Blob | 2 MiB |

Die Endpunkt-ID eines Nodes steht in `bridge_id.txt`, der geheime Schlüssel in `bridge_key.bin` (im Datenordner des
Nodes). Wer den Schlüssel verliert, bekommt beim nächsten Start eine neue ID.

### 2.2 Rollen im Protokoll

- **Seeder:** ein Node, der Blobs hat und sich bei einer Brücke einwählt (ausgehend, also ohne offenen Port).
- **Brücke:** ein Node mit öffentlicher IP, der Seeder aufnimmt, ihre Hashes verwaltet und Anfragen beantwortet.
- **Fragender:** ein Node oder die Brücke selbst, die wissen will, wer einen Hash hat.

Die Brücke selbst kann zwei Aufgaben haben (siehe Abschnitt 1): als **Verzeichnis** beantwortet sie `WHO`,
als **Onramp** holt sie Blobs per `GET` und liefert sie an LBRY-Apps über das TCP-Protokoll aus. In Version 0
lassen sich beide Aufgaben einzeln einschalten.

### 2.3 Anfragen

| Anfrage | Richtung | Bedeutung |
|---|---|---|
| `HAVE <hash> [<hash> …]` | Seeder → Brücke | „Ich habe diese Blobs.“ Gemeint sind alle Blobs, die der Seeder im Ordner `blobs/` hat (SD-Blobs und Inhaltsblobs), je ein Hash. |
| `HELLO vid1` | Seeder → Brücke | „Ich melde ganze Videos.“ Antwortet die Brücke mit `OK`, nutzt der Seeder `VID` statt `HAVE`. Ältere Brücken antworten mit `NO`; dann meldet der Seeder wie bisher jeden Blob. |
| `VID <sd> <head> [<sd> <head> …]` | Seeder → Brücke | „Diese Videos habe ich vollständig.“ Je Video der SD-Blob und der erste Blob, höchstens 250 Videos je Nachricht. |
| `HAS <hash>` | Brücke → Seeder | „Hast du diesen Blob?“ Nur wenn die Brücke den Blob keinem Video zuordnen kann, zum Beispiel nach einem Neustart. |
| `GONE <hash> [<hash> …]` | Seeder → Brücke | „Diese Blobs habe ich nicht mehr.“ |
| `WHO <hash>` | Fragender → Brücke | „Wer hat diesen Hash?“ |
| `GET <hash>` | Brücke → Seeder | „Gib mir diesen Blob.“ |
| `PING` | beide Richtungen | Lebenszeichen |

Beispiel (Zeilen gekürzt):

    HAVE 5c6e…a1 77d0…3f
    OK

### 2.4 Antworten

| Antwort | Bedeutung |
|---|---|
| `OK` | erledigt (auf `HAVE`, `GONE`, `PING`) |
| `PEERS <id> [<id> …]` | auf `WHO`: Endpunkt-IDs (Hex) der verbundenen Seeder, die den Hash haben. Kann leer sein. |
| `BLOB <n>` | auf `GET`: es folgen genau `n` Bytes Blob-Daten |
| `NO <Grund>` | abgelehnt oder nicht vorhanden. Der Grund ist freier Text ohne Zeilenumbruch |

Nach `BLOB <n>` sendet der Absender genau `n` Bytes und beendet den Stream. Der Empfänger **muss** den Blob prüfen:
SHA-384 über die Daten muss dem angefragten Hash entsprechen. Passt er nicht, ist das ein Fehlversuch des Absenders.

### 2.5 Grenzen und Schutz

Die Brücke setzt diese Grenzen durch (Standardwerte, `Limits` in `bridge_core.rs`):

| Grenze | Wert |
|---|---|
| Gleichzeitig verbundene Seeder | 256 |
| Einträge je Seeder | 1.000.000 (Einstellung `bridge_cap_hashes`). Ein Video braucht 2 Einträge, bei älteren Seedern einen je Blob. Ist die Grenze erreicht, antwortet die Brücke mit `NO voll`. |
| Einträge insgesamt | ein Zehntel des Arbeitsspeichers bei 100 Bytes je Eintrag, mindestens 200.000, höchstens 20 Millionen |
| Fehlversuche bis zur Sperre | 5 (falscher Hash, Zeitüberschreitung) |
| Anfragen je Minute und Endpunkt-ID | 120 (darüber `NO zu viele Anfragen`, über 360 wird die Verbindung getrennt) |
| Leerlauf, danach Verbindung getrennt | 120 Sekunden |
| Wartezeit auf einen Seeder bei `GET` | standardmäßig 25 Sekunden (Einstellung `bridge_seeder_timeout`, 5 bis 40 s) |

- Gesperrte Endpunkt-IDs stehen in `bridge_banned.txt`.
- Der Seeder hat ein **Tageslimit** für ausgelieferte Daten (Einstellung `seed_mb_day`, Standard 2048 MB, `0` heißt
  unbegrenzt).
- Die Brücke ist nicht vertrauenswürdig für Inhalte: Alles, was ankommt, wird per Hash geprüft.
- Die Brücke sieht, **welche Hashes ein Seeder hat**, und die IP-Adresse des Seeders, wenn keine Relay-Verbindung
  besteht. Siehe Datenschutz im [Handbuch](HANDBUCH.md#12-datenschutz-und-sicherheit).

**Warum 25 Sekunden?** Seeder im Mobilfunk (gemessen 4 bis 9 Mbit/s im Upload) brauchen für einen Blob zu 2 MiB bis etwa 32 s, solange der Weg noch
warmläuft. LBRY-Apps geben nach 30 s auf (`blob_download_timeout` im LBRY-SDK), deshalb liegt die Obergrenze bei 40 s.

### 2.6 Ablauf: LBRY-App holt einen Blob über die Brücke

1. Der Seeder verbindet sich mit der ID der Brücke und sendet `HELLO vid1`, danach je Video `VID <sd> <head>` (an ältere Brücken `HAVE <Blob-Hashes>`; alle 30 Sekunden gleicht er seinen Ordner `blobs/` ab und meldet nur Neues, Entferntes mit `GONE`). Einen fertigen Download meldet er sofort.
2. Die Brücke trägt die Hashes in ihre Ankündigung im LBRY-DHT ein (`announceable()`), mit der eigenen IP.
3. Eine LBRY-App sucht den Hash im DHT, findet die Brücken-IP und fragt sie per TCP-Blob-Protokoll an.
4. Die Brücke sendet `GET <Blob-Hash>` an einen passenden Seeder, prüft die Antwort und reicht den Blob weiter.

#### Durchleit-Modus (`onramp_keep` = 0, Standard)

Die Brücke speichert die Blobs nicht, die sie für LBRY-Apps holt. Ein Stream wird als Folge von Blobs zu 2 MiB
angefordert, deshalb **holt die Brücke voraus** in einen RAM-Puffer (`onramp_prefetch_mb`, Standard 256, höchstens 4096):
bis zu 32 Blobs parallel, 60 s je Blob; Einträge im Puffer verfallen nach 5 Minuten; nachdem der Client getrennt hat,
bedient die Brücke bis zu 90 s lang weiter, was schon angefragt war. Nichts wird auf die Platte geschrieben. Mit
`onramp_keep` = 1 werden die Blobs stattdessen in einem Zwischenspeicher behalten (siehe 2.7, Punkt 6).

Bei `WHO` fragt ein iroh-Knoten die Brücke direkt und bekommt Endpunkt-IDs. (Verbindungen von Node zu Node
stehen in 2.7.)

### 2.7 Auffinden, Verbindung von Node zu Node und Limits [im Test]

Nichts davon ändert das Protokoll `lbry-node/bridge/0`. Neue Dinge haben eigene Namen.

1. **Rollen getrennt:** „Verzeichnis“ (`HAVE`, `GONE`, `WHO`) und „Onramp“ (`GET` für LBRY-Apps mit Tageslimit
   und Bandbreitengrenze) werden einzeln eingeschaltet. Ein Verzeichnis ohne Onramp liefert nichts an LBRY-Apps aus.
2. **Auffinden von Brücken:**
   - Ankündigung im LBRY-DHT unter `SHA-384("lbry-node-bridge-v1")`, nach dem Muster des Reflector-Schlüssels.
     Das DHT speichert nur die IP. Nur Brücken mit erkannter öffentlicher IP kündigen an (alle 20 Minuten).
   - **Hello-Port** (TCP 5568, änderbar mit `LBRY_BRIDGE_HELLO_PORT`): Nach dem Verbinden schickt die Brücke eine Zeile
     `LBRYBRIDGE 0 <ID> [adresse,adresse,...]` und schließt. `<ID>` ist die iroh-ID (64 Zeichen Hex), danach bis zu
     8 andere bekannte Brücken (Peer-Austausch, eine Stufe). Der Hello-Port läuft nicht auf dem Blob-Port.
     Die ID wird nicht geglaubt: Beim iroh-Verbindungsaufbau gehört der Schlüssel zur ID, eine falsche ID verbindet nie.
     Nimmt die Brücke nur Eingeladene an, folgt die Zeile `ACCESS invited`. Seeder, die ihre Brücken selbst suchen, versuchen
     es dort nicht. Ältere Nodes überlesen die Zeile.
   - Zusätzlich `bridges.txt` (eine Adresse `ip[:port]` oder eine ID je Zeile, `#` für Kommentare) und die von Hand
     eingetragene ID auf der Karte. Adressen aus `bridges.txt` dürfen privat sein, Adressen aus DHT und Austausch nie.
3. **Mehrere Brücken je Seeder:** Ein Seeder hält bis zu 3 Verbindungen zu verschiedenen Brücken. Eine Verbindung gibt nach
   5 Fehlversuchen in Folge auf, dann sucht der Seeder Ersatz. Ohne eingetragene ID sucht er alle selbst.
4. **Von Node zu Node, ohne Brücke und ohne offenen Port** (`src/net/mesh.rs`):
   - **Eintrag:** Ein Seeder, den von außen niemand erreicht, trägt jedes vollständige Video ins LBRY-DHT ein, unter dem Schlüssel
     `SHA-384("lbry-oxide iroh-seeder v1" + SD-Hash)`, der Hash dabei als 48 Byte. Unter dem gewöhnlichen Schlüssel fänden ihn auch
     andere LBRY-Programme und wählten vergeblich seinen TCP-Port. Ein Eintrag hat dort immer 54 Byte: IPv4 (setzt der Node, der ihn
     speichert), Port, Node-ID. Statt der Node-ID stehen hier die iroh-ID (32 Byte) und die IPv6-Adresse (16 Byte, nur Nullen: keine),
     als Port der UDP-Port von iroh. Erneuert wird alle 6 Stunden.
   - **Suche:** Für jedes Video sucht ein Node unter beiden Schlüsseln zugleich. Dazu kommen Seeder, die auf „Wer hat das noch?“
     geantwortet haben.
   - **Laden:** ALPN `lbry-node/direct/0`, je Stück ein Stream mit `GET` (2.4), auch `PING` geht. Der Ladende prüft jedes Stück mit
     SHA-384. Er benutzt einen eigenen Endpunkt mit Zufallsschlüssel, der nirgends eingetragen wird und sich nach zwei Minuten ohne Arbeit
     schließt.
   - **Nur direkt:** Die Vermittlungsserver von iroh helfen beim Verbinden, Videodaten gehen nicht darüber. Beide Seiten prüfen das vor
     jedem Stück und brechen ab, wenn der direkte Weg mittendrin verloren geht. Entsteht in 8 Sekunden kein direkter Weg, lädt der Node
     woanders. Das passiert vor allem, wenn eine Seite kein IPv6 hat und ihr Router für jedes Ziel einen anderen Port nimmt, wie in
     manchen Mobilfunknetzen.
   - **Grenzen:** dieselben wie am Blob-Port (`max_sessions`, `peer_daily_gb`, `seed_mb_day`), dazu höchstens 4 Stücke zugleich je
     Besucher.
   - **Schalter:** `seed_direct` für Seeder, `share_watched` für alle anderen („Was du schaust, auch weitergeben?“), `load_direct` fürs Laden. Beide Seiten sehen dabei die Adresse des anderen, wie bei jedem
     Laden im LBRY-Netz. Mit „Immer über eine Brücke“ gibt der Node auf diesem Weg nichts ab. Wer schon Seeder war, bevor es ihn gab,
     wird einmal gefragt. Ein Handy ohne Rolle gibt nur im WLAN ab (oder mit `mobile_data` = 1), und dort gilt die Vorgabe von `seed_mb_day`.
     Was heute schon abging, steht in `seed_days.txt`, ein Neustart setzt das Limit also nicht zurück.
   - **Geprüft** im nachgebauten Netz mit zwei Haushalten hinter geschlossenen Routern: Laden, 25 Sekunden Ausfall, Neustart des Seeders.
     Im echten Netz am 27. Dezember zwischen Rechnern bei GitHub: Zwei boten je ein Video an, ein Seeder und einer ohne Rolle mit
     `share_watched`. Linux, Windows und Mac fanden beide über das DHT und luden alles direkt, ohne offenen Port. Das wiederholt
     `.github/workflows/direkt.yml`. Zwischen Heimanschlüssen und im Mobilfunk ist es noch nicht erprobt.
5. **Grenzen je Brücke:** höchste Zahl Seeder, höchste Zahl Blobs je Seeder, Bandbreite des Onramps gesamt und je
   Seeder (kbit/s). Je Seeder lässt sich das einzeln überschreiben und ein Seeder sperren (`bridge_seeders.tsv`:
   ID, Name, Obergrenze, kbit/s, gesperrt). Änderungen gelten nach höchstens 30 Sekunden, ohne Neustart.
   Pro Client-IP begrenzt der Blob-Server schon heute (`peer_daily_gb`).
   Die Bandbreite hält die Brücke ein, indem sie nur so schnell liest. Alle Stücke, die gerade unterwegs sind, teilen sie sich. Bräuchte ein Stück
   dadurch länger als `bridge_seeder_timeout`, fragt die Brücke den nächsten Seeder. Was Nodes direkt voneinander laden, läuft nicht über die Brücke.
   **Was ein Seeder anbietet:** Der Betreiber kann eine Liste mit Name, Art und Größe jeder Datei öffnen („Items anzeigen“). Die Namen stehen in den
   SD-Blobs, die die Brücke beim Öffnen der Liste holt, Titel und Bilder kommen vom Wallet-Server. Dort lassen sich einzelne Dateien sperren.
6. **Zwischenspeicher des Onramps (nur mit `onramp_keep` = 1):** Blobs, die für LBRY-Apps geholt werden, bleiben
   erhalten; sie laufen `onramp_cache_days` Tage (Standard 7, 0 = nie) nach der letzten Auslieferung ab, und zusammen
   belegen sie höchstens `onramp_cache_gb` GB (Standard 20, 0 = unbegrenzt); dann fliegt der am längsten nicht genutzte
   zuerst. Verzeichnis: `onramp_cache.tsv` (Hash, Größe, zuletzt genutzt), Aufräumen alle 10 Minuten. Nur Blobs darin werden
   je gelöscht. Lädt der Nutzer einen Stream selbst, gehört er ihm und wird nicht mehr aufgeräumt.

Noch offen: eigener Relay-Server, Claim mit Tag `lbrynode-bridge`.

### 2.8 Versionen

`lbry-node/bridge/0` ist die erste Version. Eine inkompatible Änderung bekommt einen neuen ALPN-Namen
(`lbry-node/bridge/1`). Ein Node darf mehrere ALPNs anbieten.

## 3. Streams: Format und Abspielen

Das Datenformat eines LBRY-Streams und wie der Node ein Video abspielt, während es noch lädt. Quelle: `src/content/mkstream.rs`,
`src/blobs/progressive.rs`, `src/ui.rs`.

### 3.1 Das Format (kompatibel mit dem LBRY-SDK)

Ein Stream ist eine Liste von **Blobs** plus ein kleiner **SD-Blob**, der ihn beschreibt.

| Teil | Was es ist |
|---|---|
| Daten-Blob | Ein Stück der Datei, **verschlüsselt**, höchstens 2 MiB (2.097.152 Bytes). Der Blob-Hash ist der SHA-384 der verschlüsselten Bytes. |
| Klargröße je Blob | Jeder Blob außer dem letzten enthält genau **2.097.151** Bytes der Originaldatei (AES-CBC mit PKCS7-Auffüllung füllt auf 2 MiB auf). |
| Verschlüsselung | AES-128-CBC mit PKCS7-Auffüllung. Ein zufälliger 16-Byte-Schlüssel für den ganzen Stream, ein zufälliger IV je Blob. |
| SD-Blob | JSON mit sortierten Schlüsseln (formatiert wie Pythons `json.dumps`): der Schlüssel, der Dateiname und je Daten-Blob Nummer, Hash, Länge und IV. Der letzte Eintrag hat keinen Hash und die Länge 0 (Endmarke). |
| `sd_hash` | SHA-384 des SD-Blobs. Das ist der Hash, den man zum Laden eines Streams einfügt, und der, der im Claim veröffentlicht wird. |
| `stream_hash` | Aus dem SD-Inhalt genau so berechnet wie im LBRY-SDK. |

Weil der Schlüssel im SD-Blob steckt, kann jeder, der den SD-Blob und die Daten-Blobs hat, den Stream entschlüsseln. Die
Verschlüsselung hindert einen Blob-Host nur daran, beiläufig zu lesen, was er speichert; sie ist kein Geheimnis zwischen
Veröffentlicher und Zuschauern.

**Die Kompatibilität ist getestet, nicht angenommen.** `mkstream.rs` baut Streams Byte für Byte wie
`StreamDescriptor.create_stream` aus `lbry-sdk`; die Tests vergleichen mit Testvektoren, die das LBRY-SDK erzeugt hat
(`mkstream_vectors.txt`; es gibt auch Vektoren für Kanäle, Veröffentlichen und Dateinamen-Bereinigung in `src/`). Ein von
diesem Node veröffentlichter Stream hat also denselben `sd_hash`, den das LBRY-SDK für dieselbe Eingabe berechnen würde.

### 3.2 Abspielen beim Laden

Die UI spielt ein Video über den lokalen HTTP-Server des Nodes ab (`/file/<sd_hash>`), so wie ein Browser jede Datei
abspielt, mit **Range-Anfragen**, damit das Springen funktioniert.

Weil jeder Blob außer dem letzten dieselbe Klargröße hat (2.097.151 Bytes), lässt sich eine Position im Video einem Blob
zuordnen, ohne die davor zu lesen:

    Blob-Nummer = Position / 2.097.151
    Versatz im Blob = Position % 2.097.151

(`locate()` in `progressive.rs`.) So kann ein Zuschauer zu Minute 40 springen, und der Node holt nur diesen einen Blob.

Schritte für eine Abspielanfrage (`serve_progressive` in `ui.rs`):

1. Auf den SD-Blob warten (bis etwa 90 s). Ohne ihn ist über den Stream nichts bekannt.
2. Die Gesamtgröße bestimmen. Der letzte Blob hat 1 bis 16 Bytes Auffüllung, also ist die Größe vor seinem Laden nur auf
   15 Bytes genau bekannt: Der Node nimmt die Größe aus dem Claim, wenn sie passt, sonst die obere Grenze. Liegt der
   letzte Blob auf der Platte, ist die Größe exakt.
3. Den `Range`-Header lesen (`bytes=a-b`, `bytes=a-`, `bytes=-n`) und mit `206 Partial Content` und `Content-Range`
   antworten, mit `200` ohne Range-Header oder mit `416`, wenn der Bereich unmöglich ist.
4. Für jeden Blob im Bereich: warten, bis er da ist, seinen SHA-384 prüfen, entschlüsseln, den benötigten Teil senden.

Ein kleiner Zwischenspeicher hält bis zu 4 entschlüsselte Blobs (etwa 8 MB) für 60 s, weil Player wiederholt nach dem
letzten Blob fragen (um die Größe zu prüfen) und nach Nachbarn beim Springen.

**Ladereihenfolge.** Der Node lädt zuerst den ersten Blob, dann den letzten (ein MP4 hat seinen Index meist am Ende und
manche Player brauchen ihn vor dem Start), dann den Rest. Die aktuelle Abspielposition hat Vorrang vor der einfachen
Reihenfolge. Der erste Blob läuft möglichst allein über die Leitung, damit die Wiedergabe früher beginnt; die übrigen
Verbindungen stehen dann schon bereit. Dauert er länger als eine Sekunde und bremst dabei nicht die Leitung, sondern der
Anbieter, laden die übrigen trotzdem los.

**Dateien speichern** geht auf demselben Weg, auch bei allem, was kein Video ist: direkt aus den Blobs, ohne zweite Kopie und ohne die ganze Datei im
Arbeitsspeicher. Eine Datei mit 800 MB brauchte bis 0.8.0 816 MB Arbeitsspeicher und 2 Sekunden Vorlauf, jetzt 31 MB und keinen (28. Dezember). Nur was andere
Programme in ungewöhnlich große Stücke geteilt haben, setzt der Node vorher in `export/` zusammen, Stück für Stück in eine Nebendatei.

**Wer liefert** (`src/net/pull.rs`). Alle, die das Video haben, liefern zugleich: die festen Server, LBRY-Apps und andere Nodes aus dem DHT,
Seeder zu Hause. Es beginnt, wer zuerst antwortet, die anderen kommen währenddessen dazu.

- Vier Leitungen empfangen zugleich. Sind alle beschäftigt, dürfen zwei mehr, und sie bleiben nur, wenn es dadurch mindestens 15 % schneller wird.
  Wer nach einer Viertelsekunde noch auf die Antwort eines Servers wartet, zählt nicht mit, dann bestellt ein anderer schon das nächste Stück.
- Ein Stück wird woanders ein zweites Mal bestellt, wenn die Antwort doppelt so lange braucht wie üblich (mindestens eine halbe Sekunde), wenn
  1,5 Sekunden nichts mehr kommt oder wenn es weniger als ein Drittel des üblichen Tempos hat. Das geschieht am Ende eines Downloads und bei dem
  Stück, das der Player als Nächstes braucht. Der Download endet mit dem letzten Stück, nicht mit der letzten Leitung.
- Stücke gehen beim Empfang auf die Platte, im Arbeitsspeicher liegen je Stück höchstens 128 KB. Ihren Namen bekommen sie erst, wenn der Hash stimmt.
- Kanäle und Abos laden drei Videos zugleich (Handys: zwei).

### 3.3 Was Player tun und wir abfangen

Das stammt aus Fehlern im Issue-Tracker des LBRY-SDK und ist durch Tests oder Code-Kommentare abgedeckt:

- Safari fragt zuerst `bytes=0-1`; das Ende des Bereichs wird beachtet (`bytes=10-19` liefert genau das).
- Dass ein Player eine Range-Anfrage abbricht, wenn der Nutzer springt, ist normal; der Node beendet diese Verbindung leise
  (Schreib-Timeout 60 s, ein Schreibfehler beendet die Auslieferung).
- Blobs werden einzeln gespeichert, nachdem ihr Hash geprüft wurde; ein Timeout hinterlässt also einen brauchbaren
  Teil-Stream („unvollständig x von y“), und das Laden kann später weitergehen.

### 3.4 Verglichen mit dem LBRY-Daemon

- **Gleich:** Blob-Format, SD-Format, Hashes, Verschlüsselung und das Protokoll zum Holen von Blobs.
- **Nicht verglichen:** in welcher Reihenfolge der LBRY-Daemon die Blobs eines Streams holt. Die Ladereihenfolge aus 3.2 gilt nur für LBRY Oxide.
- **Gemessen:** Holte der LBRY-Daemon einzelne Blobs nacheinander, brauchte er etwa 1,4 bis 2,4 s je Blob für DHT-Suche und Verbinden (24. November). Ein ganzer
  Download mit `lbrynet get` ist nicht gemessen.

## 4. Speichern und Ausliefern

**Ein Ort für alle Blobs.** Nur `src/blobs/shelf.rs` weiß, wo ein Blob liegt. Er schreibt in eine Zwischendatei, prüft den Hash und benennt dann um.

- Bis 1.000.000 Blobs liegen alle direkt in `blobs/`, danach kommen neue in 256 Unterordner (`blobs/00` bis `blobs/ff`, nach den ersten zwei
  Zeichen des Hashes). Auf exFAT, FAT32 und NTFS über FUSE beginnt das ab 5.000. Die Schwelle ändert `LBRY_BLOB_ROOM`.
- Grund: Ein einzelner ext4-Ordner mit gewöhnlichen Einstellungen nimmt bei rund 3,8 Millionen Blobs (etwa 8 TB) nichts mehr an. Verteilt passen
  rechnerisch rund 2.000 TB auf eine Platte.
- Vorhandenes zieht nicht um, gelesen wird an beiden Orten. Nimmt ein Ordner früher keine Datei mehr an, verteilt der Node von selbst.

**Blob-Index** (`blob_index_min`, ab 50.000 Blobs). Er merkt sich, was im Ordner liegt: etwa 20 Byte je Blob, gespeichert auch auf der Platte. Der
Ordner bleibt maßgeblich, alle 6 Stunden baut der Node den Index daraus neu auf.

**Arbeitsspeicher.** Alle zwei Minuten gibt der Node her, was abgelaufen ist: Antworten der Wallet-Server nach 3 bis 30 Minuten, ihre Transaktionen
20 Minuten nach dem letzten Zugriff, die Titel der Bibliothek nach 10 und gepackte Seiten nach 30 Minuten ohne Abruf. Dauerhaft bleiben je Blob
eines Videos 8 Byte, dazu die 20 Byte im Blob-Index, und im Mittel rund 60 Byte je Eintrag, den der Node für andere aufhebt. Die großen Posten nennt die
Diagnose unter „Speicher je Menge“.

**Ausliefern.** Geprüfte Blobs gehen unter Linux mit `sendfile` von der Platte ins Netz, ohne Umweg über den Arbeitsspeicher
(`src/net/deliver.rs`). Den Inhalt prüft der Node beim ersten Mal und dann einmal in der Woche. Das entfällt, wenn er den Blob gerade selbst geladen
oder die Bestandsprüfung ihn schon gelesen hat. Ist er beschädigt, bricht die Verbindung vor dem letzten Stück ab, und der Blob gilt als nicht vorhanden. Als Sendeverfahren nutzt er unter Linux BBR für TCP und BBR3 für iroh. Zurück auf das
ältere Verfahren geht es mit `LBRY_TCP_CC=cubic` und `LBRY_QUIC_CC=cubic`.

**Grenzen beim Ausliefern:** 30 Sekunden ohne Fortschritt beenden eine Verbindung. Je Gegenstelle gilt das Tageslimit `peer_daily_gb`. Die Zahl der
Verbindungen richtet sich nach dem freien Arbeitsspeicher, höchstens 4096.

**Bestandsprüfung** (`scrub_days`, 90 Tage je Durchgang). Ein Schaden gilt erst nach dem zweiten Lesen. Die alte Datei bleibt liegen, bis ein
geprüfter Ersatz da ist. Bei vielen Schäden kurz hintereinander hält die Prüfung an, denn das spricht für ein sterbendes Laufwerk.

**Langfristig gesichert** (`src/content/pins.rs`, Listen in `pins.tsv` und `pin_channels.tsv`) **[im Test]**.

- Schutz: Volles Limit (`evict_oldest`) und Zuschauer-Modus löschen nichts davon, ebenso wenig eigene Uploads und was „Seltenes sichern“ geholt hat. Über die
  API löscht `POST /api/streams/del/<Hash>` Gesichertes nur mit `?pinned=1`.
- Laden: Was jemand antippt, sofort, der Rest nacheinander. Bietet gerade niemand ein Stück an, wachsen die Pausen von 10 Minuten bis 3 Tage. Für ganze
  Kanäle und eingelesene Listen bleiben 5 % des Limits frei (höchstens 20 GB), und dafür wird nie etwas anderes gelöscht. Einen Kanal sieht der Node alle 6 Stunden auf Neues durch, einmal in der Woche ganz.
- Liste: `GET /api/pins/list?off=&n=&q=&sort=&f=&ch=&art=` gibt Seiten (höchstens 200), auch was „Seltenes sichern“ geholt hat. `GET /api/pins.csv` ist die ganze
  Liste, `POST /api/pins/add` mit `"list":true` liest eine ein.
- Prüfen: alle 30 Tage jedes Stück lesen und mit seinem Hash vergleichen, höchstens 10 MB/s. Schäden behebt die Bestandsprüfung. Fehlt das Laufwerk, lädt der
  Node nicht alles neu.
- Zählen: Die Zahl der anderen kommt aus dem DHT, jede Internet-Adresse zählt einmal. Nicht dabei sind der eigene Anschluss und die Brücken, mit denen der Node
  verbunden ist, denn unter deren Adresse steht auch, was er selbst abgibt. Antworten zu wenige Nodes, bleibt die alte Zahl stehen.

**Nur angesehen** (`src/blobs/seen.rs`, Liste in `seen.tsv`) **[im Test]**.

- Der Player lädt mit `GET /api/get/<SD-Hash>?watch=1`, vorab mit `?watch=pre`. Ohne `watch` heißt es: behalten. Was vorher schon da war, bleibt gewöhnlich.
- Mit `share_watched` = 1 bleibt Angesehenes liegen und wird angeboten wie jedes vollständige Video. Sonst löscht es die Weboberfläche nach dem Ansehen
  (`POST /api/streams/del/<SD-Hash>?seen=1`), die Handy-App lässt es liegen, und der Node bietet es nie an. Nur Vorgeladenes bietet er auch mit 1 nicht an.
- Sein Platz zählt als frei. Wird er gebraucht, geht das am längsten nicht gesehene zuerst, frühestens nach 15 Minuten. Im Zuschauer-Modus geht es nach
  `viewer_keep_min`, mit `share_watched` = 1 frühestens nach einem Tag.
- Wird ein Video gelöscht, während es noch lädt, hört auch das Laden auf.

**Angehalten** (`src/content/pause.rs`, Liste in `paused.tsv`) **[im Test]**.

- `POST /api/pause/<SD-Hash>` hält einen Download an, `/api/pause/all` alle laufenden. Die geladenen Stücke bleiben liegen. `POST /api/get/<SD-Hash>` macht weiter.
- Solange er angehalten ist, startet ihn auch kein anderer Auftrag: weder Abos und Sicherung noch „Alle Videos laden“, und kein Neustart. Ansehen setzt ihn fort.
- `GET /api/status` nennt ihn unter `jobs` mit `"state":"angehalten"` und wie viele Stücke da sind.

## 5. Ankündigen und Suchen im DHT

- **Was angekündigt wird:** je vollständigem Video der SD-Blob und der erste Blob, erneuert alle 6 Stunden. Einträge verfallen nach 24.
- **Nur Nodes, zu denen jeder hineinkommt:** Ein Node hinter einem Router antwortet nur dem, dem er selbst gerade geschrieben hat. Er darf suchen und
  laden, aber einen Eintrag bei ihm fände niemand. Deshalb pingt eine zweite Adresse, die sonst niemand kennt, jeden neuen Kontakt an. Wer ihr nicht
  antwortet, kommt weder in die Kontakte noch in die Liste.
- **Absender der Einträge:** Einträge gehen von einem UDP-Port hinaus, der nie antwortet und alle 4 Minuten wechselt. Node-ID und TCP-Port darin bleiben
  die eigenen. Grund: Das lbry-sdk zeigt die Einträge einer Adresse niemandem mehr, sobald sie einmal geantwortet hat und später eine einzige Antwort
  ausbleibt, bis es neu startet. Wer nie geantwortet hat, ist nur 12 Minuten je Stunde ausgeblendet. `LBRY_DHT_EXTRA=0` schaltet diesen und den
  vorigen Punkt ab.
- **Gesammelt:** Warten mindestens 500 Einträge, rechnet der Node die 8 nächsten Nodes je Eintrag selbst aus und trägt dort direkt ein, mit
  höchstens 8 Anfragen je Sekunde und Node. Eine Gegenprobe entscheidet, ob es dabei bleibt oder einzeln weitergeht.
- **Selbstprüfung:** Alle 5 Minuten sucht eine kurzlebige zweite DHT-Identität ein eigenes Video. Die Oberfläche zeigt, wie viele von 8 Nodes es im
  Schnitt der letzten Stunde nennen. Zeigt es keiner, trägt der Node es sofort neu ein.
- **Neue Internet-Adresse:** Viele Anschlüsse zu Hause bekommen regelmäßig eine andere IP. Der Node merkt das, ohne einen Dienst danach zu fragen: Das
  Token, das andere Nodes für Einträge ausgeben, gilt nur für die IP des Fragenden. Alle 2 Minuten vergleicht er es bei 10 Nodes. Ist es bei fast allen
  zugleich ein anderes, erneuert er die Freigabe im Router und trägt alles sofort neu ein, auch wenn der Wechsel im ausgeschalteten Zustand geschah.
- **Direkte Suche:** Der Node führt eine Liste aller erreichbaren DHT-Nodes (`dht_nodes.txt`), erneuert alle 6 Stunden, auf dem Handy höchstens
  einmal am Tag. Damit fragt er die nächsten Nodes zu einem Video gleichzeitig. Fehlt die Liste, sucht er auf dem gewöhnlichen Weg.
- **Eigene Treffpunkte** im selben DHT, jeweils ein fester Schlüssel: `SHA-384("lbry-node-bridge-v1")` für Brücken,
  `SHA-384("lbry-node-reflector-v1")` für Reflectoren, `SHA-384("lbry-feed-nodes-v1")` für den Feed, je halbem Tag und je Stunde einer für den
  Zensus (9.3), dazu einer je Video für Seeder ohne offenen Port (2.7, Punkt 4).
  Andere LBRY-Programme sehen darin nur Ankündigungen für Hashes, die sie nicht kennen.
- **iroh-Adresse** (`iroh_dht`): ein Eintrag je Node, alle 6 Stunden. Er ist nicht signiert, iroh prüft die ID beim Verbinden.
- **Router** (`src/net/portmap.rs`): Der Node bittet ihn über UPnP oder NAT-PMP um TCP 5555 (Videos) und UDP 5557 (DHT), je nach Rolle auch um die
  Ports für Brücke, iroh und Reflector. Die Freigaben gelten eine Stunde und werden alle 20 Minuten erneuert. `portmap` = 0 schaltet das ab.
- **Windows-Firewall** (`src/net/firewall.rs`): Der Node liest die Regeln über die Schnittstelle von Windows und beurteilt die Netzprofile, die gerade
  gelten. Eine Sperre für die Programmdatei ist stärker als jede Freigabe, sie entsteht zum Beispiel durch „Abbrechen“ beim ersten Start. Ändern darf
  nur ein Administrator: Das Programm startet sich dafür noch einmal mit `--firewall open` oder `close`, Windows fragt nach, und dieser zweite Start
  ändert nur die Regeln. Die Freigabe gilt für die Programmdatei, für TCP und UDP und in allen Netzprofilen. Regeln anderer Programme und Regeln für
  einzelne Gegenstellen bleiben stehen. `GET /api/firewall` zeigt den Zustand, `POST /api/firewall` mit `{"open":true}` oder `{"open":false}` ändert
  ihn. KI-Agenten dürfen das nicht.

## 6. Wallet-Server

Suche, Kanäle und Guthaben kommen von einem Hub. Zwei sind eingetragen. Der Node hält nach weiteren Ausschau (`src/net/hubfind.rs`):

- **Wo:** bei den Adressen aus der LBRY-Software, bei allem, was ein Hub mit `server.peers.subscribe` nennt (das trägt sein Betreiber von Hand ein), und
  mit je einem UDP-Paket bei Nodes, die gerade im DHT oder in der eigenen Blockchain leben. Handy und Anonym-Modus lassen die UDP-Pakete weg.
- **Wann:** einmal am Tag, auf dem Handy einmal in der Woche. Antwortet kein Server, sofort.
- **Prüfung:** richtige Kette, letzter Block jünger als 6 Stunden, und die Suche muss einen Treffer liefern, dessen Transaktion stimmt. Adressen im
  Heimnetz werden nie angesprochen. Die Liste steht in `hubs_found.tsv`, `GET /api/hubs` zeigt sie.
- **Einsatz:** nur, wenn keiner der eingetragenen antwortet. Sind sie wieder da, geht es dort weiter. Schweigt ein Server, versucht es nach
  1,5 Sekunden der nächste nebenher.

Der Node vertraut dem Hub nicht blind: Block-Header und Transaktionen rechnet er selbst nach (SPV). Nur die Android-App lässt das aus, weil sie dafür
beim ersten Start rund 480 MB Header laden müsste. Dort steht bei jeder Zahlung, dass sie nur vom Wallet-Server gemeldet ist.

**Wenige Runden:** Zeit kostet hier vor allem der Weg. Der Node hält bis zu drei Verbindungen 60 Sekunden offen und fragt alles, was er schon weiß, in einem Zug: alle
Transaktionen einer Seite zugleich, samt denen der Kanäle, die der Hub gleich mitnennt. Mit 100 ms Laufzeit braucht die erste Seite von „Entdecken“
im Nachbau 0,3 bis 0,5 statt 2,9 Sekunden. Guthaben und Verlauf fragt er für viele Adressen zugleich: Mit 44 benutzten Adressen und 100 Zahlungen sind beide
nach 0,5 und 0,6 statt 12 und 36 Sekunden da (28. Dezember, 100 ms Laufzeit). Was sich senden lässt, sucht er seit 0.8.2 genauso, bis zu
20.000 Adressen je Kette. Ein Test vergleicht das mit der Suche Adresse für Adresse (`scan_account`). Zahlungen abschicken und Header abgleichen: dafür nimmt er immer eine frische Verbindung.

**Listen der Startseite** (`src/net/hublists.rs`): An jeder neuen Liste rechnet der Hub selbst eine bis drei Sekunden, und wenige Sekunden später fängt er dafür wieder von
vorn an (gemessen am 27. Dezember, `scripts/suchserver-messen.py`). Der Node gibt deshalb sofort, was er vor kurzem bekam, und frischt es nebenher auf: Trends und
Beliebtes bis 30 Minuten lang, Neues bis 10 Minuten. Er holt immer drei Seiten hintereinander, damit beim Blättern niemand wartet.

**Große Kanäle:** Ein Hub zählt und liefert je Frage nur den Anfang einer Liste, ältere bis 10.000 Einträge, neuere bis 1.000. Der Node fragt danach mit dem
Zeitpunkt des letzten Eintrags weiter (`channel_list` in `src/net/hub.rs`) und zeigt so jede Seite. Die ganze Zahl kommt aus seiner eigenen Zählung
(`chansize.tsv`). Bis sie fertig ist, steht ein „+“ dahinter.

**Mehrere Wallets [im Test]:** Das erste liegt in `wallet_vault.txt`, jedes weitere in `wallet_vault-<Nr>.txt`, daneben je seine Kanäle, Schlüssel, Käufe und
Veröffentlichungen. `wallet_vault.txt.list` merkt sich das aktive und die Namen. `GET /api/wallet/list` nennt alle, `POST /api/wallet/switch {nr}` schaltet um,
`POST /api/wallet/name {nr,name}` benennt um, `create` und `restore` legen mit `"more":1` ein weiteres an. Während einer Zahlung, einer laufenden Veröffentlichung
oder eines eigenen Livestreams bleibt es beim bisherigen. `/api/status` nennt mit `wal` die Nummer des aktiven, daran merken alle offenen Seiten den Wechsel.

**Einträge ändern:** `POST /api/update/preview` und `/send` nehmen den Eintrag (`txid`, `vout`) und nur das, was sich ändert: `title`, `description`, `tags`, `thumb`,
`license`, `fee_cur`, `fee_amt`, `sd_hash` einer vorbereiteten Datei, bei Playlists `ids`. Alles Übrige bleibt Byte für Byte stehen, auch unbekannte Felder. Die Felder
stehen in aufsteigender Reihenfolge, wie das lbry-sdk sie schreibt: Suchserver und andere Apps schreiben einen Eintrag neu, bevor sie die Unterschrift prüfen. Bis
0.8.1 stimmte das nach einer Änderung oft nicht, dann fehlte dort der Kanal. In 52 Fällen ist das Ergebnis Byte
für Byte mit dem verglichen, was die protobuf-Bibliothek nach dem Schema des lbry-sdk schreibt.

Die Signatur von Kanal-Einträgen prüft der Node ebenfalls, weist ungültige aber erst mit `LBRY_SIG_ENFORCE=1` ab. Einen eigenen Suchindex gibt es noch nicht.

## 7. Feed und Livestreams

**[im Test]** Beides läuft über eigene iroh-Protokolle und ändert am LBRY-Netz nichts.

### Feed

- **Themen** in iroh-gossip: `sha256("lbry-feed-v1/" + Schlüssel)`. Der Schlüssel ist die Claim-ID eines Kanals, `v:<claim>` für die Diskussion unter einem
  Video oder `l:<session>` für den Raum eines Livestreams.
- **Beiträge** sind mit dem Schlüssel des Kanals signiert und werden vor der Annahme geprüft. Arten: `post`, `reply`, `like`, `repost`, `quote`, `del`. Text
  höchstens 1.000 Zeichen. Bilder verkleinert der Browser auf 1.280 Pixel, der Aufnahmeort fällt dabei weg.
- **Einstieg ohne festen Server** (`src/social/feed_meet.rs`): Erreichbare Nodes tragen sich alle 6 Stunden im DHT unter `sha384("lbry-feed-nodes-v1")` ein.
  Über `lbry-feed-meet/1` fragt ein Node je Thema drei von ihnen (`T <sha256 des Themas>`) und bekommt höchstens 8 Feed-IDs. Der Einstieg merkt sich den
  Fragenden 2,5 Stunden, so finden sich auch zwei Nodes hinter Routern.
- **Was andere sehen:** Im DHT steht nur, dass unter einer IP der Feed läuft. Die gefragten Einstiege sehen, nach welchen Themen ein Node fragt, und könnten so
  Folger eines Kanals erkennen. Nachbarn im Schwarm sehen die IP-Adresse.
- **Kein Archiv.** Gossip speichert nichts. Ein Node zeigt, was er empfangen hat oder was andere noch haben.

- **Auch ohne zu folgen:** Eine Antwort, ein Like oder ein Zitat geht zusätzlich in das Thema des Kanals, dem der Beitrag gehört, ebenso bei jedem Kanal, der
  im Text erwähnt wird. So erfährt er davon, auch wenn er dem Absender nicht folgt.

### Benachrichtigungen

- Der Node sammelt sie selbst (`src/social/notes.rs`, Stand in `notes.json`), auch wenn keine Oberfläche offen ist. Alle Geräte zeigen denselben Stand.
- **Woher:** Feed, Live-Streams, Abos, Swaps und neue Versionen kommen aus dem, was der Node ohnehin weiß. Eigens gefragt wird nur nach Kommentaren (Kommentar-Server)
  und eingegangenen LBC (Wallet-Server): alle 10 Minuten, auf dem Handy alle 28. Die fünf neuesten eigenen Videos sind in jeder Runde dran, die älteren reihum.
- `GET /api/notes` liefert die Liste, mit `?rev=<n>` nur bei einer Änderung. `POST /api/notes/seen {n}` setzt die rote Zahl zurück, `/api/notes/read {id}` oder `{n}` gilt
  als gelesen. `/api/status` nennt mit `bell` die Zahl der neuen und den Stand.
- `notes_off` zählt auf, was nicht erscheinen soll: `comment`, `lbc`, `reply`, `like`, `video`, `live`, `swap`. Für `update` gilt `update_hint`.

### Livestreams

- Der Browser liefert Stücke von 2 Sekunden (höchstens 2 MB). Der Node signiert jedes mit einem Sitzungsschlüssel, den der Kanal beglaubigt.
- Zuschauer holen sie über `lbry-live/1` (`INFO`, `SEG`): so viele wie `live_direct` direkt beim Sender, die übrigen bei Zuschauern, die weitergeben
  (`live_relay`), höchstens 3 Ebenen tief. Freie Plätze melden sie im Raum des Streams. Eine falsche Signatur sperrt einen Weitergeber 5 Minuten.
- Mit `live_helper` gibt ein Node bis zu 3 fremde Streams weiter, auch wenn dort niemand zuschaut.
- `lbry-speed/1` misst die Leitung gegen einen anderen Node (bis 12 MB).
- **Reichweite, nur simuliert** (70 % Handys, 29 % PCs, Sender mit 100 Mbit/s): etwa 150 Zuschauer bei 2 Mbit/s, 400 bei 1 Mbit/s und 770 bei
  0,5 Mbit/s. In einem echten Schwarm gemessen ist das nicht.

### Datensätze für KI

`GET /api/ai/export?fmt=text|pairs&limit=N` liefert JSON-Zeilen, `GET /api/ai/search?q=…` sucht darin, `GET /api/ai/channels` nennt die Kanäle. Enthalten sind nur
Feed-Texte von Kanälen, deren neuester Beitrag dazu mit `#kiok` beginnt. `#kinein` nimmt die Freigabe zurück.

## 8. Einträge für Software

**[im Test]** Die Angaben stehen als lesbarer Block am Ende der Beschreibung. Am Blockchain-Format ändert sich nichts, andere LBRY-Apps zeigen ihn als Text.
Jede App darf das Format benutzen.

```
--- Release ---
Project: My Tool
Version: 1.2.0
OS: Linux
CPU: ARM64
SHA-256: 9f2c…
Source: https://github.com/me/my-tool
Changes:
- faster start
- fixed crash
```

- Der Block beginnt mit einer eigenen Zeile `--- Release ---`, es zählt der letzte. `Project` und `Version` sind Pflicht. Reihenfolge und
  Groß-/Kleinschreibung sind egal, `Changes:` steht zuletzt. Beschreibung und Block haben zusammen höchstens 1500 Zeichen.
- **Zusammengehören:** Jede Datei ist ein eigener Eintrag im selben Kanal. Gleicher Projektname heißt gleiches Projekt.
- **README:** `Type: README` statt `Version`, die Datei ist gewöhnliches Markdown. Es zählt der neueste Eintrag. Eingefügte Bilder stehen als `data:`-Adresse am
  Ende der Datei.
- **Quellcode:** `Type: Source` und `Commit: …`, die Datei ist ein Git-Bundle (Fassung 2) mit dem ganzen Verlauf. Der Node liefert es unter
  `http://<node>/git/<kanal>/<projekt>` für `git clone` aus. Ohne unseren Node: Datei laden, dann `git clone datei.bundle ordner`. Flache Klone und `git push`
  gehen nicht, Untermodule und Git-LFS sind nicht enthalten.
- **Zurückziehen:** `Status: withdrawn` und `Reason: …`. **Spiegel:** `Mirror: yes`.
- **Quelle bestätigen:** `Source:` ist eine Angabe des Kanals. Liegt im GitHub-Projekt eine Datei `lbry-channel.txt` mit der Claim-ID des Kanals, zeigt der Node
  **Quelle bestätigt**.
- **Selbst geprüft:** Andere Kanäle bestätigen im Feed dieselbe Datei, mit den Zeilen `Check: same-as-developer` oder `Check: built-from-source` und
  `SHA-256: …`. Das sind Angaben, kein Beweis.
- **Diskussion:** Feed-Beiträge zum ältesten Eintrag des Projekts. Die erste Zeile ist der Titel, dann `Topic: bug`, `idea` oder `question`. Antworten nennen
  `Re: <Beitrags-ID>`, `Topic: closed` schließt ein Thema.
- **Ältere Software** ohne Block erkennt der Node am Dateinamen, zum Beispiel `OBS-Studio-29.1.3-x64.exe`.

**Echtheit.** Jeder LBRY-Eintrag enthält die SHA-384 der ganzen Datei und ist vom Kanal unterschrieben. Der Node setzt die Datei zusammen, vergleicht die Summe und
prüft die Unterschrift.

**Viele Dateien mit einer Tabelle** (CSV im Ordner, Komma oder Semikolon): `datei,titel,beschreibung,schlagworte,sprache,lizenz,datum`, oder englisch
`file,title,description,tags,language,license,date`.

## 9. Zensus

**[im Test]** Ein kleines, freiwilliges Protokoll: Nodes melden, dass es sie gibt und wie viel sie halten, und jeder kann das ganze Netz auswerten.
Jeder Node oder Client im LBRY-DHT kann es einbauen, zum Beispiel in Go. Quelle: `src/stats/census.rs` und `src/stats/census_days.rs`.

Ohne Zensus weiß niemand, wie viele Nodes es gibt, was sie zusammen halten und wovon es nur eine Kopie gibt. Es ersetzt keine Prüfung: Die Zahlen sind
selbst gemeldet.

### 9.1 Bereiche

Der Bereich eines Streams ergibt sich aus den ersten drei Hex-Zeichen seines **SD-Hashs**, als Zahl gelesen: `000` ist 0,
`fff` ist 4095. Niemand vergibt Bereiche. SD-Hashes sind gleichmäßig verteilt, jeder Bereich hält also etwa 1/4096 aller
Streams. Beim Stand der Chain vom 28. November 2026 (43,3 Millionen Streams, etwa 9,4 PB) sind das etwa 10.580 Streams und
etwa 2,3 TB je Bereich.

### 9.2 Der Bericht

Reiner Text, UTF-8, höchstens 64 KiB, je Zeile ein `key=value` nach einer ersten Zeile `lbry-census 1`:

```
lbry-census 1
ver=lbry-oxide-0.8.1
at=1796375100
up=86400
streams=300
complete=280
blobs=9000
bytes=190000000000
limit_gb=400
cover=<8192 Hex-Zeichen>
node=0011223344556677
sample=<280 mal 12 Hex-Zeichen>
days=20789:12:9,20790:13:10
```

| Schlüssel | Bedeutung |
|---|---|
| `ver` | Name und Version des Clients, höchstens 24 Zeichen aus `A-Z a-z 0-9 . - _`, zum Beispiel `lbry-oxide-0.8.1`. Den eigenen Clientnamen nehmen, damit sich gemischte Netze unterscheiden lassen |
| `at` | Zeitpunkt der Messung, Sekunden seit 1970 |
| `up` | Laufzeit in Sekunden |
| `streams` | Bekannte Streams (vollständig oder nicht), die der Node anbietet |
| `complete` | Davon vollständig, also `complete <= streams` |
| `blobs` | Gespeicherte Blobs |
| `bytes` | Gespeicherte Bytes |
| `limit_gb` | Speichergrenze in GB (0 = keine) |
| `cover` | 4096 Bytes als 8192 Hex-Zeichen in Kleinbuchstaben. Byte *i* ist die Zahl der **vollständigen** Streams, deren SD-Hash mit den drei Hex-Zeichen von *i* beginnt, gedeckelt bei 255 |
| `node` | Seit 0.8.1: die ersten 16 Hex-Zeichen der DHT-Kennung. Daran erkennt der Fragende, ob unter der Adresse wirklich der Node steht, den er meint |
| `sample` | Seit 0.8.1: Stichprobe der vollständigen Streams, siehe 9.6. Ohne Trennzeichen, aufsteigend, je Stream 12 Hex-Zeichen, höchstens 512 Streams |
| `days` | Seit 0.8.1: eigene Zählungen der letzten 60 Tage, durch Kommas getrennt: `Tag:gesehen:an`, der Tag als Zahl der Tage seit 1970 |

Unbekannte Schlüssel müssen ignoriert werden. Ein Bericht ohne gültiges `cover` aus genau 8192 Zeichen wird abgelehnt, ebenso einer mit mehr als 20 PB
oder 100 Millionen Streams.

**Titel, Namen und Dateien stehen nicht im Bericht.** Die Stichprobe nennt aber einzelne Videos: Wer den SD-Hash eines Videos kennt, kann ausrechnen, ob es
in der Stichprobe eines Nodes steht. Deshalb gehört nur hinein, was der Node ohnehin allen anbietet. Was nur angesehen wurde oder auf „nicht anbieten“
steht, fehlt im ganzen Bericht bis auf `blobs` und `bytes`.

### 9.3 Ankündigen im DHT

**Halbtag.** Zweimal am Tag gibt es einen neuen Treffpunkt-Schlüssel. Der halbe Tag ist das UTC-Datum und der Stundenblock, `T00` von
00:00 bis 11:59 und `T12` von 12:00 bis 23:59:

```
slot = "2026-12-04T12"
key  = SHA-384( "lbry-node-census-v1:" + slot )        (48 Bytes, wie ein Blob-Hash)
```

Ein Node kündigt diesen Schlüssel an wie jeden Blob-Hash (Eintrag mit seinem TCP-Blob-Port) und wiederholt das stündlich. Andere Clients sehen eine
Ankündigung für einen Hash, den sie nicht kennen, und ignorieren sie.

Testwert: `SHA-384("lbry-node-census-v1:2026-12-04T12")` =
`243f3c9adcb6f060acec91877c568bfd89aaf02295d51ec6540e8fdfec03a437f335cd6c022f3f825641e7cb74f1f66e`

**Lebenszeichen (seit 0.8.1).** Einträge im DHT bleiben 24 Stunden stehen, auch wenn der Node längst aus ist. Für „gerade an“ gibt es deshalb je Stunde
einen eigenen Schlüssel:

```
hour = "2026-12-28T09"
key  = SHA-384( "lbry-oxide-alive-v1:" + hour )
```

Fällig ist das Lebenszeichen in jeder Stunde zu einer festen Minute: die ersten zwei Bytes der DHT-Kennung als Zahl (großes Ende zuerst), modulo 60. Nach
dem Start und nach einer Pause meldet sich der Node sofort. Ein Node trägt bis zu zwei Einträge ein:

1. einen gewöhnlichen mit seiner DHT-Kennung und dem TCP-Blob-Port,
2. ist er direkt erreichbar (2.7), einen zweiten für den Weg über iroh. Als Kennung steht dort die iroh-ID (32 Bytes), gefolgt von den ersten 16 Bytes der
   DHT-Kennung, als Port der UDP-Port von iroh.

Dieselben 16 Bytes in beiden Einträgen zeigen dem Fragenden, dass es ein und derselbe Node ist.

### 9.4 Einen Bericht abholen

Den Node auf seinem normalen Blob-Port nach einem festen Pseudo-Hash fragen, mit der normalen Einzel-Blob-Anfrage:

```
pseudo = SHA-384( "lbry-node-census-stats-v1" )
       = c21d675a7ae4bdb7d1e8ee07d0610bf7f890ae505b4b3d47070beefa794f213505454f3b727fd81d6a66f0524beb7dca
```

Der Node antwortet im Rahmen einer Blob-Antwort: eine JSON-Zeile mit `incoming_blob` (`blob_hash` = der Pseudo-Hash,
`length` = Größe des Berichts), direkt gefolgt von so vielen Bytes, dem Bericht. Kein Zeilenumbruch dazwischen. Ein Node,
der nicht teilnimmt oder ablehnt, antwortet wie bei einem unbekannten Blob (`"error": "blob not found"`). Der Pseudo-Hash
ist kein echter Blob und zählt in der Statistik nie als ausgelieferter Blob. Die genauen Rahmen stehen in `blobex.rs`.

Kommt von außen niemand herein, geht dieselbe Frage auf dem direkten Weg (2.7): Der Pseudo-Hash wird dort wie ein Blob angefordert.

Grenzen, die der Referenz-Node anwendet: höchstens 12 Anfragen je IP und Stunde (weitere werden als unbekannt
beantwortet), Bericht 5 Minuten zwischengespeichert.

### 9.5 Auswerten

1. **Gesehen in 24 Stunden:** die Schlüssel des laufenden und der beiden vorigen halben Tage suchen (iterieren, alle Seiten lesen), private und
   Loopback-Adressen verwerfen. Einträge verfallen nach 24 Stunden, die drei zusammen decken also diese Zeit ab.
2. **Wer wann da war:** die Schlüssel der letzten 24 Stunden suchen. Jeder Eintrag gehört zu einer Stunde, in der der Node an war. **Gerade an** ist er mit
   einem Eintrag der laufenden Stunde, und mit einem der vorigen, solange das nächste Lebenszeichen noch nicht überfällig ist: fällige Minute + 5 ist
   größer als die jetzige Minute.
3. Einträge mit denselben ersten 16 Bytes der Kennung sind ein Node. Höchstens 8 Nodes je IP-Adresse und 600 insgesamt.
4. Jeden Node nach seinem Bericht fragen, erst über TCP, dann auf dem direkten Weg (16 zugleich, höchstens 150 Sekunden für alle). Steht im Bericht eine
   andere Kennung als im DHT, zählt die Antwort nicht für ihn.
5. Summieren. Wer geantwortet hat, ist an, auch ohne Lebenszeichen, und war es seit `at - up`. So zählen auch Nodes vor 0.8.1 mit, und Lücken in den
   Stunden schließen sich.

Wer inzwischen aus ist, kann fehlen: Der LBRY-Daemon zeigt Einträge nicht mehr her, sobald der Eingetragene nicht mehr antwortet. Die Zahlen für 24 Stunden
sind deshalb eher zu klein als zu groß.

Der Referenz-Node zählt alle 6 Stunden von selbst, zum ersten Mal 12 Minuten nach dem Start, wenn er selbst am Zensus teilnimmt. Handys zählen nur auf
Wunsch. `census.json` enthält die letzte Zählung ohne Adressen, `census_days.tsv` den Verlauf: acht Tage lang jede Zählung, davor ein Wert je Tag. Für Tage,
an denen der Node aus war, nimmt er den mittleren Wert aus den `days` der anderen. In welchen Stunden er selbst da war, merkt er sich in `census_on.txt`, denn
seine eigenen Einträge zeigt das DHT ihm nicht.

Das Werkzeug für die Kommandozeile: `lbry-oxide --census census.json` schreibt die Zusammenfassung und `census.json.shards.tsv` mit den Zahlen je Bereich;
aus einem leeren Ordner starten (sonst wird die Node-ID-Datei eines laufenden Nodes mitbenutzt). Es nutzt UDP-Port 5599 und kündigt nicht an.

### 9.6 Wie viele Kopien es gibt

Jeder Node nennt in `sample` bis zu 512 seiner vollständigen Streams, und zwar für alle nach derselben Rechnung:

```
place = erste 6 Bytes von SHA-384( "lbry-oxide census sample v1" ‖ SD-Hash (48 Bytes) )
```

Hinein kommen die 512 kleinsten Werte. Haben zwei Nodes dasselbe Video, steht es also in beiden Stichproben, solange dort Platz ist. Verglichen wird nur bis
zum kleinsten „letzten“ Wert aller vollen Stichproben, denn bis dahin sind alle vollständig. In diesem Ausschnitt zählt der Fragende je Video die Kopien und
rechnet das Verhältnis auf alle Videos und Bytes hoch. Bei wenigen Nodes mit kleinen Beständen ist das genau, bei großen eine Schätzung. Hat ein Node Videos,
aber keine Stichprobe (vor 0.8.1), gibt es keine Aussage über Kopien.

Der Vorsatz `lbry-oxide census sample v1` darf sich nie ändern, sonst passen die Stichproben verschiedener Versionen nicht zusammen.

### 9.7 Datenschutz und der Schalter

- Wer auswertet, sieht je Node: IP und Port (im DHT ohnehin öffentlich), ob er an ist, Zahl der Streams und Blobs, Bytes, Grenze, Laufzeit, Version, die
  Karte der Zählwerte je Bereich und die Stichprobe (siehe 9.2). Die Oberfläche zeigt keine Adressen.
- Die Teilnahme muss **abschaltbar** sein. Der Referenz-Node hat die Einstellung `census_public` (Standard an). Aus heißt:
  keine Ankündigung, und jede Anfrage wird als unbekannt beantwortet. Im Zuschauer-Modus, mit Tor und wenn der Node im LBRY-Netz unsichtbar ist, nimmt er
  auch nicht teil. Handys sind von sich aus unsichtbar.
- Die Zahlen werden nicht geprüft. Jeder kann falsche Werte melden. Stichproben (einen Node nach einem zufälligen Hash aus
  einem von ihm gemeldeten Bereich fragen) sind geplant, nicht gebaut.

### 9.8 Minimale Checkliste für Clients

- [ ] Vollständige Streams je Bereich zählen, den Berichtstext bauen. Nur, was der Node ohnehin anbietet.
- [ ] Jeden halben Tag den Schlüssel berechnen, mit dem Blob-Port ankündigen, stündlich wiederholen.
- [ ] Im Blob-Server: Anfrage nach dem Pseudo-Hash liefert den Bericht (mit Ratenbegrenzung, abschaltbar).
- [ ] Optional: das stündliche Lebenszeichen (9.3), die Stichprobe (9.6) und die Auswertung (9.5).
- [ ] Gegen die beiden Testwerte oben prüfen.

## 10. Einstellungen, Variablen und Dateien

Einstellungen stehen in `node_settings.tsv`. Vorrang: **Einstellung, dann Umgebungsvariable, dann Standard.** Ein
leerer Wert setzt auf den Standard zurück. Alles wird beim Speichern geprüft; Wallet-Geheimnisse stehen nicht darin.

**Wallet und Handel**

| Einstellung | Standard | Bedeutung |
|---|---|---|
| `pay_limit_lbc` | 50 | Höchstbetrag in LBC je Zahlung (1 bis 10.000.000). Einstellungen → Wallet |
| `lock_min` | 0 | Minuten, nach denen sich das Wallet sperrt, `0` = nie (höchstens 240) |
| `hubs` | a-hub1.odysee.com:50001, hub.lbry.grin.io:50001 | Wallet-Server, bis zu 6, durch Komma getrennt |
| `hubs_auto` | leer | Ersatz-Server selbst suchen: `1` an, `0` aus. Leer = an, außer bei eigener Liste in `hubs` |
| `comment_url` | https://comments.odysee.com/api/v2 | Kommentarserver |
| `kdf_max_lbc` | 0 | Höchstmenge LBC je Handels-Order, `0` = keine Grenze (siehe [HANDBUCH.md](HANDBUCH.md#7-lbc-handeln)) |
| `market_gossip` | 1 | Markt-Ankündigungen lesen und senden (braucht den Feed, siehe [HANDBUCH.md](HANDBUCH.md#7-lbc-handeln)) |

**KI-Agenten (siehe [HANDBUCH.md](HANDBUCH.md#8-ki-agenten))**

| Einstellung | Standard | Bedeutung |
|---|---|---|
| `agent_on` | 0 | 1 = Zugang für KI-Agenten einschalten |
| `agent_budget` | 0 | Tagesbudget in LBC für Schlüssel mit dem Recht „Betreiber“, `0` = keine Grenze |

**Node, Speicher und Netz**

| Einstellung | Standard | Bedeutung |
|---|---|---|
| `app_name` | LBRY Oxide | Name in der Oberfläche |
| `node_on` | 1 | 0 = Node pausieren: nichts ankündigen, keine eingehenden Verbindungen |
| `share_watched` | leer | Was du schaust, auch weitergeben: 1 = ja, 0 = nein, leer = noch nicht gefragt. Leer wirkt wie 0 |
| `viewer_mode` | 0 | 1 = nur zuschauen, nichts anbieten (außer mit `share_watched` = 1) |
| `viewer_keep_min` | 360 | Zuschauer-Modus: Minuten, nach denen ein nicht mehr benutztes Video gelöscht wird |
| `evict_oldest` | 0 | 1 = älteste Videos automatisch löschen, wenn das Speicherlimit erreicht ist |
| `rescue_gb` | 0 | Seltenes sichern: Anteil in GB, 0 = aus |
| `rescue_day_gb` | 20 | Seltenes sichern: höchstens so viel am Tag |
| `rescue_max` | 2 | Seltenes sichern: nur, wenn höchstens so viele andere Nodes es anbieten |
| `rescue_src` | subs | Seltenes sichern: Quellen `subs`, `list`, `top` |
| `scrub_days` | 90 | Bestandsprüfung: Tage je Durchgang (7 bis 365), 0 = aus; auf Android 0 |
| `export_gb` | 2 | Größe des Ordners `export/` in GB, `0` = unbegrenzt |
| `blob_index_min` | 50000 | Ab so vielen Blobs wird der Blob-Index aufgebaut (Umgebungsvariable `LBRY_BLOB_INDEX_MIN`) |
| `peer_daily_gb` | 4 | Wie viel ein einzelner Peer (eine IP) pro Tag holen darf, danach abgewiesen. `0` = unbegrenzt |
| `max_sessions` | 0 | Wie viele Verbindungen von anderen der Node zur selben Zeit annimmt. `0` = automatisch nach freiem Arbeitsspeicher, höchstens 4096 |
| `mobile_data` | 0 | Nur Android-App: Im Mobilnetz auch von selbst laden (neue Abo-Videos, seltene Inhalte). Setzt die Stufe „Performance“ unter Einstellungen → Handy & Akku auf 1 |
| `portmap` | 1 | 1 = Ports am Router automatisch freigeben (UPnP, NAT-PMP) |
| `iroh_udp_port` | 7843 | Fester UDP-Port für iroh, `0` = zufällig (wirkt nach Neustart) |
| `iroh_dht` | 1 | 1 = iroh-Adresse (öffentliche IP und iroh-UDP-Port) im LBRY-DHT ankündigen und andere Nodes dort suchen; 0 = aus. Ein Eintrag je Node (nicht je Blob), alle 6 Stunden erneuert; Suchen werden 5 bis 10 Minuten zwischengespeichert. Im Anonym-Modus immer aus. Die Einträge sind nicht signiert; iroh prüft die ID beim Verbinden. Eine gefundene Adresse bringt allein noch nicht durch NAT: sind beide Seiten hinter NAT, braucht es weiterhin einen Relay |
| `census_public` | 1 | 1 = am Zensus der Nodes teilnehmen (melden und Kennzahlen geben), 0 = aus |
| `views_public` | 0 | 1 = deine Aufrufzahlen öffentlich zeigen |
| `notes_off` | leer | Benachrichtigungen, die nicht erscheinen sollen, durch Komma getrennt (Abschnitt 7) |
| `update_hint` | 1 | Einmal am Tag nachsehen, ob es eine neuere Version gibt, 0 = aus. Siehe [HANDBUCH.md](HANDBUCH.md#12-datenschutz-und-sicherheit) |
| `anon_mode` | 0 | Anonym-Modus (Tor), wirkt nach einem Neustart (auch `LBRY_ANON=1`). Siehe [HANDBUCH.md](HANDBUCH.md#12-datenschutz-und-sicherheit) |
| `anon_socks` | 127.0.0.1:9050 | SOCKS5-Adresse von Tor (auch `LBRY_ANON_SOCKS`) |

**Veröffentlichen und Reflector**

| Einstellung | Standard | Bedeutung |
|---|---|---|
| `upload_part_gb` | 20 | Größe eines Teils, wenn eine große Datei geteilt wird (GB) |
| `upload_max_gb` | 200 | Größte Datei, die der Node zum Hochladen annimmt (GB) |
| `reflector_upstream` | reflector.lbry.com:5566 | Reflector, zu dem hochgeladen wird |
| `reflector_public` | leer | Öffentliche Adresse des eigenen Reflectors |
| `reflector_auto` | 1 | Gefundene Reflectors automatisch übernehmen |

**Seeder**

| Einstellung | Standard | Bedeutung |
|---|---|---|
| `offer_seed` | leer | 1 = Seeder: Videos abgeben, direkt oder über eine Brücke |
| `seed_way` | leer | `auto` = direkt, wenn von außen erreichbar, sonst über eine Brücke. `bridge` = immer über eine Brücke. Leer = `auto`; mit fester `bridge_id` = `bridge` |
| `bridge_id` | leer | Feste Brücke (64 Zeichen, auch `ID@IP:PORT`). Leer = Brücken selbst suchen |
| `seed_mb_day` | 2048 | Höchstens so viele MB pro Tag abgeben, `0` = unbegrenzt. Ein eigener Wert gilt auf allen Wegen, die Vorgabe nur über eine Brücke und auf dem Handy |
| `seed_scope` | angeboten | Was gemeldet wird: `angeboten`, `uploads` oder `alles` |
| `seed_direct` | leer | Andere LBRY Oxide laden direkt bei diesem Seeder, auch ohne offenen Port: 1 = ja, 0 = nein, leer = noch nicht gefragt. Wer die Rolle Seeder neu wählt, bekommt 1 |
| `load_direct` | 1 | Bei solchen Seedern laden (sie sehen deine Adresse). 0 = nein |

**Brücke**

| Einstellung | Standard | Bedeutung |
|---|---|---|
| `offer_dir` | leer | 1 = Verzeichnis: sagt anderen Nodes, welcher Seeder etwas hat |
| `offer_onramp` | leer | 1 = Onramp: LBRY-Apps bedienen |
| `bridge_access` | open | `open` = jeder Seeder, `invited` = nur Eingeladene. Beim Einschalten in der Oberfläche ist „Nur Eingeladene“ vorausgewählt |
| `bridge_max_seeders` | 256 | Höchstens so viele Seeder gleichzeitig |
| `bridge_cap_hashes` | 1000000 | Einträge je Seeder. Ein Video braucht 2, ältere Seeder brauchen einen je Blob |
| `bridge_seeder_timeout` | 25 | Sekunden, die die Brücke je Blob auf einen Seeder wartet (5 bis 40) |
| `bridge_bw_kbit` | 0 | Bandbreite für alle Abrufe zusammen in kbit/s, `0` = frei |
| `bridge_seed_bw_kbit` | 0 | Bandbreite je Seeder in kbit/s, `0` = frei |
| `bridge_bw_pct` | 0 | Stattdessen Anteil der gemessenen Leitung in Prozent, `0` = aus |
| `bridge_seed_bw_pct` | 0 | Stattdessen Anteil der gemessenen Geschwindigkeit je Seeder, `0` = aus |
| `bridge_log_days` | 365 | Tage, die das Protokoll (IP-Adressen, Datenmengen) bleibt (1 bis 1095) |
| `onramp_mb_day` | 20480 | Höchstens so viele MB pro Tag an LBRY-Apps, `0` = unbegrenzt |
| `onramp_keep` | 0 | 0 = durchreichen (nur RAM), 1 = Blobs auf der Platte behalten |
| `onramp_prefetch` | 4 | So viele Blobs im Voraus holen (0 bis 16) |
| `onramp_prefetch_mb` | 256 | RAM-Puffer beim Durchreichen in MB (höchstens 4096) |
| `onramp_cache_days` | 7 | Bei `onramp_keep` = 1: Tage bis zum Löschen, `0` = nie |
| `onramp_cache_gb` | 20 | Bei `onramp_keep` = 1: Platz in GB, `0` = keine Grenze |
| `bridge_mode` | off | Ältere Schreibweise der Rolle: `off`, `seed` oder `serve`. Die `offer_*`-Schalter gehen vor |

**Feed und Livestreams (siehe [HANDBUCH.md](HANDBUCH.md#6-feed-und-livestreams))**

| Einstellung | Standard | Bedeutung |
|---|---|---|
| `feed` | 0 | 1 = Feed einschalten |
| `feed_peers` | leer | Feste Kontakte für den Feed (Node-IDs, höchstens 8) |
| `feed_follow` | leer | Kanäle, denen du im Feed folgst (höchstens 100) |
| `mod_follow` | leer | Moderator-Kanäle, deren Sperrlisten gelten (höchstens 20) |
| `live_direct` | 5 | Beim Senden: so viele Zuschauer holen direkt bei dir (1 bis 100) |
| `live_relay` | 2 | Beim Zuschauen: an so viele gibst du weiter (0 bis 50) |
| `live_helper` | 0 | Helfer-Modus: so viele fremde Streams weitergeben (0 bis 3) |
| `live_unknown` | 0 | 1 = auch Streams unbekannter Kanäle zeigen |
| `up_share` | 60 | Anteil deiner Upload-Leitung für Streams in Prozent (10 bis 95) |
| `up_auto` | 0 | 1 = Plätze der Messung folgen lassen |
| `up_manual` | 0 | Upload von Hand in Mbit/s, `0` = Messwert nehmen |
| `speed_serve` | 1 | 1 = anderen Nodes bei der Leitungsmessung helfen |
| `speed_peer` | leer | Fester Messpartner (Node-ID) |

Der Node füllt `up_measured`, `up_ts`, `line_up_kbit`, `line_down_kbit` und `line_at` selbst mit Messwerten.

Wichtige Umgebungsvariablen:

| Variable | Wirkung |
|---|---|
| `LBRY_UI_PORT` | Port der Oberfläche (Standard 5580, nur lokal erreichbar) |
| `LBRY_UI_PASSWORD` | Schaltet die Oberfläche im Heimnetz ein und legt ihr Passwort fest (mindestens 8 Zeichen). Leer, aber gesetzt: Der Node denkt sich eines aus und schreibt es ins Protokoll. Ein später in der Oberfläche geändertes Passwort gilt, bis sich die Variable ändert |
| `LBRY_HOME_PORT` | Port der Oberfläche im Heimnetz (Standard 5582) |
| `LBRY_TCP_PORT`, `LBRY_DHT_PORT` | Blob-Port (Standard 5555) und DHT-Port (Standard 5557) |
| `LBRY_DATA_DIR` | Datenordner, wie `--data-dir` |
| `LBRY_DOCKER` | `1` im Docker-Image: Beim Neustart aus der Oberfläche ersetzt sich der Prozess selbst, statt einen neuen zu starten |
| `LBRY_API_TOKEN` | Zugangsschlüssel: Oberfläche und API antworten nur noch mit `Authorization: Bearer <Schlüssel>`. KI-Schlüssel gelten weiter, `/git/` bleibt offen (nur lesen). Die Android-App setzt ihn bei jedem Start neu, weil dort jede App `127.0.0.1` ansprechen kann |
| `LBRY_SPV=0` | Block-Header weder laden noch prüfen |
| `LBRY_REFLECTOR_PORT` | Port des Reflectors (Standard 5566) |
| `LBRY_PUBLIC_IP` | Eigene öffentliche IPv4, wenn die Erkennung nicht klappt |
| `LBRY_DHT_ANNOUNCE=0` | Nicht im DHT ankündigen. `1` = immer ankündigen, auch wenn die Prüfung sagt, dass niemand durchkommt |
| `LBRY_REACH` | `yes` oder `no`: übersteuert die Prüfung, ob der Node von außen erreichbar ist |
| `LBRY_BRIDGE` | `serve` oder `seed:<ID>` |
| `LBRY_SEED_MB_DAY` | Tageslimit des Seeders, wenn keine Einstellung gesetzt ist |
| `LBRY_SETTINGS_FILE` | Anderer Pfad für `node_settings.tsv` |
| `LBRY_HUBS`, `LBRY_COMMENT_URL`, `LBRY_REFLECTOR_UPSTREAM` | Vorgabewerte für Hubs, Kommentare, Reflector |
| `LBRY_TCP_CC` | Sendeverfahren am Blob-Port unter Linux, Standard `bbr`. Leer = das des Systems |
| `LBRY_BLOB_ROOM` | Ab so vielen Blobs im Ordner `blobs` kommen neue in Unterordner (Standard 1.000.000, auf exFAT/FAT32 5.000) |
| `LBRY_QUIC_CC` | `cubic` nimmt für iroh-Verbindungen (Brücke, Feed, Live) wieder das ältere Sendeverfahren statt BBR |
| `LBRY_IROH_RELAY`, `LBRY_IROH_CA` | Eigener Vermittlungsserver (`iroh-relay`) statt derer von n0, zum Beispiel `https://relay.example`, dazu bei eigenem Zertifikat die Datei der ausstellenden Stelle (DER). Alle beteiligten Nodes brauchen denselben Eintrag |
| `LBRY_TEST_NET` | `1` für Prüfläufe: Der Node sucht Brücken, Reflektoren, Feed und Zensus an eigenen Treffpunkten und klopft nicht bei fremden Nodes an. Im Android-Emulator setzt die App das selbst |

Weitere Variablen (`LBRY_DHT_*`, `LBRY_IP_DAILY_MB`, `LBRY_UPLOAD_MAX_GB` u. a.) steuern Feinheiten des DHT und der
Grenzen; sie stehen im Quelltext neben dem jeweiligen Code.

### Oberfläche im Heimnetz [im Test]

Quelle: `src/net/homeui.rs`. Ein eigener Port (5582) neben dem gewöhnlichen, der unverändert nur auf dem Gerät selbst antwortet. Ab Werk aus.

- **Wer hineinkommt:** nur Adressen aus privaten Netzen (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, 169.254.0.0/16, dazu 100.64.0.0/10 für Tailscale).
  Alle anderen Verbindungen werden ohne Antwort geschlossen. Deshalb braucht Docker `network_mode: host`, sonst sieht der Node statt der echten Adresse
  womöglich die eines Docker-Netzes.
- **Anmeldung:** Gespeichert ist nur ein Prüfwert (PBKDF2-HMAC-SHA512, 210.000 Runden). Nach fünf falschen Versuchen wächst die Pause von 30 Sekunden auf
  15 Minuten. Das Cookie ist für Skripte unsichtbar und gilt nur auf derselben Seite, eine Anmeldung verfällt 90 Tage nach der letzten Benutzung. Höchstens
  20 Geräte. Ein neues Passwort meldet alle ab.
- **Gesperrt,** weil die Übertragung unverschlüsselt ist: alles, was ein Passwort, die 12 Wörter oder eine Wallet-Datei enthält, Geld bewegt oder
  KI-Schlüssel vergibt. Die Seite schickt es gar nicht erst ab, der Node lehnt es ebenfalls ab. **Wallet auch im Heimnetz** hebt das auf.
- **Fremde Webseiten** im selben Browser können nichts auslösen: Anfragen, die etwas ändern, brauchen die passende Herkunft (`Origin`).
- **`git clone`** über diesen Port fragt nach dem Passwort, der Name ist beliebig.
- Endpunkte: `GET /api/home` (Zustand), `POST /api/home` (ändern), `POST /login`, `POST /logout`.

### Dateien

Im Arbeitsordner des Nodes liegen unter anderem:

| Datei | Inhalt |
|---|---|
| `blobs/` | Die Daten selbst, eine Datei je Blob; bei sehr vielen Blobs zusätzlich in den Unterordnern `00` bis `ff` |
| `node_settings.tsv` | Einstellungen |
| `home_ui.txt`, `home_ui_login.tsv` | Oberfläche im Heimnetz: Schalter, Prüfwert des Passworts, Prüfsummen der angemeldeten Geräte |
| `census.json`, `census_days.tsv`, `census_on.txt` | Letzte Zählung, Verlauf und die eigenen Stunden (Abschnitt 9) |
| `node_config.json` | Konfiguration des Nodes, z. B. Reflector-Größe und ob er sichtbar ist |
| `dht_seeds.txt` | Startadressen für das DHT (`IP:Port`, eine pro Zeile) |
| `dht_nodes.txt` | Liste aller erreichbaren DHT-Nodes für die direkte Suche (legt der Node selbst an) |
| `hubs_found.tsv` | Selbst gefundene Wallet-Server (legt der Node an) |
| `chansize.tsv` | Einträge und Größe der Kanäle, wie der Node sie gezählt hat |
| `newver.tsv` | Neueste bekannte Version und wann zuletzt nachgesehen wurde |
| `pins.tsv`, `pin_channels.tsv` | Was langfristig gesichert ist: Videos und ganze Kanäle |
| `seen.tsv` | Nur angesehene Videos und wann zuletzt |
| `paused.tsv` | Angehaltene Downloads |
| `notes.json` | Benachrichtigungen und was davon gelesen ist |
| `wallet_vault.txt`, `wallet_vault-2.txt` … | Je ein Wallet, verschlüsselt. Dazu gehören gleichnamige Dateien mit `.channels`, `.chankeys`, `.buys`, `.sent` und `.published` |
| `seed_days.txt` | Abgegebene Bytes je Tag, für das Tageslimit und die Anzeige der letzten 7 Tage |
| `bridge_key.bin` | **Geheimer Schlüssel der Brücke/des Seeders.** Sichern, nicht teilen. Verloren = neue ID |
| `bridge_id.txt` | Öffentliche ID dazu (zum Weitergeben) |
| `bridge_banned.txt` | Gesperrte Endpunkt-IDs |

Das Wallet wird mit einem Passwort verschlüsselt gespeichert. Lege nur Kleingeld darauf; die Wörter werden auf dem
Gerät erzeugt, auf dem der Node läuft.

## 11. Messungen

Alle Zahlen sind gemessen, sofern nicht anders vermerkt. Es sind einzelne Aufbauten, also Hinweise und keine Benchmarks.

### Im echten Netz

| Was | Ergebnis |
|---|---|
| Seeder hinter Router (PC an DS-Lite, Handy im Mobilfunk) beliefert LBRY-Apps über eine Brücke | Testclient und der echte LBRY-Daemon bekamen richtige Blobs, SHA-384 stimmte jedes Mal |
| Durchreichen von 100,7 MB (49 Blobs), November | PC im WLAN 21 s (37,6 Mbit/s), Handy im Mobilfunk 94 s (8,6 Mbit/s) |
| Handy zur Brücke, 20 MB | 20,93 MB direkt über IPv6, nichts über ein Relay |
| Gesammelt ankündigen, 22. Dezember | 5.016 von 5.016 Einträgen bei 155 Nodes in 96 s, 10 von 10 Stichproben von außen gefunden. Einzeln: 965 Einträge in 49 Minuten |
| Nodes, die unsere Einträge herzeigen, ein Server am 26. Dezember | vorher 79 von 218. Mit 0.7.6 um 14:15 dann 121 von 138, um 18:50 noch 86 (18 zeigen sie gerade nicht, 34 sind seitdem verstummt) |

Die Grenze auf dem Handy-Weg war der Upload des Handys, nicht iroh und nicht die Brücke.

### Gegen den LBRY-Daemon (25. Dezember)

In einer Testumgebung mit 2 Kernen und nachgebildeten Leitungen. Gegenüber stand der Blob-Server aus lbry-sdk 0.113.0.

| Ausliefern | LBRY-Daemon | LBRY Oxide |
|---|---|---|
| Antwort nach einer Ruhepause | 0,90 ms | 0,62 ms |
| Antwort auf einer neuen Verbindung | 0,14 ms | 0,09 ms |
| 2 MB, erste Abgabe eines Blobs, noch ungeprüft (27. Dezember) | 0,55 ms | 3,7 ms |
| 2 MB, erste Abgabe, von der Bestandsprüfung schon gelesen, auch nach einem Neustart (27. Dezember) | – | 0,5 ms |
| 2 MB, danach (27. Dezember) | 0,52 ms | 0,45 ms |
| 16 Lader gleichzeitig | 8,0 bis 8,5 ms | 1,3 bis 1,7 ms |
| 48 Lader gleichzeitig | 29 bis 30 ms | 5,3 bis 6,2 ms |
| Rechenzeit je ausgeliefertem GB, ab der zweiten Abgabe | 115 bis 129 ms | 109 bis 117 ms |
| Arbeitsspeicher bei 300 langsamen Ladern | 75 MB (nur sein Blob-Server) | 23 bis 26 MB (Node ohne Inhalte) |
| Arbeitsspeicher in Ruhe mit 3.400 Videos (180.000 Blobs) und 50.000 Einträgen anderer Nodes (28. Dezember) | nicht gemessen | 39 MB (bis 0.8.0: 72 MB) |

Die Prüfung bei der ersten Abgabe kostet rund 1,7 s Rechenzeit je GB. Sie entfällt für alles, was der Node eben geladen oder die Bestandsprüfung schon
gelesen hat. Deren Durchgang dauert von allein 90 Tage, mit „Jetzt prüfen“ (Node → Speicher) läuft er zügig. Der Besucher merkt von beidem nichts: Auf einer
Leitung mit 300 Mbit/s und 30 ms kommt ein ungeprüftes Stück nach 88,6 statt 88,4 ms an (26. Dezember).

| Leitung | mit CUBIC (Standard unter Linux) | mit BBR (LBRY Oxide) |
|---|---|---|
| 300 Mbit/s, 30 ms, ohne Verlust | 180 Mbit/s | 186 Mbit/s |
| 300 Mbit/s, 30 ms, 0,1 % Verlust | 19 bis 28 Mbit/s | 165 Mbit/s |
| 1 Gbit/s, ohne Verlust | 412 Mbit/s | 397 Mbit/s |
| Original-Client über Brücke und Seeder, 50 Mbit/s, 0,5 % Verlust | 3,7 Mbit/s, 23 von 32 Blobs in 100 s | 35 bis 39 Mbit/s, alle 32 in 14 s |

### Start eines Videos (25. Dezember, nachgebildete Leitungen)

Zeit bis zum ersten Stück, vor und nach dem Umbau des Laders:

| Leitung | vorher | jetzt |
|---|---|---|
| 300 Mbit/s, 30 ms | 0,44 s | 0,34 s |
| 50 Mbit/s, 50 ms | 1,39 s | 0,77 s |
| 20 Mbit/s | 2,79 s | 1,16 s |
| 5 Mbit/s | 12,3 s | 7,4 s |

Das ganze Video braucht gleich lang oder bis zu 10 % länger. Lieferte ein alter Daemon über eine Leitung mit Verlust, brachte der Umbau nichts.

### Große Bestände (künstliche Blobs, ein PC)

| Was | Ergebnis |
|---|---|
| Blob-Index für 3 Millionen Blobs | in 15 s aufgebaut |
| Seeder mit 3 Millionen Blobs (rund 6 TB, 30.000 Videos) | höchstens 126 MB Arbeitsspeicher, nach gut 2,5 Minuten alles gemeldet |
| Brücke für 150.000 Videos | höchstens 202 MB Arbeitsspeicher |
| Wirklich voller ext4-Ordner | 32 von 32 neuen Blobs landeten in den Unterordnern |

### Nicht belegt

- Flüssiges Abspielen eines ganzen Videos über eine Brücke, von Anfang bis Ende gemessen.
- Ein Feed oder Livestream mit vielen unabhängigen Nodes, die Reichweite ist nur simuliert.
- Home-Seeding mit echten Festplatten, viele Terabyte auf exFAT oder FAT32.
- Die neuen Zahlen zum Ausliefern unter Windows und zwischen fremden Nodes im Internet.
- Ersatz-Wallet-Server: geprüft mit nachgebauten Hubs, nicht mit einem echten Ausfall.
- Ob die bessere Auffindbarkeit aus 0.7.6 über Tage anhält. Gemessen ist bisher ein Nachmittag: Von den Nodes, die antworten, zeigten uns zuletzt
  83 %, vorher 68 %.
- Langfristig sichern über Monate. Die Prüfung alle 30 Tage ist mit vorgestellten Zeiten getestet, nicht abgewartet.
- Die Mac-App auf gewöhnlichen Macs. Jeder Bau installiert, bedient, startet neu und beendet sie auf den Macs von GitHub, einmal mit Apple-Chip und einmal
  mit Intel. macOS 13 und 14 sind nicht ausprobiert.
- Die Freigabe in der Windows-Firewall auf einem gewöhnlichen PC. Geprüft wird sie bei jedem Bau auf Windows Server 2025, von einem zweiten System aus.
  Dort stimmt Windows ohne Rückfrage zu.

## 12. Abgleich mit dem LBRY-Daemon

Vor der Veröffentlichung wurde die öffentliche Geschichte des LBRY-SDK (`lbrynet`) auf Probleme gelesen, die ein neuer Node nicht wiederholen darf:
439 Fix-Commits seit v0.30, 187 ältere Commits, alle 1.806 Issues und die Nachbarprojekte (reflector.go, lbry.go, hub, herald.go, lbry-desktop, lbry-android,
lbcd). Das ist eine Durchsicht, kein Benchmark. Diese Lücken fanden sich bei uns:

| Lücke | Altes Problem | Stand in 0.8.1 |
|---|---|---|
| Ein Client, der nicht liest, blockiert eine Sitzung für immer | #950 | behoben: 30 s ohne Fortschritt beenden sie |
| Ein tröpfelnder Peer hält einen Lader fest | #2070, #701 | behoben: mindestens 64 KB je 20 s, höchstens 5 Minuten je Blob |
| Der Start wartet auf die erste Peer-Liste | #1281, #1245 | behoben: Das DHT startet nebenher |
| Alle Blobs in einem Ordner | #3704 | behoben: Unterordner, siehe Abschnitt 4 |
| Die Routing-Tabelle behält eine alte ID, wenn eine Adresse mit neuer ID zurückkehrt | Commits 154702e6, e260de59 | behoben |
| Löschen stoppt einen laufenden Download nicht | #1199 | behoben |
| Ein Absturz im DHT-Empfang bleibt unbemerkt | PR #3734 | teilweise: Er steht im Log und in `panic.log`, der Teil startet aber nicht von selbst neu |
| Signaturen von Kanal-Einträgen werden nicht selbst geprüft | Commits 65f3d780, fe9aa666 | geprüft und gezählt, abgewiesen wird erst mit `LBRY_SIG_ENFORCE=1` |
| Ein Reflector nennt höchstens 2.000 fehlende Blobs, bei sehr großen Dateien fehlt ein zweiter Durchgang | #3296 | offen |

**Durch den Aufbau schon gelöst:** Zwischendatei, Hash-Prüfung, dann Umbenennen bei jedem Blob; Wallet-Wörter nur verschlüsselt, jede Zahlung fragt nach dem
Passwort; Start auch ohne Wallet-Server; Zeitlimits bei allen Hub-Aufrufen; Limits je Sitzung, je IP und je Tag.

## 13. Selbst bauen

    cargo build --release      # ein Build für alles, iroh ist dabei
    cargo test --release

- **Tests** in einem frischen Ordner laufen lassen, nicht im Datenordner eines laufenden Nodes. Einige lesen `node_settings.tsv` und `headers.dat` aus dem aktuellen
  Ordner.
- **Oberfläche:** Die Teile liegen in `ui/`. Nach einer Änderung baut `python3 ui/bauen.py` daraus `src/ui.html` und die nachgeladenen Dateien. Deutsche Texte sind die
  Schlüssel des englischen Wörterbuchs (`ui/js/sprache/`). Beim Öffnen steht sofort das letzte Bild der Startseite da (`ui/js/start/08-bild.js`), das der Browser
  sich gemerkt hat. Das Hauptskript ist eine eigene Datei und kommt nur einmal je Version. Große Bereiche wie Netzwerk, Studio und Handel lädt der Browser erst,
  wenn man sie öffnet, und holt sie in Ruhe schon einmal vorab.
- **Programmpakete:** `scripts/build-release.sh` (Linux x86-64 und ARM64) und `scripts/build-release.ps1` (Windows) legen ein Archiv mit Prüfsumme in `dist/`. Dasselbe
  macht `.github/workflows/release.yml` bei GitHub.
- **Apps für Windows und macOS:** siehe [app/README.md](../app/README.md). **Android-App:** Quelltext in [`android/`](../android), gebaut von `.github/workflows/android.yml`.
  Die feste Unterschrift kommt erst in `release.yml` dazu, aus einem Geheimnis des GitHub-Projekts. Eine selbst gebaute App hat eine andere und lässt sich
  deshalb nicht über die veröffentlichte installieren.
- **Verschlüsselte Verbindungen** brauchen kein `curl`. Der Node bringt seinen eigenen HTTPS-Client mit (`src/net/http.rs`).

| Befehl | Zweck |
|---|---|
| `lbry-oxide [Port]` | Node starten, Blob-Port 5555 |
| `--data-dir <Ordner>`, `--ui-port <Port>` | Datenordner und Port der Oberfläche |
| `--census <Datei>` | Zensus auswerten (Abschnitt 9) |
| `--rescue-list <Datei>` | Liste seltener Videos schreiben |
| `--make-kdf-bundle <Ordner>` | Handelsprogramm für ein Paket ohne Download vorbereiten |
| `--portmap-test` | prüfen, ob der Router Ports freigibt |
| `--firewall`, `--firewall open`, `--firewall close` | Windows: Freigabe in der Firewall zeigen, erteilen, zurücknehmen |

## 14. Fahrplan

Reihenfolge nach Nutzen und Aufwand, ohne Termine.

1. **Home-Seeding in der Praxis:** Raspberry Pi mit echten Festplatten hinter einer Brücke, danach eine Anleitung.
2. **Unabhängiger von fremden Servern:** ein eigener Suchindex auf Basis von lbcd und ein eigener iroh-Relay.
3. **Apps:** signierter Windows-Installer, bei Apple angemeldete Mac-App, Desktop-App für Linux.
4. **Große Dateien:** Teile im Node zusammensetzen und als ein Video abspielen.
5. **Direkte Verbindungen** zwischen zwei Nodes hinter Routern im Feld testen.
6. **Livestreams:** Zuschauer tauschen auch untereinander Stücke.
7. **Zensus:** Angaben mit Stichproben prüfen.

Was nicht gehen wird: LBRY-Apps sprechen kein iroh, sie brauchen für Nodes hinter einem Router immer eine Brücke. Titel, Kanäle und Zahlungen stehen in der
Blockchain, ohne Hub oder eigenen Index kann sie kein Node lesen.
