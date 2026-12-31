# ADR 0018: Show the changes of other tools to the scripts

- **Status**: Accepted
- **Date**: 2026-12-17

## Context

The scripts keep a copy of each entity. They send only the values that differ from their own last values. Before protocol 36, Rust did not tell them about changes from RPC, MCP, the CLI, animation or prefab placement. So a script read old data. And a script that set its old value again did not send it. For example, the scripts last had x = 0, another tool set x = 3, and the script set x = 0. Then x stayed 3 in Rust.

Rust has no change ticks. `phi_core` keeps each component in a map, and many writers change components without `apply_scene_command`. So there is no one place to mark a change from a tool.

## Decision

`phi_script` keeps a Rust copy of the shared components that the scripts last had (`ScriptCopies`). In each phase, it compares the world with that copy and sends each changed component in `entity_updates` (script protocol 36). It sends them until a step succeeds.

- After a successful step and its commands, the copy becomes the world. The world then has the script changes, so the scripts do not get their own changes back.
- After a failed step, Rust does not know if the scripts took the data. So it keeps the entity and the key of each value that it sent, and sends the current value of these keys until a step succeeds, also when the world went back to the copy. The scripts keep a new entity from its first step, so the data of a failed first step becomes its copy. Only a failed step fills these keys, so a game with no failed step sends nothing more. A transform is one component, so a script change of only the rotation, the scale or the 2D `z` of a moving body in a failed step also sends the old position, and the body goes back one time.
- Rust sends each body pose in `body_poses` or `body_poses_2d`, so a body pose is not a change.
- The scripts write a Rust value only when the component has no script change that Rust does not have yet. Then the Rust value becomes their last value. A script write in the same phase applies after it.
- So for one component, the later writer in frame order wins. A tool change and a script change to two different components both stay.

This follows bevy_rapier, which compares with the last value that it synced, and does not add Bevy change ticks to `phi_core`.

### Bones that Rust poses (2026-12-30)

A bone with a `ClipPose` and no body, such as a free bone of cloth, has a new 3D transform in each fixed step, and a piece of cloth has many such bones. When each of them was an update, the scripts parsed and applied them in each phase, also when no script read a bone. In stack samples of a release build of the cloth scene of the browser tests, 89 % of the time of a fixed step was in the script step. So the scripts get the 3D transform of such a bone only when they read it, as with the world transforms:

- Rust lists the bone in `local_reads` and not in `entity_updates`. The first read or write of a field of its `Transform3D` in a phase gets the transform of the phase start, with the rule above. A write and a new `Transform3D` read first, so the fields that the script does not set keep the Rust value, and a new transform is a script change. The compare of the flush also reads first, so it finds no change that no script made.
- Rust keeps which bones the scripts read on demand in the last successful step and in the failed steps after it. When a bone leaves that set, its transform is an update also with no change, because the last read of the scripts can be older than the copy.
- A removed bone and the end of a scene give the transform of the copy, which is what the scripts had before this rule. The runtime reads a bone before it removes it, so a transform that a script keeps has the last pose. If Rust refused the last script write of the bone, the scripts then get the Rust value.

The other bones that a clip moves still go in `entity_updates`. A script can write them, and a clip writes their `Transform3D` and not a `ClipPose`, so the same rule does not find them.

### Parent changes (2026-12-31)

At first, the scripts kept their old link when another tool changed a parent. So `entity.parent`, `entity.children` and `entity.isVisibleInTree` were wrong. Now `ScriptTree` keeps the child list of each parent as the copy, with the rules above. It compares the lists and not only the parents, because `set_parent` also moves a child to the end of its own parent.

- An update gives the parent and the child before the entity. It does not give an index, because the scripts can still have a removed child, or have a spawn that Rust does not have yet.
- A script change that Rust does not have yet stays. If it would make a cycle with the tool change, Rust refuses it.
- After a failed step, the scripts join their own changes with those of Rust, and the result can be different from the tree in Rust. So Rust sends the links of the next good step one more time.

## Consequences

- The scripts see a tool change by the next phase, and a script that sets its old value again sends it.
- In each phase, Rust reads two times the transforms, sprites, meshes, texture cameras, view layers, lights, bodies, colliders and character bodies of each entity that the scripts have. It reads them once to compare and once to refresh the copy after the step. Only the changed entities go on the wire.
- Animated bones and other entities that a Rust system moves go to the scripts while they move. A bone with a `ClipPose` and no body goes on demand, so a script that does not read it costs nothing.
- Protocol 36 covers the 2D and 3D transforms, sprites, meshes, texture cameras, view layers, point lights, spot lights, bodies, colliders and character bodies. Body poses stay in `body_poses` and `body_poses_2d`. Protocol 51 covers the parent changes, in `parent_updates`.
- Rust still does not correct a script value that it refused. The exception is the 3D transform of a posed bone that Rust removes or that is at the end of a scene.

## Sources

- [bevy_rapier](https://github.com/dimforge/bevy_rapier), the sync of Rapier poses and Bevy transforms
- [Bevy change detection](https://docs.rs/bevy/latest/bevy/ecs/change_detection/index.html)
