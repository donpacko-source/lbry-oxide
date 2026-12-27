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

<p align="center"><img src="assets/screenshots/en/start.webp" alt="Home page with new videos" width="900"></p>

Written in Rust, used in the browser or as an app. LBRY Oxide speaks the protocols of the LBRY network. Existing wallets, channels and videos keep
working, and LBRY apps can download from you.

> **Early version (0.8.0).** The node runs every day on the maintainer's server, PC and phone. What is marked **in test** below has not been tried by
> many people yet. Keep wallet amounts small and keep your 12 words.

## What is new

**Carrying the network**

- **Share what you watch** *(in test)*: whoever watches a video has downloaded it anyway. With your Yes, other LBRY Oxide nodes fetch it straight from you, without a big server in between. Without a Yes nothing happens.
- **No open port needed:** a phone, laptop or NAS behind any router helps out. Other LBRY Oxide nodes download straight from it **[in test]**, a bridge makes it reachable for the other LBRY apps.
- **Home seeding** *(in test)*: offer many terabytes from home, through your own small server.
- **Preserving videos** *(in test)*: one tap on the shield and the node keeps a video or a whole channel for good, checks it and shows how many others still have it. If you like, it looks for rare videos by itself.

**Publishing**

- **Studio** *(in test)*: cut, filters, text, subtitles, screen recording, then publish straight away.
- **YouTube import** *(in test)*: bring your own channel along from the Google export, with a fixed maximum cost.
- **Software and source code** *(in test)*: project pages with versions, README and discussion, `git clone` straight from the node.

**From person to person, without a server**

- **Feed and live streams** *(in test)*: posts, replies and live video from node to node.
- **Trading LBC** *(prototype)*: atomic swaps directly with another person, without an exchange.
- **AI agents** *(in test)*: their own keys with four rights, from reading to running a node.

<p align="center">
  <img src="assets/screenshots/en/m-feed.webp" alt="Feed" width="24%">
  <img src="assets/screenshots/en/m-netz.webp" alt="Your own devices behind your own bridge" width="24%">
  <img src="assets/screenshots/en/m-handel.webp" alt="Trading" width="24%">
  <img src="assets/screenshots/en/m-ki.webp" alt="Access for AI agents" width="24%">
</p>

## Download

| Device | File |
|---|---|
| Windows 10 and 11 (64-bit) | [Installer (.exe)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-windows-setup.exe) |
| Mac with macOS 13 or later (Apple chip or Intel), *in test* | [App (.dmg)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-macos.dmg) |
| Linux (64-bit) | [Archive (.tar.gz)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-linux-x86_64.tar.gz) |
| Raspberry Pi and other ARM64 devices | [Archive (.tar.gz)](https://github.com/donpacko-source/lbry-oxide/releases/latest/download/lbry-oxide-linux-arm64.tar.gz) |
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

## Pictures

<table>
<tr>
<td width="50%"><img src="assets/screenshots/en/video.webp" alt="Plays while loading"><br><sub>Plays while the video is still loading</sub></td>
<td width="50%"><img src="assets/screenshots/en/studio.webp" alt="Studio"><br><sub>Studio: filters, frames and text</sub></td>
</tr>
<tr>
<td width="50%"><img src="assets/screenshots/en/handel.webp" alt="Trading"><br><sub>Trading: price, history and order book</sub></td>
<td width="50%"><img src="assets/screenshots/en/netz.webp" alt="Network"><br><sub>Network: your own devices behind your own bridge</sub></td>
</tr>
</table>

<p align="center">
  <img src="assets/screenshots/en/m-start.webp" alt="Home page" width="24%">
  <img src="assets/screenshots/en/m-video.webp" alt="Video" width="24%">
  <img src="assets/screenshots/en/m-studio.webp" alt="Studio" width="24%">
  <img src="assets/screenshots/en/m-projekt.webp" alt="Project page" width="24%">
</p>

<sub>All pictures come from a test node with invented channels, videos and amounts.</sub>

## Compared

| | LBRY Desktop (SDK) | LBRY Oxide |
|---|---|---|
| Design | service, app and database | one program |
| Behind a router | download only | download and share |
| 16 downloads at once | 8.0 to 8.5 ms | 1.3 to 1.7 ms |
| 300 slow downloaders | 75 MB RAM | 26 MB RAM |

Wallet, channels and videos stay the same. Measured in a test environment, not on the internet. All measurements and what is not proven yet: [Technical, section 11](docs/TECHNICAL.md#11-measurements).

## Good to know

- **Your IP address is visible** to everyone your node talks to directly. An anonymous mode over Tor is in test and can do less.
- **A bridge passes on other people's data under your IP address.** It is voluntary. You do not need it for your own videos.
- **Search and balance** come from wallet servers. If the preset one fails, the node looks for a spare. A search index of its own is planned.
- **Trading is real money and your own risk.** So far only two small swaps between LBC and LTC have been tried.

## More

- [Handbook](docs/HANDBOOK.md): set-up, roles, publishing, studio, feed, trading, AI, storage, privacy, help
- [Technical](docs/TECHNICAL.md): architecture, protocols, settings, measurements, building, roadmap
- Bugs and ideas: [Issues](https://github.com/donpacko-source/lbry-oxide/issues)

## Licence and name

MIT, see [LICENSE](LICENSE). Copyright (c) 2026 donpacko. FFmpeg, the Komodo DeFi Framework and lbcd are separate programs with their own licences.
On computers the node downloads them only at the press of a button. The apps for Android and macOS already contain the Komodo DeFi Framework 3.0.0-beta, unmodified
and under GPL-3.0: [source code](https://github.com/KomodoPlatform/komodo-defi-framework/tree/v3.0.0-beta),
[licence text, start program and build script for Android](android/kdf), [build script for macOS](app/kdf).

“LBRY” and the logo belong to LBRY Inc. This project is independent and comes neither from LBRY Inc. nor from Odysee.
