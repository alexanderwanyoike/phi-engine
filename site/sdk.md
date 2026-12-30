---
title: TypeScript SDK
---

# TypeScript SDK

The SDK connects your TypeScript code to the engine. Each time we build this website, we make the [full reference](./reference/) from the SDK source.

## Modules

Import each name from its module, for example `import { Component } from 'phi-engine/scene'`. The package root `phi-engine` exports nothing.

| Module                                           | Exports                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| ------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`phi-engine/scene`](./reference/scene/)         | `Component`, `Scene`, `registerComponents`, `Transform2D`, `Transform3D`, `Sprite2D`, `Mesh3D`, `PointLight`, `SpotLight` and the types `Entity`, `EngineData`, `EngineDataClass`, `PrefabPath`, `PrefabSpawnOptions`, `ScenePath`, `SceneAccessor`, `SceneService`, `EntityBlueprint`, `WorldTransform2D`, `WorldTransform3D` and `ShadowMarkerPatch`                                                                                                                                          |
| [`phi-engine/math`](./reference/math/)           | `Vector2`, `Vector3`, `Quaternion`, `Euler`, `Color` and the type `EulerOrder`                                                                                                                                                                                                                                                                                                                                                                                                                  |
| [`phi-engine/game`](./reference/game/)           | `Game`, `Time` and the type `GameNames`                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| [`phi-engine/input`](./reference/input/)         | `Input`, `Key`, `Press`, `Cursor` and the types `ActionName`, `AxisName`, `KeyName`, `PressQuestion`, `CursorMode` and `CursorState`                                                                                                                                                                                                                                                                                                                                                            |
| [`phi-engine/animation`](./reference/animation/) | `Animator` and the types `AnimatorKey`, `AnimatorLayer`, `BoneName`, `ClipName`, `LayerOptions`, `MarkerClip`, `MarkerEvent`, `MarkerName` and `PlayOptions`                                                                                                                                                                                                                                                                                                                                    |
| [`phi-engine/assets`](./reference/assets/)       | `Assets`, `AssetsService`, `AssetPath`, `CubeMapPath`, `EffectPath`, `ImagePath`, `MaterialPath`, `MeshPath`, `ModelPath`, `SkyMaterialPath`, `SoundPath`, `TexturePath`                                                                                                                                                                                                                                                                                                                        |
| [`phi-engine/audio`](./reference/audio/)         | `Audio` and the types `AudioService`, `AudioBus`, `AudioBusName`, `PlayingSound`, `SoundOptions`, `FadeOptions` and `StopOptions`                                                                                                                                                                                                                                                                                                                                                               |
| [`phi-engine/particles`](./reference/particles/) | `Particles` and the types `EmissionShape`, `EmitterName`, `EmitterPatch`, `LifeValue`, `ParticleBlend`, `ParticleBurst`, `ParticleCurve`, `ParticleDraw`, `ParticleEmitter`, `ParticleFlipbook`, `ParticleGradient`, `ParticleRange`, `ParticlesKey`, `ParticleShape` and `ParticleSpace`                                                                                                                                                                                                       |
| [`phi-engine/physics`](./reference/physics/)     | `Body2D`, `Body3D`, `Collider2D`, `Collider3D`, `CharacterBody2D`, `CharacterBody3D`, `Joint2D`, `Joint3D`, `Physics`, `Physics2D` and the collision shape and layer types, including `LayerName` and `ColliderLayerOptions`                                                                                                                                                                                                                                                                    |
| [`phi-engine/render`](./reference/render/)       | `Camera`, `Environment`, `EnvironmentPatch`, `SkyMaterial`, `SkyLightFile`, `MaterialParams`, `MaterialParamValue`, `PostProcess`, `PostProcessPatch`, `Tonemap`, `RenderTextureName`, `ViewLayerName`, `TextureLink`, `TextureCamera2D`, `TextureCamera3D`, `ViewLayer`, `ClipPlane`, `MaterialTexture`, `CameraClear`, `Camera2DOptions`, `Camera3DOptions`, `MainCamera2D`, `MainCamera3D`, `ViewLayerSelection`, `TextureCameraOptions`, `TextureCamera2DOptions`, `TextureCamera3DOptions` |
| [`phi-engine/save`](./reference/save/)           | `SaveFile` and the types `SavedFields`, `SaveFileOptions`, `SaveFileService`, `SaveState` and `SaveUpgrades`                                                                                                                                                                                                                                                                                                                                                                                    |
| [`phi-engine/settings`](./reference/settings/)   | `Settings`, `Display` and the types `SettingsSaveState`, `SettingsService`, `DisplayService`, `DisplayChange`, `DisplayMode`, `DisplayMonitor`, `DisplayPatch`, `DisplaySize`, `DisplayState`, `DisplaySupport` and `WindowMode`                                                                                                                                                                                                                                                                |
| [`phi-engine/ui`](./reference/ui/)               | `Layer`, `Row`, `Column`, `Text`, `Button`, `Toggle`, `Slider`, `Choice`, `Bar`, `Icon`, `Image`, `Spacer`, `Theme`                                                                                                                                                                                                                                                                                                                                                                             |

