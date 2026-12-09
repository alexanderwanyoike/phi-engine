# ADR 0012: The entity tree, world transforms and prefabs

- **Status**: Accepted
- **Date**: 2026-12-06

## Context

The Scene hierarchy and prefabs feature lets an entity have a parent and children in 2D and 3D. It gives each entity a world transform, puts trees of entities in scene files, and adds prefab files that scene files, scripts, RPC, MCP and the CLI can place.

Today each entity is a root. Scripts get 3D rotations as Euler angles, and `bridge.rs` converts them to and from quaternions in each step. Scripts read engine data through one shortcut for each type (`sprite2d`, `mesh3d`, `pointLight`). Scene files end in `.scene.json`.

The owner approved the PRD recommendations and made the decisions below on 2026-12-06. Each part copies a proven design from Bevy 0.19 and 0.20 (MIT or Apache-2.0) or Godot 4.7 (MIT), with credit.

## Decision

1. **The tree lives in `phi_scene`.** `ChildOf` and `Children` are `phi_scene` components, as in Bevy. Only the functions of the `hierarchy` module can make or change them, so the tree cannot become wrong. `set_parent` refuses a cycle. Each tool removes an entity with `despawn_tree`, which also removes its children. `phi_core` does not change.
2. **Rust is the only place that calculates world transforms.** `propagate_transforms` calculates `GlobalTransform3D`, `GlobalTransform2D` and `InheritedVisibility` from the roots down. The cached components give the rendered pose, including physics interpolation, before the extract step. Authoritative world reads calculate the current local transforms from the root down and do not use interpolation. Scripts read those authoritative world transforms from the step data and do no world transform maths. `setWorldPosition3d()`, `setWorldPosition2d()` and `setParent()` with the world transform kept are commands, and Rust calculates the new local transform. RPC and MCP calculate a fresh authoritative value from the ancestors, as Bevy's `TransformHelper` does. Captures calculate the fresh rendered value.
3. **3D rotations are quaternions.** Rust, the scene files, the step data and the script commands store a 3D rotation as `[x, y, z, w]`. `Transform3D.rotation` in the scripts is a `Quaternion`. The `Euler` class is a helper for people and agents to write and read angles. It is never the stored value. Its default order is `YXZ`. 2D keeps one rotation angle.

   Planned API (card 22):

   ```ts
   this.transform3d.setEuler(Euler.fromDegrees(0, 90, 0));
   ```

4. **Scripts read engine data with `get(Type)`.** `entity.get(Mesh3D)` has the type `Mesh3D | null`. The shortcuts `sprite2d`, `mesh3d` and `pointLight` go away. `transform2d` and `transform3d` stay direct properties, because each entity has them. Later features add data classes for `get()`, never new shortcuts.
5. **Scenes are `.scn` and prefabs are `.pfb`, both JSON.** A prefab is a `.pfb` file in the `prefabs` folder of the project or a subfolder of it. It holds one `version` and one `root` entity in the entity format of scene files version 4, with its children nested. It has no camera, sun, environment or post-process. A prefab cannot hold another prefab in this version. A scene instance can change only the root of the prefab: position, rotation, scale, name, tag, the hidden flag and the properties of the root components. One function, `phi_scene::spawn_prefab`, makes the entities of an instance for scene files, scripts and agents.
6. **glam `scalar-math` for the whole workspace.** On x86_64, glam uses SSE2 for the quaternion product, and the web build uses the scalar code. The two add the terms in a different order, so a parent rotation times a child rotation can differ in the last bit. With `scalar-math`, the desktop and the browser give the same bits for each world transform.

## Alternatives

