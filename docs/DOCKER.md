# LBRY Oxide on a NAS, a Raspberry Pi or a home server

[Deutsch](DOCKER.de.md)

For a device that is always on and keeps your videos. It needs no screen, you use it in the browser of your phone or PC.

New in 0.8.1 and **[in test]**: the image is checked automatically on x86-64 and ARM64 before every release, but nobody has tried it on a real NAS yet.

## With Docker

You need Docker with Compose. On many NAS devices it is already there or a package in the vendor's store, Synology calls it “Container Manager”,
QNAP “Container Station”. The Raspberry Pi needs a 64-bit system.

1. Create a folder on the large drive and download the file [compose.yaml](../compose.yaml) into it:

       mkdir lbry-oxide && cd lbry-oxide
       curl -O https://raw.githubusercontent.com/donpacko-source/lbry-oxide/main/compose.yaml

2. Enter a password for the interface in the file, at least 8 characters. `PUID` and `PGID` decide who owns the files, the command `id` shows your
   numbers.
3. Start it:

       docker compose up -d

4. On another device in the same network, open `http://ADDRESS:5582` and log in. ADDRESS is the address of the device in your home network, it is also
   in the log (`docker compose logs`).

If you left the password empty, the node makes one up: `docker compose logs | grep -i password`.

Many NAS devices also accept the file in their own interface, on Synology under **Container Manager → Project**.

**Keep `network_mode: host`.** On 5582 the node only answers devices in your home network. For that it has to see where a connection comes from. In a
separate Docker network this address can get lost, and the node would then take strangers for devices in your home network.

## Set up afterwards

- **Node → Storage:** how much space the node may use. The default is 10 GB. Leave about 5 % of the drive free.
- **Network → Iroh:** with the role **Seeder**, other LBRY Oxide nodes download straight from you, usually even without an open port on the router.
- **Creator → Back up → Odysee:** find your channel and preserve it. You preserve any other channel on its page through the menu with the three dots.

## Without Docker

Download `lbry-oxide-linux-arm64.tar.gz` (Raspberry Pi) or `lbry-oxide-linux-x86_64.tar.gz` from
[Releases](https://github.com/donpacko-source/lbry-oxide/releases) and start the program with a password:

    tar xzf lbry-oxide-linux-arm64.tar.gz
    cd lbry-oxide-*/
    LBRY_UI_PASSWORD="your password" ./lbry-oxide --data-dir /mnt/drive/lbry

To have the node start by itself after a reboot, create the file `/etc/systemd/system/lbry-oxide.service` as root (adjust user and paths):

    [Unit]
    Description=LBRY Oxide
    After=network-online.target
    Wants=network-online.target

    [Service]
    User=pi
    Environment="LBRY_UI_PASSWORD=your password"
    ExecStart=/home/pi/lbry-oxide/lbry-oxide --data-dir /mnt/drive/lbry
    Restart=always

    [Install]
    WantedBy=multi-user.target

Then `systemctl enable --now lbry-oxide`. Otherwise you turn on the access in the home network on the device itself: **Settings → Access → Open in the
home network**.

## Wallet and on the go

In the home network the transmission is not encrypted. Everything around the wallet is therefore locked there: unlocking, paying, publishing and trading.
Watching, downloading, preserving and settings work as usual. There are two ways to use the wallet:

- **With an SSH tunnel**, then everything is encrypted. Keep `ssh -L 5580:127.0.0.1:5580 USER@ADDRESS` open on your PC and open
  `http://127.0.0.1:5580`. Nothing is locked there.
- **Settings → Access → Wallet in the home network too.** Only turn this on in a network you trust.

A node that only keeps and shares videos needs no wallet at all.

**On the go** you reach the interface through a VPN such as Tailscale or WireGuard. Never open port 5582 on the router: the node does not answer
addresses from the internet there, not even with the correct password.

## Ports

| Port | What for | Open it on the router? |
|---|---|---|
| TCP 5582 | interface in the home network | no |
| TCP 5555 | videos for all LBRY apps | optional, everyone then downloads straight from you |
| UDP 5557 | DHT, the directory of the LBRY network | optional, together with 5555 |
| UDP 7843 | direct way between LBRY Oxide nodes | no, it usually works anyway |

If one is already taken, enter another one in `compose.yaml` under `environment`: `LBRY_HOME_PORT` (5582), `LBRY_TCP_PORT` (5555),
`LBRY_DHT_PORT` (5557). On the device itself the node also uses 5580 (`LBRY_UI_PORT`), 5566 (`LBRY_REFLECTOR_PORT`) and 5581 (`LBRY_GUEST_PORT`).

## Updating, moving, forgotten password

- **New version:** `docker compose pull && docker compose up -d`. Your data stays.
- **Moving:** everything is in the folder `data`. Run `docker compose down`, copy the folder together with `compose.yaml` and start it on the new device.
- **Forgotten password:** enter another one in `compose.yaml`, then `docker compose up -d`. All devices have to log in again afterwards.

## When something does not work

| Problem | Hint |
|---|---|
| The page on 5582 does not load | Is the container running (`docker compose ps`)? Is the other device in the same network, not in the guest Wi-Fi? |
| “Port 5582 ist belegt” in the log (port in use) | Set `LBRY_HOME_PORT` to another number |
| “Permission denied” in the log | `PUID` and `PGID` must belong to a user who may write in the folder `data` |
| Copying addresses, camera or recording do not work | Browsers only allow this on the device itself or through the SSH tunnel |
| Docker Desktop on Windows or Mac | Use the app there |
