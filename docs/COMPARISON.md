# What is new compared to the lbry-sdk?

> As of LBRY Oxide 0.8.1, December 2026. Compared with the lbry-sdk 0.113.0 (`lbrynet`, last change on GitHub: 2 August 2024). That is the service that also
> does the work inside LBRY Desktop. [Deutsch](VERGLEICH.md)

LBRY Oxide is written from scratch and speaks the same protocols: wallets, channels and videos stay the same, and both programs download from each other. This
page goes area by area through what has been added, what works differently and [what the lbry-sdk can do and LBRY Oxide cannot](#15-what-the-lbry-sdk-can-do-and-lbry-oxide-cannot).

**[in test]** means: built and checked, but used by few people so far. **[prototype]** means: hardly tried.

## Contents

1. [The most important first](#1-the-most-important-first)
2. [Structure and use](#2-structure-and-use)
3. [Sharing](#3-sharing)
4. [Being found in the network](#4-being-found-in-the-network)
5. [Downloading and playing](#5-downloading-and-playing)
6. [Storing and preserving](#6-storing-and-preserving)
7. [Publishing](#7-publishing)
8. [Software and source code](#8-software-and-source-code)
9. [Feed, comments and live streams](#9-feed-comments-and-live-streams)
10. [Wallet and blockchain](#10-wallet-and-blockchain)
11. [Trading and AI agents](#11-trading-and-ai-agents)
12. [Security and privacy](#12-security-and-privacy)
13. [Measured](#13-measured)
14. [What stays the same](#14-what-stays-the-same)
15. [What the lbry-sdk can do and LBRY Oxide cannot](#15-what-the-lbry-sdk-can-do-and-lbry-oxide-cannot)
16. [All 94 commands compared](#16-all-94-commands-compared)
17. [How this was compared](#17-how-this-was-compared)

## 1. The most important first

- **You can share from any connection,** even if the router lets nobody in.
- **Everything is in one program:** node, interface, wallet, studio, feed and trading.
- **Videos and whole channels can be preserved long-term.** The node checks them regularly and shows how many others still have them.
- **Feed and live streams** run from node to node, with no server in between.
- **Software** gets project pages with versions, a README and source code to clone.
- **LBC can be swapped** without an exchange and without a custodian.
- **It needs less:** 300 slow downloaders take 26 instead of 75 MB of memory, 16 fast ones get their data about five times as soon.

## 2. Structure and use

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Use | a service that other programs control with commands. Only LBRY Desktop brings an interface | its own interface, in the browser or as an app, in English and German |
| Ready-made programs | Windows, Mac and Linux for Intel and AMD | also Mac with Apple chip, Raspberry Pi and other ARM64 devices, Android and Docker |
| From other devices | without a password, so it only makes sense on the device itself | in the home network with a password **[in test]**, plus a link for guests who may only watch |
| Data | files and a database | files only |
| Is everything working? | the command `status` | a page that says so in one sentence, with the reason if something is wrong |
| Appearance | – | two looks, each light and dark, with fonts and colours to choose |
| New version | – | the node looks on GitHub once a day and tells you. It installs nothing by itself, and you can turn the check off |

## 3. Sharing

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| The router lets nobody in | nobody can download from you | other LBRY Oxide nodes still download straight from you, even if both are behind a router. For the other LBRY apps a bridge helps **[in test]** |
| Opening the port in the router | UPnP | UPnP or NAT-PMP, plus a check from outside every 10 minutes |
| Windows firewall | set it up yourself | one switch **[in test]** |
| IPv6 | no | yes, between LBRY Oxide nodes |
| Several devices on one connection | each needs its own open port | do not get in each other's way |
| What you only watch | is stored and offered by itself | the node asks once. Without a Yes it offers none of it **[in test]** |
| Limits | none to set | amount per remote node and day, amount per day, speed, number of connections |
| Sending finished files to a server | everything downloaded and published goes to one fixed reflector | only what you send, to a reflector of your choice |
| Being a reflector yourself | no setting for it | turn it on and decide how many GB others may use |

**New roles:** A **bridge** is a server that passes on other people's videos without storing them, for example for your own devices at home. A **helper** passes on
live streams. The node checks by itself which roles your device can take.

## 4. Being found in the network

Both enter two records per video in the network's directory (DHT): one for the description, one for the first piece.

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Many records | at most ten at once, each with its own search | in bulk: 5,016 records in 96 seconds (measured on 22 December) |
| Renewal | every 12 hours | every 6 hours |
| Where they are stored | also on nodes that strangers cannot reach | only on nodes that everyone can reach |
| Check | counts how many nodes accepted | searches for one of its own videos every 5 minutes, the way a stranger would. If nobody finds it, it is entered again |
| New internet address | the records only follow at the next renewal | the node notices within minutes and enters everything again at once |
| Nodes without an open port | enter themselves but cannot be reached | have a record of their own that lets other LBRY Oxide nodes reach them directly **[in test]** |
| How big is the network? | – | census: how many LBRY Oxide nodes there are, which one was on when, what exists only once **[in test]** |

## 5. Downloading and playing

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Pieces of a video | one after the other. Up to four sources race to deliver the same piece | every source delivers a different piece at the same time |
| Start | the first piece | the first piece alone on the line, then the last one, which many players need before they start, then the rest |
| Jumping | loads from the new position | the same, and that position goes before everything else |
| Fixed servers | after 2 seconds | at once, at the same time as the search in the network |
| Slow sources | cut off after 30 seconds per piece, even if data is still coming | cut off only when fewer than 64 KB arrive in 20 seconds |
| Saving a file | writes a second, decrypted copy | delivers it straight from the pieces, without a second copy |
| A whole channel | – | one video after the other, also with the page closed and for channels with tens of thousands of videos |

Also new: sections for shorts, articles, books, music and photos, your own lists, continue watching, and a map of where the pieces come from.

## 6. Storing and preserving

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Preserving long-term | – | one video or a whole channel, including what is added later. Never deleted by itself, checked every 30 days, and you see how many others still have it **[in test]** |
| Damaged files | only looks whether a file exists and how big it is | reads everything bit by bit, compares the checksums and fetches replacements from the network |
| Storage limit reached | deletes the oldest single pieces, which leaves videos incomplete | downloads nothing new or, if you like, deletes whole videos: those only watched first, never preserved ones or your own uploads |
| Helping the network, if you like | downloads pieces that happen to match its own ID | downloads videos that hardly anyone offers any more |
| Very large collections | all pieces in one folder. On common Linux drives it is full at about 8 TB | spreads them over subfolders. Checked with artificial data: 6 TB with at most 126 MB of memory **[in test]** |
| Another drive | change the folder and restart | move while running, with a verified copy **[in test]** |
| Crash while writing | writes under the final name right away | writes next to it, checks, then renames |
| What was deleted? | – | a list: what, when and why |

## 7. Publishing

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| One file | one command with all details | drag it in. The node recognises what it is and shows the next steps |
| Many files | one command per file | a whole folder at once, details from the file names or a CSV file |
| Editing | converts a video if FFmpeg is installed | studio: cut, split, join, portrait format, text, filters, frames, subtitles, logo, screen and camera recording. The node sets up FFmpeg **[in test]** |
| YouTube channel | – | from your own Google export, oldest first, with the old date if you like, never above your maximum amount **[in test]** |
| Costs | preview on request | always shown before sending |
| Thumbnail | the address of a picture that is already online | the same, or your own picture, served by your node if it can be reached from outside |
| Very large files | up to about 22 GB, the description cannot hold more | from 20 GB the node splits them into parts that belong together |
| Changing it later | every detail, one command per entry | title, text, tags, price, license, thumbnail and file, also many entries at once. The same for playlists and channels **[in test]** |
| Overview | commands that list entries | calendar, playlists, views through your node **[in test]** |

## 8. Software and source code

The lbry-sdk only knows single files. LBRY Oxide turns files that belong together into a project page **[in test]**:

- **Release:** all files of a version at once, the right one for the device first, with SHA-256.
- **README** of any length, with earlier versions and a draft.
- **Source code** with all branches and the whole history. Others get it with `git clone` straight from your node.
- **Discussion** with bug reports, ideas and questions.
- **Mirror** for GitHub projects, a **warning** on a withdrawn version, a **notice** when there is a newer one.

The entries are ordinary LBRY entries. Other LBRY apps show them as single files.

## 9. Feed, comments and live streams

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Comments | only signs them, LBRY Desktop does the rest | read, write, react and delete, through Odysee's comment server or another one |
| Feed | – | short posts, replies, likes, quotes and pictures, signed with your LBRY channel. They go from node to node, there is no archive **[in test]** |
| Live streams | – | send your camera or screen. Viewers pass the stream on, the delay is 5 to 10 seconds **[in test]** |
| Blocking | – | block channels and follow the block lists of moderators |

## 10. Wallet and blockchain

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| File on disk | unencrypted until you set a password | always encrypted with your password |
| Paying | once the wallet is open, every command pays without asking | every payment shows amount and fee and needs the password. Limit per payment: 50 LBC, adjustable |
| Moving in | reads its own files | takes over the 12 words, wallet files and channel keys from LBRY Desktop |
| A wallet server fails | takes the fastest one from a list | looks for others once a day and checks them first: right chain, current block, correct results **[in test]** |
| Your own blockchain | set it up by hand | lbcd, the full node, with one click **[in test]** |
| Several wallets | in one node, plus several accounts per wallet | in one node, each with its own password. You switch at your name at the top **[in test]** |
| History | a command, page by page | all payments, also as a table (CSV) with the balance after each payment |
| Supports | a command | a list with a button to take them back |

Both verify the blockchain proofs themselves and do not trust the server blindly. Only the phone app of LBRY Oxide leaves that out, because it would have to
download about 480 MB for it.

## 11. Trading and AI agents

The lbry-sdk has neither.

- **Trading [prototype]:** swap LBC directly with another person, for example for LTC, DOGE or BTC. Both payments are locked on their blockchains and released
  together or not at all (atomic swap). With order book, history, portfolio and price alerts. This is real money and your own risk. So far two small swaps between
  LBC and LTC have been tried.
- **AI agents [in test]:** an AI gets its own key with one of four permissions, from reading only to its own node with its own wallet. It never gets to your 12
  words. Everything is off by default.

## 12. Security and privacy

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Statistics for the maker | possible, off by default | not built in |
| Someone downloads too much or blocks | no limit on connections | limits per connection, per address and per day, single seeders can be blocked |
| Anonymous | cannot be set | anonymous mode over Tor, with fewer functions **[in test]** |

**True for both programs:** whoever shares is visible in the network with their IP address and is legally a provider.

## 13. Measured

In a test environment with two cores and simulated lines, against the blob server from lbry-sdk 0.113.0. These are hints, not benchmarks.

| | lbry-sdk | LBRY Oxide |
|---|---|---|
| Answer after a pause | 0.90 ms | 0.62 ms |
| 2 MB, repeated | 0.52 ms | 0.45 ms |
| 16 downloaders at once | 8.0 to 8.5 ms | 1.3 to 1.7 ms |
| 48 downloaders at once | 29 to 30 ms | 5.3 to 6.2 ms |
| Memory with 300 slow downloaders | 75 MB | 23 to 26 MB |
| Computing time per GB | 115 to 129 ms | 109 to 117 ms |

LBRY Oxide is **slower** when it serves a piece for the first time: 3.7 instead of 0.55 ms for 2 MB, because it verifies the checksum first. On a line with
300 Mbit/s that is 0.2 of 88 ms.

**Not measured against the lbry-sdk** is everything else: downloading whole videos, starting up, and how it behaves with strangers' nodes on the internet. All numbers,
and what is not proven yet: [Technical, section 11](TECHNICAL.md#11-measurements).

## 14. What stays the same

- The format of the videos, their encryption and all checksums.
- The protocol nodes use to exchange pieces, and the directory (DHT).
- Entries on the blockchain: channels, videos, reposts, supports and playlists.
- The 12 words and the addresses made from them.

A video from LBRY Oxide plays in every LBRY app, and the other way round.

## 15. What the lbry-sdk can do and LBRY Oxide cannot

- **Programs that control `lbrynet`** do not work with LBRY Oxide. It has its own interface and does not understand the 94 commands of the lbry-sdk.
- **Several accounts in one wallet.** In LBRY Oxide every account is a wallet of its own, and one of them is active at a time.
- **Syncing wallet and settings between devices.**
- **Prices in US dollars or Bitcoin** when publishing. LBRY Oxide sells in LBC only. It can buy in LBC and US dollars, not in Bitcoin.
- **Locations** in entries. **Language, author and date** of an entry are fixed in LBRY Oxide once it is published.
- **Exporting channel keys** so that another program can read them.
- **Managing single coins** and analysing transactions inside the program. LBRY Oxide gives you the table for that.
- **Search with all filters.** LBRY Oxide offers a fixed selection.
- **BitTorrent,** UDP trackers and metrics for Prometheus.

The lbry-sdk has also been in use for years. LBRY Oxide is young, and much of it has been used by few people so far.

## 16. All 94 commands compared

**Yes** means: the function exists and is used through the interface. The command itself is not understood.

| Commands of the lbry-sdk | In LBRY Oxide |
|---|---|
| `status`, `version`, `resolve`, `get`, `stop`, `ffmpeg_find` | yes |
| `settings_get`, `settings_set`, `settings_clear` | yes |
| `preference_get`, `preference_set`, `sync_hash`, `sync_apply` | no, there is no syncing between devices |
| `wallet_create`, `wallet_import`, `wallet_balance`, `wallet_status`, `wallet_lock`, `wallet_unlock`, `wallet_encrypt`, `wallet_send`, `wallet_remove`, `wallet_reconnect` | yes |
| `wallet_list`, `wallet_add` | yes **[in test]** |
| `wallet_export`, `wallet_decrypt` | no. A wallet always has a password |
| `account_balance`, `account_send` | yes, for the active wallet |
| `account_list`, `account_create`, `account_add`, `account_remove` | yes, every account as a wallet of its own **[in test]** |
| `account_set`, `account_max_address_gap`, `account_fund`, `account_deposit` | no |
| `address_list`, `address_unused` | yes |
| `address_is_mine` | no |
| `file_list`, `file_delete`, `file_save` | yes, under Library |
| `file_set_status` | yes: pause and resume **[in test]** |
| `file_reflect` | yes, under Network → Reflector |
| `blob_reflect`, `blob_reflect_all` | no, only whole videos |
| `purchase_list`, `purchase_create` | yes, for prices in LBC and US dollars |
| `claim_list`, `channel_list`, `stream_list` | yes, under My channel and Creator |
| `claim_search` | partly, with a fixed selection of filters |
| `support_sum` | no |
| `channel_create`, `channel_update`, `channel_import` | yes |
| `channel_abandon` | yes **[in test]** |
| `channel_export`, `channel_sign` | no |
| `channel_new` | outdated there and without a function |
| `publish`, `stream_create`, `stream_repost`, `stream_abandon`, `stream_cost_estimate` | yes |
| `stream_update` | yes, except language, author, date and location **[in test]** |
| `collection_create`, `collection_list`, `collection_resolve` | yes, as playlists **[in test]** |
| `collection_update`, `collection_abandon` | yes **[in test]** |
| `support_create`, `support_list`, `support_abandon` | yes |
| `transaction_list` | yes |
| `transaction_show`, `txo_list`, `txo_spend`, `txo_sum`, `txo_plot`, `utxo_list`, `utxo_release` | no |
| `blob_get`, `blob_delete`, `blob_list`, `blob_clean` | yes, as whole videos |
| `blob_announce` | happens by itself |
| `peer_list` | yes, per video |
| `peer_ping`, `routing_table_get` | no. The number of contacts is shown under Network |
| `tracemalloc_enable`, `tracemalloc_disable`, `tracemalloc_top` | no. The diagnostics show the memory |

## 17. How this was compared

On 28 December 2026 the source code of the lbry-sdk was read area by area (state `e7666f4`): all commands, all settings, DHT, exchange of pieces, storage, wallet,
publishing and the background services. The statements about the lbry-sdk come from there and apply to its default settings. Before that, all 1,806 issues and 626
older commits were read through, to avoid repeating old mistakes: [Technical, section 12](TECHNICAL.md#12-checked-against-the-lbry-daemon).

Is something wrong here? Please say so under [Issues](https://github.com/donpacko-source/lbry-oxide/issues).