Use the version of the package that is the same as the version of `phi`. The package and `phi` must use the same script protocol. If the protocols are different, `phi` stops the scripts. The error tells you to run `yarn add phi-engine@<phi version>` or to update `phi`, and then to start the game again.

## Component methods

Extend [`Component`](./reference/scene/classes/Component.md) and add the methods that you need.

| Method                                          | When it runs                                                                                                                                                                                               |
| ----------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `onStart()`                                     | One time, before the first fixed or frame update of the component                                                                                                                                          |
| `onFixedUpdate(dt)`                             | 60 times for each second of game time, for movement and game rules                                                                                                                                         |
| `onTriggerEnter(other)`, `onTriggerExit(other)` | After a fixed step when this entity enters or leaves a sensor, or detects another collider                                                                                                                 |
| `onContactEnter(other)`, `onContactExit(other)` | After a fixed step when this entity touches or leaves another solid collider, if one of the two has `contactEvents: true` and one is dynamic                                                               |
| `Animator.onMarker(name, callback)`             | Not a method to add. Call it in a hook. The callback runs after the animation of each fixed step that passes the marker. The calling component owns it, and it is removed when that component is destroyed |
| `onUpdate(dt)`                                  | One time for each frame, for the camera and visual changes. While the game is paused, only on components with `static runsWhenPaused = true`                                                               |
| `onDestroy()`                                   | When a script destroys the entity, or after another tool removes it                                                                                                                                        |

A component added after the start pass begins waits for the next fixed or frame update phase. Its `onStart()` runs before its first update, regardless of the order of entities.

Use `this.entity` to get the entity, and `this.entity.destroy()` to remove it. Use `this.scene` to find and add entities. Use `this.ui` to show the interface elements of the component. Phi removes them when the component is destroyed.

## Services

