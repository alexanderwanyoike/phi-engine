---
title: Build your first scene
---

# Build your first scene

This guide uses `examples/still_life`. You will run the scene, change it, and then make your own project.

## Install the tools

You need these tools:

- [Rust](https://www.rust-lang.org/tools/install) to build the engine
- [Bun](https://bun.sh/docs/installation) to bundle the TypeScript files

On Ubuntu or Debian, also install the C compiler and the sound, input and graphics packages:

```bash
sudo apt-get install build-essential libasound2-dev libudev-dev pkg-config mesa-vulkan-drivers
```

CI builds and tests Phi on Ubuntu. We did not test Phi on Windows or macOS.

## Run the example

::: danger Before you open a game window
Do not browse the web while a game window is open. Close programs that you do not trust before you open the window, and keep them closed. The [status page](./status) gives the reason.
:::

Get the repository and start the scene:

```bash
git clone https://github.com/alexanderwanyoike/phi-engine.git
cd phi-engine
cargo run -p phi_cli -- run examples/still_life
```

The first build takes longer than later builds. When the window opens, press A or D to turn the pyramid.

## Set up the project

`phi.toml` names the start scene and script file. It also sets the window size and input controls.

<<< ../examples/still_life/phi.toml

An axis gives a number from -1 to 1. An action is on or off. You choose the names, and your scripts use the same names. The [Neon Survivors project file](https://github.com/alexanderwanyoike/phi-engine/blob/main/examples/neon_survivors/phi.toml) also has actions.

## Edit the scene

The scene file contains the camera, sun, colour settings and entities. An entity can have a transform, a mesh, a light and scripts.

::: details Show the full scene file

<<< ../examples/still_life/scenes/main.scene.json

:::

Find the entity with the name `Sphere`. Change the `albedo` values in its material, then run the scene again. Colour values are linear. They are not the sRGB values that most colour pickers show.

3D meshes can be a `cube`, `sphere`, `plane`, `cylinder` or `pyramid`. A `plane` always shows a blue grid. To make a plain floor, use a flat `cube` as this scene does.

## Write a component

A component adds behaviour to an entity. This component turns its entity when the player uses the `turn` axis:

<<< ../examples/still_life/scripts/Turntable.ts

`onFixedUpdate` runs 60 times for each second of game time. If the game runs slowly, game time can be slower than real time. Use `onFixedUpdate` for movement. `onUpdate` runs one time for each frame. Use it for the camera and visual changes.

The script file must register each component:

<<< ../examples/still_life/scripts/index.ts

The scene connects the component to the `Sculpture` entity by name. Values in `props` replace the public values of the component. The [SDK overview](./sdk) lists the other methods and services.

## Save an image

This command runs 60 frames without a window and saves the last one:

```bash
cargo run -p phi_cli -- run examples/still_life --screenshot still-life.png --frames 60
```

The image uses the window size in `phi.toml`. The width and height cannot be more than 2048 pixels.

::: warning Check the display scale
The limit for a window is also 2048 physical pixels. The display scale changes the number of physical pixels. At 200% scale, a 1280 by 800 window needs 2560 by 1600 physical pixels. Phi can stop if the window is larger than the limit.
:::

## Make a new project

This command makes a 3D project. Remove `--3d` to make a 2D project.

```bash
cargo run -p phi_cli -- new my_game --3d
cargo run -p phi_cli -- run my_game
```

::: warning Keep the repository in the same place
The new project uses the SDK in your copy of the repository. If you move the repository or the project to a different computer, you must change the SDK imports.
:::
