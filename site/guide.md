---
title: Run and change a game
---

# Run and change a game

This guide uses Lampwarden, the game in `examples/lampwarden`. You will run the game, change it, and then make your own project.

## Install Phi

Run this command on Linux or macOS:

```bash
curl --proto '=https' --tlsv1.2 -fsSL https://github.com/alexanderwanyoike/phi-engine/releases/latest/download/install.sh | sh
```

Run this command on Windows:

```powershell
powershell -c "irm https://github.com/alexanderwanyoike/phi-engine/releases/latest/download/install.ps1 | iex"
```

The installer downloads `phi` from the newest GitHub release and checks its SHA-256. If the SHA-256 is not correct, the installer stops and changes nothing. It puts `phi` in `~/.phi/bin`, or in `%LOCALAPPDATA%\Phi\bin` on Windows. You do not need administrator rights.

The installer adds that folder to `PATH` in the config of your shell, unless the config already has the line. For zsh, the file is `.zshrc`, in `ZDOTDIR` if you set it. For bash, the files are the startup files that exist (`.bash_profile`, `.bash_login` and `.bashrc`). If none exists, the file is `.bashrc` on Linux and `.profile` on macOS. For fish, the file is `~/.config/fish/conf.d/phi.fish`. For another shell, the file is `.profile`. On Windows, the installer adds the folder to your user `Path`, unless it is already there. If the installer cannot write the file, or if you run it with `--no-modify-path` (`PHI_NO_MODIFY_PATH=1` on Windows), it changes no file and tells you what to add:

```bash
curl --proto '=https' --tlsv1.2 -fsSL https://github.com/alexanderwanyoike/phi-engine/releases/latest/download/install.sh | sh -s -- --no-modify-path
```

If another `phi` comes first on `PATH` in this terminal, for example an older `phi` from `cargo install`, and the installer added the folder, it tells you that a new terminal runs the new `phi`. If a new terminal can still run the other `phi`, the installer gives a warning with its path and the fix. Then open a new terminal. Make sure that `phi` works:

```bash
phi --version
```

Phi also needs these tools:

