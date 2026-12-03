---
title: Run and change a game
---

# Run and change a game

This guide uses Lampwarden, the game in `examples/lampwarden`. You will run the game, change it, and then make your own project.

## Install the tools

You need these tools:

- [Rust](https://www.rust-lang.org/tools/install) to build the engine
- [Bun](https://bun.sh/docs/installation) to bundle the TypeScript files
- [Node.js](https://nodejs.org/) and [Yarn 1](https://classic.yarnpkg.com/en/docs/install) to link the `phi-engine` SDK package

On Ubuntu or Debian, also install the C compiler and the sound, input and graphics packages:

```bash
sudo apt-get install build-essential libasound2-dev libudev-dev pkg-config mesa-vulkan-drivers
```

CI builds and tests Phi on Ubuntu. We did not test Phi on Windows or macOS.

## Run the example

Get the repository, link the SDK package, and start the game:

```bash
git clone https://github.com/alexanderwanyoike/phi-engine.git
cd phi-engine
yarn install
cargo run -p phi_cli -- run examples/lampwarden
```

The first build takes longer than later builds. When the window opens, use these controls:

| Control                                          | What it does                                          |
| ------------------------------------------------ | ----------------------------------------------------- |
| WASD or arrow keys                               | Move                                                  |
| Hold Shift                                       | Sprint. This uses more oil.                           |
| Hold Space near a lamp                           | Light the lamp. This also uses oil.                   |
| Release Space, then press it again after the end | Start the night again, or start a new game if you won |

Light all five lamps at the same time to bring the dawn. Go back to the fire to fill your lantern. The HUD in the top-left corner shows the night, your oil and the lamps that burn. A message in the center of the screen tells you when the night ends. Press Escape to pause the game, and press it again to continue.

## Set up the project

`phi.toml` names the start scene and script file. It also sets the window size and input controls.

<<< ../examples/lampwarden/phi.toml

An axis gives a number from -1 to 1. An action is on or off. You choose the names, and your scripts use the same names.

## Edit the scene

The scene file contains the camera, sun, colour settings and entities. An entity can have a transform, a mesh, a light and scripts.

Open `examples/lampwarden/scenes/main.scene.json` and find the entity with the name `Hearth`. This is the flame of the fire. Give its component a new value:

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

3D meshes can be a `cube`, `sphere`, `plane`, `cylinder` or `pyramid`. A `plane` always shows a blue grid. To make a plain floor, use a flat `cube` as this scene does.

## Write a component

A component adds behaviour to an entity. This is the component for the fire. It fills the lantern when the warden is near, and it makes the light flicker:

<<< ../examples/lampwarden/scripts/Hearth.ts

`onFixedUpdate` runs 60 times for each second of game time. If the game runs slowly, game time can be slower than real time. Use `onFixedUpdate` for movement and game rules. `onUpdate` runs one time for each frame. Use it for the camera and visual changes.

The script file must register each component:

<<< ../examples/lampwarden/scripts/index.ts

The scene connects the `Hearth` component to the `Hearth` entity. Values in `props` replace the public values of the component. Thus, `refillPerSecond` in the scene replaces the value in `Hearth.ts`. The [SDK overview](./sdk) lists the other methods and services.

## Save an image

This command runs 60 frames without a window and saves the last one:

```bash
cargo run -p phi_cli -- run examples/lampwarden --screenshot lampwarden.png --frames 60
```

The image uses the window size in `phi.toml`. Add `--size 1920x1080` to save the image at a different size.

::: warning Check the display scale
The limit for a window is also 2048 physical pixels. The display scale changes the number of physical pixels. At 200% scale, a 1280 by 800 window needs 2560 by 1600 physical pixels. Phi can stop if the window is larger than the limit.
:::

## Make a new project

Install the `phi` command from your copy of the repository. Do this again after you update the repository.

```bash
cargo install --locked --path crates/phi_cli
```

Go to the folder where you keep your games. See the templates, then make a project from one of them. The default template is `2d`.

```bash
phi new --list
phi new my-game --template 3d
```

The new project is a normal project with its own lint, format and type checks. It does not depend on the place of the repository.

::: warning The SDK package is not on npm yet
The project asks for the `phi-engine` package. Until that package is on npm, link the SDK from your copy of the repository, then run the game:

```bash
cd my-game
yarn add phi-engine@file:/path/to/phi-engine/sdk
phi run .
```

Change `/path/to/phi-engine` to the place of your copy.
:::
