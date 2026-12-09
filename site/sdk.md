---
title: TypeScript SDK
---

# TypeScript SDK

The SDK connects your TypeScript code to the engine. Each time we build this website, we make the [full reference](./reference/) from the SDK source.

## Modules

Import each name from its module, for example `import { Component } from 'phi-engine/scene'`. The package root `phi-engine` exports nothing.

| Module                                     | Exports                                                                                                                                                                              |
| ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [`phi-engine/scene`](./reference/scene/)   | `Component`, `Entity`, `Scene`, `ScenePath`, `PrefabPath`, `PrefabSpawnOptions`, `registerComponents`, `Transform2D`, `Transform3D`, `Sprite2D`, `Mesh3D`, `PointLight`, `SpotLight` |
| [`phi-engine/math`](./reference/math/)     | `Vector2`, `Vector3`, `Quaternion`, `Euler`, `Color`                                                                                                                                 |
| [`phi-engine/game`](./reference/game/)     | `Game`, `Time`                                                                                                                                                                       |
| [`phi-engine/input`](./reference/input/)   | `Input`, `ActionName`, `AxisName`                                                                                                                                                    |
| [`phi-engine/assets`](./reference/assets/) | `Assets`, `AssetsService`, `AssetPath`, `ImagePath`, `MeshPath`, `ModelPath`, `SoundPath`                                                                                            |
| [`phi-engine/audio`](./reference/audio/)   | `Audio`, `SoundName`                                                                                                                                                                 |
| [`phi-engine/render`](./reference/render/) | `Camera`, `Environment`, `PostProcess`                                                                                                                                               |
| [`phi-engine/ui`](./reference/ui/)         | `Layer`, `Row`, `Column`, `Text`, `Button`, `Toggle`, `Slider`, `Choice`, `Bar`, `Icon`, `Spacer`, `Theme`, `Settings`                                                               |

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

Use `this.entity` to get the entity. Use `this.scene` to find, add and remove entities. Use `this.ui` to show the interface elements of the component. Phi removes them when the component is destroyed.

## Services

| Service                                                              | Use                                                |
| -------------------------------------------------------------------- | -------------------------------------------------- |
| [`Input`](./reference/input/interfaces/InputService.md)              | Read actions, axes, keys and the mouse position    |
| [`Game`](./reference/game/interfaces/GameService.md)                 | Pause and resume the game                          |
| [`Time`](./reference/game/interfaces/TimeService.md)                 | Read the elapsed time and frame number             |
| [`Camera`](./reference/render/interfaces/CameraService.md)           | Move the 2D or 3D camera                           |
| [`Audio`](./reference/audio/interfaces/AudioService.md)              | Play one of the built-in sounds                    |
| [`Environment`](./reference/render/interfaces/EnvironmentService.md) | Change procedural sky light intensity and rotation |
| [`PostProcess`](./reference/render/interfaces/PostProcessService.md) | Change bloom, saturation and exposure              |

## Scene objects

| Object                                                                                                                  | Use                                                         |
| ----------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| [`Entity`](./reference/scene/classes/Entity.md)                                                                         | Contains transforms, visuals, lights and components         |
| [`Transform2D`](./reference/scene/classes/Transform2D.md) and [`Transform3D`](./reference/scene/classes/Transform3D.md) | Set the position, rotation and scale                        |
| [`Sprite2D`](./reference/scene/classes/Sprite2D.md) and [`Mesh3D`](./reference/scene/classes/Mesh3D.md)                 | Set the shape, typed mesh path and material alpha settings. |
| [`PointLight`](./reference/scene/classes/PointLight.md)                                                                 | Set light colour, strength, radius and shadows              |
| [`SpotLight`](./reference/scene/classes/SpotLight.md)                                                                   | Set light colour, range, cone angles and shadows            |
| [`EntityBlueprint`](./reference/scene/interfaces/EntityBlueprint.md)                                                    | Describe an entity that `scene.spawn()` will make           |

Use `entity.parent` and `entity.children` to read direct links. Use `entity.findChild('gun-pivot')` to find the first descendant with that name. Use `entity.setParent(parent)` to change the link while keeping the world transform. `entity.destroy()` removes the tree. If a parent change is pending or another tool changed the tree, the destruction hooks run in the next phase, when Rust confirms the removed entities.

Read a child's position, rotation and scale with `worldTransform2d` or `worldTransform3d`. These read-only values come from the start of the phase. A root shows its current local values. Use `setWorldPosition2d(position)` or `setWorldPosition3d(position)` to move an entity after the phase.

Use `this.scene.spawnPrefab('prefabs/room.pfb', { parent: this.entity })` to make an instance. Read the root, children and components in the same phase. Run `phi types` to update the prefab paths that TypeScript accepts. The root options are in [`PrefabSpawnOptions`](./reference/scene/interfaces/PrefabSpawnOptions.md).

For a prefab with models, call `Assets.preload(['prefabs/room.pfb'])` first. When `Assets.isReady('prefabs/room.pfb')` is true, the script can spawn it and read all imported nodes in the same phase.

## Interface elements

Make a HUD or a menu from the elements in `phi-engine/ui`. Add a layer with `this.ui.add()`. Phi sends a property to the engine only when its value changes. Lengths are in UI units. A UI unit is one pixel on a 1920 by 1080 screen.

| Element                                                                                 | Use                                                    |
| --------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| [`Layer`](./reference/ui/classes/Layer.md)                                              | The root of a tree, at an anchor of the screen         |
| [`Row`](./reference/ui/classes/Row.md) and [`Column`](./reference/ui/classes/Column.md) | Put elements from left to right, or from top to bottom |
| [`Text`](./reference/ui/classes/Text.md)                                                | Show text in the `body`, `heading` or `title` size     |
| [`Button`](./reference/ui/classes/Button.md)                                            | Do an action when the player presses it                |
| [`Toggle`](./reference/ui/classes/Toggle.md)                                            | Turn a setting on or off, such as subtitles            |
| [`Slider`](./reference/ui/classes/Slider.md)                                            | Set a number in steps, such as a volume                |
| [`Choice`](./reference/ui/classes/Choice.md)                                            | Select one option of a list, such as a text size       |
| [`Bar`](./reference/ui/classes/Bar.md)                                                  | Show a value from 0 to 1, such as health               |
| [`Icon`](./reference/ui/classes/Icon.md)                                                | Show a circle, square, diamond, triangle or check mark |
| [`Spacer`](./reference/ui/classes/Spacer.md)                                            | Add empty space                                        |
| [`Theme`](./reference/ui/interfaces/ThemeValues.md)                                     | Set the default colours and sizes of new elements      |
| [`Settings`](./reference/ui/interfaces/SettingsService.md)                              | Set the text size of the player, from 1 to 2           |