| Alternative | Why Phi did not take it |
| --- | --- |
| The tree in `phi_core` | `phi_core` is the tiny kernel. The tree is scene data, as `Name` and the transforms are. |
| Scripts calculate world transforms | There would be two implementations, with `f64` numbers in the scripts and `f32` glam in Rust. The scripts could then disagree with the renderer, RPC and physics. The owner decided that Rust is the single source of truth. |
| One calculation in each frame, before the extract only | A script in the second fixed step of a frame would read old world transforms. |
| Euler angles as the stored 3D rotation | Each step converts the values, and Euler angles lock at some angles. Unity, Bevy and Unreal store a quaternion. Godot stores a basis. |
| One shortcut property for each engine data type | Each new feature adds a member to `Entity` and `Component`. |
| Keep `.scene.json`, or read both extensions | Phi is experimental. One extension for each file kind keeps the loaders and tools simple. |
| `.pfb` files in any folder of the project | Phi must then walk all folders, with `node_modules` in them. |
| Nested prefabs and changes below the root of an instance | The PRD keeps them out of the first version. The Editor core feature can design deeper changes. |
| glam with its default SIMD code on the desktop | The desktop and the browser can give different bits for the same world transform, and the replay test needs equal values. |

## Consequences

- A script that moves a parent and reads a child in the same phase gets the world transform from the start of the phase, as in Bevy. The script world-transform card adds this rule to `docs/SCRIPTING.md`.
- Each phase sends the world transforms of the children that moved, so the step data grows a little.
- `rotX`, `rotY` and `rotZ` go away. Each 3D script that turns an entity must change. A script that ported angles from the old API must give the `XYZ` order.
- A turned child of a parent with a non-uniform scale can lose its shear, in a reparent that keeps the world transform and in a 2D sprite.
- The scalar glam code can be a little slower on the desktop. The fps overlay is the check.
- Physics, animation and audio add data classes for `get()`.
- Scene files go to version 4. An older Phi refuses a version 4 file with a clear error. Prefab files use the same version number as the entity format.

## Sources

- Bevy `ChildOf`, `Children` and despawn of children: `crates/bevy_ecs/src/hierarchy.rs`, https://github.com/bevyengine/bevy
- Bevy transform propagation, `TransformHelper` and `set_parent_in_place`: https://docs.rs/crate/bevy_transform/0.19.0/source/src/systems.rs, https://docs.rs/crate/bevy_transform/0.19.0/source/src/helper.rs, https://docs.rs/crate/bevy_transform/0.19.0/source/src/commands.rs
- Bevy `InheritedVisibility`: https://docs.rs/crate/bevy_camera/0.19.0/source/src/visibility/mod.rs
- Godot `Node` (`reparent()`, `find_child()`, `queue_free()`): https://docs.godotengine.org/en/stable/classes/class_node.html
- Godot `Node3D` (`basis`, `rotation`, `quaternion`, `rotation_order`): https://docs.godotengine.org/en/stable/classes/class_node3d.html
- Godot `PackedScene` and instance properties in `.tscn` files: https://docs.godotengine.org/en/stable/classes/class_packedscene.html, https://docs.godotengine.org/en/stable/contributing/development/file_formats/tscn.html
- Unity `Component.GetComponent<T>()` and `Component.transform`: https://docs.unity3d.com/ScriptReference/Component.GetComponent.html, https://docs.unity3d.com/ScriptReference/Component-transform.html
- Unity `Transform.rotation`: https://docs.unity.com/en-us/engine/current/script-reference/unityengine/transform/rotation
- Bevy `Transform`: https://docs.rs/bevy_transform/latest/bevy_transform/components/struct.Transform.html
- Unreal `FTransform` and `TRotator`: https://docs.unrealengine.com/4.26/en-US/API/Runtime/Core/Math/FTransform/, https://dev.epicgames.com/documentation/unreal-engine/API/Runtime/Core/TRotator
- three.js `Euler` and `Quaternion.setFromEuler`: https://github.com/mrdoob/three.js/blob/dev/src/math/Euler.js
- glam 0.29.3 `scalar-math` feature, `src/f32/sse2/quat.rs` and `src/f32/scalar/quat.rs`: https://github.com/bitshifter/glam-rs
