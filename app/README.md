# LBRY Oxide for Windows and macOS

The apps for Windows and macOS, built with [Tauri](https://tauri.app). The node runs **inside** the app: the crate `lbry_node` as a library, started in a thread. The
window shows the node's own interface from `127.0.0.1:5580`. `dist/index.html` is only a start page that waits until the node answers.

For phones there is a native app in [`android/`](../android).

## Build

On GitHub: **Actions → Release → Run workflow**. The files are the artifacts `windows-installer` and `mac-app`. On a Windows PC with Rust and Node.js:

    cd app
    npm install
    npm run tauri -- icon src-tauri/icon.png
    npm run tauri -- build --bundles nsis

On a Mac with Rust, Node.js and the Xcode command line tools:

    cd app
    npm install
    npm run tauri -- icon src-tauri/icon-mac.png
    npm run tauri -- build

That gives an app without trading. How the trading program gets into it is in [kdf/README.md](kdf/README.md) and `.github/workflows/release.yml`.

## Good to know

- **Data** is in `%APPDATA%\org.lbrynode.app` or `~/Library/Application Support/org.lbrynode.app`, not in the folder of a node you started by hand.
- **The installer and the Mac app are not signed** with a paid certificate, so both systems show a warning. The Mac app carries an ad-hoc signature; without it
  macOS would call it damaged.
- **Other programs on the same computer** can reach the interface on `127.0.0.1:5580`, as with the plain program.
- **Restart node** in the interface restarts the app.
- **macOS only** (`src-tauri/src/mac.rs`): the app draws the questions of the interface (`confirm`, `prompt`), saves downloads and asks macOS not to slow it down
  while its window is covered. What Linux says in `/proc`, the node gets from system calls there (`src/stats/mac.rs`).
