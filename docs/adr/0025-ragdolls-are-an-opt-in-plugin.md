# ADR 0025: Ragdolls are an opt-in plugin, and the clip pose comes before the physics step

- **Status**: Accepted
- **Date**: 2026-12-25

## Context

Release 1 of physics on skeletons gives models hit boxes, limp ragdolls and powered parts that follow the clip. Most games need no ragdolls. A ragdoll part is a body on a bone, so the physics step must see the clip pose of the same step. Today `AnimationPlugin` writes the clip pose in `FixedPostUpdate`, after the physics step, so the physics sees the pose of the step before ([ADR 0016](0016-fixed-step-animation.md)).

The owner approved three decisions for this feature with the Physics on skeletons PRD (2026-12-18). The numbers are the numbers of the PRD:

- Decision 6: a game turns ragdolls on. They are an opt-in engine plugin.
- Decision 2: the rig data is a `physics_rig` field on the model node of a prefab or a scene file. It is not in a sidecar rig file. It is text with explicit bone names, the load checks it, and RPC can change it.
- Decision 1: in each fixed step, the clip pose comes before the physics step.

## Decision

**Opt-in plugins.** `phi.toml` gets a `[plugins]` table. Each key turns on one plugin that most games do not need. The first key is `ragdoll`, with `false` as the default. An unknown key is an error with the file and the line. The project loader adds `RagdollPlugin` after `AnimationPlugin` only if the value is `true`. With the value `false`, the app has none of its systems. The released `phi` binary and the web engine contain the crate in both cases.

**Crates.** Joints, impulses at a point and joint drives go in `phi_physics`, because doors, panels and chains need them in any game. The data, the checks and the commands of `joint` and `physics_rig` go in `phi_scene`. `phi_scene` also makes the part components when it places a model, because a script can spawn a prefab and start its ragdoll in one phase. The new plugin crate `phi_ragdoll` moves the bones: the overlaps of new rigs, the drives, the blend and the settle. It depends on `phi_core`, `phi_scene` and `phi_physics`. Only `phi_engine` depends on it. `phi_animation` and `phi_ragdoll` do not know each other. They share the `ClipPose` component of `phi_scene`.

**The rig in the file.** A model node in a prefab or a scene file has an optional `physics_rig` field with the layers, the mask, the damping and the parts of the rig. The parts are normal `Body`, `Collider3D` and `Joint` components on the bone entities. So hit boxes and limp parts use the physics world of today, with no second physics path. How many prefabs share one rig waits for the owner (question 1 of the HLDD), because a prefab cannot hold a prefab.

**The clip pose before the physics step.** `AnimationPlugin` moves its clocks, its markers and the clip pose to the end of `FixedUpdate`. The project loader adds the animation after the scripts, so the clip pose comes after `onFixedUpdate`. The physics step in `FixedPostUpdate` then sees the clip pose of the same step. There is no new stage, and the order of the plugins stays the same. The render poses stay in `Update`. `RagdollPlugin` comes after `AnimationPlugin`, so its systems in `FixedUpdate` run after the clip pose and before the physics step, and its systems in `FixedPostUpdate` run after the step.

## Consequences

A game with no `[plugins]` table works as before, and the app has no ragdoll system. A new opt-in plugin later gets a key in the same table.

The new order changes some cases for a game with no ragdoll. A trigger callback sees the bone pose of this step, and a collider on a bone is at the bone pose of this step. A clip that `onTriggerEnter` starts moves in the next step. A clip that `onTriggerEnter` stops has already moved in this step, so its marker of this step still arrives in `onMarker`. A kinematic body below a bone moves in the step with its speed. A script that writes the transform of a bone in `onFixedUpdate` has no effect while a clip moves that bone, because the clip pose comes after it. The recordings of games with no clips do not change. The card that moves the clip pose tests each case, and the docs of the callbacks tell them.

`onMarker` stays in `FixedLast` ([ADR 0021](0021-fixed-last-stage.md)), after the physics and the clip pose.

## Sources

- Physics on skeletons PRD (2026-12-18) and its release 1 HLDD (2026-12-25), sections 3 and 4, in the Phi Project in Notion
- [Godot 4.5 `PhysicalBoneSimulator3D`](https://github.com/godotengine/godot/blob/4.5-stable/scene/3d/physics/physical_bone_simulator_3d.cpp), a separate node that a game adds to a skeleton for its physical bones
- [Jolt Physics 5.3.0 `Ragdoll`](https://github.com/jrouwe/JoltPhysics/blob/v5.3.0/Jolt/Physics/Ragdoll/Ragdoll.cpp), which drives the parts to the pose of the animation of the same step
