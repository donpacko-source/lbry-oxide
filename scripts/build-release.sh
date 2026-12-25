#!/usr/bin/env bash
# Baut den Node auf diesem Rechner (Linux x86_64, Raspberry Pi / ARM64) und packt ein Archiv nach dist/.
# Aufruf im Projektordner:  bash scripts/build-release.sh
set -euo pipefail
cd "$(dirname "$0")/.."
command -v cargo >/dev/null || . "$HOME/.cargo/env" 2>/dev/null || { echo "Rust fehlt: https://rustup.rs"; exit 1; }

VER=$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)"/\1/')
ARCH=$(uname -m)
case "$ARCH" in
  x86_64) NAMEARCH=linux-x86_64 ;;
  aarch64|arm64) NAMEARCH=linux-arm64 ;;
  *) echo "Unbekannte Architektur: $ARCH"; exit 1 ;;
esac
NAME="lbry-oxide-${VER}-${NAMEARCH}"

cargo build --release
rm -rf "dist/$NAME" && mkdir -p "dist/$NAME/assets"
cp target/release/lbry-oxide "dist/$NAME/"
cp README.md README.de.md LICENSE "dist/$NAME/"; cp -r docs "dist/$NAME/"; cp -r assets/screenshots "dist/$NAME/assets/"
( cd dist && tar czf "$NAME.tar.gz" "$NAME" && sha256sum "$NAME.tar.gz" | tee "$NAME.tar.gz.sha256" )
echo "Fertig: dist/$NAME.tar.gz"
