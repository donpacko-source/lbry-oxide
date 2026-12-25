#!/data/data/com.termux/files/usr/bin/bash
# Sucht automatisch alte Streams und prüft, welche im DHT Peers haben.
# Aufruf im Projektordner:  bash scripts/suche.sh
cd "$(dirname "$0")/.."
command -v curl >/dev/null || { echo "curl fehlt: pkg install curl"; exit 1; }
PROBE=./lbry-dht/target/release/probe
[ -x "$PROBE" ] || { echo "probe fehlt: cd lbry-dht && cargo build --release --bin probe"; exit 1; }
SEED=$(cut -d' ' -f1 dht_peers.txt 2>/dev/null | head -1)
[ -n "$SEED" ] || { echo "dht_peers.txt leer: erst den Node einmal starten"; exit 1; }
BASE='https://chainquery.lbry.com/api/sql?query=SELECT%20name,sd_hash%20FROM%20claim%20WHERE%20type="stream"%20AND%20transaction_time%20BETWEEN%20'
: > hashes.txt
# je ein Zeitraum aus 2019, 2020, 2021 (Unix-Zeit), je 8 Streams
for range in "1559347200%20AND%201559520000" "1590969600%20AND%201591142400" "1622505600%20AND%201622678400"; do
  curl -s "${BASE}${range}%20AND%20sd_hash%20IS%20NOT%20NULL%20LIMIT%208" \
    | grep -o '"sd_hash": *"[0-9a-f]\{96\}"' | grep -o '[0-9a-f]\{96\}' >> hashes.txt
done
echo "$(wc -l < hashes.txt) Hashes geholt, prüfe sie (je ca. 30 s) ..."
while read -r h; do
  out=$($PROBE lookup "$SEED" "$h" 2>&1)
  n=$(echo "$out" | grep -o '^[0-9]* Peers gefunden' | grep -o '^[0-9]*')
  echo "${n:-?} Peers  $h"
  [ "${n:-0}" -gt 0 ] && { echo "$out"; echo "$h" >> treffer.txt; }
done < hashes.txt
echo "Fertig. Treffer stehen in treffer.txt"
