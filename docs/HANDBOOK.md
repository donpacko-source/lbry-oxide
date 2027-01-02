# LBRY Oxide: Handbook

How to set up LBRY Oxide and use it. How it works inside is described in [TECHNICAL.md](TECHNICAL.md). Deutsche Fassung:
[HANDBUCH.md](HANDBUCH.md).

As of version 0.8.1, December 2026. **[in test]** means: it runs on the maintainer's devices (server, PC, phone) but has not yet been
tried with many independent people. Everything without a mark is in everyday use.

## Contents

1. [Getting started](#1-getting-started)
2. [Your role in the network](#2-your-role-in-the-network)
3. [Watching and collecting](#3-watching-and-collecting)
4. [Publishing](#4-publishing)
5. [Publishing software](#5-publishing-software)
6. [Feed and live streams](#6-feed-and-live-streams)
7. [Trading LBC](#7-trading-lbc)
8. [AI agents](#8-ai-agents)
9. [Storage](#9-storage)
10. [Wallet, wallet servers and your own blockchain](#10-wallet-wallet-servers-and-your-own-blockchain)
11. [Several devices, one account](#11-several-devices-one-account)
12. [Privacy and security](#12-privacy-and-security)
13. [Settings and files](#13-settings-and-files)
14. [When something does not work](#14-when-something-does-not-work)

## 1. Getting started

The ready-made files are under [Releases](https://github.com/donpacko-source/lbry-oxide/releases).

**Windows.** Download the installer and run it. Windows warns because the file is not signed: “More info”, then “Run anyway”. Your data is
in `%APPDATA%\org.lbrynode.app`.

**Mac, macOS 13 or later, Apple chip or Intel [in test].** Open `lbry-oxide-macos.dmg`, drag LBRY Oxide into Applications and start it there. The app is not
registered with Apple, so macOS stops the first start: “Apple could not verify …”. Choose **Done**, not “Move to Trash”. Then open **System Settings →
Privacy & Security**, scroll down to the message about LBRY Oxide and choose **Open Anyway**. macOS asks for your password once, from then on the app
starts normally. It also asks whether LBRY Oxide may find devices on your local network: allow it, otherwise the node cannot ask the router to open its
ports. If the firewall of macOS is on, also allow incoming connections. Trading and studio are in the app. Your data is in `~/Library/Application Support/org.lbrynode.app` and stays when you throw the app away.

**Linux and Raspberry Pi (64-bit).** Extract the archive, start the program, then open **http://127.0.0.1:5580** in the browser:

    tar xzf lbry-oxide-*.tar.gz
    cd lbry-oxide-*/
    ./lbry-oxide

The data is in the folder you start it in. Choose another folder with `--data-dir <folder>` and another port for the interface with
`--ui-port <port>`.

**NAS, Raspberry Pi or home server, with or without Docker [in test].** The device is always on, you use it from your phone or PC. There is a short guide
of its own: [DOCKER.md](DOCKER.md).

**Server (VPS, Debian or Ubuntu, as root).** The script installs what is missing, builds the program, opens the firewall and sets up a
service that starts by itself after a reboot:

    git clone https://github.com/donpacko-source/lbry-oxide
    cd lbry-oxide && ./scripts/setup-seed.sh

The interface can only be reached on the server itself. Keep a tunnel open on your PC and use the same address there:
`ssh -L 5580:127.0.0.1:5580 root@SERVER`.

**Android 7 or later, 64-bit [in test].** Download `lbry-oxide-android.apk` and open it. The first time, Android asks whether your browser may
install apps; allow it. Node, trading and studio are in the app. To keep the node running in the background, allow that under
**Settings → Phone & battery**. **Uninstalling deletes everything, including the wallet. Write down the 12 words first.** Without the app it
works with Termux from F-Droid: `pkg install rust git`, then build as below and open the interface in the phone's browser.

**Open it in the home network [in test].** If the node runs on your PC, you can reach the same interface from your phone or another device in your Wi-Fi.
Turn it on under **Settings → Access → Open in the home network** and think of a password, at least 8 characters. The address is then shown there, for
example `http://192.168.178.20:5582`. Addresses from the internet get no answer, not even with the password. Nothing is encrypted in the home network, so
payments, passwords and the 12 words stay locked there until you allow **Wallet in the home network too**.

**From source.** You need a current Rust:

    cargo build --release
    ./target/release/lbry-oxide

**After that:** You need no account to watch, download and share. To publish, comment and pay, create one under **Wallet** and write down
the 12 words. A wallet from LBRY Desktop comes along with its 12 words or its wallet file; addresses and channels stay the same. Camera,
microphone and screen recording only work over `localhost` or HTTPS, so on a server use the tunnel.

## 2. Your role in the network

<p align="center"><img src="../assets/screenshots/en/m-netz.webp" alt="Your own devices behind your own bridge" width="260"></p>

Everyone can watch without any setting. Everything else is voluntary. At the first start the node asks once whether it may share what you watch.
For more, tap a role under **Network → Iroh**, it applies at once.

| Role | For whom | What the node does |
|---|---|---|
| Viewer | everyone | Downloads and plays videos. No open port needed. Shares what you watch only if you allow it **[in test]** |
| Seeder | anyone who wants to share videos, also behind a router or on mobile data | Picks the way itself: if the port is open, everyone downloads directly. If it is closed, other LBRY Oxide nodes still do, and a bridge helps the other LBRY apps |
| Direct only | nodes with an open port | Never uses a bridge |
| Bridge, voluntary | servers with a public IP | Passes on other people's videos under its own IP address |
| Reflector | servers with plenty of space | Accepts videos from people who publish |
| Helper | nodes with a good line | Relays live streams **[in test]** |

**Share what you watch [in test].** While you watch, your node downloads the whole video anyway. If you answer **Yes**, it stays until the space is
needed, and other LBRY Oxide nodes download it straight from you, even if your port is closed. That way the network does not depend on big
servers. Two things to know first: everything that is complete on your node is offered, with your IP address public next to it. Legally this
makes you a distributor, and with copyrighted films or music that can get expensive. Without a Yes your node offers nothing you only watched. In
the browser and in the apps for PC and Mac it is then deleted right after watching, in the phone app only when the space is needed. You can
change it at any time under **Take part**.

**Seeder.** Tap the role, done. Only complete videos are offered.

**Without an open port [in test].** If nobody gets through your router, other LBRY Oxide nodes still download straight from you. To do so, your
node lists its complete videos in the LBRY network with your IP address, like every LBRY seeder. You need neither a bridge nor a port forward,
and several devices behind the same router do not get in each other's way. Whoever was a seeder before is asked once. You switch it under
**Network → Iroh → Ways** with **Share directly** and **Fetch directly**. Not every connection allows it: if one side has no IPv6 and a strict
router, as in some mobile networks, the other side downloads elsewhere.

**The other LBRY apps** reach you without an open port only through a bridge. The node finds up to three itself. For a particular one, enter
its ID (64 characters). Through a bridge a daily limit of 2048 MB applies, on a phone always, `0` means unlimited. If your address should not
appear next to your videos anywhere, choose **Always through a bridge**.

**With an open port.** Open **TCP 5555** (videos) and **UDP 5557** (DHT) in the router, or let the node ask the router (UPnP, NAT-PMP). On a server
set up with the script above it is UDP 4444. Every 10 minutes a bridge calls back to check whether the port is open. If it is,
everyone downloads straight from you and sees your IP address; **Always through a bridge** avoids that.

**Windows Firewall [in test].** Even with an open router, Windows by itself lets nobody through. Under **Network → Iroh → Ways** the switch
**Windows Firewall** allows the node, this program only and nothing else. Windows asks for your permission. If you tapped “Cancel” at the first
start, the switch lifts that block too. The same switch takes the permission back, preferably also before you uninstall. If you use a security
program with a firewall of its own, allow the node there.

**Bridge.** You need a server with a public IP. In addition to the ports above, open **TCP 5568** and **UDP 7843** (after the script:
`ufw allow 5568/tcp && ufw allow 7843/udp`). Then tap the role and choose who may use it: **Invited only** (recommended, for example your own
devices at home) or **Open to everyone**. With “Open”, anyone can distribute content through your IP address. Give the ID shown to your seeders.
Back up `bridge_key.bin`: if the file is lost, the ID changes. The bridge stores nothing, it only passes data through. Under **Home seeders**
and **Open** you see every seeder and can set its name, speed and limit, or block it.

**Home seeding [in test].** A device at home (Raspberry Pi, NAS, old laptop) holds the videos, your server makes them reachable as a bridge.
The seeder reports only two entries per video, so many terabytes work too. Measured with artificial data: 3 million blobs (about 6 TB) needed at
most 126 MB of memory on the seeder. It has not been tried with real disks yet.

**Reflector.** Under **Network → Reflector** you set how many GB you reserve for others, and make **TCP 5566** reachable from outside.

**Phones** list nothing in the network and share nothing on their own. If you allow sharing what you watch, other LBRY Oxide nodes download
straight from your phone, but only on Wi-Fi and at most 2 GB a day. If you choose the seeder role there, the other LBRY apps are added through a bridge.

## 3. Watching and collecting

![Home page with new videos](../assets/screenshots/en/start.webp)

- **Plays while loading:** the video starts as soon as the first piece is there. If you jump, the node fetches the part you want to see first.
- **Keep a video:** watching alone does not keep it. **Load** under a video fetches all of it to your node. The button shows how far it is, and **Done** at the end. If a part is missing
  right now, **Try again** continues where it stopped.
- **Pause [in test]:** tap the button while it is loading and the download pauses. Tap again and it continues where it stopped, even after a restart. Under
  **Library → Loading** you pause all of them at once.
- **Preserve long-term [in test]:** tap the shield under a video. The node downloads all of it, never deletes it automatically, checks it every 30 days and shows
  how many other nodes still have it. Everything is listed under **Library → Preserved**, the rarest first, with search
  and filters. You can download the whole list and read it on another node, which then preserves it, too. The count covers nodes that announce themselves in the
  LBRY network. Servers such as Odysee's do not.
- **Preserve a whole channel [in test]:** the same for everything from a channel, including what is added later. You see beforehand how much space it takes. The node
  begins with the newest and deletes nothing else for it. Paid videos you have not bought are left out. A phone downloads for this on Wi-Fi only and does not
  check again by itself.
- **Home:** new videos from your subscriptions, **Discover** with trends, new items and topics, **Continue watching**. Shorts, articles, books, music,
  photos and software are under **Media**.
- **A whole channel:** in the menu of a channel page, **Download all videos** fetches one video after the other, even with the page closed. Set the storage
  limit first, large channels have many hundreds of GB.
- **Viewer mode:** watched videos are deleted after 6 hours without use, and you offer nothing. What was there before stays. If you share what you
  watch, they stay for one day and are offered for that long.
- **Guest link:** under **Settings → Access** you create a link that lets others browse and watch on your node. Wallet, settings and administration
  stay locked.

## 4. Publishing

Drop a file in under **Creator**. The node recognises what it is and shows the next steps. Deposit and fee are shown before anything is sent, and every
payment needs your password.

- **Premiere:** a release date up to 7 days ahead. The video is already in the network then, it only appears in the lists later.
- **Price:** offer videos for a price in LBC **[in test]**. This is no copy protection: in the LBRY network the key is always in the stream description.
- **Change it later [in test]:** under **Creator → My content** you change title, description, tags, price, license, thumbnail and the file itself, with
  articles also the text. Address, channel and date stay. It costs only the small network fee. Whoever has already downloaded the old file keeps it.
- **Delete:** in the same place, the deposit comes back. A whole channel is deleted under **My channel → Edit → Delete channel** **[in test]**. The node tells
  you beforehand how many of your entries would be left without a channel, and you confirm with its name. This cannot be undone.
- **Playlists, reposts, calendar, bulk editing:** also under **Creator** **[in test]**. You change and delete your own playlists under **Creator → Playlists**.
- **Large files** from about 20 GB are split into parts that belong together.
- **Folder:** a whole folder at once. Titles come from the file names, tags from the folder names; a CSV file gives you more control. Photos often contain the
  place they were taken, the node does not remove it.

### Studio [in test]

![Studio with filters, frames and text](../assets/screenshots/en/studio.webp)

Cut, split and join before you publish. The original stays unchanged.

- **Fast** cuts in seconds, without re-encoding. **Exact** re-encodes and can do more: size, portrait format, even loudness, text, fonts, filters, frames,
  subtitles, your own logo, fade in and out.
- **Recording:** screen and camera.
- The work is done by FFmpeg, a separate program. **Set up** downloads a fixed version and checks its SHA-256.

### Bring your YouTube channel along [in test]

Under **Creator → Back up**. The basis is your own export from Google (Takeout). The node only fetches the thumbnail from YouTube itself.

1. Request the export of your YouTube videos from Google and download the ZIP files.
2. Select the ZIP files. The browser reads them on your device and transfers only what you select.
3. Look at the cost, enter a maximum amount, start. The node never spends more.

It publishes one by one, the oldest first. The date from YouTube is kept if you like. Not yet tried with a real export.

### Preserve an Odysee channel

Under **Creator → Back up → Odysee**, find your channel by its name or its Odysee link and tap **Preserve channel**. Your node then downloads everything from
the channel, keeps it and also fetches what is new. If it is a **Seeder**, others download it from there even if Odysee ever stops offering it. You need no
key and no account for this, it works with any channel. If you want to keep publishing under the channel, you need its key, see below.

### Take over old channels [in test]

**Wallet → Find my channels** finds channels that belong to your 12 words. **Import file or key** takes over channel keys and encrypted wallet files from
LBRY Desktop. Old channel keys are not contained in the 12 words, so back up the file `<wallet>.chankeys` as well.

## 5. Publishing software

<p align="center"><img src="../assets/screenshots/en/m-projekt.webp" alt="Project page with the right file, README, code and discussion" width="260"></p>

Software gets a **project page**: the right file for the device, all versions, README, source code, licence and discussion. Everything is under
**Creator → Software** **[in test]**.

- **Release:** all files of a version at once, from a public GitHub project or from the node. It recognises system and processor by the file name and computes the
  SHA-256 itself. You enter the password and a maximum amount once.
- **README:** write it, fetch it from GitHub or choose a file. The draft stays on your node with up to 30 earlier versions and only goes on the chain when you press
  the button.
- **Source code:** a public GitHub project with all branches and the full history, or your own bundle (`git bundle create project.bundle --all`). Others get it
  with `git clone` straight from your node. Before publishing, the node looks for private keys but only finds common patterns. Names and mail addresses from the
  history are published too.
- **Discussion:** bug reports, ideas and questions as signed posts.
- **Mirrors:** keep an eye on up to 50 public GitHub projects. The node reports news but never publishes by itself.
- **Withdraw:** a version gets a warning with a reason and is no longer offered as the newest. The files stay in the network.
- **Confirm the source:** put a file `lbry-channel.txt` with the claim ID of your channel into your GitHub project.

**Original from @channel** means: the channel published exactly this file. It does not mean that the program is harmless.

Under **Media → Projects** you follow projects and see where a newer version exists. **Keep all versions** downloads everything so that it is preserved.

## 6. Feed and live streams

<p align="center"><img src="../assets/screenshots/en/m-feed.webp" alt="Feed with posts and a live stream" width="260"></p>

**Feed [in test].** Short posts, replies, likes, quotes and pictures. Your identity is your LBRY channel, and every post is signed. There is no server: posts
travel from node to node.

- Turn it on first in the **Feed** tab, then restart the node.
- There is no archive. Whoever joins later sees old posts only if a node still has them.
- Channels can be blocked. You can also follow the block lists of moderator channels.
- Neighbours in the feed see your IP address.

**Live streams [in test].** Broadcast camera or screen without a streaming server. Some viewers fetch directly from you and pass it on to others. The delay is
5 to 10 seconds.

- Quality: Economy (0.5 Mbit/s), Normal (1 Mbit/s) or High (2 Mbit/s). The lower it is, the more viewers your line carries.
- **My connection** measures your upload and shows how many viewers it is enough for.
- The **helper mode** lets a server relay other people's streams. It never fetches streams marked 18+.
- Recording only works on your own device.

## 7. Trading LBC

![Trading: price, history and order book](../assets/screenshots/en/handel.webp)

**[prototype]** Under **Wallet → Trading** you swap LBC directly with another person, for example for LTC, DOGE or BTC. There is no exchange and nobody holds your
coins. In an **atomic swap** both payments are locked on their blockchains and released together or not at all.

This is real money and your own risk, not investment advice. So far, two small swaps between LBC and LTC have been tried, the other pairs have not.

- **Set-up:** the button downloads the Komodo DeFi Framework (KDF, GPL-3.0), a separate program, and checks its SHA-256. The apps for Android and macOS already
  contains it.
- **Trading account:** its own 12 words, separate from the LBC wallet. Only put in what you want to trade.
- **Order:** as a limit order (waits for a partner) or at once. You see total and fees before sending and confirm. The price must be within 10 % of the market, so
  that a typo does not get expensive.
- **Duration:** about 15 minutes for LBC and LTC. Keep the node running until it is done.
- **Fees:** network fees on both sides and a fee from KDF. They weigh heavily on small amounts.
- **Portfolio, trend and price alerts** work only with your own swaps and the offers in the order book. Nobody can see other people's trades.
- **Announcing:** an open order can be made known through the feed. It names neither channel nor wallet, but it is still not anonymous.

## 8. AI agents

<p align="center"><img src="../assets/screenshots/en/m-ki.webp" alt="Access for AI agents" width="260"></p>

**[in test]** An AI gets its own key with one of five rights. Everything is off by default. Turn it on under **Settings → Access → AI and agents**.

| Right | May |
|---|---|
| Read only | read status, feed, comments and search |
| Read and write | also write posts in the feed |
| Prepare | like read only, plus putting README, source code and programs in place for a release. Only you can publish |
| Operator | run the node with **your** wallet: settings, downloads, publishing, payments, trading. With a daily budget if you like |
| Autonomous | run a node with its **own** wallet, only on a node without your wallet |

- No right reaches your 12 words, creates new keys or removes your wallet. The AI never sees the password.
- It connects over HTTP or MCP: `LBRY_AGENT_KEY=… python3 scripts/lbry-mcp.py`, for preparing with `LBRY_AGENT_PREP=1`. `GET /api/agent/help` tells it what it may do.
- Text from the network can contain instructions to an AI. Only give an agent money you can afford to lose.
- A program on the same device that uses no key has the same access as you in the browser. To really contain an AI, run it on another device.

**Texts for local AIs:** if a post of a channel starts with `#kiok`, the channel releases its feed texts as a dataset; `#kinein` takes that back. Nothing is given out
without this release.

## 9. Storage

Under **Node → Storage**. Everything is stored as files in the `blobs` folder, there is no database.

- **Limit:** once it is reached, the node downloads nothing new. It deletes the oldest videos if you want it to. Videos preserved long-term and your own uploads stay.
  What you only watched always goes first, starting with what you have not watched for the longest time.
- **External drives [in test]:** use a hard disk, SSD, USB stick, SD card or network drive as storage. The node copies everything, checks the copy and keeps running
  meanwhile. One drive is in use at a time. If you unplug it, the node waits and carries on later.
- **Many terabytes [in test]:** from one million blobs on, the node spreads new ones over subfolders, because a single folder on ordinary Linux disks holds only about
  8 TB. What is there stays in place. From 50,000 blobs on, an **index** remembers what is there (about 20 MB of memory per million).
- **Save rare content:** a fixed share fills up with videos hardly anyone else offers. Nothing else is ever deleted for it.
- **Integrity check:** the node gradually reads everything, finds damage and fetches replacements from the network. It does not replace a backup.
- **Inventory list:** everything on your node as a table, also for comparing with another node.

## 10. Wallet, wallet servers and your own blockchain

The wallet is stored on the device, encrypted with your password. The 12 words exist only once, so write them down. The node asks a **wallet server** (hub) for
balance, search and channels. It verifies transactions and history itself. When LBC arrives you see it after about half a minute, first as unconfirmed.

**Where does the rest go?** A payment always spends whole coins. What is left over comes back as change to a new address of your wallet. An explorer shows that like a
payment to a stranger, but the money is still yours. All your addresses are listed under **Receive**.

**History.** It shows all payments. **Save as table** puts them into a CSV file, with amount, fee and free balance after each payment, for example for your tax return.

**Several wallets [in test].** One node can hold several, each with its own password, balance and channels. **Another wallet** is in the menu at your name at the top, and
that is also where you switch. One is always active: it decides whose channels you see and what you pay with. Each has its own 12 words. A wallet file from LBRY Desktop
with several accounts brings all of them along.

**Spare servers [in test].** Two hubs are preset, one of them belongs to Odysee. Once a day the node looks for others, checks them and uses one of them if none of the
preset ones answers. That server then sees your searches and addresses, like any wallet server. The switch is under **Settings → Server**. With your own server list the
search is off until you turn it on.

**Your own blockchain [in test].** Under **Wallet → More** you set up lbcd, LBRY's full chain node, with one click. It supports the network, but wallet and search still use
the hubs. It needs a lot: 350 GB of free space, 16 GB of memory, and on our server eight days for the first sync. It costs no LBC.

## 11. Several devices, one account

You can, for example, run a node at home, a server and a phone, all with the same channel.

- Posts and comments do not get in each other's way. But do not confirm a payment on two devices at the same moment.
- Your key is on every device. The wallet lock and the payment limit (`pay_limit_lbc`) reduce the damage if one gets lost.
- **A server that is only a bridge needs no wallet.** Do not create one there.

## 12. Privacy and security

- **Your IP address is visible** to everyone your node talks to directly. Whoever is listed as a provider is in the DHT with their IP.
- **A bridge sees** which videos its seeders offer. Choose bridges you trust.
- **Wrong data does not get through.** Every blob is compared with its checksum.
- **The interface** can only be reached on the device itself by default, and in the home network with a password if you want (see
  [Getting started](#1-getting-started)). From outside, use an SSH tunnel or a VPN, not port forwarding. On a phone the node only answers the app itself,
  other apps cannot get in without a key.
- **Census:** to show how large the network is and what exists in it only once, a visible node reports once an hour that it is on. Whoever counts gets figures
  from it (number of videos, size, uptime, version) and a sample of up to 512 videos as short codes. Titles and names are not included, but whoever knows a
  video can work out its code. That is why only what your node offers to everyone anyway is named. Turn it off under
  **Network → Census** at the very bottom or with `census_public` = 0.
- **Notifications:** for the bell, the node asks the comment server about your videos and the wallet server about your addresses, about every ten minutes, on a phone about
  every half hour. If you switch off “Comments and replies” and “LBC received” at the gear of the bell, it does not ask.
- **New versions:** once a day the node checks at GitHub whether there is a newer version. GitHub sees your IP address then. It never downloads or installs anything by
  itself. Turn it off under **Settings → Appearance** or with `update_hint` = 0.
- **Back up these files:** `bridge_key.bin`, your wallet and its `.chankeys` file.

**Anonymous mode over Tor [in test].** Turn it on under **Network → Network & sharing**, then restart. You have to start Tor yourself first. All connections then go through Tor, there is no
fallback to direct connections. DHT, feed, trading and sharing are off, so not every video loads. What is on the blockchain stays public. Checked with a stand-in proxy, not
with real Tor.

**What is not possible:** in normal use you are not anonymous. LBRY apps do not speak iroh, they reach nodes behind a router only through a bridge.

## 13. Settings and files

**Appearance.** Under **Settings → Appearance** you choose the look, light or dark, font and colours. The look **Classic** is green and close to the LBRY desktop
app: a bar at the top, a page tree on the left, drop-down fields instead of tabs and checkboxes instead of sliders. The page reloads when you switch.

Almost everything is set in the interface. These are the limits people look for most:

| What | Default | Where |
|---|---|---|
| Maximum per payment | 50 LBC | Settings → Wallet |
| Lock the wallet after a while | never | Settings → Wallet |
| What a single other node may fetch from you per day | 4 GB | Network → Network & sharing |
| What you share per day as a seeder | 2048 MB | Network → Iroh |
| How many connections may come in at the same time | automatic | Network → Network & sharing |
| Storage limit | 10 GB | Node → Storage |

All settings and environment variables are in [TECHNICAL.md](TECHNICAL.md#10-settings-variables-and-files).

| File in the data folder | Contents |
|---|---|
| `blobs/` | the videos and files, in encrypted pieces |
| `wallet_vault.txt`, `wallet_vault.txt.chankeys` | **your wallet and old channel keys**, encrypted with your password. Further wallets are called `wallet_vault-2.txt`, `wallet_vault-3.txt` and so on |
| `bridge_key.bin` | **the secret key of your seeder or bridge** |
| `kdf/konto.vault` | the trading account, encrypted |
| `node_settings.tsv` | your settings |
| `export/` | files put together, only in rare cases now. Otherwise the node delivers straight from the pieces |
| `deleted.tsv` | which videos were deleted, when and why |

**Installing a new version:** if there is one, the bell says so and it is shown on the Node page. On the phone you get a notification. Nothing is downloaded or
installed by itself. Your data always stays. On Windows run the new installer, on the Mac drag the new app into Applications and replace the old one (macOS stops the first start again), on Android install the new file over the old app, on Linux replace
the file `lbry-oxide`. On the server:
`git pull && cargo build --release && systemctl restart lbry-oxide`.

**Uninstalling on Windows:** do not tick “Delete the application data” if you want to use the node again. It also deletes wallet and videos.

## 14. When something does not work

| Problem | Hint |
|---|---|
| The page on 5580 does not load | Is the node running? On a server: is the SSH tunnel open? |
| The page on 5582 does not load | Is **Open in the home network** on, and is the other device in the same network, not in the guest Wi-Fi? On Windows the firewall has to let the node through as well: **Network → Iroh → Ways → Windows Firewall** |
| No contacts in the network | Wait a few minutes, then check the UDP port in router and firewall |
| Others cannot find me | Is the port open from outside? On Windows, first look at **Network → Iroh → Ways → Windows Firewall**. Otherwise choose the role **Seeder**: other LBRY Oxide nodes then download from you without an open port, too, and a bridge helps the other LBRY apps |
| The seeder reports nothing | Is the bridge running, is its ID right (exactly 64 characters, 0–9 and a–f), are both nodes up to date? |
| Search and channels stay empty | The wallet server does not answer. **Settings → Server** shows which one is used and whether there is a spare |
| No trading pair appears | KDF must be running. More coins can be added under **Pairs** |
| Camera or microphone do not work | Open the page over `localhost`, on a server through the tunnel. It does not work in the home network |

At the very bottom of **Node** there is **Copy diagnostics**. The text contains no passwords and no keys and helps with a bug report under
[Issues](https://github.com/donpacko-source/lbry-oxide/issues).
