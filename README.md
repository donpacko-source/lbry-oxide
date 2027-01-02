<h1 align="center">LBRY Oxide</h1>

<p align="center">
  <b>Your own LBRY node, everything in one program.</b><br>
  Watch, preserve, share and publish videos. From home too, without open ports.
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="docs/HANDBOOK.md">Handbook</a> ·
  <a href="docs/TECHNICAL.md">Technical</a> ·
  <a href="README.de.md">Deutsch</a>
</p>

<p align="center"><img src="assets/screenshots/en/titel.webp" alt="LBRY Oxide on a PC and on a phone" width="900"></p>

Written in Rust, used in the browser or as an app. LBRY Oxide speaks the protocols of the LBRY network. Existing wallets, channels and videos keep
working, and LBRY apps can download from you.

> **Early version (0.8.4).** The node runs every day on the maintainer's server, PC and phone. What is marked `in test` here has not been tried by
> many people yet. Keep wallet amounts small and keep your 12 words.

**New in 0.8.4:** less processor time while downloading · a bridge set to pass-through keeps nothing on the disk · the open video is there again when you come back<br>
**Shortly before:** faster downloads, above all old videos and whole channels · [everything you preserve in one list, to search, take along and pass on](#preserve-long-term) · [AI prepares your releases](docs/HANDBOOK.md#8-ai-agents) · bridges see what their seeders offer · [change or delete entries, playlists and channels](docs/HANDBOOK.md#4-publishing) · [several wallets](docs/HANDBOOK.md#10-wallet-wallet-servers-and-your-own-blockchain) · [NAS, Raspberry Pi and Docker, used from your phone](#nas-raspberry-pi-and-home-server) · [Census: how big is the network?](#how-big-is-the-network) · [Classic look](#also-in-a-classic-look) · [Share what you watch](#share-what-you-watch)

## Preserve and share

### Preserve long-term

`in test`

A video only stays in the network as long as someone offers it. Tap the shield under a video and your node keeps it for good: it downloads all of it,
never deletes it by itself, checks it every 30 days and shows how many other nodes still have it.

<p align="center">
  <img src="assets/screenshots/en/sichern.webp" alt="Library with preserved videos and channels, each video shows how many other nodes have it" width="900"><br>
  <sub>Everything you preserve in one place, the rarest first</sub>
</p>

- **One video:** tap the shield, done.
- **A whole channel,** for example your own one from Odysee (**Creator → Back up**): everything in it, including what is published later. You see beforehand how much space it
  takes. Nothing is deleted for it.
- **Everything in one list:** search, sort, filter. Download the list and read it on another node, a friend's for example, which then preserves the same.
- **Rare videos, automatically:** if you like, a fixed share of your storage fills up with videos that hardly anyone else offers.

<p align="center">
  <img src="assets/screenshots/en/m-sichern.webp" alt="A preserved video" width="31%">
  <img src="assets/screenshots/en/m-kanal-sichern.webp" alt="Preserving a whole channel" width="31%">
  <img src="assets/screenshots/en/m-selten.webp" alt="Preserving rare videos" width="31%"><br>
  <sub>One video · a whole channel · rare videos, automatically</sub>
</p>

A phone downloads for this on Wi-Fi only and does not check again by itself.

### Share what you watch

`in test`

Whoever watches a video has downloaded it anyway. With your Yes, other LBRY Oxide nodes fetch it straight from you, even if your port is closed. That is
how the network gets by without big servers. The node asks once, at the first start, and you can change it at any time under **Take part**.

<p align="center">
  <img src="assets/screenshots/en/m-frage.webp" alt="The question at the first start" width="31%">
  <img src="assets/screenshots/en/m-teilen.webp" alt="Others download straight from the phone" width="31%">
  <img src="assets/screenshots/en/m-mitmachen.webp" alt="Choices under Take part" width="31%"><br>
  <sub>The question at the first start · others download straight from you · change it later</sub>
</p>

- **Good to know first:** everything complete on your node is offered then, and your IP address is public next to it.
- **Without a Yes** the node offers nothing that you only watched.
- **A phone** shares on Wi-Fi only, at most 2 GB a day.

### From home, without an open port

`in test`

PC, laptop, NAS or Raspberry Pi: tap **Seeder** under **Network**, the node finds the way itself.

<p align="center">
  <img src="assets/screenshots/en/netz.webp" alt="Network: your own devices behind your own bridge" width="900"><br>
  <sub>Your own devices at home, connected to your own bridge</sub>
</p>

- **Other LBRY Oxide nodes** download straight from you, even if both routers are closed and several devices share one router. If a connection does not
  allow it, as in some mobile networks, the other side downloads elsewhere.
- **The other LBRY apps** reach you through a bridge. The node looks for one itself.
- **Home seeding:** use your own small server as the bridge. It only passes data on, the videos stay at home. This is built for many terabytes, but not
  yet tried with drives that large.

### NAS, Raspberry Pi and home server

`new in 0.8.1` `in test`

A device that is always on keeps your videos and shares them. It needs no screen: you use it in the home network from your phone or PC, with a password.
Set it up with Docker or without: **[guide](docs/DOCKER.md)**.

<p align="center">
  <img src="assets/screenshots/en/m-heimnetz.webp" alt="Settings: open in the home network, with address and a code to scan" width="31%">
  <img src="assets/screenshots/en/m-anmelden.webp" alt="Logging in on the phone" width="31%"><br>
  <sub>Address and a code to scan · logging in on the phone</sub>
</p>

- **Also with the node on your PC:** turn it on under **Settings → Access**, scan the code, log in.
- **From the internet** nobody gets in, not even with the password.
- **Payments, passwords and the 12 words** stay locked until you allow them, because nothing is encrypted in the home network.

## Publish

Pick a file: the node recognises what it is and shows the next steps. Before anything is sent you see the deposit and the fee, and every payment needs
your password.

<p align="center">
  <img src="assets/screenshots/en/m-hochladen.webp" alt="Upload: video recognised, the next steps" width="31%">
  <img src="assets/screenshots/en/m-youtube.webp" alt="YouTube videos with costs and spending limit" width="31%">
  <img src="assets/screenshots/en/m-code.webp" alt="Source code on the project page" width="31%"><br>
  <sub>Upload · bring your YouTube channel · source code</sub>
</p>

- **Bring your YouTube channel** `in test`: you pick your own export from Google and see beforehand what it costs. The node never spends more than your
  limit. Not yet tried with a real export.
- **Software and source code** `in test`: project pages with versions, README and discussion. Others get the code with `git clone` straight from your
  node.
- **Change it later** `in test`: title, text, price, license, thumbnail and even the file. Playlists and channels can be changed and deleted as well.
- **And more** `in test`: prices in LBC, reposts, a calendar and whole folders at once.

### Studio

`in test`

Cutting, filters, frames, text and subtitles, plus screen and camera recording. The work is done on your own node, the original stays unchanged.

<p align="center">
  <img src="assets/screenshots/en/studio.webp" alt="Studio with filters, frames and text" width="900"><br>
  <sub>Filters, frames and text with a preview</sub>
</p>

## Feed, trading and AI agents

<p align="center">
  <img src="assets/screenshots/en/m-feed.webp" alt="Feed with posts and a live stream" width="31%">
  <img src="assets/screenshots/en/m-handel.webp" alt="Trading with price and chart" width="31%">
  <img src="assets/screenshots/en/m-ki.webp" alt="Access for AI agents" width="31%"><br>
  <sub>Feed · trading · AI agents</sub>
</p>

- **Feed and live streams** `in test`: posts, replies and live video go from node to node, without a server. Your identity is your LBRY channel.
- **Trading LBC** `prototype`: atomic swaps directly with another person. No exchange, nobody holds your coins.
- **AI agents** `in test`: their own keys with five rights, from reading to running a node, with a daily budget if you like. None of them gets to your 12
  words.

## Your node at a glance

One sentence at the top says whether everything is fine and, if not, why. Below it there is one line per topic, the details unfold in place. When there is
a new version, the node tells you. It never installs anything by itself.

<p align="center">
  <img src="assets/screenshots/en/node.webp" alt="Node page: everything is fine, below it one line per topic" width="900"><br>
  <sub>All pictures come from a test node with invented channels, videos and amounts</sub>
</p>

### How big is the network?

`new in 0.8.1` `in test`

The census shows how many LBRY Oxide nodes there are, which one was on when in the last 24 hours, what they hold together and how many copies of it exist.
There is no counting server: every six hours your node asks the others itself.

<p align="center">
  <img src="assets/screenshots/en/zensus.webp" alt="Census: curve over 30 days, below it 24 bars per node for the last hours" width="900"><br>
  <sub>Example with invented numbers</sub>
</p>

Your node takes part if it is visible in the LBRY network: it reports once an hour that it is on and gives key figures when asked, but no titles and no
names. The handbook says [what exactly](docs/HANDBOOK.md#12-privacy-and-security) and how to turn it off.

## Also in a classic look

`new in 0.8.1`

Under **Settings → Appearance → Look** there is "Classic", close to the LBRY desktop app: green, with a bar at the top and a page tree instead of tabs, light
or dark. On the PC, the Mac, in the browser and in the phone app. The look so far stays the default.

<p align="center">
  <img src="assets/screenshots/en/klassisch-start.webp" alt="Home page in the classic look: green bar at the top, page tree on the left" width="900"><br>
  <img src="assets/screenshots/en/klassisch-bibliothek.webp" alt="Library in the classic look" width="49%">
  <img src="assets/screenshots/en/klassisch-node.webp" alt="Node page in the classic look" width="49%"><br>
  <sub>Home · Library · Node</sub>
</p>

## Download

| Device | File |
|---|---|
| Windows 10 and 11 (64-bit) | [Installer (.exe)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-windows-setup.exe) |
| Mac with macOS 13 or later (Apple chip or Intel), *in test* | [App (.dmg)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-macos.dmg) |
| Linux (64-bit) | [Archive (.tar.gz)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-linux-x86_64.tar.gz) |
| Raspberry Pi and other ARM64 devices | [Archive (.tar.gz)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-linux-arm64.tar.gz) |
| NAS, Raspberry Pi and home server with Docker, *in test* | [guide](docs/DOCKER.md) |
| Server | [set up with one script](docs/HANDBOOK.md#1-getting-started) |
| Android 7 or later (64-bit), *in test* | [App (.apk)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-android.apk) |

The files do not come from a store, so Windows, macOS and Android ask before you can start or install them. Checksums and older versions: [Releases](https://github.com/donpacko-source/lbry-oxide/releases).

## Getting started

1. **Start it.** On Windows run the installer. On the Mac open the file, drag LBRY Oxide into Applications and start it there; macOS stops the first
   start, [this is how you allow it](docs/HANDBOOK.md#1-getting-started). On Linux extract the archive and run `./lbry-oxide`. On Android open the file and allow your
   browser to install apps.
2. **Open it.** The apps for Windows, macOS and Android show the interface themselves, otherwise open **http://127.0.0.1:5580** in the browser.
3. **Watch.** You need no account for that. The node asks once whether it may share what you watch. If you want to help more, tap **Seeder** under
   **Network**, it finds the way itself.

To publish and comment, create an account under **Wallet** or bring your old one along with its 12 words.

From source: `cargo build --release`, then `./target/release/lbry-oxide`.

## Compared

| | LBRY Desktop (SDK) | LBRY Oxide |
|---|---|---|
| Design | service, app and database | one program |
| Behind a router | download only | download and share |
| 16 downloads at once | 8.0 to 8.5 ms | 1.3 to 1.7 ms |
| 300 slow downloaders | 75 MB RAM | 26 MB RAM |

Wallet, channels and videos stay the same. Measured in a test environment, not on the internet. All measurements and what is not proven yet: [Technical, section 11](docs/TECHNICAL.md#11-measurements).

**In detail, area by area: [What is new compared to the lbry-sdk?](docs/COMPARISON.md)** It also says what the lbry-sdk can do and LBRY Oxide cannot.

## Good to know

- **Your IP address is visible** to everyone your node talks to directly. An anonymous mode over Tor is in test and can do less.
- **Whoever shares is a provider.** With protected films or music that can become expensive.
- **A bridge passes on other people's data under your IP address.** It is voluntary. You do not need it for your own videos.
- **Search and balance** come from wallet servers. If the preset one fails, the node looks for a spare. A search index of its own is planned.
- **Trading is real money and your own risk.** So far only two small swaps between LBC and LTC have been tried.

## More

- [Handbook](docs/HANDBOOK.md): set-up, roles, publishing, studio, feed, trading, AI, storage, privacy, help
- [NAS, Raspberry Pi, Docker](docs/DOCKER.md): short guide
- [Technical](docs/TECHNICAL.md): architecture, protocols, settings, measurements, building, roadmap
- Bugs and ideas: [Issues](https://github.com/donpacko-source/lbry-oxide/issues)

## Licence and name

MIT, see [LICENSE](LICENSE). Copyright (c) 2026 donpacko. FFmpeg, the Komodo DeFi Framework and lbcd are separate programs with their own licences.
On computers the node downloads them only at the press of a button. The apps for Android and macOS already contain the Komodo DeFi Framework 3.0.0-beta, unmodified
and under GPL-3.0: [source code](https://github.com/KomodoPlatform/komodo-defi-framework/tree/v3.0.0-beta),
[licence text, start program and build script for Android](android/kdf), [build script for macOS](app/kdf).

“LBRY” and the logo belong to LBRY Inc. This project is independent and comes neither from LBRY Inc. nor from Odysee.
