# LBRY Oxide auf NAS, Raspberry Pi oder Heimserver

[English](DOCKER.md)

Für ein Gerät, das immer läuft und deine Videos behält. Einen Bildschirm braucht es nicht, bedient wird es im Browser von Handy oder PC.

Neu in 0.8.1 und **[im Test]**: Das Image wird vor jedem Release auf x86-64 und ARM64 automatisch geprüft, auf einem echten NAS hat es noch niemand
ausprobiert.

## Mit Docker

Du brauchst Docker mit Compose. Auf vielen NAS ist es schon da oder ein Paket im Laden des Herstellers, bei Synology heißt es „Container Manager“,
bei QNAP „Container Station“. Der Raspberry Pi braucht ein 64-Bit-System.

1. Lege auf der großen Platte einen Ordner an und lade die Datei [compose.yaml](../compose.yaml) hinein:

       mkdir lbry-oxide && cd lbry-oxide
       curl -O https://raw.githubusercontent.com/donpacko-source/lbry-oxide/main/compose.yaml

2. Trage in der Datei ein Passwort für die Oberfläche ein, mindestens 8 Zeichen. `PUID` und `PGID` bestimmen, wem die Dateien gehören, deine
   Nummern zeigt der Befehl `id`.
3. Starte:

       docker compose up -d

4. Öffne auf einem anderen Gerät im selben Netz `http://ADRESSE:5582` und melde dich an. ADRESSE ist die Adresse des Geräts im Heimnetz, sie steht
   auch im Protokoll (`docker compose logs`).

Hast du das Passwort leer gelassen, denkt sich der Node eines aus: `docker compose logs | grep -i password`.

Viele NAS nehmen die Datei auch in ihrer eigenen Oberfläche an, bei Synology unter **Container Manager → Projekt**.

**Lass `network_mode: host` stehen.** Der Node antwortet unter 5582 nur Geräten aus dem Heimnetz. Dafür muss er sehen, woher eine Verbindung kommt.
In einem eigenen Netz von Docker kann ihm diese Adresse verloren gehen, dann hält er auch Fremde für Geräte im Heimnetz.

## Danach einstellen

- **Node → Speicher:** Wie viel Platz der Node nutzen darf. Ab Werk sind es 10 GB. Lass auf der Platte etwa 5 % frei.
- **Netzwerk → Iroh:** Mit der Rolle **Seeder** laden andere LBRY Oxide direkt bei dir, meist auch ohne offenen Port am Router.
- **Creator → Sichern → Odysee:** Deinen Kanal suchen und sichern. Jeden anderen Kanal sicherst du auf seiner Seite über das Menü mit den drei Punkten.

## Ohne Docker

Lade `lbry-oxide-linux-arm64.tar.gz` (Raspberry Pi) oder `lbry-oxide-linux-x86_64.tar.gz` unter
[Releases](https://github.com/donpacko-source/lbry-oxide/releases) und starte das Programm mit einem Passwort:

    tar xzf lbry-oxide-linux-arm64.tar.gz
    cd lbry-oxide-*/
    LBRY_UI_PASSWORD="dein Passwort" ./lbry-oxide --data-dir /mnt/platte/lbry

Damit der Node nach einem Neustart von selbst läuft, lege als root die Datei `/etc/systemd/system/lbry-oxide.service` an (Nutzer und Pfade anpassen):

    [Unit]
    Description=LBRY Oxide
    After=network-online.target
    Wants=network-online.target

    [Service]
    User=pi
    Environment="LBRY_UI_PASSWORD=dein Passwort"
    ExecStart=/home/pi/lbry-oxide/lbry-oxide --data-dir /mnt/platte/lbry
    Restart=always

    [Install]
    WantedBy=multi-user.target

Dann `systemctl enable --now lbry-oxide`. Den Zugang im Heimnetz schaltest du sonst am Gerät selbst ein: **Einstellungen → Zugriff → Im Heimnetz öffnen**.

## Wallet und unterwegs

Im Heimnetz ist die Übertragung nicht verschlüsselt. Deshalb ist dort alles rund ums Wallet gesperrt: Entsperren, Zahlen, Veröffentlichen und Handeln.
Ansehen, Laden, Sichern und Einstellen gehen ganz normal. Für das Wallet gibt es zwei Wege:

- **Mit einem SSH-Tunnel**, dann ist alles verschlüsselt. Am PC `ssh -L 5580:127.0.0.1:5580 NUTZER@ADRESSE` offen halten und
  `http://127.0.0.1:5580` öffnen. Dort gilt keine Sperre.
- **Einstellungen → Zugriff → Wallet auch im Heimnetz.** Schalte das nur in einem Netz ein, dem du vertraust.

Ein Node, der nur Videos behält und weitergibt, braucht gar kein Wallet.

**Unterwegs** erreichst du die Oberfläche über ein VPN wie Tailscale oder WireGuard. Gib Port 5582 nie im Router frei: Der Node antwortet Adressen aus
dem Internet dort nicht, auch nicht mit richtigem Passwort.

## Ports

| Port | Wofür | Im Router öffnen? |
|---|---|---|
| TCP 5582 | Oberfläche im Heimnetz | nein |
| TCP 5555 | Videos für alle LBRY-Apps | freiwillig, dann laden alle direkt bei dir |
| UDP 5557 | DHT, das Verzeichnis des LBRY-Netzes | freiwillig, zusammen mit 5555 |
| UDP 7843 | direkter Weg zwischen LBRY Oxide | nein, das geht meist auch so |

Ist einer schon belegt, trägst du in `compose.yaml` unter `environment` einen anderen ein: `LBRY_HOME_PORT` (5582), `LBRY_TCP_PORT` (5555),
`LBRY_DHT_PORT` (5557). Auf dem Gerät selbst belegt der Node außerdem 5580 (`LBRY_UI_PORT`), 5566 (`LBRY_REFLECTOR_PORT`) und 5581
(`LBRY_GUEST_PORT`).

## Aktualisieren, umziehen, Passwort vergessen

- **Neue Version:** `docker compose pull && docker compose up -d`. Deine Daten bleiben.
- **Umziehen:** Alles liegt im Ordner `data`. `docker compose down`, Ordner samt `compose.yaml` kopieren, auf dem neuen Gerät wieder starten.
- **Passwort vergessen:** In `compose.yaml` ein anderes eintragen, dann `docker compose up -d`. Alle Geräte müssen sich danach neu anmelden.

## Wenn etwas nicht klappt

| Problem | Hinweis |
|---|---|
| Die Seite unter 5582 lädt nicht | Läuft der Container (`docker compose ps`)? Ist das andere Gerät im selben Netz und nicht im Gast-WLAN? |
| „Port 5582 ist belegt“ im Protokoll | `LBRY_HOME_PORT` auf eine andere Zahl setzen |
| „Permission denied“ im Protokoll | `PUID` und `PGID` müssen zu einem Nutzer gehören, der im Ordner `data` schreiben darf |
| Kopieren von Adressen, Kamera oder Aufnahme gehen nicht | Browser erlauben das nur auf dem Gerät selbst oder über den SSH-Tunnel |
| Docker Desktop unter Windows oder auf dem Mac | Nimm dort die fertige App |
