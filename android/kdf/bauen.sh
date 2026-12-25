#!/usr/bin/env bash
# Baut aus der offiziellen Android-Bibliothek von KDF ein startbares Programm. Aufruf: bauen.sh <NDK-Ordner> <Zielordner>
# Android startet Programme nur aus dem Bibliotheksordner der App, deshalb heißt die Datei lib….so.
set -euo pipefail
NDK=$1; OUT=$2; HERE=$(cd "$(dirname "$0")" && pwd); T=$(mktemp -d)
TAG=v3.0.0-beta; NAME=kdf_d56a7bc-android-aarch64.zip
SHA=1f2303240131ce11dec0afa67a014dd8753c1d3989faa9c701996f09c3e7b595
curl -fsSL --retry 3 -o "$T/k.zip" "https://github.com/KomodoPlatform/komodo-defi-framework/releases/download/$TAG/$NAME"
echo "$SHA  $T/k.zip" | sha256sum -c -
unzip -q "$T/k.zip" -d "$T"
BIN=$(ls -d "$NDK"/toolchains/llvm/prebuilt/*/bin)
"$BIN/clang" --target=aarch64-linux-android24 -O2 -c "$HERE/kdfrun.c" -o "$T/kdfrun.o"
"$BIN/clang++" --target=aarch64-linux-android24 -o "$T/libkdfrun.so" "$T/kdfrun.o" "$T/libkdf.a" \
  -Wl,--gc-sections -Wl,-z,max-page-size=16384 -static-libstdc++ -llog -lz -lm -ldl
"$BIN/llvm-strip" "$T/libkdfrun.so"
mkdir -p "$OUT"; cp "$T/libkdfrun.so" "$OUT/"; ls -la "$OUT"; "$BIN/llvm-readelf" -d "$OUT/libkdfrun.so" | grep NEEDED || true
rm -rf "$T"