- [Bun](https://bun.com/docs/installation) 1.1.30 or later to bundle the TypeScript files. If Bun is missing, `phi` shows the install command.
- [Node.js](https://nodejs.org/) 20.19 or later and [Yarn 1](https://classic.yarnpkg.com/en/docs/install) to install the packages of a project.

On Linux, `phi` also needs the ALSA and udev libraries and a Vulkan driver. Most desktop systems have them. If the ALSA or udev library is missing, the installer names it. On Ubuntu or Debian, install all three with this command:

```bash
sudo apt-get install libasound2 libudev1 mesa-vulkan-drivers
```

Linux builds need glibc 2.35 or later, for example Ubuntu 22.04, Debian 12 or Fedora 36. CI tests the install on Linux, macOS and Windows before each release. We did not test Phi on Windows or macOS hardware.

### Install a given version

Each release from 0.10.2 has its own installers. Put the version in the address. For example, on Linux or macOS:

```bash
curl --proto '=https' --tlsv1.2 -fsSL https://github.com/alexanderwanyoike/phi-engine/releases/download/v0.10.2/install.sh | sh
```

On Windows:

```powershell
powershell -c "irm https://github.com/alexanderwanyoike/phi-engine/releases/download/v0.10.2/install.ps1 | iex"
```

### Update or remove Phi

To update Phi, run the install command again. On Windows, stop all `phi` programs first, because Windows cannot replace a program that runs.

To remove Phi, delete `~/.phi`. Then remove the lines under `# Added by the phi installer` from your shell config, or delete `~/.config/fish/conf.d/phi.fish`.

On Windows, delete `%LOCALAPPDATA%\Phi`. Then remove the `Phi\bin` folder from your user `Path`.

### Check a download

GitHub keeps an attestation for each release file. It shows that the release workflow of this repository made the file. With the [GitHub CLI](https://cli.github.com/), check a file that you downloaded from a release:

```bash
gh attestation verify phi_cli-x86_64-unknown-linux-gnu.tar.gz --repo alexanderwanyoike/phi-engine
```

## Run the example

Get the repository at its `main` branch, which has the newest release. Install the packages. Then start the game:

```bash
git clone --branch main https://github.com/alexanderwanyoike/phi-engine.git
cd phi-engine
yarn install
phi run examples/lampwarden
```

The game starts at the title. Select Start with the arrow keys and Enter, or click it. Settings has the text size, the volumes and the display. In the game, use these controls:

| Control                        | What it does                                          |
| ------------------------------ | ----------------------------------------------------- |
| WASD or arrow keys, left stick | Move                                                  |
| Hold Shift, or hold B          | Sprint. This uses more oil.                           |
| Hold Space, or hold A          | Light the lamp in reach. This also uses oil.          |
| Escape, or Start               | Pause the game. Select Resume, or press Escape again. |

Light all five lamps at the same time to bring the dawn. Go back to the fire to fill your lantern. The HUD in the top-left corner shows the night, your oil and the lamps that burn. The HUD in the top-right corner shows the controls of the keyboard or the gamepad that you used last. Near a lamp that you can light, a prompt at the bottom of the screen tells you which button to hold, and its bar fills while you hold it. At the end of a night, a screen shows the result. Select Next night, Play again or Title. The pause menu also has Settings, Restart and Title.

## Set up the project

`phi.toml` names the start scene and script file. It also sets the window size and input controls.

<<< ../examples/lampwarden/phi.toml

An unknown name in `phi.toml` stops the game. The error gives the line, the table, the names of the table and the nearest name, such as `phi.toml line 7: window: unknown name "widht". It has width, height. Did you mean width?`. Only the tables of your own names, such as `[input.actions]`, `[input.axes]`, `[input.labels]`, `[audio.buses]` and `[render_textures]`, take each name.

The `[plugins]` table turns on the engine plugins that most games do not need. Each one is off by default. Ragdolls are the first, with `ragdoll = true`. The ragdoll features come in later versions.

An axis gives a number from -1 to 1. Set `invert_gamepad_axis = true` to reverse only its gamepad stick value, for example when forward is negative Z. An action is on or off. You choose the names, and your scripts use the same names.

### Render texture and view layer settings

Declare render texture names and extra view layers in `phi.toml`:

```toml
[render]
view_layers = ["portal", "minimap"]

[render_textures.portal-view]
scale = 1.0

[render_textures.minimap]
size = [256, 256]
```

The optional `default_material` in `[render]` sets the shader for all meshes without a material file, including glTF models.
For example, set `default_material = "assets/materials/green.mat"` to use a mesh material from your game.
To keep the built-in shader on one mesh, set `"file": "standard"` in its material.

Set `screen_effects = ["assets/materials/invert.mat"]` in `[render]` to apply a [screen material](https://github.com/alexanderwanyoike/phi-engine/blob/dev/docs/RENDERING.md#screen-materials).
Set `"screen_effects": []` in the scene environment to disable the effects in that scene.

Run `phi build --web` to check every material under `assets/` and build the Full and Standard shaders.
If a shader fails, fix the file in the error message and build again.

A scene entity with `texture_camera2d` or `texture_camera3d` draws into a declared texture on Full and Standard.

A texture uses either a window fraction (`scale`, from 0.1 to 2) or a fixed pixel size (`size`). If you set neither, the scale is 1. Do not put `default` in `view_layers`. It is always the first layer. There can be up to 31 extra layers.

Run `phi types` to update the project name types. Give an entity or model a `view_layer` in its scene or prefab file, such as `"portal"`. A camera with `"layers": ["default"]` draws only entities on the default layer. Without a layer list, the camera draws all layers. Scripts can set camera and layer data with `get(TextureCamera2D)`, `get(TextureCamera3D)` or `get(ViewLayer)`. See [view layers](https://github.com/alexanderwanyoike/phi-engine/blob/dev/docs/RENDERING.md#view-layers).

With a running game that uses `--rpc`, list its textures with `phi rpc render-textures`. Check each camera state to find a skipped view. Use `phi rpc capture --render-texture minimap` to save `minimap.png`. The PNG goes in `.phi/captures/`. Basic does not draw render textures and cannot capture them.

### Show a second view

Use the `portal-view` texture from the project settings above. Add a texture camera and a surface to your scene's `entities` list:

```json
[
  {
    "name": "Portal camera",
    "transform3d": {
      "position": [0, 0, 6],
      "rotation": [0, 0, 0, 1],
      "scale": [1, 1, 1]
    },
    "texture_camera3d": { "target": "portal-view", "layers": ["default"] }
  },
  {
    "name": "Portal surface",
    "transform3d": {
      "position": [0, 0, 0],
      "rotation": [0, 0, 0, 1],
      "scale": [4, 2, 0.1]
    },
    "view_layer": "portal",
    "mesh3d": {
      "shape": "cube",
      "visible": true,
      "material": {
        "albedo": { "r": 0, "g": 0, "b": 0, "a": 1 },
        "metallic": 0,
        "roughness": 1,
        "emissive": { "r": 1, "g": 1, "b": 1, "a": 1 },
        "emissive_strength": 1,
        "emissive_texture": { "render_texture": "portal-view" },
        "texture_mapping": "screen",
        "unlit": true
      }
    }
  }
]
```

The camera draws down its local negative Z axis. Move it to the destination. The layer mask hides the portal surface from its own camera. Screen mapping makes the view match the main camera's screen coordinates. For a fixed display, use mesh mapping instead. The unlit flag shows only the camera view, with no scene light on the surface.

A moving portal must turn and move its texture camera with the main camera. Set its clip plane at the far portal to hide objects behind that plane. The [portal script](https://github.com/alexanderwanyoike/phi-engine/blob/dev/tests/web/fixtures/portal/scripts/index.ts) shows the camera transform and the clip plane.

For a 2D map, use a texture camera on a 2D entity. Set a sprite or interface image to the texture name. See the [Neon Survivors minimap](https://github.com/alexanderwanyoike/phi-engine/tree/dev/examples/neon_survivors). Full and Standard draw the second view. Basic draws the surface colour or image tint instead.

## Edit the scene

The scene file is a JSON file with the `.scn` extension. It contains the camera, sun, colour settings and entities. An entity can have a transform, a mesh, a light and scripts. The `entities` and `children` lists accept entities and prefab placements.

To reuse an entity tree in a desktop game, save it as a JSON `.pfb` file under `prefabs/`. Use its project path in the scene. Start the game with `phi run .` from the project directory. Use prefab version 7 or later for an entity with a body or collider. A placed prefab keeps its physics fields, including sensors. The placement can set properties of an existing root `Body`, `Collider2D`, `Collider3D` or `CharacterBody` through `props`.

```json
{ "prefab": "prefabs/jump-pad.pfb", "transform3d": { "position": [4, 0, 2] } }
```

A placement can change its root. Use `props` for root component properties, such as `PointLight.intensity`. The [scene format reference](https://github.com/alexanderwanyoike/phi-engine/blob/dev/docs/RENDERING.md) describes the fields.

Open `examples/lampwarden/scenes/main.scn` and find the entity with the name `Hearth`. This is the flame of the fire. Give its component a new value:

```json
"scripts": [
  {
    "component": "Hearth",
    "props": { "refillPerSecond": 60 }
  }
]
```

Run the game again and stand near the fire. Your lantern now fills about two times as quickly.

To change a colour, find an entity that has a mesh. Change the `albedo` values in its material. Colour values are linear. They are not the sRGB values that most colour pickers show.

3D meshes can be a `cube`, `sphere`, `plane`, `cylinder` or `pyramid`.

## Write a component

A component adds behaviour to an entity. This is the component for the fire. It fills the lantern when the warden is near, and it makes the light flicker:

<<< ../examples/lampwarden/scripts/Hearth.ts

`onFixedUpdate` runs 60 times for each second of game time. If the game runs slowly, game time can be slower than real time. Use `onFixedUpdate` for movement and game rules. `onUpdate` runs one time for each frame. Use it for the camera and visual changes.

The script file must register each component:

<<< ../examples/lampwarden/scripts/index.ts

The scene connects the `Hearth` component to the `Hearth` entity. Values in `props` replace the public values of the component. Thus, `refillPerSecond` in the scene replaces the value in `Hearth.ts`. An unknown field gives a script error with the scene path, entity, component, prop and a nearby field name if one exists. Use `#private` fields for values that props must not set at run time. The [SDK overview](./sdk) lists the other methods and services.

## Save an image

This command runs 60 frames without a window and saves the last one:

```bash
phi run examples/lampwarden --screenshot lampwarden.png --frames 60
```

The image uses the window size in `phi.toml`. Add `--size 1920x1080` to save the image at a different size.

## Make a new project

Go to the folder where you keep your games. See the templates, then make a project from one of them. The default template is `2d`.

```bash
phi new --list
phi new my-game --template 3d
```

The new project is a normal project with its own lint, format and type checks. It does not depend on the place of the repository. If `yarn` is not on PATH, `phi new` says how to install it with Node.js and `npm install --global yarn`.

Then install the packages of the project and run the game. Yarn gets the `phi-engine` SDK package from npm.

```bash
cd my-game
yarn install
phi run .
```

## Build Phi from the repository

To change Phi itself, build it with Rust. You need [Rust](https://www.rust-lang.org/tools/install), and on Ubuntu or Debian also the C compiler and the development packages:

```bash
sudo apt-get install build-essential libasound2-dev libudev-dev pkg-config mesa-vulkan-drivers
```

In your copy of the repository, run a game with `cargo run -p phi_cli -- run examples/lampwarden`, or install `phi` from the repository. Install `phi` again after you update the repository.

```bash
cargo install --locked --path crates/phi_cli
phi --version
```

A `phi` from the repository compiles the web engine for `phi build --web`, so it needs more tools. [Make a web build](/web#build-phi-from-the-repository) lists them.
