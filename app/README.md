# LBRY Oxide for Windows

The Windows app, built with [Tauri](https://tauri.app). The node runs **inside** the app: the crate `lbry_node` as a library, started in a thread. The window shows
the node's own interface from `127.0.0.1:5580`. `dist/index.html` is only a start page that waits until the node answers.

For phones there is a native app in [`android/`](../android).

## Build

On GitHub: **Actions → Release → Run workflow**. The installer is the artifact `windows-installer`. On a Windows PC with Rust and Node.js:

    cd app
    npm install
    npm run tauri -- icon src-tauri/icon.png
    npm run tauri -- build --bundles nsis

## Good to know

- **Data** is in `%APPDATA%\org.lbrynode.app`, not in the folder of a node you started by hand.
- **The installer is not signed**, so Windows shows a warning.
- **Other programs on the same PC** can reach the interface on `127.0.0.1:5580`, as with the plain program.
- **Restart node** in the interface restarts the app.
