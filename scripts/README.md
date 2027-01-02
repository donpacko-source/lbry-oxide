# scripts/

| Script | Purpose |
|---|---|
| `build-release.sh`, `build-release.ps1` | Build release binaries (Linux/Termux, Windows) |
| `setup-seed.sh` | Set up a server (Debian/Ubuntu, as root) as a DHT seed with a systemd unit |
| `windows-fenster.ps1` | Check of the installed Windows app, run by the release workflow: no console windows, trading engine ends with the app |
| `mac-pruefen.py` | Check of the Mac app on a real Mac, run by the release workflow: first start, dialogs, downloads, video, studio, trading, restart, quit |
| `direkt-pruefen.py` | Check of the direct way between real machines in different places, run by the workflow `direkt.yml`: they find each other through the real DHT and download without an open port |
| `suchserver-messen.py` | How fast the wallet servers answer the questions of the home page, run by the workflow `direkt.yml` with the input `suchserver` |
| `laden-messen.py` | How fast the fixed blob servers deliver, depending on the number of connections, run by the workflow `direkt.yml` with the input `laden`. It stores nothing |
| `suche.sh` | Find old streams automatically and check which have peers in the DHT (Termux) |
| `lbry-mcp.py` | MCP bridge (stdio) for agents; read-only by default, `LBRY_AGENT_WRITE=1` allows posts, `LBRY_AGENT_PREP=1` adds preparing releases for keys with the right `prep` (publishing stays with you), `LBRY_AGENT_POWER=1` adds wallet and trading for keys with the scope `op` or `auto`. |

Do not run these from inside the data folder of a running node.
