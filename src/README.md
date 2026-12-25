# src/ (the node)

Module names stay flat (`crate::kdf`, `crate::dht`, …); the folders only group the files (`#[path]` in `lib.rs`).

| Folder | Contents |
|---|---|
| `wallet/` | Wallet, SPV, transactions, vault, words, keys. **Handle with care: changes here move money.** |
| `net/` | DHT, blob exchange (`blobex`), bridge (`bridge_core`, `bridge_iroh`), hub client, HTTP client, port mapping, measurements of the line |
| `blobs/` | Blob files, blob index, storage and volumes, eviction, streams, progressive loading, limits |
| `reflector/` | Reflector server, client and the reflector network |
| `content/` | Channels, claims, comments, publishing, subscriptions, lists, picks, whole-channel download (`getall`), guest links, block lists |
| `social/` | Feed (`feed*`), live streams (`plive`, `live`), viewer mode |
| `trade/` | Trading through KDF (`kdf`) and the price (`price`) |
| `stats/` | Traffic, resource use, size of the network (census) |
| root | `lib.rs` (start, command line), `main.rs`, `node.rs`, `config.rs`, `settings.rs`, `thr.rs`, `web.rs`, `ui.rs`, `ui.html` (**generated**, see `ui/LIESMICH.md`), `assets/`, icons |

Test data files (`*_vectors.txt`, `kdf_test.zip`, …) lie next to the module that uses them.
