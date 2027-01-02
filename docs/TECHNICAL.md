# LBRY Oxide: Technical documentation

For everyone who wants to understand the node, talk to it or build on it. How to use it is described in [HANDBOOK.md](HANDBOOK.md). Deutsche
Fassung: [TECHNIK.md](TECHNIK.md).

As of version 0.8.1, December 2026. **[in test]** means: built and running on the maintainer's devices, but not yet tried with many independent
nodes. What has been measured and what has not is in section 11.

## Contents

1. [Architecture on one page](#1-architecture-on-one-page)
2. [Bridge protocol](#2-bridge-protocol)
3. [Streams: format and playback](#3-streams-format-and-playback)
4. [Storing and serving](#4-storing-and-serving)
5. [Announcing and searching in the DHT](#5-announcing-and-searching-in-the-dht)
6. [Wallet servers](#6-wallet-servers)
7. [Feed and live streams](#7-feed-and-live-streams)
8. [Entries for software](#8-entries-for-software)
9. [Census](#9-census)
10. [Settings, variables and files](#10-settings-variables-and-files)
11. [Measurements](#11-measurements)
12. [Checked against the LBRY daemon](#12-checked-against-the-lbry-daemon)
13. [Building it yourself](#13-building-it-yourself)
14. [Roadmap](#14-roadmap)

## 1. Architecture on one page

**Problem.** Only those who can be reached from outside carry the LBRY network. Phones, laptops and everything behind a router or on mobile data (CGNAT) can
watch but not help. The LBRY apps cannot be changed.

**Idea.** The LBRY network stays as it is. Next to it comes a thin layer over [iroh](https://github.com/n0-computer/iroh) (QUIC) that lets unreachable nodes
take part as well.

```mermaid
flowchart LR
  A["LBRY app"] -- "1 searches the DHT" --> D(("LBRY DHT"))
  D -- "2 address of the bridge" --> A
  A -- "3 asks over TCP" --> B["Bridge<br/>public IP"]
  S["Seeder<br/>phone or PC behind a router"] -- "opens the connection (iroh)" --> B
  B -- "4 fetches the blob" --> S
  B -- "announces the videos" --> D
```

| Part | What it is | Where |
|---|---|---|
| Node | one program: DHT, blob server, reflector, wallet, publishing, interface | `src/`, `lbry-dht/` |
| Interface | one embedded page, German and English, built from small parts | `ui/`, `src/ui.rs` |
| Seeder and bridge | connection over iroh, directory and delivery | `src/net/bridge_core.rs`, `src/net/bridge_iroh.rs` |
| Feed and live | signed posts and live streams between nodes | `src/social/` |
| Software | project pages, releases, source code with `git clone` | `src/content/` |
| Trading | control of the Komodo DeFi Framework, a separate program | `src/trade/` |
| Apps | Windows and macOS (Tauri), Android (Kotlin), the node runs inside the app | `app/`, `android/` |
| Docker | one image for x86-64 and ARM64, built from the finished programs of the release | `docker/`, `compose.yaml` |

**Rules**

1. The LBRY protocol is not changed. Everything new has its own port or protocol name.
2. Neither bridge nor seeder is trusted. Every blob is checked with SHA-384.
3. A bridge stores nothing unless it is explicitly set to.
4. Every role is voluntary and has daily limits. Nobody needs an open port to watch.
5. The files in the `blobs` folder are the state. There is no database.

**Which way a node takes** is decided in one place (`src/net/way.rs`):

| Role | reachable | not reachable | cannot be checked |
|---|---|---|---|
| Direct only | direct | not at all, with `share_watched` from node to node | direct, with `share_watched` also from node to node |
| Seeder | direct, without a bridge | from node to node (2.7, item 4) and through a bridge | direct if the router confirmed the port, otherwise as if not reachable |
| Seeder, “Always through a bridge” | bridge | bridge | bridge |
| Bridge | direct | direct, with a warning | direct |
| Viewer mode, phone without a role | not at all, with `share_watched` from node to node | the same | the same |

Reachable means: a bridge was able to call back (every 10 minutes), or a connection from the internet really came in during the last half hour. Only three failed
probes in a row switch over. A node that is not reachable does not list itself as an ordinary provider in the DHT. A phone never does;
for an old phone that runs at home as a server, `LBRY_DHT_ANNOUNCE=1` lifts that.

**Compatibility.** DHT, blob exchange and reflector speak the same protocol as the LBRY SDK. An existing wallet (12 words or file) keeps its addresses, balance and
channels.

## 2. Bridge protocol

This is how nodes talk to each other over iroh. Other programs may join in. Source: `src/net/bridge_core.rs` (messages, registry, limits) and
`src/net/bridge_iroh.rs` (connection to iroh). The protocol names with `lbry-node` stay, even though the program has a different name.

### 2.1 Basics

| Property | Value |
|---|---|
| Transport | iroh (QUIC); connect by endpoint ID (public key, Ed25519); hole punching, relay as fallback |
| ALPN | `lbry-node/bridge/0` |
| Framing | One bidirectional QUIC stream per request: one text line request, one text line reply, then data if any |
| Encoding | UTF-8, line end `\n` (a preceding `\r` is ignored) |
| Hashes | SHA-384 as 96 lowercase hex characters |
| Longest line | 64 KiB, not counting blob data |
| Hashes per message | at most 500 |
| Largest blob | 2 MiB |

A node's endpoint ID is in `bridge_id.txt`, its secret key in `bridge_key.bin` (in the node's data folder). If the key
is lost, the node gets a new ID at the next start.

### 2.2 Roles in the protocol

- **Seeder:** a node that holds blobs and dials into a bridge (outbound only, so no open port needed).
- **Bridge:** a node with a public IP that accepts seeders, keeps their hashes and answers requests.
- **Asker:** a node, or the bridge itself, that wants to know who has a hash.

The bridge itself can do two jobs: as a **directory** it answers `WHO`; as an **onramp** it fetches blobs with `GET`
and serves them to LBRY apps over the TCP blob protocol. In version 0 both jobs can be switched on separately.

### 2.3 Requests

| Request | Direction | Meaning |
|---|---|---|
| `HAVE <hash> [<hash> …]` | seeder → bridge | "I have these blobs": every blob in the seeder's `blobs/` folder (SD blobs and content blobs), one hash each |
| `HELLO vid1` | seeder → bridge | "I report whole videos." If the bridge answers `OK`, the seeder uses `VID` instead of `HAVE`. Older bridges answer `NO`; the seeder then reports every blob as before. |
| `VID <sd> <head> [<sd> <head> …]` | seeder → bridge | "I have these videos completely." SD blob and first blob of each video, at most 250 videos per message. |
| `HAS <hash>` | bridge → seeder | "Do you have this blob?" Only used when the bridge cannot match the blob to a video, for example after a restart. |
| `GONE <hash> [<hash> …]` | seeder → bridge | "I no longer have these blobs" |
| `WHO <hash>` | asker → bridge | "Who has this hash?" |
| `GET <hash>` | bridge → seeder | "Give me this blob" |
| `PING` | both ways | liveness |

Example (lines shortened):

    HAVE 5c6e…a1 77d0…3f
    OK

### 2.4 Replies

| Reply | Meaning |
|---|---|
| `OK` | done (for `HAVE`, `GONE`, `PING`) |
| `PEERS <id> [<id> …]` | for `WHO`: endpoint IDs (hex) of connected seeders that have the hash. May be empty. |
| `BLOB <n>` | for `GET`: exactly `n` bytes of blob data follow |
| `NO <reason>` | refused or not available; the reason is free text without line breaks |

After `BLOB <n>` the sender sends exactly `n` bytes and ends the stream. The receiver **must** verify the blob: the
SHA-384 of the data has to equal the requested hash. A mismatch counts as a strike against the sender.

### 2.5 Limits and protection

The bridge enforces these limits (defaults, `Limits` in `bridge_core.rs`):

| Limit | Value |
|---|---|
| Concurrently connected seeders | 256 |
| Entries per seeder | 1,000,000 (setting `bridge_cap_hashes`). A video needs 2 entries; older seeders need one per blob. When the limit is reached the bridge answers `NO voll`. |
| Entries in total | one tenth of the RAM at 100 bytes per entry, at least 200,000, at most 20 million |
| Strikes until ban | 5 (wrong hash, timeout) |
| Requests per minute per endpoint ID | 120 (above that `NO too many requests`; above 360 the connection is dropped) |
| Idle time before disconnect | 120 seconds |
| Wait for a seeder on `GET` | 25 seconds by default (setting `bridge_seeder_timeout`, 5 to 40 s) |

- Banned endpoint IDs are listed in `bridge_banned.txt`.
- The seeder has a **daily limit** for data served (setting `seed_mb_day`, default 2048 MB, `0` = unlimited).
- The bridge is not trusted for content: everything that arrives is checked against its hash.
- The bridge sees **which hashes a seeder has**, and the seeder's IP address when no relay is in between.
  See the privacy section of the [handbook](HANDBOOK.md#12-privacy-and-security).

**Why 25 seconds?** Seeders on mobile data (measured 4 to 9 Mbit/s upload) need up to about 32 s for a 2 MiB blob while the path is still warming up. LBRY apps give up
after 30 s (`blob_download_timeout` in the LBRY SDK), which is why the upper limit is 40 s.

### 2.6 Flow: an LBRY app fetches a blob through the bridge

1. The seeder connects with the bridge's ID and sends `HELLO vid1`, then `VID <sd> <head>` for each video (to older bridges `HAVE <blob hashes>`; every 30 seconds it compares its `blobs/`
   folder and reports only what is new, what is gone with `GONE`). It reports a finished download at once.
2. The bridge adds the hashes to its announcement in the LBRY DHT (`announceable()`), with its own IP.
3. An LBRY app looks up the hash in the DHT, finds the bridge IP and asks it over the TCP blob protocol.
4. The bridge sends `GET <blob hash>` to a matching seeder, checks the answer and passes the blob on.

#### Pass-through mode (`onramp_keep` = 0, default)

The bridge does not store the blobs it fetches for LBRY apps. A stream is requested as a series of 2 MiB blobs, so the
bridge **prefetches** ahead into a RAM buffer (`onramp_prefetch_mb`, default 256, maximum 4096): up to 32 blobs in
parallel, 60 s per blob; buffered entries expire after 5 minutes; after the client disconnects the bridge keeps
serving what was already requested for up to 90 s. Nothing is written to disk. With `onramp_keep` = 1 the blobs are
kept in a cache instead (see section 7, item 6).

For `WHO` an iroh node asks the bridge directly and gets endpoint IDs. (Connections from node to node are in
2.7.)

### 2.7 Discovery, connection from node to node, and limits [in test]

None of this changes the protocol `lbry-node/bridge/0`. New things have names of their own.

1. **Roles separated:** "directory" (`HAVE`, `GONE`, `WHO`) and "onramp" (`GET` for LBRY apps with daily limit and
   bandwidth limit) are switched on one by one. A directory without onramp serves nothing to LBRY apps.
2. **Finding bridges:**
   - Announcement in the LBRY DHT under `SHA-384("lbry-node-bridge-v1")`, modelled on the reflector key. The DHT stores
     only the IP. Only bridges with a detected public IP announce (every 20 minutes).
   - **Hello port** (TCP 5568, change with `LBRY_BRIDGE_HELLO_PORT`): after connecting, the bridge sends one line
     `LBRYBRIDGE 0 <ID> [address,address,...]` and closes. `<ID>` is the iroh ID (64 hex characters), followed by up to
     8 other known bridges (peer exchange, one level). The hello port is not the blob port.
     The ID is not taken on faith: in iroh the key belongs to the ID, so a wrong ID never connects.
     If the bridge only accepts invited seeders, the line `ACCESS invited` follows. Seeders that look for bridges themselves
     do not try there. Older nodes skip the line.
   - Also `bridges.txt` (one `ip[:port]` or one ID per line, `#` for comments) and the ID typed by hand on the card.
     Addresses from `bridges.txt` may be private; addresses from DHT and exchange never.
3. **Several bridges per seeder:** a seeder keeps up to 3 connections to different bridges. A connection gives up after
   5 consecutive strikes, then the seeder looks for a replacement. Without a configured ID it finds all by itself.
4. **From node to node, without a bridge and without an open port** (`src/net/mesh.rs`):
   - **Entry:** a seeder nobody can reach from outside lists every complete video in the LBRY DHT under the key
     `SHA-384("lbry-oxide iroh-seeder v1" + SD hash)`, with the hash as 48 bytes. Under the ordinary key other LBRY programs would find it
     too and dial its TCP port in vain. An entry there always has 54 bytes: IPv4 (set by the node that stores it), port, node ID. Instead
     of the node ID it carries the iroh ID (32 bytes) and the IPv6 address (16 bytes, all zero: none), and as the port the UDP port of
     iroh. It is renewed every 6 hours.
   - **Search:** for every video a node looks under both keys at once. Seeders that answered "Who still has this?" are added.
   - **Download:** ALPN `lbry-node/direct/0`, one stream with `GET` per piece (2.4), `PING` works too. The downloader checks every piece
     with SHA-384. It uses an endpoint of its own with a random key that is not listed anywhere and closes after two idle minutes.
   - **Direct only:** the relay servers of iroh help to connect, video data does not pass through them. Both sides check this before every
     piece and stop if the direct path is lost midway. If no direct path appears within 8 seconds, the node downloads elsewhere. This
     happens mostly when one side has no IPv6 and its router uses a different port for every destination, as in some mobile networks.
   - **Limits:** the same as on the blob port (`max_sessions`, `peer_daily_gb`, `seed_mb_day`), plus at most 4 pieces at a time per visitor.
   - **Switches:** `seed_direct` for seeders, `share_watched` for everyone else (“Share what you watch, too?”), `load_direct` for downloading. Both sides see each other's address, as with every download in
     the LBRY network. With "Always through a bridge" the node shares nothing this way. Whoever was a seeder before this existed is asked
     once. A phone without a role shares on Wi-Fi only (or with `mobile_data` = 1), and there the default of `seed_mb_day` applies. What was shared today is kept in
     `seed_days.txt`, so a restart does not reset the limit.
   - **Tested** in a rebuilt network with two households behind closed routers: downloading, a 25-second outage, a restart of the seeder.
     In the real network on December 27, between machines at GitHub: two offered one video each, a seeder and one without a role but with
     `share_watched`. Linux, Windows and Mac found both through the DHT and downloaded everything directly, without an open port.
     `.github/workflows/direkt.yml` repeats that. Between home connections and in mobile networks it has not been tried yet.
5. **Limits per bridge:** maximum number of seeders, maximum number of blobs per seeder, bandwidth of the onramp in total
   and per seeder (kbit/s). Per seeder each of these can be overridden individually and a seeder can be blocked
   (`bridge_seeders.tsv`: ID, name, cap, kbit/s, blocked). Changes apply within 30 seconds at most, no restart. Per client
   IP the blob server already limits today (`peer_daily_gb`).
   The bridge keeps to the bandwidth by reading only that fast; all pieces under way share it. If a piece would take longer than
   `bridge_seeder_timeout` that way, the bridge asks the next seeder. What nodes load directly from each other does not pass the bridge.
   **What a seeder offers:** the operator can open a list with name, kind and size of every file ("Show items"). The names come from the SD blobs,
   which the bridge fetches when the list is opened, titles and thumbnails from the wallet server. Single files can be blocked there.
6. **Onramp cache (only with `onramp_keep` = 1):** blobs fetched for LBRY apps are kept; they expire `onramp_cache_days`
   days (default 7, 0 = never) after the last delivery, and together they take at most `onramp_cache_gb` GB (default 20,
   0 = unlimited); then the least recently used goes first. Index: `onramp_cache.tsv` (hash, size, last used), cleanup
   every 10 minutes. Only blobs listed there are ever deleted. If the user downloads a stream themselves, it belongs to
   them and is no longer cleaned up.

Still open: own relay server, claim with tag `lbrynode-bridge`.

### 2.8 Versions

`lbry-node/bridge/0` is the first version. An incompatible change gets a new ALPN name (`lbry-node/bridge/1`). A node may
offer several ALPNs.

## 3. Streams: format and playback

The data format of a LBRY stream and how the node plays a video while it is still loading. Source: `src/content/mkstream.rs`,
`src/blobs/progressive.rs`, `src/ui.rs`.

### 3.1 The format (compatible with the LBRY SDK)

A stream is a list of **blobs** plus one small **SD blob** that describes it.

| Part | What it is |
|---|---|
| Data blob | A piece of the file, **encrypted**, at most 2 MiB (2,097,152 bytes). The blob hash is the SHA-384 of the encrypted bytes. |
| Plain size per blob | Every blob except the last holds exactly **2,097,151** bytes of the original file (AES-CBC with PKCS7 padding fills it up to 2 MiB). |
| Encryption | AES-128-CBC with PKCS7 padding. One random 16-byte key for the whole stream, a random IV per blob. |
| SD blob | JSON with sorted keys (formatted like Python's `json.dumps`): the key, the file name, and for each data blob its number, hash, length and IV. The last entry has no hash and length 0 (end marker). |
| `sd_hash` | SHA-384 of the SD blob. This is the hash you paste to load a stream, and the one published in the claim. |
| `stream_hash` | Computed from the SD content exactly as the LBRY SDK does. |

Because the key is inside the SD blob, anyone who has the SD blob and the data blobs can decrypt the stream. The
encryption stops a blob host from reading what it stores casually; it is not a secret between publisher and viewers.

**Compatibility is tested, not assumed.** `mkstream.rs` builds streams byte-for-byte like `lbry-sdk`'s
`StreamDescriptor.create_stream`; the tests compare against test vectors produced by the LBRY SDK
(`mkstream_vectors.txt`; there are also vectors for channels, publishing and file-name cleaning in `src/`). A stream published by this node therefore has the same `sd_hash` the LBRY SDK would compute for
the same input.

### 3.2 Playing while loading

The UI plays a video through the node's local HTTP server (`/file/<sd_hash>`), the same way a browser plays any file, with
**Range requests** so seeking works.

Because every blob except the last has the same plain size (2,097,151 bytes), a position in the video maps to a blob
without reading the blobs before it:

    blob number = position / 2,097,151
    offset in blob = position % 2,097,151

(`locate()` in `progressive.rs`.) This is what lets a viewer jump to minute 40 and have the node fetch just that blob.

Steps for one playback request (`serve_progressive` in `ui.rs`):

1. Wait for the SD blob (up to about 90 s). Without it nothing is known about the stream.
2. Work out the total size. The last blob has 1 to 16 bytes of padding, so before it is loaded the size is known only
   to within 15 bytes: the node takes the size from the claim if it fits, otherwise the upper bound. Once the last blob
   is on disk the size is exact.
3. Parse the `Range` header (`bytes=a-b`, `bytes=a-`, `bytes=-n`) and answer `206 Partial Content` with
   `Content-Range`, or `200` without a Range header, or `416` if the range is impossible.
4. For each blob in the range: wait until it is there, check its SHA-384, decrypt it, send the needed part.

A small cache keeps up to 4 decrypted blobs (about 8 MB) for 60 s, because players ask repeatedly for the same last
blob (to check the size) and for neighbours when seeking.

**Load order.** The node loads the first blob first, then the last one (a MP4 usually has its index at the end and some
players need it before they start), then the rest. The current play position has priority over the plain order.
The first blob gets the line to itself if possible, so that playback starts earlier; the other connections are already open by
then. If it takes longer than a second and the provider is the limit, not the line, the others start anyway.

**Saving files** takes the same way, also for everything that is not a video: straight from the blobs, without a second copy and without the whole file in memory. An
800 MB file needed 816 MB of memory and 2 seconds of preparation up to 0.8.0, now 31 MB and none (28 December). Only what other programs have split into pieces of
unusual size is put together in `export/` first, piece by piece in a file next to it.

**Who delivers** (`src/net/pull.rs`). Everybody who has the video delivers at the same time: the fixed servers, LBRY apps and other nodes from the
DHT, seeders at home. Loading starts with whoever answers first, the others join while it runs.

- Four connections receive at once. Two more are allowed when all are busy, and stay only if that makes it at least 15 % faster. Who still waits
  for a server's answer after a quarter of a second does not count, somebody else orders the next piece meanwhile.
- A piece is ordered a second time elsewhere if the answer takes twice as long as usual (at least half a second), if nothing arrives for 1.5
  seconds, or if it runs at less than a third of the usual speed. This happens at the end of a download and for the piece the player needs next.
  The download ends with the last piece, not with the last connection.
- Pieces go to the disk as they arrive, at most 128 KB each are in memory. They get their name only after the hash is right.
- Channels and subscriptions load three videos at once (phones: two).

### 3.3 Things players do that we handle

These came from bugs in the LBRY SDK's issue tracker and are covered by tests or code comments:

- Safari first asks for `bytes=0-1`; the end of the range is honoured (`bytes=10-19` returns exactly that).
- A player aborting a Range request when the user seeks is normal; the node ends that connection quietly (write
  timeout 60 s, write error ends the delivery).
- Blobs are stored one by one after their hash is checked, so a timeout leaves a usable partial stream ("incomplete
  x of y"), and loading can continue later.

### 3.4 Compared with the LBRY daemon

- **Same:** blob format, SD format, hashes, encryption and the protocol for fetching blobs.
- **Not compared:** the order in which the LBRY daemon fetches the blobs of a stream. The loading order in 3.2 only applies to LBRY Oxide.
- **Measured:** when the LBRY daemon fetched single blobs one after the other, it needed about 1.4 to 2.4 s per blob for DHT search and connecting (24 November). A
  complete download with `lbrynet get` has not been measured.

## 4. Storing and serving

**One place for all blobs.** Only `src/blobs/shelf.rs` knows where a blob lies. It writes to a temporary file, checks the hash and then renames it.

- Up to 1,000,000 blobs all lie directly in `blobs/`, after that new ones go into 256 subfolders (`blobs/00` to `blobs/ff`, by the first two characters of the
  hash). On exFAT, FAT32 and NTFS over FUSE this starts at 5,000. `LBRY_BLOB_ROOM` changes the threshold.
- Reason: a single ext4 folder with ordinary settings accepts nothing more at around 3.8 million blobs (about 8 TB). Spread out, about 2,000 TB fit on one disk by
  calculation.
- What exists does not move, both places are read. If a folder stops accepting files earlier, the node starts spreading by itself.

**Blob index** (`blob_index_min`, from 50,000 blobs). It remembers what lies in the folder: about 20 bytes per blob, also stored on disk. The folder stays
authoritative; every 6 hours the node rebuilds the index from it.

**Memory.** Every two minutes the node lets go of what has expired: answers of the wallet servers after 3 to 30 minutes, their transactions 20 minutes after they
were last used, the titles of the library after 10 and packed pages after 30 minutes without a request. What stays is 8 bytes per blob of a video, plus the 20
bytes in the blob index, and about 60 bytes on average per entry the node keeps for others. The diagnosis lists the large items under "Memory per set".

**Serving.** On Linux, checked blobs go from disk to the network with `sendfile`, without a detour through memory (`src/net/deliver.rs`). The node checks the content
the first time and then once a week. It skips that if it has just downloaded the blob itself or if the integrity check has already read it. If the content is
damaged, the connection is cut before the last piece and the blob counts as missing. For sending it uses BBR for TCP and
BBR3 for iroh on Linux. `LBRY_TCP_CC=cubic` and `LBRY_QUIC_CC=cubic` switch back to the older method.

**Limits when serving:** 30 seconds without progress end a connection. The daily limit `peer_daily_gb` applies per remote address. The number of connections follows
the free memory, at most 4096.

**Integrity check** (`scrub_days`, 90 days per pass). Damage only counts after the second read. The old file stays until a checked replacement is there. If a lot of
damage appears in a short time, the check stops, because that points to a dying drive.

**Preserved long-term** (`src/content/pins.rs`, lists in `pins.tsv` and `pin_channels.tsv`) **[in test]**.

- Protection: a full limit (`evict_oldest`) and viewer mode delete none of it, nor your own uploads, nor what “Saving rare content” fetched. Through the API,
  `POST /api/streams/del/<hash>` deletes something preserved only with `?pinned=1`.
- Downloading: whatever someone taps at once, the rest one after the other. If nobody offers a piece right now, the pauses grow from 10 minutes to 3 days. For whole
  channels and lists read in, 5 % of the limit stays free (at most 20 GB), and nothing else is ever deleted for them. The node looks through a channel for new items every 6 hours, and completely once a week.
- List: `GET /api/pins/list?off=&n=&q=&sort=&f=&ch=&art=` gives pages (at most 200), including what “Saving rare content” fetched. `GET /api/pins.csv` is the whole
  list, `POST /api/pins/add` with `"list":true` reads one in.
- Checking: every 30 days it reads every piece and compares it with its hash, at most 10 MB/s. The integrity check repairs damage. If the drive is missing, the node
  does not download everything again.
- Counting: the number of others comes from the DHT, each internet address counts once. Your own connection is left out, and so are the bridges the node is connected to,
  because their address also stands for what the node itself serves. If too few nodes answer, the old number stays.

**Watched only** (`src/blobs/seen.rs`, list in `seen.tsv`) **[in test]**.

- The player downloads with `GET /api/get/<SD hash>?watch=1`, ahead of time with `?watch=pre`. Without `watch` it means: keep. What was there before stays an ordinary video.
- With `share_watched` = 1, watched videos stay and are offered like every complete video. Otherwise the web interface deletes them after watching
  (`POST /api/streams/del/<SD hash>?seen=1`), the phone app leaves them, and the node never offers them. What was only preloaded is not offered with 1 either.
- Their space counts as free. When it is needed, the one not watched for the longest time goes first, after 15 minutes at the earliest. In viewer mode they go after
  `viewer_keep_min`, with `share_watched` = 1 after one day at the earliest.
- If a video is deleted while it is still downloading, the download stops too.

**Paused** (`src/content/pause.rs`, list in `paused.tsv`) **[in test]**.

- `POST /api/pause/<SD hash>` pauses a download, `/api/pause/all` all that are running. The pieces already there stay. `POST /api/get/<SD hash>` continues.
- While it is paused, no other task starts it either: not subscriptions, preserving or “Download all videos”, and not a restart. Watching it continues it.
- `GET /api/status` lists it under `jobs` with `"state":"angehalten"` and the number of pieces that are there.

## 5. Announcing and searching in the DHT

- **What is announced:** the SD blob and the first blob of every complete video, renewed every 6 hours. Entries expire after 24.
- **Only nodes that anyone can get through to:** a node behind a router only answers those it has just written to itself. It may search and download, but nobody
  would find an entry stored there. So a second address that nobody else knows pings every new contact. Whoever does not answer it goes neither into the contacts
  nor into the list.
- **Sender of the entries:** entries go out from a UDP port that never answers and changes every 4 minutes. The node ID and TCP port in them stay the node's own.
  Reason: the lbry-sdk no longer shows the entries of an address to anyone once it has answered at some point and a single later answer is missing, until it
  restarts. An address that has never answered is only hidden for 12 minutes per hour. `LBRY_DHT_EXTRA=0` switches off this point and the one before.
- **In bulk:** if at least 500 entries are waiting, the node works out the 8 closest nodes for each entry itself and stores it there directly, with at most
  8 requests per second and node. A cross-check decides whether it stays that way or continues one by one.
- **Self-check:** every 5 minutes a short-lived second DHT identity looks for one of the node's own videos. The page shows how many of 8 nodes name it on average
  over the last hour. If none does, the node stores it again at once.
- **New internet address:** many home connections regularly get a different IP. The node notices without asking any service: the token other nodes hand out
  for entries is only valid for the IP of whoever asked. Every 2 minutes it compares the token at 10 nodes. If nearly all of them have a different one at the
  same time, it renews the port on the router and enters everything again at once, even if the change happened while it was switched off.
- **Direct search:** the node keeps a list of all reachable DHT nodes (`dht_nodes.txt`), renewed every 6 hours, on a phone at most once a day. With it, it asks
  the closest nodes for a video all at once. Without the list it searches the usual way.
- **Own meeting points** in the same DHT, each a fixed key: `SHA-384("lbry-node-bridge-v1")` for bridges, `SHA-384("lbry-node-reflector-v1")` for reflectors,
  `SHA-384("lbry-feed-nodes-v1")` for the feed, one per half day and one per hour for the census (9.3), plus one per video for seeders without an open port (2.7, item 4). Other LBRY programs only see announcements for hashes they do not know.
- **iroh address** (`iroh_dht`): one entry per node, every 6 hours. It is not signed, iroh checks the ID when connecting.
- **Router** (`src/net/portmap.rs`): the node asks it over UPnP or NAT-PMP for TCP 5555 (videos) and UDP 5557 (DHT), and depending on the role for the
  ports of the bridge, iroh and the reflector. The openings last one hour and are renewed every 20 minutes. `portmap` = 0 turns this off.
- **Windows Firewall** (`src/net/firewall.rs`): the node reads the rules through the Windows interface and judges the network profiles in effect right
  now. A block for the program file is stronger than any permission; it appears for example after “Cancel” at the first start. Only an administrator may
  change rules: the program starts itself once more with `--firewall open` or `close`, Windows asks, and that second start changes the rules and nothing
  else. The permission covers the program file, TCP and UDP, in all network profiles. Rules of other programs and rules for single remote addresses stay.
  `GET /api/firewall` shows the state, `POST /api/firewall` with `{"open":true}` or `{"open":false}` changes it. AI agents may not do that.

## 6. Wallet servers

Search, channels and balance come from a hub. Two are preset. The node looks out for more (`src/net/hubfind.rs`):

- **Where:** at the addresses from the LBRY software, at everything a hub names with `server.peers.subscribe` (its operator types that in by hand), and with one UDP
  packet each at nodes that are currently alive in the DHT or in your own blockchain. Phones and anonymous mode leave out the UDP packets.
- **When:** once a day, on a phone once a week. If no server answers, at once.
- **Check:** right chain, last block younger than 6 hours, and the search must return a hit whose transaction is correct. Addresses in the home network are never
  contacted. The list is in `hubs_found.tsv`, `GET /api/hubs` shows it.
- **Use:** only if none of the preset ones answers. When they are back, the node returns to them. If a server stays silent, the next one is tried alongside after
  1.5 seconds.

The node does not trust the hub blindly: it verifies block headers and transactions itself (SPV). Only the Android app leaves this out, because it would have to
download about 480 MB of headers at the first start. There, every payment is marked as reported by the wallet server only.

**Few round trips:** what costs time here is mostly the distance. The node keeps up to three connections open for 60 seconds and asks for everything it already knows in one
go: all transactions of a page at once, together with those of the channels the hub names along with them. With 100 ms of latency the first page of “Discover” takes 0.3 to
0.5 instead of 2.9 seconds in a rebuilt setup. Balance and history are asked for many addresses at once: with 44 used addresses and 100 payments they are there after 0.5
and 0.6 instead of 12 and 36 seconds (28 December, 100 ms of latency). What can be spent is looked up the same way
since 0.8.2, for up to 20,000 addresses per chain. A test compares that with a search address by address (`scan_account`).
For sending payments and syncing headers it always uses a fresh connection.

**Lists of the home page** (`src/net/hublists.rs`): for every new list the hub itself computes for one to three seconds, and a few seconds later it starts all over again for it
(measured on December 27, `scripts/suchserver-messen.py`). So the node gives at once what it got a short while ago and refreshes it alongside: trends and popular items for up
to 30 minutes, new items for up to 10. It always fetches three pages in a row, so nobody waits while paging.

**Large channels:** per question a hub counts and returns only the beginning of a list, older ones up to 10,000 entries, newer ones up to 1,000. After that the
node goes on asking with the time of the last entry (`channel_list` in `src/net/hub.rs`) and can show every page. The full number comes from its own count
(`chansize.tsv`). Until that is finished, a “+” stands behind it.

**Several wallets [in test]:** the first one is in `wallet_vault.txt`, every further one in `wallet_vault-<no>.txt`, each with its channels, keys, purchases and
publications next to it. `wallet_vault.txt.list` remembers the active one and the names. `GET /api/wallet/list` lists all, `POST /api/wallet/switch {nr}` switches,
`POST /api/wallet/name {nr,name}` renames, `create` and `restore` add another one with `"more":1`. During a payment, while something is being published or during your own
live stream the node does not switch. `/api/status` gives the number of the active one as `wal`, which is how all open pages notice the change.

**Changing entries:** `POST /api/update/preview` and `/send` take the entry (`txid`, `vout`) and only what changes: `title`, `description`, `tags`, `thumb`, `license`,
`fee_cur`, `fee_amt`, the `sd_hash` of a prepared file, and `ids` for playlists. Everything else stays byte for byte, unknown fields included. The fields are in ascending
order, the way the lbry-sdk writes them: search servers and other apps rewrite an entry before they check the signature. Up to 0.8.1 this was often wrong after a
change, and the channel was missing there. In 52 cases the result has been compared byte for byte with what the protobuf library writes using the schema of the lbry-sdk.

The node also checks the signature of channel entries, but rejects invalid ones only with `LBRY_SIG_ENFORCE=1`. There is no search index of its own yet.

## 7. Feed and live streams

**[in test]** Both run over their own iroh protocols and change nothing in the LBRY network.

### Feed

- **Topics** in iroh-gossip: `sha256("lbry-feed-v1/" + key)`. The key is the claim ID of a channel, `v:<claim>` for the discussion under a video or `l:<session>` for the
  room of a live stream.
- **Posts** are signed with the channel's key and checked before they are accepted. Kinds: `post`, `reply`, `like`, `repost`, `quote`, `del`. Text at most
  1,000 characters. The browser scales pictures down to 1,280 pixels, which also drops the place they were taken.
- **Entry without a fixed server** (`src/social/feed_meet.rs`): reachable nodes list themselves in the DHT every 6 hours under `sha384("lbry-feed-nodes-v1")`. Over
  `lbry-feed-meet/1` a node asks three of them per topic (`T <sha256 of the topic>`) and gets at most 8 feed IDs. The entry node remembers who asked for 2.5 hours, so two
  nodes behind routers find each other too.
- **What others see:** the DHT only shows that a feed runs at an IP. The entry nodes that are asked see which topics a node asks for and could recognise followers of a channel
  that way. Neighbours in the swarm see the IP address.
- **No archive.** Gossip stores nothing. A node shows what it has received or what others still have.
- **Even without following:** a reply, a like or a quote also goes to the topic of the channel that owns the post, and to every channel mentioned in the text. That way
  the channel learns about it even if it does not follow the sender.

### Notifications

- The node collects them itself (`src/social/notes.rs`, state in `notes.json`), even if no interface is open. All devices show the same state.
- **Where from:** feed, live streams, subscriptions, swaps and new versions come from what the node knows anyway. It asks only for comments (comment server) and incoming
  LBC (wallet server): every 10 minutes, on a phone every 28. The five newest videos of your own are checked in every round, the older ones in turn.
- `GET /api/notes` returns the list, with `?rev=<n>` only if something changed. `POST /api/notes/seen {n}` resets the red number, `/api/notes/read {id}` or `{n}` marks as
  read. `/api/status` gives the number of new ones and the state as `bell`.
- `notes_off` lists what should not appear: `comment`, `lbc`, `reply`, `like`, `video`, `live`, `swap`. For `update` there is `update_hint`.

### Live streams

- The browser delivers pieces of 2 seconds (at most 2 MB). The node signs each with a session key that the channel vouches for.
- Viewers fetch them over `lbry-live/1` (`INFO`, `SEG`): as many as `live_direct` straight from the sender, the others from viewers who pass them on (`live_relay`), at most
  3 levels deep. Free places are reported in the room of the stream. A wrong signature blocks a relay for 5 minutes.
- With `live_helper` a node relays up to 3 streams of other people, even if nobody is watching there.
- `lbry-speed/1` measures the line against another node (up to 12 MB).
- **Reach, simulated only** (70 % phones, 29 % PCs, sender with 100 Mbit/s): about 150 viewers at 2 Mbit/s, 400 at 1 Mbit/s and 770 at 0.5 Mbit/s. This has not been
  measured in a real swarm.

### Datasets for AI

`GET /api/ai/export?fmt=text|pairs&limit=N` returns JSON lines, `GET /api/ai/search?q=…` searches them, `GET /api/ai/channels` lists the channels. They contain only feed texts of
channels whose latest post on the matter starts with `#kiok`. `#kinein` withdraws the release.

## 8. Entries for software

**[in test]** The details are a readable block at the end of the description. Nothing changes in the blockchain format, other LBRY apps show it as text. Any app may use the
format.

```
--- Release ---
Project: My Tool
Version: 1.2.0
OS: Linux
CPU: ARM64
SHA-256: 9f2c…
Source: https://github.com/me/my-tool
Changes:
- faster start
- fixed crash
```

- The block starts with a line of its own, `--- Release ---`; the last one counts. `Project` and `Version` are required. Order and case do not matter, `Changes:` comes last.
  Description and block together have at most 1500 characters.
- **Belonging together:** every file is an entry of its own in the same channel. The same project name means the same project.
- **README:** `Type: README` instead of `Version`; the file is ordinary Markdown. The newest entry counts. Inserted pictures are `data:` addresses at the end of the file.
- **Source code:** `Type: Source` and `Commit: …`; the file is a Git bundle (version 2) with the full history. The node serves it at `http://<node>/git/<channel>/<project>` for
  `git clone`. Without our node: download the file, then `git clone file.bundle folder`. Shallow clones and `git push` do not work, submodules and Git LFS are not included.
- **Withdraw:** `Status: withdrawn` and `Reason: …`. **Mirror:** `Mirror: yes`.
- **Confirm the source:** `Source:` is a statement by the channel. If the GitHub project contains a file `lbry-channel.txt` with the claim ID of the channel, the node shows the source as
  confirmed.
- **Checked by others:** other channels confirm in the feed that they have the same file, with the lines `Check: same-as-developer` or `Check: built-from-source` and `SHA-256: …`. These are
  statements, not proof.
- **Discussion:** feed posts on the oldest entry of the project. The first line is the title, then `Topic: bug`, `idea` or `question`. Replies name `Re: <post ID>`, `Topic: closed` closes a
  topic.
- **Older software** without the block is recognised by the file name, for example `OBS-Studio-29.1.3-x64.exe`.

**Authenticity.** Every LBRY entry contains the SHA-384 of the whole file and is signed by the channel. The node assembles the file, compares the checksum and verifies the signature.

**Many files with a table** (CSV in the folder, comma or semicolon): `file,title,description,tags,language,license,date`.

## 9. Census

**[in test]** A small, voluntary protocol: nodes report that they exist and how much they hold, and anyone can evaluate the whole network. Any node or
client in the LBRY DHT can implement it, for example in Go. Source: `src/stats/census.rs` and `src/stats/census_days.rs`.

Without a census nobody knows how many nodes there are, what they hold together and what exists only once. It is not a replacement for checking: the
figures are self-reported.

### 9.1 Areas

The area of a stream is given by the first three hex characters of its **SD hash**, read as a number: `000` is 0,
`fff` is 4095. Nobody assigns areas. SD hashes are spread evenly, so every area holds about 1/4096 of all streams.
With the chain state of 28 November 2026 (43.3 million streams, about 9.4 PB) that is about 10,580 streams and about
2.3 TB per area.

### 9.2 The report

Plain text, UTF-8, at most 64 KiB, one `key=value` per line after a first line `lbry-census 1`:

```
lbry-census 1
ver=lbry-oxide-0.8.1
at=1796375100
up=86400
streams=300
complete=280
blobs=9000
bytes=190000000000
limit_gb=400
cover=<8192 hex characters>
node=0011223344556677
sample=<280 times 12 hex characters>
days=20789:12:9,20790:13:10
```

| Key | Meaning |
|---|---|
| `ver` | Client name and version, at most 24 characters from `A-Z a-z 0-9 . - _`, for example `lbry-oxide-0.8.1`. Use your own client name so mixed networks can be told apart |
| `at` | Time of the measurement, seconds since 1970 |
| `up` | Uptime in seconds |
| `streams` | Streams (complete or not) that the node offers |
| `complete` | Of these, held completely, so `complete <= streams` |
| `blobs` | Blobs stored |
| `bytes` | Bytes stored |
| `limit_gb` | Storage limit in GB (0 = none) |
| `cover` | 4096 bytes as 8192 lowercase hex characters. Byte *i* is the number of **complete** streams whose SD hash starts with the three hex characters of *i*, capped at 255 |
| `node` | Since 0.8.1: the first 16 hex characters of the DHT node ID. It tells the asking node whether the one it means really is at that address |
| `sample` | Since 0.8.1: a sample of the complete streams, see 9.6. No separators, ascending, 12 hex characters per stream, at most 512 streams |
| `days` | Since 0.8.1: the node's own counts of the last 60 days, separated by commas: `day:seen:on`, the day as the number of days since 1970 |

Unknown keys must be ignored. A report without a valid `cover` of exactly 8192 characters is rejected, and so is one with more than 20 PB or
100 million streams.

**The report holds no titles, names or files.** The sample does name single videos, though: whoever knows the SD hash of a video can work out whether it is
in the sample of a node. So only what the node offers to everyone anyway belongs in it. What was only watched, or is set to "do not offer", is missing from
the whole report except for `blobs` and `bytes`.

### 9.3 Announcing in the DHT

**Half-day.** Twice a day there is a new rendezvous key. The half-day is the UTC date and the hour block, `T00` from 00:00 to
11:59 and `T12` from 12:00 to 23:59:

```
slot = "2026-12-04T12"
key  = SHA-384( "lbry-node-census-v1:" + slot )        (48 bytes, like a blob hash)
```

A node announces this key like any blob hash (store with its TCP blob port) and repeats that hourly. Other clients see an announcement for a hash they do
not know and ignore it.

Test value: `SHA-384("lbry-node-census-v1:2026-12-04T12")` =
`243f3c9adcb6f060acec91877c568bfd89aaf02295d51ec6540e8fdfec03a437f335cd6c022f3f825641e7cb74f1f66e`

**Sign of life (since 0.8.1).** Entries stay in the DHT for 24 hours, even if the node was switched off long ago. For "on right now" there is therefore a
key of its own for every hour:

```
hour = "2026-12-28T09"
key  = SHA-384( "lbry-oxide-alive-v1:" + hour )
```

The sign of life is due at a fixed minute of every hour: the first two bytes of the DHT node ID as a number (big-endian), modulo 60. After the start and
after a pause the node reports at once. A node stores up to two entries:

1. an ordinary one with its DHT node ID and the TCP blob port,
2. if it can be reached directly (2.7), a second one for the way over iroh. The ID there is the iroh ID (32 bytes) followed by the first 16 bytes of the
   DHT node ID, the port is the UDP port of iroh.

The same 16 bytes in both entries tell the asking node that it is one and the same node.

### 9.4 Fetching a report

Ask the node on its normal blob port for a fixed pseudo hash, with the normal single-blob request:

```
pseudo = SHA-384( "lbry-node-census-stats-v1" )
       = c21d675a7ae4bdb7d1e8ee07d0610bf7f890ae505b4b3d47070beefa794f213505454f3b727fd81d6a66f0524beb7dca
```

The node answers in the frame of a blob reply: a JSON line with `incoming_blob` (`blob_hash` = the pseudo hash,
`length` = size of the report) directly followed by that many bytes, the report. No newline in between. A node that
does not take part, or refuses, answers like for an unknown blob (`"error": "blob not found"`). The pseudo hash is not
a real blob and never counts as a delivered blob in statistics. See `blobex.rs` for the exact frames.

If nobody gets in from outside, the same question goes the direct way (2.7): the pseudo hash is requested there like a blob.

Limits that the reference node applies: at most 12 queries per IP and hour (more are answered as unknown), report
cached for 5 minutes.

### 9.5 Evaluating

1. **Seen in 24 hours:** find the keys of the current and the two previous half-days (iterate, read all pages), drop private and loopback addresses.
   Entries expire after 24 hours, so the three together cover this period.
2. **Who was there when:** find the keys of the last 24 hours. Every entry belongs to one hour in which the node was on. It is **on right now** with an entry
   of the current hour, and with one of the previous hour as long as the next sign of life is not overdue: due minute + 5 is greater than the current minute.
3. Entries with the same first 16 bytes of the ID are one node. At most 8 nodes per IP address and 600 in total.
4. Ask every node for its report, first over TCP, then the direct way (16 at a time, 150 seconds at most for all). If the report names another ID than the
   DHT, the answer does not count for that node.
5. Sum up. Whoever answered is on, even without a sign of life, and has been since `at - up`. This way nodes before 0.8.1 count as well, and gaps in the
   hours are closed.

Nodes that are off by now can be missing: the LBRY daemon stops showing entries once the node behind them no longer answers. The figures for 24 hours are
therefore too small rather than too large.

The reference node counts by itself every 6 hours, for the first time 12 minutes after the start, if it takes part in the census itself. Phones only count
on request. `census.json` holds the last count without addresses, `census_days.tsv` the history: every count for eight days, one value per day before that.
For days on which the node was off it takes the median of the `days` of the others. The hours in which it was on itself are kept in `census_on.txt`, because
the DHT does not show it its own entries.

The command line tool: `lbry-oxide --census census.json` writes the summary and `census.json.shards.tsv` with the figures per area, run from an
empty folder (otherwise the node ID file of a running node is shared). It uses UDP port 5599 and does not announce.

### 9.6 How many copies there are

In `sample` every node names up to 512 of its complete streams, chosen by the same calculation for everyone:

```
place = first 6 bytes of SHA-384( "lbry-oxide census sample v1" ‖ SD hash (48 bytes) )
```

The 512 smallest values go in. If two nodes have the same video, it is therefore in both samples as long as there is room. Only the range up to the smallest
"last" value of all full samples is compared, because up to there all of them are complete. In this range the asking node counts the copies per video and
extends the ratio to all videos and bytes. With few nodes and small libraries this is exact, with large ones an estimate. If a node has videos but no sample
(before 0.8.1), there is no statement about copies.

The prefix `lbry-oxide census sample v1` must never change, or the samples of different versions no longer match.

### 9.7 Privacy and the switch

- Anyone who evaluates sees, per node: IP and port (already public in the DHT), whether it is on, number of streams and blobs, bytes, limit, uptime,
  version, the map of counts per area and the sample (see 9.2). The interface shows no addresses.
- Taking part must be **switchable**. The reference node has the setting `census_public` (default on). Off means:
  no announcement and every query is answered as unknown. In viewer mode, with Tor and when the node is invisible in the LBRY network it does not take
  part either. Phones are invisible by default.
- The figures are not checked. Anyone can report wrong values. Spot checks (ask a node for a random hash from an area
  it reports) are planned, not built.

### 9.8 Minimal client checklist

- [ ] Count complete streams per area, build the report text. Only what the node offers anyway.
- [ ] Every half-day compute the key, announce with the blob port, repeat hourly.
- [ ] In the blob server: request for the pseudo hash returns the report (rate limited, switchable).
- [ ] Optional: the hourly sign of life (9.3), the sample (9.6) and the evaluation (9.5).
- [ ] Check against the two test values above.

## 10. Settings, variables and files

Settings are in `node_settings.tsv`. Precedence: **setting, then environment variable, then default.** An empty value
resets to the default. Everything is validated on save; wallet secrets are not stored there.

**Wallet and trading**

| Setting | Default | Meaning |
|---|---|---|
| `pay_limit_lbc` | 50 | Highest amount in LBC per payment (1 to 10,000,000). Settings → Wallet |
| `lock_min` | 0 | Minutes after which the wallet locks itself, `0` = never (at most 240) |
| `hubs` | a-hub1.odysee.com:50001, hub.lbry.grin.io:50001 | Wallet servers, up to 6, separated by commas |
| `hubs_auto` | empty | Find spare servers: `1` on, `0` off. Empty = on, except with your own list in `hubs` |
| `comment_url` | https://comments.odysee.com/api/v2 | Comment server |
| `kdf_max_lbc` | 0 | Highest amount of LBC per trade order, `0` = no limit (see [HANDBOOK.md](HANDBOOK.md#7-trading-lbc)) |
| `market_gossip` | 1 | Read and send market announcements (needs the feed, see [HANDBOOK.md](HANDBOOK.md#7-trading-lbc)) |

**AI agents (see [HANDBOOK.md](HANDBOOK.md#8-ai-agents))**

| Setting | Default | Meaning |
|---|---|---|
| `agent_on` | 0 | 1 = turn on access for AI agents |
| `agent_budget` | 0 | Daily budget in LBC for keys with the "Operator" permission, `0` = no limit |

**Node, storage and network**

| Setting | Default | Meaning |
|---|---|---|
| `app_name` | LBRY Oxide | Name in the UI |
| `node_on` | 1 | 0 = pause the node: announce nothing, no incoming connections |
| `share_watched` | empty | Share what you watch, too: 1 = yes, 0 = no, empty = not asked yet. Empty acts like 0 |
| `viewer_mode` | 0 | 1 = watch only, offer nothing (except with `share_watched` = 1) |
| `viewer_keep_min` | 360 | Viewer mode: minutes after which an unused video is deleted |
| `evict_oldest` | 0 | 1 = delete the oldest videos automatically when the storage limit is reached |
| `rescue_gb` | 0 | Save rare content: share in GB, 0 = off |
| `rescue_day_gb` | 20 | Save rare content: at most this much per day |
| `rescue_max` | 2 | Save rare content: only if at most this many other nodes offer it |
| `rescue_src` | subs | Save rare content: sources `subs`, `list`, `top` |
| `scrub_days` | 90 | Integrity check: days per pass (7 to 365), 0 = off; 0 on Android |
| `export_gb` | 2 | Size of the folder `export/` in GB, `0` = unlimited |
| `blob_index_min` | 50000 | From this many blobs on the blob index is built (env `LBRY_BLOB_INDEX_MIN`) |
| `peer_daily_gb` | 4 | How much a single peer (one IP) may fetch per day, then refused. `0` = unlimited |
| `max_sessions` | 0 | How many connections from others the node accepts at the same time. `0` = automatic, based on free memory, at most 4096 |
| `mobile_data` | 0 | Android app only: also fetch on its own over mobile data (new videos from subscriptions, rare content). The “Performance” level under Settings → Phone & battery sets it to 1 |
| `portmap` | 1 | 1 = open ports on the router automatically (UPnP, NAT-PMP) |
| `iroh_udp_port` | 7843 | Fixed UDP port for iroh, `0` = random (takes effect after a restart) |
| `iroh_dht` | 1 | 1 = announce the iroh address (public IP and iroh UDP port) in the LBRY DHT and look up other nodes there; 0 = off. One entry per node (not per blob), refreshed every 6 hours; lookups are cached for 5 to 10 minutes. Always off in anonymous mode. Entries are unsigned; iroh checks the ID on connect. Finding an address does not get through NAT by itself: both sides behind NAT still need a relay |
| `census_public` | 1 | 1 = take part in the census of nodes (announce and give key figures), 0 = off |
| `views_public` | 0 | 1 = show your view counts publicly |
| `notes_off` | empty | Notifications that should not appear, separated by commas (section 7) |
| `update_hint` | 1 | Check once a day whether there is a newer version, 0 = off. See [HANDBOOK.md](HANDBOOK.md#12-privacy-and-security) |
| `anon_mode` | 0 | Anonymous mode (Tor), takes effect after a restart (also `LBRY_ANON=1`). See [HANDBOOK.md](HANDBOOK.md#12-privacy-and-security) |
| `anon_socks` | 127.0.0.1:9050 | SOCKS5 address of Tor (also `LBRY_ANON_SOCKS`) |

**Publishing and reflector**

| Setting | Default | Meaning |
|---|---|---|
| `upload_part_gb` | 20 | Size of one part when a large file is split (GB) |
| `upload_max_gb` | 200 | Largest file the node accepts for upload (GB) |
| `reflector_upstream` | reflector.lbry.com:5566 | Reflector uploads go to |
| `reflector_public` | empty | Public address of your own reflector |
| `reflector_auto` | 1 | Adopt reflectors that were found automatically |

**Seeder**

| Setting | Default | Meaning |
|---|---|---|
| `offer_seed` | empty | 1 = seeder: share videos, directly or through a bridge |
| `seed_way` | empty | `auto` = directly if reachable from outside, otherwise through a bridge. `bridge` = always through a bridge. Empty = `auto`; with a fixed `bridge_id` = `bridge` |
| `bridge_id` | empty | Fixed bridge (64 characters, also `ID@IP:PORT`). Empty = find bridges itself |
| `seed_mb_day` | 2048 | Give at most this many MB per day, `0` = unlimited. Your own value counts for all ways, the default only through a bridge and on a phone |
| `seed_scope` | angeboten | What is reported: `angeboten` (offered), `uploads` or `alles` (everything) |
| `seed_direct` | empty | Other LBRY Oxide nodes download straight from this seeder, even without an open port: 1 = yes, 0 = no, empty = not asked yet. Newly choosing the seeder role sets 1 |
| `load_direct` | 1 | Download from such seeders (they see your address). 0 = no |

**Bridge**

| Setting | Default | Meaning |
|---|---|---|
| `offer_dir` | empty | 1 = directory: tells other nodes which seeder has something |
| `offer_onramp` | empty | 1 = onramp: serve LBRY apps |
| `bridge_access` | open | `open` = any seeder, `invited` = invited ones only. When you switch the bridge on in the UI, "invited only" is preselected |
| `bridge_max_seeders` | 256 | At most this many seeders at the same time |
| `bridge_cap_hashes` | 1000000 | Entries per seeder. A video needs 2, older seeders need one per blob |
| `bridge_seeder_timeout` | 25 | Seconds the bridge waits for a seeder per blob (5 to 40) |
| `bridge_bw_kbit` | 0 | Bandwidth for all requests together in kbit/s, `0` = free |
| `bridge_seed_bw_kbit` | 0 | Bandwidth per seeder in kbit/s, `0` = free |
| `bridge_bw_pct` | 0 | Instead: share of the measured line in percent, `0` = off |
| `bridge_seed_bw_pct` | 0 | Instead: share of the measured speed per seeder, `0` = off |
| `bridge_log_days` | 365 | Days the log (IP addresses, amounts of data) is kept (1 to 1095) |
| `onramp_mb_day` | 20480 | At most this many MB per day to LBRY apps, `0` = unlimited |
| `onramp_keep` | 0 | 0 = pass-through (RAM only), 1 = keep blobs on disk |
| `onramp_prefetch` | 4 | Fetch this many blobs ahead (0 to 16) |
| `onramp_prefetch_mb` | 256 | RAM buffer in pass-through mode in MB (at most 4096) |
| `onramp_cache_days` | 7 | With `onramp_keep` = 1: days until deletion, `0` = never |
| `onramp_cache_gb` | 20 | With `onramp_keep` = 1: space in GB, `0` = no limit |
| `bridge_mode` | off | Older form of the role: `off`, `seed` or `serve`. The `offer_*` switches take precedence |

**Feed and live streams (see [HANDBOOK.md](HANDBOOK.md#6-feed-and-live-streams))**

| Setting | Default | Meaning |
|---|---|---|
| `feed` | 0 | 1 = turn the feed on |
| `feed_peers` | empty | Fixed contacts for the feed (node IDs, at most 8) |
| `feed_follow` | empty | Channels you follow in the feed (at most 100) |
| `mod_follow` | empty | Moderator channels whose block lists apply (at most 20) |
| `live_direct` | 5 | When streaming: this many viewers fetch straight from you (1 to 100) |
| `live_relay` | 2 | When watching: you pass the stream on to this many (0 to 50) |
| `live_helper` | 0 | Helper mode: pass on this many foreign streams (0 to 3) |
| `live_unknown` | 0 | 1 = also show streams from unknown channels |
| `up_share` | 60 | Share of your upload line for streams in percent (10 to 95) |
| `up_auto` | 0 | 1 = let the slots follow the measurement |
| `up_manual` | 0 | Upload set by hand in Mbit/s, `0` = use the measurement |
| `speed_serve` | 1 | 1 = help other nodes measure their line |
| `speed_peer` | empty | Fixed partner for measuring (node ID) |

The node fills `up_measured`, `up_ts`, `line_up_kbit`, `line_down_kbit` and `line_at` itself with measurements.

Important environment variables:

| Variable | Effect |
|---|---|
| `LBRY_UI_PORT` | Port of the UI (default 5580, local only) |
| `LBRY_UI_PASSWORD` | Turns on the interface in the home network and sets its password (at least 8 characters). Set but empty: the node makes one up and writes it to the log. A password changed later in the interface applies until the variable changes |
| `LBRY_HOME_PORT` | Port of the interface in the home network (default 5582) |
| `LBRY_TCP_PORT`, `LBRY_DHT_PORT` | Blob port (default 5555) and DHT port (default 5557) |
| `LBRY_DATA_DIR` | Data folder, like `--data-dir` |
| `LBRY_DOCKER` | `1` in the Docker image: on a restart from the interface the process replaces itself instead of starting a new one |
| `LBRY_API_TOKEN` | Access key: UI and API only answer with `Authorization: Bearer <key>`. Keys for AI agents keep working, `/git/` stays open (read-only). The Android app sets a new one at every start, because on Android every app can reach `127.0.0.1` |
| `LBRY_SPV=0` | Neither download nor verify block headers |
| `LBRY_TCP_PORT` | TCP blob port |
| `LBRY_REFLECTOR_PORT` | Port of the reflector (default 5566) |
| `LBRY_PUBLIC_IP` | Your public IPv4 if detection fails |
| `LBRY_DHT_ANNOUNCE=0` | Do not announce in the DHT. `1` = always announce, even if the check says nobody gets through |
| `LBRY_REACH` | `yes` or `no`: overrides the check whether the node can be reached from outside |
| `LBRY_BRIDGE` | `serve` or `seed:<ID>` |
| `LBRY_SEED_MB_DAY` | Daily limit of the seeder if no setting is set |
| `LBRY_SETTINGS_FILE`, `LBRY_HEADERS_FILE` | Other path for `node_settings.tsv`, `headers.dat` |
| `LBRY_HUBS`, `LBRY_COMMENT_URL`, `LBRY_REFLECTOR_UPSTREAM` | Defaults for hubs, comments, reflector |
| `LBRY_TCP_CC` | Congestion control on the blob port under Linux, default `bbr`. Empty = the system default |
| `LBRY_BLOB_ROOM` | From this many blobs in the folder `blobs` on, new ones go into subfolders (default 1,000,000, on exFAT/FAT32 5,000) |
| `LBRY_QUIC_CC` | `cubic` returns iroh connections (bridge, feed, live) to the older congestion control instead of BBR |
| `LBRY_IROH_RELAY`, `LBRY_IROH_CA` | A relay server of your own (`iroh-relay`) instead of those run by n0, for example `https://relay.example`, and with a certificate of your own the file of the issuing authority (DER). All nodes involved need the same entry |
| `LBRY_TEST_NET` | `1` for test runs: the node looks for bridges, reflectors, feed and census at meeting points of its own and does not knock at other people's nodes. In the Android emulator the app sets it by itself |

More variables (`LBRY_DHT_*`, `LBRY_IP_DAILY_MB`, `LBRY_UPLOAD_MAX_GB` and others) control details of the DHT and the
limits; they are in the source next to the code that uses them.

### Interface in the home network [in test]

Source: `src/net/homeui.rs`. A port of its own (5582) next to the ordinary one, which still only answers on the device itself. Off by default.

- **Who gets in:** only addresses from private networks (10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, 169.254.0.0/16, plus 100.64.0.0/10 for Tailscale).
  All other connections are closed without an answer. This is why Docker needs `network_mode: host`, otherwise the node may see an address of a Docker
  network instead of the real one.
- **Logging in:** only a check value is stored (PBKDF2-HMAC-SHA512, 210,000 rounds). After five wrong tries the pause grows from 30 seconds to 15 minutes.
  The cookie is invisible to scripts and only valid on the same site, a login expires 90 days after it was last used. At most 20 devices. A new password
  logs everyone out.
- **Locked,** because the transmission is not encrypted: everything that contains a password, the 12 words or a wallet file, moves money or hands out AI
  keys. The page does not even send it, and the node refuses it as well. **Wallet in the home network too** lifts this.
- **Other websites** in the same browser cannot trigger anything: requests that change something need the matching `Origin`.
- **`git clone`** over this port asks for the password, any name works.
- Endpoints: `GET /api/home` (state), `POST /api/home` (change), `POST /login`, `POST /logout`.

### Files

In the node's working folder you will find, among others:

| File | Content |
|---|---|
| `blobs/` | The data itself, one file per blob; with very many blobs also in the subfolders `00` to `ff` |
| `node_settings.tsv` | Settings |
| `home_ui.txt`, `home_ui_login.tsv` | Interface in the home network: switch, check value of the password, checksums of the logged-in devices |
| `census.json`, `census_days.tsv`, `census_on.txt` | Last count, history and the node's own hours (section 9) |
| `node_config.json` | Node configuration, e.g. reflector size and whether it is visible |
| `dht_seeds.txt` | Start addresses for the DHT (`IP:port`, one per line) |
| `dht_nodes.txt` | List of all reachable DHT nodes for the direct search (the node creates it itself) |
| `hubs_found.tsv` | Wallet servers found by the node (it creates the file) |
| `chansize.tsv` | Entries and size of the channels as counted by the node |
| `newver.tsv` | Newest known version and when the node last looked |
| `pins.tsv`, `pin_channels.tsv` | What is preserved long-term: videos and whole channels |
| `seen.tsv` | Videos that were only watched, and when last |
| `paused.tsv` | Paused downloads |
| `notes.json` | Notifications and which of them have been read |
| `wallet_vault.txt`, `wallet_vault-2.txt` … | One wallet each, encrypted. Files of the same name with `.channels`, `.chankeys`, `.buys`, `.sent` and `.published` belong to it |
| `seed_days.txt` | Bytes shared per day, for the daily limit and the display of the last 7 days |
| `bridge_key.bin` | **Secret key of the bridge/seeder.** Back it up, do not share. Lost = new ID |
| `bridge_id.txt` | The matching public ID (to hand out) |
| `bridge_banned.txt` | Blocked endpoint IDs |
| `uploads/` | Files waiting to be prepared for publishing |

The wallet is stored encrypted with a password. Keep only small change on it; the words are generated on the device
the node runs on.

## 11. Measurements

All figures are measured unless stated otherwise. They come from single set-ups, so take them as hints, not as benchmarks.

### In the real network

| What | Result |
|---|---|
| Seeder behind a router (PC on DS-Lite, phone on mobile data) serves LBRY apps through a bridge | test client and the real LBRY daemon got correct blobs, SHA-384 matched every time |
| Passing through 100.7 MB (49 blobs), November | PC on Wi-Fi 21 s (37.6 Mbit/s), phone on mobile data 94 s (8.6 Mbit/s) |
| Phone to bridge, 20 MB | 20.93 MB directly over IPv6, nothing over a relay |
| Announcing in bulk, 22 December | 5,016 of 5,016 entries at 155 nodes in 96 s, 10 of 10 samples found from outside. One by one: 965 entries in 49 minutes |
| Nodes that show our entries, one server on 26 December | before 79 of 218. With 0.7.6 121 of 138 at 14:15 and 86 at 18:50 (18 do not show them at the moment, 34 have gone silent since) |

The limit on the phone's path was the phone's upload, not iroh and not the bridge.

### Against the LBRY daemon (25 December)

In a test environment with 2 cores and simulated lines. The counterpart was the blob server from lbry-sdk 0.113.0.

| Serving | LBRY daemon | LBRY Oxide |
|---|---|---|
| Answer after an idle pause | 0.90 ms | 0.62 ms |
| Answer on a new connection | 0.14 ms | 0.09 ms |
| 2 MB, first time a blob is served, not checked yet (27 December) | 0.55 ms | 3.7 ms |
| 2 MB, first time, already read by the integrity check, also after a restart (27 December) | – | 0.5 ms |
| 2 MB, afterwards (27 December) | 0.52 ms | 0.45 ms |
| 16 downloaders at once | 8.0 to 8.5 ms | 1.3 to 1.7 ms |
| 48 downloaders at once | 29 to 30 ms | 5.3 to 6.2 ms |
| CPU time per GB served, from the second time on | 115 to 129 ms | 109 to 117 ms |
| Memory with 300 slow downloaders | 75 MB (its blob server only) | 23 to 26 MB (node without content) |
| Memory at rest with 3,400 videos (180,000 blobs) and 50,000 entries of other nodes (28 December) | not measured | 39 MB (up to 0.8.0: 72 MB) |

The check at the first delivery costs about 1.7 s of CPU time per GB. It is skipped for everything the node has just downloaded or the integrity check has already
read. A pass takes 90 days by itself, with “Check now” (Node → Storage) it runs quickly. Visitors notice neither: on a line with 300 Mbit/s and 30 ms an
unchecked piece arrives after 88.6 instead of 88.4 ms (26 December).

| Line | with CUBIC (Linux default) | with BBR (LBRY Oxide) |
|---|---|---|
| 300 Mbit/s, 30 ms, no loss | 180 Mbit/s | 186 Mbit/s |
| 300 Mbit/s, 30 ms, 0.1 % loss | 19 to 28 Mbit/s | 165 Mbit/s |
| 1 Gbit/s, no loss | 412 Mbit/s | 397 Mbit/s |
| Original client through bridge and seeder, 50 Mbit/s, 0.5 % loss | 3.7 Mbit/s, 23 of 32 blobs in 100 s | 35 to 39 Mbit/s, all 32 in 14 s |

### Start of a video (25 December, simulated lines)

Time to the first piece, before and after the downloader was reworked:

| Line | before | now |
|---|---|---|
| 300 Mbit/s, 30 ms | 0.44 s | 0.34 s |
| 50 Mbit/s, 50 ms | 1.39 s | 0.77 s |
| 20 Mbit/s | 2.79 s | 1.16 s |
| 5 Mbit/s | 12.3 s | 7.4 s |

The whole video takes the same time or up to 10 % longer. When an old daemon served over a line with loss, the rework gained nothing.

### Large collections (artificial blobs, one PC)

| What | Result |
|---|---|
| Blob index for 3 million blobs | built in 15 s |
| Seeder with 3 million blobs (about 6 TB, 30,000 videos) | at most 126 MB of memory, everything reported after a good 2.5 minutes |
| Bridge for 150,000 videos | at most 202 MB of memory |
| An ext4 folder that is really full | 32 of 32 new blobs went into the subfolders |

### Not proven

- Smooth playback of a whole video through a bridge, measured from start to end.
- A feed or live stream with many independent nodes; the reach is only simulated.
- Home seeding with real disks, many terabytes on exFAT or FAT32.
- The new serving figures on Windows and between unrelated nodes on the internet.
- Spare wallet servers: checked with stand-in hubs, not with a real outage.
- Whether being easier to find since 0.7.6 lasts for days. So far one afternoon has been measured: of the nodes that answer, 83 % showed us at the end, 68 % before.
- Preserving over months. The check every 30 days was tested with shifted dates, not by waiting.
- The Mac app on ordinary Macs. Every build installs, uses, restarts and closes it on GitHub's Macs, one with an Apple chip and one with Intel. macOS 13 and 14 have not been tried.
- The permission in Windows Firewall on an ordinary PC. Every build checks it on Windows Server 2025 from a second system. There Windows agrees
  without asking.

## 12. Checked against the LBRY daemon

Before the release, the public history of the LBRY SDK (`lbrynet`) was read for problems a new node must not repeat: 439 fix commits since v0.30, 187 older commits, all
1,806 issues and the neighbouring projects (reflector.go, lbry.go, hub, herald.go, lbry-desktop, lbry-android, lbcd). This is a review, not a benchmark. These gaps were found
in our node:

| Gap | Old problem | State in 0.8.1 |
|---|---|---|
| A client that does not read blocks a session forever | #950 | fixed: 30 s without progress end it |
| A trickling peer holds a downloader | #2070, #701 | fixed: at least 64 KB per 20 s, at most 5 minutes per blob |
| Startup waits for the first peer list | #1281, #1245 | fixed: the DHT starts alongside |
| All blobs in one folder | #3704 | fixed: subfolders, see section 4 |
| The routing table keeps an old ID when an address returns with a new one | commits 154702e6, e260de59 | fixed |
| Deleting does not stop a running download | #1199 | fixed |
| A crash in the DHT receiver goes unnoticed | PR #3734 | partly: it is in the log and in `panic.log`, but that part does not restart by itself |
| Signatures of channel entries are not checked by the node | commits 65f3d780, fe9aa666 | checked and counted, rejected only with `LBRY_SIG_ENFORCE=1` |
| A reflector names at most 2,000 missing blobs, very large files would need a second pass | #3296 | open |

**Already solved by the design:** temporary file, hash check, then rename for every blob; wallet words only encrypted, every payment asks for the password; starts without a
wallet server; time limits on all hub calls; limits per session, per IP and per day.

## 13. Building it yourself

    cargo build --release      # one build for everything, iroh is included
    cargo test --release

- **Run tests** in a fresh folder, not in the data folder of a running node. Some read `node_settings.tsv` and `headers.dat` from the current folder.
- **Interface:** the parts are in `ui/`. After a change, `python3 ui/bauen.py` builds `src/ui.html` and the files loaded later. German strings are the keys of the English dictionary
  (`ui/js/sprache/`). On opening, the last picture of the home page is there at once (`ui/js/start/08-bild.js`), remembered by the browser. The main script is a file of its own
  and is fetched only once per version. Large areas such as network, studio and trading are loaded only when you open them, and fetched ahead of time when nothing else is going on.
- **Program packages:** `scripts/build-release.sh` (Linux x86-64 and ARM64) and `scripts/build-release.ps1` (Windows) put an archive with a checksum into `dist/`.
  `.github/workflows/release.yml` does the same on GitHub.
- **Apps for Windows and macOS:** see [app/README.md](../app/README.md). **Android app:** source in [`android/`](../android), built by `.github/workflows/android.yml`.
  The permanent signature is added in `release.yml`, from a secret of the GitHub project. An app you build yourself has a different one, so it cannot be
  installed over the published one.
- **Encrypted connections** need no `curl`. The node brings its own HTTPS client (`src/net/http.rs`).

| Command | Purpose |
|---|---|
| `lbry-oxide [port]` | start the node, blob port 5555 |
| `--data-dir <folder>`, `--ui-port <port>` | data folder and port of the interface |
| `--census <file>` | evaluate the census (section 9) |
| `--rescue-list <file>` | write a list of rare videos |
| `--make-kdf-bundle <folder>` | prepare the trading program for a package without a download |
| `--portmap-test` | check whether the router opens ports |
| `--firewall`, `--firewall open`, `--firewall close` | Windows: show, give or take back the permission in the firewall |

## 14. Roadmap

Ordered by benefit and effort, without dates.

1. **Home seeding in practice:** a Raspberry Pi with real disks behind a bridge, then a guide.
2. **Less dependent on other people's servers:** a search index of its own based on lbcd, and an iroh relay of its own.
3. **Apps:** a signed Windows installer, a Mac app registered with Apple, a desktop app for Linux.
4. **Large files:** join parts in the node and play them as one video.
5. **Direct connections** between two nodes behind routers, tested in the field.
6. **Live streams:** viewers also exchange pieces with each other.
7. **Census:** check the figures with samples.

What will not work: LBRY apps do not speak iroh, for nodes behind a router they always need a bridge. Titles, channels and payments are in the blockchain; without a hub or an index of
its own, no node can read them.