| Service                                                              | Use                                                                                                                                                                                                                                               |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Input`](./reference/input/interfaces/InputService.md)              | Ask questions about actions and keys with `Press`, as in [Let TypeScript check your names](./guide/typed-names). Read axes and mouse input. Request and read the cursor with `Input.setCursor()` and `Input.cursor()`.                            |
| [`Game`](./reference/game/interfaces/GameService.md)                 | Pause and resume the game                                                                                                                                                                                                                         |
| [`Time`](./reference/game/interfaces/TimeService.md)                 | Read the elapsed time and frame number (read-only)                                                                                                                                                                                                |
| [`Camera`](./reference/render/interfaces/CameraService.md)           | Read and move the main cameras. Set view layers.                                                                                                                                                                                                  |
| [`Audio`](./reference/audio/interfaces/AudioService.md)              | Play a WAV or Ogg sound file on a bus. Fade a sound. Set the bus volumes from the settings of the player.                                                                                                                                         |
| [`SaveFile`](./reference/save/interfaces/SaveFile.md)                | Save and load the data of the player, such as progress and profiles.                                                                                                                                                                              |
| [`Environment`](./reference/render/interfaces/EnvironmentService.md) | Set the sky (`'gradient'` or a sky material and its params), the sky light file and the sky light intensity and rotation with an `EnvironmentPatch`. `SkyMaterialPath` takes only sky materials, and `CubeMapPath` takes only `.ktx2` cube files. |
| [`PostProcess`](./reference/render/interfaces/PostProcessService.md) | Change bloom, saturation, exposure, tone map and vignette                                                                                                                                                                                         |

## Scene objects

Use `entity.get(Mesh3D)` or `this.get(Mesh3D)` in a script component to get the mesh. Both calls give `null` if the entity has no mesh. Read transforms directly with `transform2d` and `transform3d`. Use `getComponent()` for script components.

| Object                                                                                                                                 | Use                                                 |
| -------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- |
| [`Entity`](./reference/scene/interfaces/Entity.md)                                                                                     | Contains transforms, visuals, lights and components |
| [`Transform2D`](./reference/scene/classes/Transform2D.md) and [`Transform3D`](./reference/scene/classes/Transform3D.md)                | Set the position, rotation and scale                |
| [`Sprite2D`](./reference/scene/classes/Sprite2D.md) and [`Mesh3D`](./reference/scene/classes/Mesh3D.md)                                | Set the shape, the material, its maps and unlit     |
| [`TextureCamera2D`](./reference/render/classes/TextureCamera2D.md), [`TextureCamera3D`](./reference/render/classes/TextureCamera3D.md) | Draw a view into a named render texture             |
| [`ViewLayer`](./reference/render/classes/ViewLayer.md)                                                                                 | Set the view layer of an entity                     |
| [`PointLight`](./reference/scene/classes/PointLight.md)                                                                                | Set light colour, strength, radius and shadows      |
| [`SpotLight`](./reference/scene/classes/SpotLight.md)                                                                                  | Set light colour, range, cone angles and shadows    |
| [`EntityBlueprint`](./reference/scene/interfaces/EntityBlueprint.md)                                                                   | Describe an entity that `scene.spawn()` will make   |

In a transform constructor, blueprint or prefab override, use `position` and `scale` vectors or the corresponding scalar fields. Do not mix vector and scalar forms for the same position or scale.

Use `entity.parent` and `entity.children` to read direct links. Use `entity.findChild('gun-pivot')` to find the first descendant with that name. Use `entity.setParent(parent)` to change the link while keeping the world transform. `entity.destroy()` removes the tree. If a parent change is pending or another tool changed the tree, the destruction hooks run in the next phase, when Rust confirms the removed entities.

Set `entity.visible = false` to take the entity and all the entities below it out of the picture. `entity.isVisibleInTree` is `false` when the entity or an entity above it is hidden. `visible` of `Sprite2D` and `Mesh3D` hides only that shape.

Read a child's position, rotation and scale with `worldTransform2d` or `worldTransform3d`. These read-only values come from the start of the phase. A root shows its current local values. Use `setWorldPosition2d(position)` or `setWorldPosition3d(position)` to move an entity after the phase.

Use `this.scene.spawnPrefab('prefabs/room.pfb', { parent: this.entity })` to make an instance. Read the root, children and components in the same phase. Run `phi types` to update the prefab paths that TypeScript accepts. The root options are in [`PrefabSpawnOptions`](./reference/scene/interfaces/PrefabSpawnOptions.md).

## Physics

Use `this.get(Body3D)` and `this.get(Collider3D)` to read physics data in a component. Use `Body2D` and `Collider2D` for a 2D entity. Read the latest body pose with `this.transform3d` or `this.transform2d`, and the velocities with `linearVelocity` and `angularVelocity` of the body. `Physics.applyImpulse(entity, impulse)` applies an impulse to a dynamic 3D body on the next fixed step, and `Physics2D.applyImpulse(entity, impulse)` does this for a 2D body. A third value, such as `hit.point`, gives the point where the impulse acts. A point away from the centre of mass also turns the body. See the [physics reference](./reference/physics/). The guide [Add 2D physics](./guide/2d-physics) makes a small 2D game with these calls.

For a player with a character body and a collider, call `moveAndSlide()` during the fixed step. Velocity is in world space. Movement changes the local transform under the parent.

```typescript
import { CharacterBody3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

class Player extends Component {
  override onFixedUpdate(dt: number): void {
    const body = this.get(CharacterBody3D);
    if (!body) return;
    if (!body.isOnFloor()) body.velocity.y -= 9.81 * dt;
    body.velocity.z = -3;
    body.moveAndSlide();
  }
}
```

The call updates the position and velocity. The floor, wall, ceiling and slide collision results are available on the next line.

Set the limits before a move.

```typescript
body.maxStepHeight = 0.3;
body.minStepWidth = 0.1;
body.floorSnapLength = 0.1;
body.floorMaxAngle = Math.PI / 4;
```

Distances use engine units. Set the step height or snap length to zero to disable that behaviour. Ground snap does not apply during a jump.

Use `Physics.intersectRay()` to find the first 3D collider along a ray.

```typescript
import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

class GroundProbe extends Component {
  override onFixedUpdate(): void {
    const hit = Physics.intersectRay(this.transform3d.position, new Vector3(0, -1, 0), 2, {
      exclude: [this.entity],
    });
    if (hit) this.transform3d.y = hit.point.y + 1;
  }
}
```

A ray gives a hit or `null`. Use the optional mask, exclusion list and sensor flag to select colliders. `Physics2D.intersectRay()` does the same for 2D colliders with `Vector2` values. Each service finds only the colliders of its own dimension.

Use `Physics.interpolatedPosition(entity)` to follow the shown position instead of the physics position. This keeps a camera smooth when the display runs faster than the fixed physics steps. Call `Physics.resetPhysicsInterpolation(entity)` after a teleport. It accepts a moving root body, a character below a parent and a dynamic body on an enabled joint. `Physics2D` has the same two calls for a 2D body. `interpolatedPosition` gives the current position if interpolation is off.

A 3D collider without a body joins the nearest ancestor 3D body in its 3D transform chain. A ray hit still gives the child collider entity.

Collider shapes and offsets are read-only. Set a new value to change the shape or offset. The setter checks the new value at once.

Use a shape cast to stop a camera arm before a wall.

```typescript
import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

class CameraArm extends Component {
  override onUpdate(): void {
    const hit = Physics.castShape(
      { kind: 'sphere', radius: 0.2 },
      this.transform3d.position,
      new Vector3(0, 0, 1),
      5,
      { exclude: [this.entity] },
    );
    this.log(String(hit?.distance ?? 5));
  }
}
```

`Physics.intersectShape()` returns the entities that overlap a shape. Both calls accept the same options as a ray. `Physics2D` has the same two calls for 2D shapes.

## Interface elements

Make a HUD or a menu from the elements in `phi-engine/ui`. Add a layer with `this.ui.add()`. Phi sends a property to the engine only when its value changes. Lengths are in UI units. A UI unit is one pixel on a 1920 by 1080 screen.

| Element                                                                                 | Use                                                      |
| --------------------------------------------------------------------------------------- | -------------------------------------------------------- |
| [`Layer`](./reference/ui/classes/Layer.md)                                              | The root of a tree, at an anchor of the screen           |
| [`Row`](./reference/ui/classes/Row.md) and [`Column`](./reference/ui/classes/Column.md) | Put elements from left to right, or from top to bottom   |
| [`Text`](./reference/ui/classes/Text.md)                                                | Show text in a size token or a letter height, and a font |
| [`Button`](./reference/ui/classes/Button.md)                                            | Do an action when the player presses it                  |
| [`Toggle`](./reference/ui/classes/Toggle.md)                                            | Turn a setting on or off, such as subtitles              |
| [`Slider`](./reference/ui/classes/Slider.md)                                            | Set a number in steps, such as a volume                  |
| [`Choice`](./reference/ui/classes/Choice.md)                                            | Select one option of a list, such as a text size         |
| [`Bar`](./reference/ui/classes/Bar.md)                                                  | Show a value from 0 to 1, such as health                 |
| [`Icon`](./reference/ui/classes/Icon.md)                                                | Show a circle, square, diamond, triangle or check mark   |
| [`Image`](./reference/ui/classes/Image.md)                                              | Show an image file or a render texture                   |
| [`Spacer`](./reference/ui/classes/Spacer.md)                                            | Add empty space                                          |
| [`Theme`](./reference/ui/interfaces/ThemeValues.md)                                     | Set the default colours and sizes of new elements        |
| [`Settings`](./reference/settings/interfaces/SettingsService.md)                        | Set the text size of the player, save and reset settings |
| [`Display`](./reference/settings/interfaces/DisplayService.md)                          | Change the window, vsync and the frame limit             |

A text uses the engine font or a font file of `[ui] fonts` in `phi.toml`. Its `font` is a `FontPath` from `phi-names.d.ts`, or `null` for the engine font, so a misspelt font path is a TypeScript error. `Theme.font` gives the font of new texts, button labels and controls, and the `font` option of a control sets the font of its label. The `size` of a text is `body`, `heading`, `title` or a letter height from 18 to 160 UI units, such as `64`:

```ts
Theme.font = 'fonts/Exo2-Regular.ttf';
const title = new Text('GAME OVER', { font: 'fonts/Bangers-Regular.ttf', size: 64 });
```

A size outside 18 to 160 gives a `RangeError` at the script line. A font path that `phi.toml` does not list gives a script error with the nearest path.

The `outline` of a text is a stroke under its letters, with a width above 0 and up to 16 UI units, or `null` for none. The getter gives a frozen copy. The contrast report checks a text with an outline against its outline colour, drawn with its alpha over the background of the text:

```ts
const clock = new Text('02:41', { size: 64, outline: { width: 4, color: INK } });
clock.outline = { width: 6, color: new Color(1, 0.18, 0.28) };
```

A layer with `bloom: true` draws into the scene before bloom, so its bright pixels glow. The `emissive` of a text in that layer multiplies its colour, so a value above 1 glows more and a value below 1 is darker. Basic has no bloom and draws the layer as a normal layer:

```ts
const title = new Text('GAME OVER', { size: 'title', emissive: 4 });
this.ui.add(new Layer({ anchor: 'center', bloom: true }, [title]));
```
