---
title: Status
---

# What works, and what does not

Phi is in early development. This page compares the planned engine with the current code.

## Available now

| Area           | What you can use                                                                                                                |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| 2D             | Quads, circles, rings, diamonds and triangles                                                                                   |
| 3D             | Cubes, spheres, planes, cylinders and pyramids                                                                                  |
| Materials      | Colour, metallic, roughness and emissive values                                                                                 |
| Lights         | One sun, sky and ground light, and up to 16 point lights                                                                        |
| Image controls | Bloom, exposure, saturation, vibrance and contrast                                                                              |
| Scripts        | TypeScript components with fixed updates and frame updates                                                                      |
| Input          | Named actions and axes for the keyboard and mouse                                                                               |
| Screen display | Coloured bars                                                                                                                   |
| Output         | A window, or an image without a window                                                                                          |
| Remote control | `phi run --rpc` lets the `phi rpc` command and MCP tools control a game. It is off by default, and each game uses a new secret. |

## Available, but not fully tested

- We did not test gamepad input with a gamepad.
- We did not test sound with speakers or headphones.
- We did not test Phi on Windows or macOS.
- Script reload has only one automatic test. It checks that the scripts receive all the entities again.

## Known limits

- Windows and saved images cannot be more than 2048 physical pixels wide or high. The display scale changes the physical size of a window. Phi can stop if the window is larger than this limit.
- The renderer does not show more than 4,096 3D meshes, 16,384 sprites or 256 rectangles in the screen display. It does not give a warning.
- A component can get an update before `onStart()`. This can occur when another `onStart()` adds its entity, or when a script uses `addComponent()` on an existing entity.
- In `onFixedUpdate()`, `Input.actionJustPressed()` and `Input.actionJustReleased()` can miss a change or report it more than once. Use them in `onUpdate()`.
- A 3D plane always shows a blue grid.
- After the scripts add an entity, they do not see changes that other tools make to its data. When a script changes that entity, it replaces those changes. If a script sets its own old value again and changes nothing else in the entity, the engine does not receive the value. The [scripting notes](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#changes-from-other-tools) give an example.
- If a script step fails, its spawn, destroy, camera, screen display, image and sound commands are lost.
- We measured script speed with Lampwarden, which has 174 entities at the start and about 200 during play. We did not measure larger games.
- The `phi-engine` package is not on npm yet, so a new project must link the SDK from a copy of the repository. The [guide](./guide#make-a-new-project) gives the command.

## Not built

- Textures, model files and animation
- Shadows, normal maps, image-based lighting and 3D anti-aliasing
- Physics
- Text on the screen
- A visual editor
- Browser builds

## In what order we will work

Text and a game interface are next. We also plan to let you play Lampwarden on this website. This needs browser builds, and we will publish the game after it can show text. We will also improve the tools for making a game, and then work on the renderer. We will not work on multiplayer until the core tools are reliable.
