---
title: Build a web game
---

# Build a web game

`phi build --web` makes a folder of static files. A player opens the game from this folder in a web browser. You can put the folder on a static web host, for example GitHub Pages.

The page in the folder only starts the game. A loader page with a Play button and a progress bar comes later.

## Install the tools

First, install the tools in [Run and change a game](/guide#install-the-tools). The web build also needs these tools:

- The WebAssembly target of Rust
- The `wasm-bindgen` CLI, at the same version as the `wasm-bindgen` crate of the engine
- `wasm-opt` from [binaryen](https://github.com/WebAssembly/binaryen/releases)

In your copy of the repository, add the target and the `wasm-bindgen` CLI:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

On Linux x86_64, this script installs `wasm-opt` from the official binaryen release. It also checks the download. Then add the folder to `PATH`:

```bash
scripts/install-binaryen.sh ~/.local/binaryen
export PATH="$HOME/.local/binaryen/bin:$PATH"
```

On other systems, get binaryen from its releases page, and add its `bin` folder to `PATH`.

If a tool is missing or has the wrong version, `phi build --web` stops. The message tells you what to install.

## Build the example

In the repository, link the SDK package and build Lampwarden:

```bash
yarn install
cargo run -p phi_cli -- build --web examples/lampwarden --out dist/lampwarden
```

The first build compiles the engine for the web, so it takes longer than later builds. At the end, the command shows the size of each file with gzip. A player downloads this size.

## The output folder

| File                              | Content                                                  |
| --------------------------------- | -------------------------------------------------------- |
| `index.html`                      | The page that starts the game                            |
| `phi_web_bg.wasm`, `phi_web.js`   | The engine and its JavaScript bindings                   |
| `game/phi.toml`, `game/scenes/`   | The project file and all the scenes                      |
| `game/scripts.js`, `game/shim.js` | The script bundle and the CommonJS globals that it needs |
| `game/fonts/OFL.txt`              | The license of the fonts that are in the engine          |
| `files.json`                      | The name and size of each file                           |

If `phi.toml` lists font files in its `[ui]` table, the build copies them to the same paths in `game/`. The web game cannot use them yet.

The command replaces an earlier web build in the output folder. It does not write to a folder that has other files.

## Set the size limit

The build fails if the total size with gzip is more than 1500 kB. The engine is most of this size. To change the limit for your game, add this table to `phi.toml`:

```toml
[web]
max_gzip_kb = 2000
```

## Test the game on your computer

A browser does not start the game from a file on the disk. Serve the folder with a local web server:

```bash
python3 -m http.server 8080 --bind 127.0.0.1 --directory dist/lampwarden
```

Open `http://127.0.0.1:8080/` in your browser. Click the game, and then use the controls of the game. To stop the server, press Ctrl+C.

The game needs a browser with WebGL2. We tested the web build in Chromium.

## Put the game on a web host

Copy all the files in the output folder to a static web host. Keep the folder structure. The host must send `.wasm` files with the `application/wasm` type. GitHub Pages and most other hosts do this.

## Build your own game

Make the project and link the SDK package as in [Make a new project](/guide#make-a-new-project). Then, in the project folder, build the game:

```bash
phi build --web . --out dist/web
```

`phi build --web` compiles the engine from the copy of the repository that you installed `phi` from. So, keep that copy in the same place.
