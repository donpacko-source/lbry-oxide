# Komodo DeFi Framework in the Android app

The Android app contains the Komodo DeFi Framework (KDF) as a separate program for trading LBC. It runs in its own process, the node only talks to it
over a local connection.

- **Version:** 3.0.0-beta, commit d56a7bc, the unmodified Android library from the official release
- **Source code:** https://github.com/KomodoPlatform/komodo-defi-framework/tree/v3.0.0-beta
- **Licence:** GPL-3.0, see [LICENSE](LICENSE). This also covers the small start program `kdfrun.c`. The rest of LBRY Oxide is under the MIT licence.
- **Build:** `bauen.sh <NDK folder> <target folder>` downloads the official library, checks its SHA-256 and links it with `kdfrun.c`
