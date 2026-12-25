# lbry-dht

The DHT of the LBRY network (UDP and bencode, compatible with the LBRY SDK). Only the standard library and threads, no other crates.

| File | Contents |
|---|---|
| `src/bencode.rs` | bencode; integer root keys are normalised when reading |
| `src/wire.rs` | datagrams, the four methods `ping`, `findNode`, `findValue`, `store`, protocol v0 and v1, compact peers |
| `src/id.rs` | 48-byte IDs, XOR distance |
| `src/token.rs` | store tokens with rotation |
| `src/routing.rs` | k-buckets (k = 8) with a replacement cache |
| `src/node.rs` | socket, handlers, client calls, iterative search, `announce`, `bootstrap` |
| `src/bin/probe.rs` | tool for trying things out against other nodes |

## Protocol facts

- Root keys `0` to `4`, types 0/1/2, message ID 20 bytes, node ID and hashes 48 bytes. Old software sends the root keys as integers, both are accepted.
- `findValue` answers with `token`, `protocolVersion`, `contacts` or a list of peers under the hash, `p` is the number of pages.
- A compact peer has 54 bytes: IPv4, **TCP** port, node ID. Datagrams have at most 1400 bytes.
- IPv4 only, like the protocol.

## Try it

    cargo test
    cargo run --bin probe -- ping 127.0.0.1:4444
    cargo run --bin probe -- lookup 127.0.0.1:4444 <blob hash, 96 hex characters>

A bootstrap node is an ordinary DHT node with a public address:

    cargo run --release --bin probe -- serve 0.0.0.0:4444 3333 --seeds dht_seeds.txt --peers dht_peers.txt
