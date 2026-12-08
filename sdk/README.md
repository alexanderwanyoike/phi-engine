# phi-engine

The TypeScript SDK for games made with [Phi Engine](https://github.com/alexanderwanyoike/phi-engine).

A Phi game is a folder with a `phi.toml` file, scenes in JSON and TypeScript components. The `phi` command runs the game. This package gives the classes and types that the components use.

The package contains only TypeScript source files. Phi bundles the scripts of a game when it runs the game, so the package has no build step.

## Modules

Import each name from its module. The package root `phi-engine` exports nothing.

| Module               | Exports                                                                                                                                                                              |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `phi-engine/scene`   | `Component`, `Scene`, `registerComponents`, `Transform2D`, `Transform3D`, `Sprite2D`, `Mesh3D`, `PointLight`, `SpotLight` and the types `Entity`, `EngineData` and `EngineDataClass` |
| `phi-engine/math`    | `Vector2`, `Vector3`, `Quaternion`, `Euler`, `Color`                                                                                                                                 |
| `phi-engine/game`    | `Game`, `Time` and the type `GameNames`                                                                                                                                              |
| `phi-engine/input`   | `Input`, `ActionName`, `AxisName`                                                                                                                                                    |
| `phi-engine/audio`   | `Audio` and the type `SoundName`                                                                                                                                                     |
| `phi-engine/physics` | `Body`, `Collider2D`, `Collider3D`, `CharacterBody2D`, `CharacterBody3D`, `Physics`, `LayerName` and collision shape types                                                           |
| `phi-engine/render`  | `Camera`, `PostProcess`                                                                                                                                                              |
| `phi-engine/ui`      | `Layer`, `Row`, `Column`, `Text`, `Button`, `Toggle`, `Slider`, `Choice`, `Bar`, `Icon`, `Spacer`, `Theme`, `Settings`                                                               |

Use the version of the package that is the same as the version of `phi`. The package and `phi` must use the same script protocol. If the protocols are different, `phi` stops the scripts. The error tells you to run `yarn add phi-engine@<phi version>` or to update `phi`, and then to start the game again.

Use `this.get(CharacterBody3D)` to set the world-space character velocity and call `moveAndSlide()` in a fixed step. The call writes the movement result into the character's local transform under its parent. Read the floor, wall and ceiling results immediately.

Use `Physics.intersectRay(from, direction, maxDistance, { exclude: [entity] })` for a 3D ray. It gives a typed `RayHit` or `null`. The optional `RayOptions` also select layer names and sensors.

A 3D collider without a body joins the nearest ancestor 3D body in its 3D transform chain. Ray hits still give the child collider entity.

Collider shapes and offsets are read-only values. Set a new shape or offset to change it. The setter checks the replacement before it stores it.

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

## Learn more

- [Website](https://alexanderwanyoike.github.io/phi-engine/)
- [Game guide](https://alexanderwanyoike.github.io/phi-engine/guide)
- [SDK reference](https://alexanderwanyoike.github.io/phi-engine/sdk)
- [Repository](https://github.com/alexanderwanyoike/phi-engine)
