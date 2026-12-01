---
title: Status
---

# What works, and what does not

Phi is in early development. This page compares the planned engine with the current code.

## Security warning

::: danger Before you open a game window
Do not browse the web while a game window is open. Close programs that you do not trust before you open the window, and keep them closed.

Phi tries to open a control port on your computer when a game window starts. Other software on your computer, and possibly a web page, can use this port. It can change the game. It can also replace or empty image files that you can change. `phi run` does not have an option to turn the port off.
:::

## Available now

| Area           | What you can use                                           |
| -------------- | ---------------------------------------------------------- |
| 2D             | Quads, circles, rings, diamonds and triangles              |
| 3D             | Cubes, spheres, planes, cylinders and pyramids             |
| Materials      | Colour, metallic, roughness and emissive values            |
| Lights         | One sun, sky and ground light, and up to 16 point lights   |
| Image controls | Bloom, exposure, saturation, vibrance and contrast         |
| Scripts        | TypeScript components with fixed updates and frame updates |
| Input          | Named actions and axes for the keyboard and mouse          |
| Screen display | Coloured bars                                              |
| Output         | A window, or an image without a window                     |

## Available, but not fully tested

- We did not test gamepad input with a gamepad.
- We did not test sound with speakers or headphones.
- We did not test Phi on Windows or macOS.
- Script reload does not have an automatic test.

## Known limits

- Windows and saved images cannot be more than 2048 physical pixels wide or high. The display scale changes the physical size of a window. Phi can stop if the window is larger than this limit.
- The renderer does not show more than 4,096 3D meshes, 16,384 sprites or 256 rectangles in the screen display. It does not give a warning.
- A component can get an update before `onStart()`. This can occur when another `onStart()` adds its entity, or when a script uses `addComponent()` on an existing entity.
- In `onFixedUpdate()`, `Input.actionJustPressed()` and `Input.actionJustReleased()` can miss a change or report it more than once. Use them in `onUpdate()`.
- A 3D plane always shows a blue grid.
- After the scripts add an entity, they do not see changes that other tools make to its data. If a script then sets its own old value again, the engine does not receive it. The [scripting notes](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#changes-from-other-tools) give an example.
- If a script step fails, its spawn, destroy, camera, screen display, image and sound commands are lost.
- We measured script speed with the 174 entities in Lampwarden, but not with larger games.
- Projects from `phi new` contain a path to your copy of the repository.

## Not built

- Textures, model files and animation
- Shadows, normal maps, image-based lighting and anti-aliasing
- Physics
- Text on the screen
- A visual editor
- Browser builds

## In what order we will work

Text and a game interface are next. We also plan to let you play Lampwarden on this website. This needs browser builds, and we will publish the game after it can show text. We will also improve the tools for making a game, and then work on the renderer. We will not work on multiplayer until the core tools are reliable.

Remote control through RPC and MCP needs a new design. Do not use it yet.
