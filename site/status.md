---
title: Status
---

# What works, and what does not

Phi is in early development. This page compares the planned engine with the current code.

## Available now

| Area             | What you can use                                                                                                                                                                                                                            |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 2D               | Sprites with images, image regions, smooth or pixelated filters, and quads, circles, rings, diamonds and triangles                                                                                                                          |
| 3D               | Cubes, spheres, planes, cylinders and pyramids, and meshes from glTF and GLB files                                                                                                                                                          |
| Materials        | Colour, metallic, roughness and emissive values, and maps for colour, metal and roughness, occlusion, normals and emission. Alpha modes, unlit and double-sided faces. Material files with game shader hooks and passes, and sky materials  |
| Lights           | One sun, an ambient sky and ground light, an image-based sky light, and up to 256 point and spot lights in each frame. Shadows from the sun and from some point and spot lights. A light can select the view layers that cast its shadows   |
| Image controls   | Bloom, exposure, three tonemaps, saturation, vibrance, contrast, vignette, fog and screen materials                                                                                                                                         |
| Views            | Render textures, 2D and 3D texture cameras, and view layers                                                                                                                                                                                 |
| Render levels    | Full, Standard and Basic. Phi uses the next level when a level cannot start, down to a software renderer on the desktop and a 2D canvas in a browser                                                                                        |
| Animation        | glTF clips, crossfades, layers on a set of bones, markers that call a script, skinned meshes and bone attachments                                                                                                                           |
| Particles        | Effect files for 2D and 3D, with bursts, flipbooks, streaks and ribbons. Scripts can start, stop and change an effect                                                                                                                       |
| Physics          | 2D and 3D bodies, colliders, character bodies, joints, ray casts, shape queries, trigger and contact events and collision layers. A debug view draws the colliders, the joints and the cloth                                                |
| Ragdolls         | Hit boxes on the bones of a 3D model, limp and powered ragdolls, a start from one bone and a blend back to the clip. `phi rig make` writes the first rig                                                                                    |
| Cloth            | Tails, scarves, capes and flags on a grid of bones of a 3D model. They touch the hit boxes, other bodies and each other, and they go with the character in a teleport. Scripts and agents can turn a piece off and on, tune it and reset it |
| Characters       | A 2D or 3D character body walks on floors and slopes, goes up steps of up to 0.3 units by default, and moves with a moving platform. A floating 2D character moves in all directions, for a game from above                                 |
| Scripts          | TypeScript components with start, fixed update, frame update, trigger, contact and destroy hooks, entity trees and prefabs. Scripts reload on the desktop when you save                                                                     |
| Input            | Named actions and axes for the keyboard, mouse and gamepad, a cursor lock, and gamepad vibration with a strength for the player                                                                                                             |
| Sound            | WAV and Ogg Vorbis files, loops, audio buses, a volume for each sound and bus, a master volume, and fades                                                                                                                                   |
| Game interface   | Text, buttons, toggles, sliders, choices, bars, images and icons, with rows, columns, layers and focus movement. Project fonts, text outlines and glow                                                                                      |
| Player settings  | `Settings.save()` keeps the text size, the vibration strength, the volumes, the display and the graphics for the next start. `Settings.reset()` gives the values of the game again. Save files keep the progress of a game                  |
| Display settings | On the desktop, the window mode, the window size, the resolution, the monitor, vsync and a frame limit. In a browser, fullscreen. F3 shows the frame statistics                                                                             |
| Browser games    | `phi build --web` makes a browser game. You can play Lampwarden on the [home page](./)                                                                                                                                                      |
| Projects         | `phi new` makes a project from the `2d` or `3d` template. The `phi-engine` SDK package is on npm                                                                                                                                            |
| Remote control   | `phi run --rpc` lets the `phi rpc` command and MCP tools control a game. It is off by default, and each game uses a new secret                                                                                                              |

## Available, but not fully tested

- We did not test Phi on Windows or macOS hardware. We plan to test it.
- We did not test gamepad input with a gamepad. CI tests gamepad vibration with simulated gamepads, and nobody felt a pulse on a real gamepad yet.
- We listened to Lampwarden on a Linux desktop, and the sound worked. We did not listen to a game in a browser.

## Known limits

- The `phi` program is for Linux and macOS on x86_64 and ARM, and for Windows on x86_64. The [guide](./guide#install-phi) gives the install command.
- Full and Standard do not show more than 4,096 3D meshes or 16,384 sprites in one view. They do not give a warning.
- A mesh uses only the first 16 point and spot lights that reach it. It does not give a warning.
- The Basic level uses the colour and emissive values of a mesh material. It ignores its maps, its metallic and roughness values and its material file, and draws blended meshes as opaque. It draws the gradient sky in place of a sky material. It has no shadows, texture cameras, screen materials or image-based sky light.
- A material map of a glTF file must use the first UV set of the mesh. Phi ignores a map that uses a different UV set, and gives a warning.
- A player can select a screen resolution only for exclusive fullscreen on X11, Windows and macOS. Nobody has tested this on Windows and macOS.
- Scripts see the changes that other tools make to transforms, sprites, meshes, lights, texture cameras, view layers, bodies, colliders, character bodies and particles. The [scripting notes](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#changes-from-other-tools) give the rules.
- If a script step fails, Phi keeps the changes that the step made to the settings, the volumes, the display and the save files. On the desktop, the next step sends its spawn, parent, move, destroy, entity value and interface changes again. All other commands from that step are lost, such as scene changes, impulses, sounds, particle commands and animation commands. In a browser, there is no next step, because a script error stops the game.
- Cloth is only for 3D models, because the 2D physics has no cloth. Rays, shape queries and character moves go through cloth, and cloth gives no trigger or contact event.
- We measured script speed only with Lampwarden. Its courtyard has about 180 entities at the start and about 200 during play. We did not measure larger games.

## Not built

- Multiplayer. The network code exists, but a game project cannot use it yet
- A visual editor

## In what order we will work

We work on a stable engine first, and we correct bugs at the same time. After that, we will work on the editor, more tools for agents and multiplayer.
