---
title: Build a web game
---

# Build a web game

`phi build --web` makes a folder of static files. A player opens the game from this folder in a web browser. You can put the folder on a static web host, for example GitHub Pages.

The folder has a loader page. Before Play, it shows a picture of the game, a Play button and the controls. It does not download the game until the player selects Play. Then it shows the progress in bytes, and starts the game.

## Install the tools

First, install Phi and the tools in [Install Phi](/guide#install-phi). An installed `phi` has the engine files of its version, so the web build needs no other tools.

### Build Phi from the repository

A `phi` that you build from the repository compiles the engine for each web build, so it also needs these tools:

- The WebAssembly target of Rust
- The `wasm-bindgen` CLI, at the same version as the `wasm-bindgen` crate of the engine
- `wasm-opt` from [binaryen](https://github.com/WebAssembly/binaryen/releases)

In your copy of the repository, install the toolchain and target from `rust-toolchain.toml`, and install the `wasm-bindgen` CLI:

```bash
rustup toolchain install
cargo install wasm-bindgen-cli --version 0.2.130 --locked
```

On Linux x86_64, this script installs `wasm-opt` from the official binaryen release. It also checks the download. Then add the folder to `PATH`:

```bash
scripts/install-binaryen.sh ~/.local/binaryen
export PATH="$HOME/.local/binaryen/bin:$PATH"
```

On other systems, get binaryen from its releases page, and add its `bin` folder to `PATH`.

If a tool is missing or has the wrong version, `phi build --web` stops. The message tells you what to install.

## Add a screenshot

The loader page shows `screenshot.webp` from the root folder of the project before Play. The build stops if this file is missing. A new project has the screenshot of its template, so its first web build works. Replace the screenshot with a frame that shows your game well.

To make a picture, run the game headless, and save the frame as WebP. For example, with `cwebp` from the WebP tools:

```bash
phi run . --screenshot screenshot.png --frames 120
cwebp -q 80 screenshot.png -o screenshot.webp
```

Use a lossy WebP to keep the download small. The Lampwarden picture is 15 kB.

### Make a new template screenshot

Each template in `templates/` has a `screenshot.webp`, and `phi new` copies it. When you change a template, make its screenshot again. In the repository, run the template headless and save the frame as a lossy WebP. For the `2d` template:

```bash
yarn install
cargo run -p phi_cli -- run templates/2d --screenshot screenshot.png --frames 60
cwebp -q 50 -m 6 screenshot.png -o templates/2d/screenshot.webp
```

At `-q 80`, a template picture is about 27 kB. At `-q 50 -m 6`, each picture is about 18 kB, so the download of a new project is smaller. The developer replaces the picture, so the lower quality is satisfactory. A `phi_cli` test fails if a template has no `screenshot.webp`, or if the file is not a simple lossy WebP.

## Build the example

In your copy of the repository from [Run the example](/guide#run-the-example), build Lampwarden:

```bash
yarn install
phi build --web examples/lampwarden --out dist/lampwarden
```

The output has the Full (WebGPU), Standard (WebGL2) and Basic (CPU) engines. The command reports the gzip size of each file and the package total for each level. The page requests the selected engine. It may not request all packaged files.

## The output folder

| File                                         | Content                                                      |
| -------------------------------------------- | ------------------------------------------------------------ |
| `index.html`                                 | The loader page, with the name and controls of the game      |
| `loader.js`, `render-level.js`, `loader.css` | The scripts and style of the loader page                     |
| `screenshot.webp`                            | The picture of the game that the page shows before Play      |
| `phi_web_bg.wasm`, `phi_web.js`              | The Standard engine and its JavaScript bindings              |
| `full/phi_web_bg.wasm`, `full/phi_web.js`    | The Full engine and its JavaScript bindings                  |
| `basic/phi_web_bg.wasm`, `basic/phi_web.js`  | The Basic engine and its JavaScript bindings                 |
| `game/phi.toml`, `game/scenes/`              | The project file and all the scenes                          |
| `game/prefabs/`                              | The prefab files, with their project paths                   |
| `game/scripts.js`, `game/shim.js`            | The script bundle and the CommonJS globals that it needs     |
| `game/fonts/`                                | The font files of `[ui] fonts` and their license files       |
| `engine/fonts/HankenGrotesk-OFL.txt`         | The license of the fonts that are in the engine              |
| `licenses/`                                  | The licenses for the PBR Neutral and TonyMcMapface tone maps |
| `files.json`                                 | The name and size of each file                               |

If `phi.toml` lists font files in its `[ui]` table, the build copies them to the same paths in `game/`, and the loader downloads them before the game starts. Put the license of a font next to it as `<family>-OFL.txt` or `<family>-LICENSE.txt`, where the family is the file name up to the first `-`, such as `fonts/Bangers-OFL.txt` for `fonts/Bangers-Regular.ttf`. The build copies it with the font.

The command replaces an earlier web build in the output folder. It does not write to a folder that has other files.

## Download size

The build does not have a size limit. A larger game can take longer to load. An old project can have a `[web]` table with `max_gzip_kb` in `phi.toml`. Delete the table, because `phi.toml` has no `[web]` table, and an unknown name stops the game on the desktop and in the web build.

## Test the game on your computer

A browser does not start the game from a file on the disk. Serve the folder with a local web server:

```bash
python3 -m http.server 8080 --bind 127.0.0.1 --directory dist/lampwarden
```

Open `http://127.0.0.1:8080/` in your browser, and select Play. When the game starts, it has the keyboard focus. The first key or mouse press in the game starts sound output. Use the controls of the game. Tab moves the focus out of the game, and the game pauses. To stop the server, press Ctrl+C.

On desktop Linux the page starts with Standard when WebGL2 is available. Select **Enable WebGPU** to save a preference for Full in this browser. Add `?level=full` to try it for one session. Use `?level=standard` or `?level=basic` to set a lower limit. The level in `phi.toml` also limits the choice.

### See the log of the engine

The engine writes its warnings and errors to the console of the browser, for example when a save or the saved settings are damaged. Open the developer tools of the browser to see them. Each line starts with the part of the engine that wrote it.

Add `?log=<level>` to the address to set the level: `warn` (the default), `info`, `debug` or `trace`. For example, `http://127.0.0.1:8080/?log=debug` also shows the info and debug lines. A normal game writes no line at the default level. The lines of wgpu and naga do not come to the console, because they use a different log library.

## What the player sees

- On a phone or a tablet with no mouse, the page shows the picture and says that the game needs a keyboard or a gamepad. It does not show Play.
- If the WebGPU and WebGL2 levels cannot start, the page tries Basic. Basic draws on the CPU and presents to a 2D canvas.
- If a file is missing, a script stops with an error, or the engine stops, the page shows the error over the last frame of the game, or over the picture before the game starts. A Reload button opens the page again.
- Nothing on the page moves before Play.

The page has a strict content security policy in a `meta` tag. It runs only the scripts in the folder, and no inline scripts or styles.

## Put the game on a web host

Copy all the files in the output folder to a static web host. Keep the folder structure. The host must send `.wasm` files with the `application/wasm` type, and `.css` files with the `text/css` type. GitHub Pages and most other hosts do this.

## Show the game in a frame on another page

To start the game immediately in a frame, add `?play` to the address of the loader page. Omit `?play` to let the player see the controls and change available settings before Play, as the Phi website does with **Controls and settings**. On a phone with no mouse, the loader page shows a message that the game needs a keyboard or a gamepad.

Put the frame on your page only after the player chooses to open the game, and then give the focus to the frame. The page downloads game files after this choice, and the keys go to the game. We tested this only with the frame and the page on the same site:

```html
<iframe src="lampwarden/?play" title="Lampwarden" allow="gamepad; fullscreen"></iframe>
```

If your page and the game have different origins, for example two subdomains, the game can go to fullscreen only if `allow` has `fullscreen`.

If the game uses cursor lock and the frame has a `sandbox` attribute, include `allow-pointer-lock` in its sandbox permissions. Without this permission, the browser does not lock the cursor.

## Build your own game

Make the project and install its packages as in [Make a new project](/guide#make-a-new-project). The project has the screenshot of its template. Replace it with a frame of your game, as in [Add a screenshot](#add-a-screenshot). Then, in the project folder, build the game:

```bash
phi build --web . --out dist/web
```

An installed `phi` writes the engine files of its own version. A `phi` from the repository compiles the engine from the copy of the repository that you installed it from. Keep that copy in the same place.

The page shows a table of the controls from the input map in `phi.toml`. Give each action and axis a name for the player in an `[input.labels]` table. Without a label, the table shows the name from `phi.toml`, such as "Move x" for `move_x`. Lampwarden uses these labels:

```toml
[input.labels]
light = "Hold to light a lamp"
sprint = "Hold to sprint"
move_x = "Move left and right"
move_forward = "Move forward and back"
```
