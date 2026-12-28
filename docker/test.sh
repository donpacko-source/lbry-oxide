#!/bin/bash
# Prüft ein fertiges Image auf dem echten System: docker/test.sh <image>
# Start ohne Passwort, Anmelden über die Adresse im Heimnetz, Neustart aus der Oberfläche, Besitzer der Dateien, Anhalten, compose.yaml.
set -euo pipefail
I="$1"; N=lbry-oxide-test; D="$(mktemp -d)/data"; UI=5790; HOME_PORT=5792; cd "$(dirname "$0")/.."
NET=(-e LBRY_TEST_NET=1 -e LBRY_HUBS=127.0.0.1:1 -e LBRY_PRICE=off -e LBRY_UI_PORT=$UI -e LBRY_HOME_PORT=$HOME_PORT -e LBRY_TCP_PORT=5791 -e LBRY_DHT_PORT=5793 -e LBRY_REFLECTOR_PORT=5794 -e LBRY_GUEST_PORT=5795)
gut() { echo "  ok    $*"; }; schlecht() { echo "  FEHLT $*"; docker logs $N 2>&1 | tail -40; exit 1; }
trap 'docker rm -f $N > /dev/null 2>&1 || true' EXIT
IP=$(ip -4 route get 192.0.2.1 | grep -oP 'src \K\S+' || hostname -I | cut -d' ' -f1); A="http://${TEST_IP:-$IP}:$HOME_PORT"
code() { curl -s --noproxy '*' -m 10 -o /dev/null -w '%{http_code}' "$@" || true; }
warte() { for _ in $(seq 1 60); do [ "$(code "$1")" = "$2" ] && return 0; sleep 1; done; return 1; }

mkdir -p "$D"
docker run -d --name $N --network host -e PUID=1234 -e PGID=1235 "${NET[@]}" -v "$D:/data" "$I" > /dev/null
warte "$A/api/status" 401 || schlecht "Oberfläche im Heimnetz ($A)"; gut "Oberfläche antwortet auf $A und verlangt eine Anmeldung"
[ "$(code "http://127.0.0.1:$UI/api/home")" = 200 ] || schlecht "Oberfläche auf dem Gerät selbst"; gut "auf dem Gerät selbst antwortet sie wie immer"
PW=$(docker logs $N 2>&1 | grep -oP 'password for the interface\): \K\S+' || true); [ -n "$PW" ] || schlecht "Passwort im Protokoll"; gut "Passwort steht im Protokoll"
C=$(mktemp); [ "$(curl -s --noproxy '*' -c "$C" -d "{\"key\":\"$PW\"}" "$A/login")" = '{"ok":true}' ] || schlecht "Anmelden"; gut "Anmelden geht"
[ "$(code -b "$C" "$A/api/status")" = 200 ] || schlecht "Status nach dem Anmelden"; [ "$(code -b "$C" "$A/")" = 200 ] || schlecht "Seite nach dem Anmelden"; gut "Seite und Status da"
[ "$(stat -c %u:%g "$D/node_config.json")" = 1234:1235 ] || schlecht "Besitzer der Dateien: $(stat -c %u:%g "$D"/* | sort | uniq -c)"; gut "Dateien gehören PUID und PGID"
docker top $N -eo pid,uid,args | grep -qE '^ *[0-9]+ +1234 .*lbry-oxide' || schlecht "Nutzer des Programms: $(docker top $N -eo pid,uid,args)"; gut "das Programm läuft nicht als root"
S=$(docker inspect -f '{{.State.StartedAt}}' $N); curl -s --noproxy '*' -b "$C" -d '{}' "$A/api/restart" > /dev/null; sleep 3
warte "$A/api/status" 401 || schlecht "nach dem Neustart"; [ "$(docker inspect -f '{{.State.StartedAt}} {{.State.Running}}' $N)" = "$S true" ] || schlecht "Container ist mit neu gestartet"
[ "$(code -b "$C" "$A/api/status")" = 200 ] || schlecht "Anmeldung nach dem Neustart"; gut "Neustart aus der Oberfläche, die Anmeldung gilt weiter"
for _ in $(seq 1 100); do H=$(docker inspect -f '{{.State.Health.Status}}' $N); [ "$H" = healthy ] && break; sleep 1; done; [ "$H" = healthy ] || schlecht "Gesundheit: $H"; gut "Docker meldet: healthy"
T=$(date +%s); docker stop $N > /dev/null; T=$(($(date +%s) - T)); [ $T -lt 6 ] || schlecht "Anhalten dauert $T s"; gut "Anhalten dauert $T s"
docker start $N > /dev/null; warte "$A/api/status" 401 || schlecht "zweiter Start"; [ "$(code -b "$C" "$A/api/status")" = 200 ] || schlecht "Anmeldung nach dem zweiten Start"; gut "zweiter Start, alles noch da"
docker rm -f $N > /dev/null

# compose.yaml, nur mit anderem Image und anderen Ports
O=$(mktemp -d); sed "s#image: .*#image: $I#; s#LBRY_UI_PASSWORD: \"\"#LBRY_UI_PASSWORD: \"nur ein Test\"#" compose.yaml > "$O/compose.yaml"
printf 'services:\n  lbry-oxide:\n    container_name: %s\n    environment:\n' $N > "$O/compose.override.yaml"; for e in "${NET[@]}"; do [ "$e" = -e ] || echo "      ${e%%=*}: \"${e#*=}\"" >> "$O/compose.override.yaml"; done
(cd "$O" && docker compose up -d --pull never > /dev/null 2>&1) || schlecht "docker compose up"
warte "$A/api/status" 401 || schlecht "compose: Oberfläche"; [ "$(curl -s --noproxy '*' -d '{"key":"nur ein Test"}' "$A/login")" = '{"ok":true}' ] || schlecht "compose: Passwort aus der Datei"; [ -f "$O/data/node_config.json" ] || schlecht "compose: Ordner data"
gut "compose.yaml: startet, nimmt das Passwort, legt data an"; (cd "$O" && docker compose down > /dev/null 2>&1)
echo "alles gut"
