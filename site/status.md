---
title: Status
---

# What works, and what does not

Phi is in early development. This page compares the planned engine with the current code.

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

- Gamepad input has not been tested with a gamepad.
- Sound has not been tested with speakers or headphones.
- Phi has not been tested on Windows or macOS.
- Script reload has no automatic test.

## Known limits

- The window and saved images cannot be more than 2048 pixels wide or high.
- A 3D plane always shows a blue grid.
- The engine sends all entities to the scripts as JSON in each update. We have not measured the cost in large scenes.
- Projects from `phi new` contain a path to your copy of the repository.

## Not built

- Textures, model files and animation
- Shadows, normal maps, image-based lighting and anti-aliasing
- Physics
- Text on the screen
- A visual editor
- Browser builds that we have tested

## In what order we will work

We will improve the tools for making a game first. Then we will work on the renderer. Work on multiplayer has stopped until the core tools are reliable.

Remote control through RPC and MCP needs a new design. Do not use it yet.
