---
title: Status
---

# What works, and what does not

Phi is in early development. This page compares the planned engine with the current code.

## Available now

| Area             | What you can use                                                                                                                                                                |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 2D               | Sprites with images, image regions, smooth or pixelated filters, and quads, circles, rings, diamonds and triangles                                                              |
| 3D               | Cubes, spheres, planes, cylinders and pyramids, and meshes from glTF and GLB files                                                                                              |
| Materials        | Colour, metallic, roughness, emissive values, colour and emissive textures, alpha modes and double-sided faces. Material files with game shader hooks and passes                |
| Lights           | One sun, an ambient sky and ground light, an image-based sky light, and up to 256 point and spot lights in each frame. Shadows from the sun and from some point and spot lights |
| Image controls   | Bloom, exposure, three tonemaps, saturation, vibrance, contrast, vignette, fog and screen materials                                                                             |
| Views            | Render textures, 2D and 3D texture cameras, and view layers                                                                                                                     |
| Render levels    | Full, Standard and Basic. Phi uses the next level when a level cannot start, down to a software renderer on the desktop and a 2D canvas in a browser                            |
| Animation        | glTF clips, crossfades, layers on a set of bones, skinned meshes and bone attachments                                                                                           |
| Physics          | 3D bodies, colliders, character bodies, ray casts, shape queries, triggers and collision layers                                                                                 |
| Scripts          | TypeScript components with start, fixed update, frame update, trigger and destroy hooks, entity trees and prefabs. Scripts reload on the desktop when you save                  |
| Input            | Named actions and axes for the keyboard, mouse and gamepad                                                                                                                      |
| Sound            | WAV and Ogg Vorbis files                                                                                                                                                        |
| Game interface   | Text, buttons, toggles, sliders, choices, bars, images and icons, with rows, columns, layers and focus movement                                                                 |
| Display settings | On the desktop, vsync, a frame limit and the window mode. F3 shows the frame statistics                                                                                         |
| Browser games    | `phi build --web` makes a browser game. You can play Lampwarden on the [home page](./)                                                                                          |
| Projects         | `phi new` makes a project from the `2d` or `3d` template. The `phi-engine` SDK package is on npm                                                                                |
| Remote control   | `phi run --rpc` lets the `phi rpc` command and MCP tools control a game. It is off by default, and each game uses a new secret                                                  |

## Available, but not fully tested

- We did not test Phi on Windows or macOS hardware. We plan to test it.
- We did not test gamepad input with a gamepad.
- We did not test sound with speakers or headphones.

## Known limits

- There is no `phi` program to download yet. Install it from a copy of the repository with Rust. The [guide](./guide#make-a-new-project) gives the command.
- 2D physics is not built. A scene can have 2D colliders, but they do not move or touch.
- The renderer does not show more than 4,096 3D meshes or 16,384 sprites in one view. It does not give a warning.
- A mesh uses only the first 16 point and spot lights that reach it. It does not give a warning.
- The Basic level draws material values without textures, ignores material files, and draws blended meshes as opaque. It has no shadows, texture cameras, screen materials or image-based sky light.
- Materials do not have normal maps or metallic and roughness maps.
- A font file in `phi.toml` works on the desktop, but a browser game with a font file does not start.
- There is no setting for the screen resolution. Fullscreen uses the current mode of the display.
- Scripts see the changes that other tools make to transforms, sprites, meshes, lights, texture cameras and view layers. For bodies, colliders and character bodies, the script copy keeps its own values until a script changes them. The [scripting notes](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#changes-from-other-tools) give the rules.
- If a script step fails, Phi sends again only its spawn, parent, move, destroy, entity value and interface changes. All other commands from that step are lost, such as scene changes, impulses, sounds and animation commands.
- We measured script speed with Lampwarden, which has 174 entities at the start and about 200 during play. We did not measure larger games.

## Not built

- Particles
- Multiplayer. The network code exists, but a game project cannot use it yet
- A visual editor

## In what order we will work

We work on a stable engine first. The order is:

1. Fix the known bugs and correct the documentation.
2. Add particles, sky materials, animation events, project fonts and sound buses.
3. Add saved player settings, gamepad vibration and 2D physics.
4. Add ragdolls, then cloth.

After that, we will work on the editor, more tools for agents and multiplayer.
