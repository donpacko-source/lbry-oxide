# Komodo DeFi Framework in the Mac app

The Mac app contains the Komodo DeFi Framework (KDF) as a separate program for trading LBC. It runs in its own process, the node only talks to it
over a local connection. Windows and Linux download the official program when you turn on trading, but the project does not offer one for macOS.

- **Version:** 3.0.0-beta, commit d56a7bc, built from the unmodified source code
- **Source code:** https://github.com/KomodoPlatform/komodo-defi-framework/tree/v3.0.0-beta
- **Licence:** GPL-3.0, see [LICENSE](../../android/kdf/LICENSE). The rest of LBRY Oxide is under the MIT licence.
- **Build:** `bauen-mac.sh <aarch64|x86_64> <target folder>` on a Mac. GitHub does this in [kdf-mac.yml](../../.github/workflows/kdf-mac.yml).
