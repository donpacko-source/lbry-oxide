#!/usr/bin/env bash
# Richtet diesen Server als LBRY-DHT-Seed ein (Debian/Ubuntu, als root ausführen).
# Voraussetzung: das Projekt liegt in diesem Ordner.
set -euo pipefail

DIR="$(cd "$(dirname "$0")/.." && pwd)"
SVC=lbry-oxide

apt-get update
apt-get install -y build-essential curl ufw
if ! command -v cargo >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
fi
. "$HOME/.cargo/env"

cd "$DIR"
cargo build --release

# Firewall: SSH, DHT (UDP 4444), Blob-Transfer (TCP 5555), Reflector (TCP 5566). Die UI bleibt nur lokal.
ufw allow OpenSSH
ufw allow 4444/udp
ufw allow 5555/tcp
# Reflector (Port 5566): nimmt Blobs anderer Publisher an. Nur nötig, wenn du den Reflector anbietest.
ufw allow 5566/tcp
ufw --force enable

cat > /etc/systemd/system/$SVC.service <<UNIT
[Unit]
Description=LBRY Oxide (DHT-Seed)
After=network-online.target
Wants=network-online.target

[Service]
WorkingDirectory=$DIR
Environment=LBRY_DHT_PORT=4444
Environment=LBRY_DHT_ANNOUNCE=1
ExecStart=$DIR/target/release/lbry-oxide 5555
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
UNIT

systemctl daemon-reload
systemctl enable --now $SVC

IP=$(curl -s https://api.ipify.org || echo "DEINE-SERVER-IP")
echo
echo "Fertig. Dieser Seed ist erreichbar unter:  $IP:4444"
echo "Auf den Handys:  echo \"$IP:4444\" > dht_seeds.txt"
echo "Status:          systemctl status $SVC      Log: journalctl -u $SVC -f"
