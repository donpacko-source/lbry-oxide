# Komodo DeFi Framework in the Mac app

The Mac app contains the Komodo DeFi Framework (KDF) as a separate program for trading LBC. It runs in its own process, the node only talks to it
over a local connection. Windows and Linux download the official program when you turn on trading, but the project does not offer one for macOS.

- **Version:** 3.0.0-beta, commit d56a7bc, built from the unmodified source code
- **Source code:** https://github.com/KomodoPlatform/komodo-defi-framework/tree/v3.0.0-beta
- **Licence:** GPL-3.0, see [LICENSE](../../android/kdf/LICENSE). The rest of LBRY Oxide is under the MIT licence.
- **Build:** `bauen-mac.sh <target folder>` on a Mac with Rust and the Xcode command line tools, about an hour. GitHub does this in
  [release.yml](../../.github/workflows/release.yml) and keeps the result for the next build.
