#!/bin/sh
# Startet den Node als gewöhnlichen Nutzer. PUID und PGID legen fest, wem die Dateien in /data gehören (sonst 1000).
set -e
# Ohne eigenes Passwort denkt sich der Node eines aus und schreibt es ins Protokoll. Dafür muss die Variable da sein, auch wenn sie leer ist
export LBRY_UI_PASSWORD="${LBRY_UI_PASSWORD-}"
if [ "$(id -u)" = 0 ] && [ "${PUID:-1000}" != 0 ]; then
  u="${PUID:-1000}" g="${PGID:-1000}"
  # Nur beim ersten Mal oder nach einem Wechsel: Bei vielen Blobs dauert das
  if [ "$(stat -c %u:%g /data)" != "$u:$g" ]; then
    echo "start: /data -> $u:$g"
    chown -R "$u:$g" /data
  fi
  exec setpriv --reuid="$u" --regid="$g" --clear-groups -- /usr/local/bin/lbry-oxide "$@"
fi
exec /usr/local/bin/lbry-oxide "$@"
