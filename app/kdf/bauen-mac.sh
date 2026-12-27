#!/usr/bin/env bash
# Baut das Komodo DeFi Framework für macOS aus dem unveränderten Quelltext, eine Datei für Apple- und Intel-Prozessoren:
#   bauen-mac.sh <zielordner>
# Für macOS bietet das Projekt keine fertige Datei an. Version und Commit sind dieselben wie bei Windows, Linux und Android.
set -euo pipefail
mkdir -p "$1"; OUT=$(cd "$1" && pwd)
TAG=v3.0.0-beta; COMMIT=d56a7bc5028f10b9c1bb8370bb2ee16444796a23
RUST=1.94   # die stabile Fassung vom April 2026, als diese Version entstand
W=$(mktemp -d); cd "$W"
git clone -q --depth 1 --branch "$TAG" https://github.com/KomodoPlatform/komodo-defi-framework.git kdf
[ "$(git -C kdf rev-parse HEAD)" = "$COMMIT" ] || { echo "Falscher Quelltext"; exit 1; }
curl -fsSL -o protoc.zip https://github.com/protocolbuffers/protobuf/releases/download/v25.3/protoc-25.3-osx-universal_binary.zip
echo "c06b6c5527c9b11a30a9c103400ee59eb6882f1766ea786fe4bdbb7f55ee5e6f  protoc.zip" | shasum -a 256 -c -
unzip -q protoc.zip -d protoc; export PROTOC="$W/protoc/bin/protoc"
export KDF_BUILD_TAG=${COMMIT:0:7} MACOSX_DEPLOYMENT_TARGET=13.0
rustup toolchain install "$RUST" --profile minimal --no-self-update
cd kdf
for A in aarch64-apple-darwin x86_64-apple-darwin; do
  rustup target add --toolchain "$RUST" "$A"
  cargo "+$RUST" build --release --locked --target "$A" --bin kdf
done
lipo -create target/{aarch64,x86_64}-apple-darwin/release/kdf -output "$OUT/kdf"
chmod 755 "$OUT/kdf"; codesign --force --sign - "$OUT/kdf"; ls -la "$OUT"; lipo -info "$OUT/kdf"; rm -rf "$W"
