# scripts/

| Script | Purpose |
|---|---|
| `build-release.sh`, `build-release.ps1` | Build release binaries (Linux/Termux, Windows) |
| `setup-seed.sh` | Set up a server (Debian/Ubuntu, as root) as a DHT seed with a systemd unit |
| `windows-fenster.ps1` | Check of the installed Windows app, run by the release workflow: no console windows, trading engine ends with the app |
| `suche.sh` | Find old streams automatically and check which have peers in the DHT (Termux) |
| `lbry-mcp.py` | MCP bridge (stdio) for agents; read-only by default, `LBRY_AGENT_WRITE=1` allows posts, `LBRY_AGENT_POWER=1` adds wallet and trading for keys with the scope `op` or `auto`. |

Do not run these from inside the data folder of a running node.
