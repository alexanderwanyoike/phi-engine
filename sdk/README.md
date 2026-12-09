# phi-engine

The TypeScript SDK for games made with [Phi Engine](https://github.com/alexanderwanyoike/phi-engine).

A Phi game is a folder with a `phi.toml` file, scenes in JSON and TypeScript components. The `phi` command runs the game. This package gives the classes and types that the components use.

The package contains only TypeScript source files. Phi bundles the scripts of a game when it runs the game, so the package has no build step.

## Modules

Import each name from its module. The package root `phi-engine` exports nothing.

| Module              | Exports                                                                                                                                                                                                   |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `phi-engine/scene`  | `Component`, `Entity`, `Scene`, `ScenePath`, `PrefabPath`, `PrefabSpawnOptions`, `registerComponents`, `Transform2D`, `Transform3D`, `Sprite2D`, `Mesh3D`, `PointLight`, `SpotLight`, `ShadowMarkerPatch` |
| `phi-engine/math`   | `Vector2`, `Vector3`, `Quaternion`, `Euler`, `Color`                                                                                                                                                      |
| `phi-engine/game`   | `Game`, `GameNames`, `Time`                                                                                                                                                                               |
| `phi-engine/input`  | `Input`, `ActionName`, `AxisName`                                                                                                                                                                         |
| `phi-engine/assets` | `Assets`, `AssetsService`, `AssetPath`, `ImagePath`, `MeshPath`, `ModelPath`, `SoundPath`                                                                                                                 |
| `phi-engine/audio`  | `Audio`, `SoundName`                                                                                                                                                                                      |
| `phi-engine/render` | `Camera`, `Environment`, `PostProcess`                                                                                                                                                                    |
| `phi-engine/ui`     | `Layer`, `Row`, `Column`, `Text`, `Button`, `Toggle`, `Slider`, `Choice`, `Bar`, `Icon`, `Spacer`, `Theme`, `Settings`                                                                                    |

Use the version of the package that is the same as the version of `phi`. The package and `phi` must use the same script protocol. If the protocols are different, `phi` stops the scripts. The error tells you to run `yarn add phi-engine@<phi version>` or to update `phi`, and then to start the game again.

Set `Mesh3D.mesh` to a typed `MeshPath` or set `Mesh3D.shape` to a built-in shape. The unused source is null. Set `alphaMode`, `alphaCutoff` and `doubleSided` to control the material.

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

An entity in a scene uses the component by its name. The `props` set the public fields.

```json
"scripts": [{ "component": "Spinner", "props": { "speed": 3 } }]
```

Read the entity tree with `this.entity.parent`, `this.entity.children` and `this.entity.findChild(name)`.

Use `this.scene.spawnPrefab('prefabs/room.pfb', { parent: this.entity })` to add a prefab tree. The root, its children and components are ready to read at once. Run `phi types` to update the prefab paths that TypeScript accepts.

For a prefab with models, call `Assets.preload(['prefabs/room.pfb'])` first. When `Assets.isReady('prefabs/room.pfb')` is true, the script can spawn it and read all imported nodes in the same phase.

Read a child's world position, rotation and scale with `worldTransform2d` or `worldTransform3d`. These values come from the start of the phase. Roots show the current local values. `setWorldPosition2d(position)` and `setWorldPosition3d(position)` move the entity after the phase.

## Learn more

- [Website](https://alexanderwanyoike.github.io/phi-engine/)
- [Game guide](https://alexanderwanyoike.github.io/phi-engine/guide)
- [SDK reference](https://alexanderwanyoike.github.io/phi-engine/sdk)
- [Repository](https://github.com/alexanderwanyoike/phi-engine)

Point and spot lights can cast shadows on Full and Standard. Set `this.pointLight.shadows` or `this.spotLight.shadows` to true when the entity has that light.
