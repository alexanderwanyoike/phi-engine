---
title: TypeScript SDK
---

# TypeScript SDK

The SDK connects your TypeScript code to the engine. Each time we build this website, we make the [full reference](./reference/) from the SDK source.

## Component methods

Extend [`Component`](./reference/classes/Component.md) and add the methods that you need.

| Method              | When it runs                                                        |
| ------------------- | ------------------------------------------------------------------- |
| `onStart()`         | One time, usually before the first update of the component          |
| `onFixedUpdate(dt)` | 60 times for each second of game time, for movement and game rules  |
| `onUpdate(dt)`      | One time for each frame, for the camera and visual changes          |
| `onDestroy()`       | When a script destroys the entity, or after another tool removes it |

::: warning Start order
If `onStart()` adds an entity, the components of that entity can get an update before their own `onStart()`. This can also occur when a script uses `addComponent()` on an existing entity. Before `onStart()` runs, do not use values that only it sets.
:::

Use `this.entity` to get the entity. Use `this.scene` to find, add and remove entities.

## Services

| Service                                                       | Use                                             |
| ------------------------------------------------------------- | ----------------------------------------------- |
| [`Input`](./reference/interfaces/InputService.md)             | Read actions, axes, keys and the mouse position |
| [`Time`](./reference/interfaces/TimeService.md)               | Read the elapsed time and frame number          |
| [`Camera`](./reference/interfaces/CameraService.md)           | Move the 2D or 3D camera                        |
| [`Audio`](./reference/interfaces/AudioService.md)             | Play one of the built-in sounds                 |
| [`Hud`](./reference/interfaces/HudService.md)                 | Show bars on the screen                         |
| [`PostProcess`](./reference/interfaces/PostProcessService.md) | Change bloom, saturation and exposure           |

## Scene objects

| Object                                                                                                      | Use                                                 |
| ----------------------------------------------------------------------------------------------------------- | --------------------------------------------------- |
| [`Entity`](./reference/classes/Entity.md)                                                                   | Contains transforms, visuals, lights and components |
| [`Transform2D`](./reference/classes/Transform2D.md) and [`Transform3D`](./reference/classes/Transform3D.md) | Set the position, rotation and scale                |
| [`Sprite2D`](./reference/classes/Sprite2D.md) and [`Mesh3D`](./reference/classes/Mesh3D.md)                 | Set the shape and material                          |
| [`PointLight`](./reference/classes/PointLight.md)                                                           | Set the light colour, strength and radius           |
| [`EntityBlueprint`](./reference/interfaces/EntityBlueprint.md)                                              | Describe an entity that `scene.spawn()` will make   |
