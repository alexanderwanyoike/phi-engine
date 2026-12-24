# ADR 0018: Show the changes of other tools to the scripts

- **Status**: Accepted
- **Date**: 2026-12-17

## Context

The scripts keep a copy of each entity. They send only the values that differ from their own last values. Before protocol 36, Rust did not tell them about changes from RPC, MCP, the CLI, animation or prefab placement. So a script read old data. And a script that set its old value again did not send it. For example, the scripts last had x = 0, another tool set x = 3, and the script set x = 0. Then x stayed 3 in Rust.

Rust has no change ticks. `phi_core` keeps each component in a map, and many writers change components without `apply_scene_command`. So there is no one place to mark a change from a tool.

## Decision

`phi_script` keeps a Rust copy of the shared components that the scripts last had (`ScriptCopies`). In each phase, it compares the world with that copy and sends each changed component in `entity_updates` (script protocol 36). It sends them until a step succeeds.

- After a successful step and its commands, the copy becomes the world. The world then has the script changes, so the scripts do not get their own changes back.
- Rust sends each body pose in `body_poses` or `body_poses_2d`, so a body pose is not a change.
- The scripts write a Rust value only when the component has no script change that Rust does not have yet. Then the Rust value becomes their last value. A script write in the same phase applies after it.
- So for one component, the later writer in frame order wins. A tool change and a script change to two different components both stay.

This follows bevy_rapier, which compares with the last value that it synced, and does not add Bevy change ticks to `phi_core`.

## Consequences

- The scripts see a tool change by the next phase, and a script that sets its old value again sends it.
- In each phase, Rust reads two times the transforms, sprites, meshes, texture cameras, view layers, lights, bodies, colliders and character bodies of each entity that the scripts have. It reads them once to compare and once to refresh the copy after the step. Only the changed entities go on the wire.
- Animated bones and other entities that a Rust system moves go to the scripts while they move.
- Protocol 36 covers the 2D and 3D transforms, sprites, meshes, texture cameras, view layers, point lights, spot lights, bodies, colliders and character bodies. Body poses stay in `body_poses` and `body_poses_2d`.
- Rust still does not correct a script value that it refused.

## Sources

- [bevy_rapier](https://github.com/dimforge/bevy_rapier), the sync of Rapier poses and Bevy transforms
- [Bevy change detection](https://docs.rs/bevy/latest/bevy/ecs/change_detection/index.html)
