# phi-engine

The TypeScript SDK for games made with [Phi Engine](https://github.com/alexanderwanyoike/phi-engine).

A Phi game is a folder with a `phi.toml` file, scenes in JSON and TypeScript components. The `phi` command runs the game. This package gives the classes and types that the components use.

The package contains only TypeScript source files. Phi bundles the scripts of a game when it runs the game, so the package has no build step.

## Modules

Import each name from its module. The package root `phi-engine` exports nothing.

| Module                 | Exports                                                                                                                                                                                                                                                                                                                                                                                              |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `phi-engine/scene`     | `Component`, `Scene`, `registerComponents`, `Transform2D`, `Transform3D`, `Sprite2D`, `Mesh3D`, `PointLight`, `SpotLight` and the types `Entity`, `EngineData`, `EngineDataClass`, `PrefabPath`, `PrefabSpawnOptions`, `ScenePath`, `SceneAccessor`, `SceneService`, `EntityBlueprint`, `WorldTransform2D`, `WorldTransform3D` and `ShadowMarkerPatch`                                               |
| `phi-engine/math`      | `Vector2`, `Vector3`, `Quaternion`, `Euler`, `Color` and the type `EulerOrder`                                                                                                                                                                                                                                                                                                                       |
| `phi-engine/game`      | `Game`, `Time` and the type `GameNames`                                                                                                                                                                                                                                                                                                                                                              |
| `phi-engine/input`     | `Input`, `Key`, `Press`, `Cursor` and the types `ActionName`, `AxisName`, `InputDevice`, `KeyName`, `PressQuestion`, `CursorMode`, `CursorState`, `Pulse` and `VibrationStatus`                                                                                                                                                                                                                      |
| `phi-engine/animation` | `Animator` and the types `AnimatorKey`, `ClipName` and `PlayOptions`                                                                                                                                                                                                                                                                                                                                 |
| `phi-engine/assets`    | `Assets`, `AssetsService`, `AssetPath`, `EffectPath`, `ImagePath`, `MeshPath`, `ModelPath`, `SoundPath`, `TexturePath`                                                                                                                                                                                                                                                                               |
| `phi-engine/audio`     | `Audio`, `AudioService`, `PlayingSound`, `SoundOptions`                                                                                                                                                                                                                                                                                                                                              |
| `phi-engine/particles` | `Particles` and the types `EmissionShape`, `EmitterName`, `EmitterPatch`, `LifeValue`, `ParticleBlend`, `ParticleBurst`, `ParticleCurve`, `ParticleDraw`, `ParticleEmitter`, `ParticleFlipbook`, `ParticleGradient`, `ParticleRange`, `ParticlesKey`, `ParticleShape` and `ParticleSpace`                                                                                                            |
| `phi-engine/physics`   | `Body2D`, `Body3D`, `Collider2D`, `Collider3D`, `CharacterBody2D`, `CharacterBody3D`, `Physics`, `Physics2D` and the collision shape and layer types, including `LayerName` and `ColliderLayerOptions`                                                                                                                                                                                               |
| `phi-engine/render`    | `Camera`, `Environment`, `PostProcess`, `PostProcessPatch`, `Tonemap`, `TextureCamera2D`, `TextureCamera3D`, `ViewLayer`, `ClipPlane`, `RenderTextureName`, `ViewLayerName`, `TextureLink`, `MaterialTexture`, `CameraClear`, `Camera2DOptions`, `Camera3DOptions`, `MainCamera2D`, `MainCamera3D`, `ViewLayerSelection`, `TextureCameraOptions`, `TextureCamera2DOptions`, `TextureCamera3DOptions` |
| `phi-engine/save`      | `SaveFile` and the types `SavedFields`, `SaveFileOptions`, `SaveFileService`, `SaveState` and `SaveUpgrades`                                                                                                                                                                                                                                                                                         |
| `phi-engine/settings`  | `Settings`, `Display` and the types `SettingsSaveState`, `SettingsService`, `DisplayService`, `DisplayChange`, `DisplayMode`, `DisplayMonitor`, `DisplayPatch`, `DisplaySize`, `DisplayState`, `DisplaySupport` and `WindowMode`                                                                                                                                                                     |
| `phi-engine/ui`        | `Layer`, `Row`, `Column`, `Text`, `Button`, `Toggle`, `Slider`, `Choice`, `Bar`, `Icon`, `Image`, `Spacer`, `Theme`                                                                                                                                                                                                                                                                                  |

A model root with a skin or clips has an Animator. Use `entity.get(Animator.of(modelPath))` to read it and `play('Walk', { loop: true })` to play a clip. Load the optional `from` file before play. Its bone paths must match.

A scene mesh from a model file has a null `Mesh3D.shape`. Its material can change from a script. Set a built-in shape to replace its geometry.

The service interfaces contain only game API members. The properties of `Time` are read-only. Use `invert_gamepad_axis = true` in an axis of `phi.toml` to reverse its analog stick direction without changing keyboard input. Use `Input.mousePosition()` to read the pointer position in the game window from -1 to 1 on each axis. `Input.mouseDelta()` gives mouse movement in pixels for the current phase. `Input.setCursor(Cursor.Locked)` requests a cursor lock. `Input.cursor()` reads its state. `Input.vibrate({ strength: 0.5, seconds: 0.2 })` plays a gamepad pulse, `Input.stopVibration()` stops all pulses and `Input.vibration` tells if a pulse can play.

Use the version of the package that is the same as the version of `phi`. The package and `phi` must use the same script protocol. If the protocols are different, `phi` stops the scripts. The error tells you to run `yarn add phi-engine@<phi version>` or to update `phi`, and then to start the game again.

Use `this.get(CharacterBody3D)`, or `this.get(CharacterBody2D)` for a 2D character with `Vector2` values, to set the world-space character velocity and call `moveAndSlide()` in a fixed step. The call writes the movement result into the character's local transform under its parent. Read the floor, wall and ceiling results immediately. Set `maxStepHeight`, `minStepWidth`, `floorSnapLength` and `floorMaxAngle` to tune movement. Set `motionMode = 'floating'` for a top-down or flying character with no floor.

Use `Physics.intersectRay(from, direction, maxDistance, { exclude: [entity] })` for a 3D ray. It gives a typed `RayHit` or `null`. The optional `RayOptions` also select layer names and sensors. `Physics2D.intersectRay()` does the same for 2D colliders with `Vector2` values and gives a `RayHit2D`.

Use `Physics.interpolatedPosition(entity)` for the shown position of a moving root 3D body. Call `Physics.resetPhysicsInterpolation(entity)` after a teleport to reset the render poses. It accepts a moving root body, a character below a parent and a dynamic body on an enabled joint. `Physics2D` has the same two calls for a 2D body. `Time.fixedFraction` gives the fraction of a fixed step.

A 3D collider without a body joins the nearest ancestor 3D body in its 3D transform chain. Ray hits still give the child collider entity.

Collider shapes and offsets are read-only values. Set a new shape or offset to change it. The setter checks the replacement before it stores it.

Use `Physics.castShape(shape, from, direction, maxDistance)` to find the first collider of a moving shape. Use `Physics.intersectShape(shape, position)` to find overlapping entities. Both take the ray options. `Physics2D` has the same two calls for 2D shapes. Each service finds only the colliders of its own dimension.

## Install

```bash
yarn add phi-engine
```

## Write a component

A component is a class that extends `Component`. Phi calls its lifecycle methods, such as `onUpdate`. Register each component in `scripts/index.ts`.

```ts
import { Component, registerComponents } from 'phi-engine/scene';

/** Turns its entity at a constant speed. */
export class Spinner extends Component {
  public speed = 1.5;

  override onUpdate(dt: number): void {
    this.transform2d.rotation += this.speed * dt;
  }
}

registerComponents({ Spinner });
```

A component can use `onTriggerEnter(other)` and `onTriggerExit(other)` to react to a sensor, and `onContactEnter(other)` and `onContactExit(other)` to react to a hit. A hit calls them only if one of the two colliders has `contactEvents: true`.

An entity in a scene uses the component by its name. The `props` set public fields of the game component. Phi rejects unknown fields with the scene path, entity, component, prop and a nearby field name if one exists. Phi does not let props set engine members such as `entity`, `scene` or a lifecycle method. Use `#private` fields for values that props must not set at run time.

```json
"scripts": [{ "component": "Spinner", "props": { "speed": 3 } }]
```

Read the entity tree with `this.entity.parent`, `this.entity.children` and `this.entity.findChild(name)`.

In a transform constructor, blueprint or prefab override, use `position` and `scale` vectors or the corresponding scalar fields. Do not mix vector and scalar forms for the same position or scale.

Use `this.scene.spawnPrefab('prefabs/room.pfb', { parent: this.entity })` to add a prefab tree. The root, its children and components are ready to read at once. Run `phi types` to update the prefab paths that TypeScript accepts.

For a prefab with models or images, call `Assets.preload(['prefabs/room.pfb'])` first. When `Assets.isReady('prefabs/room.pfb')` is true, the script can spawn it and read all imported nodes in the same phase. A failed file is not ready until a save fixes it, so check `Assets.state('prefabs/room.pfb')` for `failed` too.

Read a child's world position, rotation and scale with `worldTransform2d` or `worldTransform3d`. These values come from the start of the phase. Roots show the current local values. `setWorldPosition2d(position)` and `setWorldPosition3d(position)` move the entity after the phase.

## Texture views

Use the names in `phi-names.d.ts` for texture targets and view layers.

```ts
import { Camera, TextureCamera2D } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';

export class MapView extends Component {
  override onStart(): void {
    const camera = this.get(TextureCamera2D);
    if (camera) {
      camera.target = 'map';
      camera.layers = ['default', 'minimap'];
    }
    Camera.set2D(0, 0, { layers: ['default'] });
  }
}
```

Read the main camera with `Camera.main2D` or `Camera.main3D`. Set a sprite or material link to an image path or an object such as `{ renderTexture: 'map' }`.

## Learn more

- [Website](https://alexanderwanyoike.github.io/phi-engine/)
- [Game guide](https://alexanderwanyoike.github.io/phi-engine/guide)
- [SDK reference](https://alexanderwanyoike.github.io/phi-engine/sdk)
- [Repository](https://github.com/alexanderwanyoike/phi-engine)

Point and spot lights can cast shadows on Full and Standard. Use `this.get(PointLight)` or `this.get(SpotLight)`. If the entity has the light, set its `shadows` property to true.
