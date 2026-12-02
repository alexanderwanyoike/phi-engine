---
title: TypeScript SDK
---

# TypeScript SDK

The SDK connects your TypeScript code to the engine. Each time we build this website, we make the [full reference](./reference/) from the SDK source.

## Modules

Import each name from its module, for example `import { Component } from 'phi-engine/scene'`. The package root `phi-engine` exports nothing.

| Module                                     | Exports                                                                                                       |
| ------------------------------------------ | ------------------------------------------------------------------------------------------------------------- |
| [`phi-engine/scene`](./reference/scene/)   | `Component`, `Entity`, `registerComponents`, `Transform2D`, `Transform3D`, `Sprite2D`, `Mesh3D`, `PointLight` |
| [`phi-engine/math`](./reference/math/)     | `Vector2`, `Vector3`, `Color`                                                                                 |
| [`phi-engine/game`](./reference/game/)     | `Game`, `Time`                                                                                                |
| [`phi-engine/input`](./reference/input/)   | `Input`                                                                                                       |
| [`phi-engine/audio`](./reference/audio/)   | `Audio`, `SoundName`                                                                                          |
| [`phi-engine/render`](./reference/render/) | `Camera`, `PostProcess`, `Hud`                                                                                |

Use the version of the package that is the same as the version of `phi`. The package and `phi` must use the same script protocol. If the protocols are different, `phi` stops the scripts. The error tells you to run `yarn add phi-engine@<phi version>` or to update `phi`, and then to start the game again.

## Component methods

Extend [`Component`](./reference/scene/classes/Component.md) and add the methods that you need.

| Method              | When it runs                                                                                                                                 |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `onStart()`         | One time, usually before the first update of the component                                                                                   |
| `onFixedUpdate(dt)` | 60 times for each second of game time, for movement and game rules                                                                           |
| `onUpdate(dt)`      | One time for each frame, for the camera and visual changes. While the game is paused, only on components with `static runsWhenPaused = true` |
| `onDestroy()`       | When a script destroys the entity, or after another tool removes it                                                                          |

::: warning Start order
If `onStart()` adds an entity, the components of that entity can get an update before their own `onStart()`. This can also occur when a script uses `addComponent()` on an existing entity. Before `onStart()` runs, do not use values that only it sets.
:::

Use `this.entity` to get the entity. Use `this.scene` to find, add and remove entities.

## Services

| Service                                                              | Use                                             |
| -------------------------------------------------------------------- | ----------------------------------------------- |
| [`Input`](./reference/input/interfaces/InputService.md)              | Read actions, axes, keys and the mouse position |
| [`Game`](./reference/game/interfaces/GameService.md)                 | Pause and resume the game                       |
| [`Time`](./reference/game/interfaces/TimeService.md)                 | Read the elapsed time and frame number          |
| [`Camera`](./reference/render/interfaces/CameraService.md)           | Move the 2D or 3D camera                        |
| [`Audio`](./reference/audio/interfaces/AudioService.md)              | Play one of the built-in sounds                 |
| [`Hud`](./reference/render/interfaces/HudService.md)                 | Show bars on the screen                         |
| [`PostProcess`](./reference/render/interfaces/PostProcessService.md) | Change bloom, saturation and exposure           |

## Scene objects

| Object                                                                                                                  | Use                                                 |
| ----------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- |
| [`Entity`](./reference/scene/classes/Entity.md)                                                                         | Contains transforms, visuals, lights and components |
| [`Transform2D`](./reference/scene/classes/Transform2D.md) and [`Transform3D`](./reference/scene/classes/Transform3D.md) | Set the position, rotation and scale                |
| [`Sprite2D`](./reference/scene/classes/Sprite2D.md) and [`Mesh3D`](./reference/scene/classes/Mesh3D.md)                 | Set the shape and material                          |
| [`PointLight`](./reference/scene/classes/PointLight.md)                                                                 | Set the light colour, strength and radius           |
| [`EntityBlueprint`](./reference/scene/interfaces/EntityBlueprint.md)                                                    | Describe an entity that `scene.spawn()` will make   |
