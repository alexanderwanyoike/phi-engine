# ADR 0026: Cloth is an opt-in plugin, and the physics world owns its soft bodies

- **Status**: Accepted
- **Date**: 2026-12-29

## Context

Release 2 of physics on skeletons gives models cloth: a scarf, a tail, a cape or a flag on a grid of bones. Most games need no cloth. Rapier 0.36.1 has a soft body with a cloth builder in 3D. The cloth must stay on the collar of a character at each speed and in each clip. It must touch the parts of the rig and other bodies. It must give the same bits on each run and on each platform.

The owner approved the Physics on skeletons PRD (2026-12-18). Its release 2 HLDD (2026-12-29) makes four decisions.

## Decision

**An opt-in plugin.** `phi_cloth` is a plugin crate that a game turns on with `cloth = true` in `[plugins]` of `phi.toml` ([ADR 0025](0025-ragdolls-are-an-opt-in-plugin.md)). The default is `false`. The project loader adds `ClothPlugin` after `RagdollPlugin` and before the particles, only if the value is `true`. The plugin inserts the resource `ClothEnabled` of `phi_scene`, so the checks of a rig with cloth know that the plugin is on. `phi_cloth` depends on `phi_core` and `phi_scene`. Only its tests use `phi_physics`. Only `phi_engine` depends on it, and `phi_cloth` and `phi_ragdoll` do not know each other. The released `phi` binary and the web engine contain the crate in both cases.

**The physics world owns the soft bodies.** `phi_physics` is the one owner of the Rapier world, its hooks, its trigger collector and its reset at a scene change. So it makes, steps and removes the Rapier soft bodies too. It syncs them from a data component of `phi_scene`, `ClothBody`, in its existing 3D step. `phi_cloth` never touches Rapier. It makes the rest shape, gives each pinned particle its pin for the step, and writes the bones after the step. A game with no cloth has no `ClothBody`, so the sync does nothing. 2D has no cloth, because `rapier2d` has no cloth builder.

**The pins take the clip pose of the same step, or attach to a dynamic body.** For each pinned bone, `phi_cloth` walks up past kinematic and fixed bodies to the first dynamic body or character body. Below a dynamic body, the particle is attached to the body at the clip place of the bone, so a ragdoll or a vehicle that the step moves carries the pin in the same step. A target that is set before the step would be one step behind a body that the step moves, 10 cm at 6 m/s. In each other case, the particle gets a kinematic target from the clip pose of the same step. One rule covers a character, a flag on a vehicle, a limp or a powered ragdoll and a cape on the arms.

**The bones use the end pose of the anchor.** After the physics step and after the trigger callbacks, `phi_cloth` writes each free bone from the particles, in the space of its parent. The world transform of the parent comes from the world transform of the anchor at the end of the step, which `phi_physics` stores, and not from the live transform. So a teleport in a trigger callback does not tear the cloth.

## Consequences

A game with no `cloth` key works as before, and the app has no cloth system. A rig file with a `cloth` list and the plugin off is a load error that names the switch.

The cloth, the parts of the rig and the bodies of the scene are in one Rapier world, so the cloth touches the parts and the other bodies with the collision layers of today. Rays, shape casts, `moveAndSlide()` and trigger zones do not see cloth.

A script that reads a free cloth bone in `onTriggerEnter` gets the pose of the step before, because the bones are written after the trigger callbacks.

## Sources

- Physics on skeletons PRD (2026-12-18) and its release 2 HLDD (2026-12-29), sections 1 to 4, 6 and 7, in the Phi Project in Notion
- [Rapier 0.36.1](https://github.com/dimforge/rapier/tree/v0.36.1), the soft body and `SoftBodyBuilder::cloth`
- [Godot 4.5 `SoftBody3D`](https://github.com/godotengine/godot/blob/4.5-stable/scene/3d/physics/soft_body_3d.cpp), pinned points that follow the nodes of a skeleton
