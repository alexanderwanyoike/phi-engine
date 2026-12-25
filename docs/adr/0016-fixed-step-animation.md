# ADR 0016: Fixed-step skeletal animation

- **Status**: Accepted. Amended by [ADR 0025](0025-ragdolls-are-an-opt-in-plugin.md), which moves the clip pose to the end of `FixedUpdate`, before the physics step
- **Date**: 2026-12-10

## Context

Models with skins have bone entities. Scripts and headless tools need the same pose at the same simulation step. A display can draw frames more frequently than the simulation writes poses.

## Decision

Keep clip assets, animator components and the play command in `phi_scene`. Put the clock and sampling systems in `phi_animation`, which depends on `phi_core` and `phi_scene`. The project adds it after scripts and before the render plugin.

Advance the clock and write local transforms in `FixedPostUpdate`. Sample the remaining fraction of a step in `Update` and store it in a separate `RenderPose3D`. The hierarchy uses that pose for rendering only, under the existing physics interpolation switch. Exact capture can call `write_poses` without advancing time.

A bone attachment uses an ordinary entity parent. In a scene or prefab file, the model name selects a sibling model and the bone name selects the first matching imported node. The hierarchy gives the attachment both the simulation and the render transforms. There is no second attachment transform system. The file form is part of scene version 17.

## Consequences

The animation clock does not depend on frame rate and stops with the simulation. The interpolated view can lag by a fixed step. Each clip can bind to multiple model files with the same bone name paths. Prepared model assets must have unique matching target paths.

Play of the active clip keeps its time while it plays. If a clip does not loop and has ended, play of that clip starts it at 0, as Godot does. If the call gives a time, use it. A positive crossfade blends from the end pose on replay.

The scene crate does not need the animation plugin to load, place or edit a model. Crossfades use the same fixed-step clock and render pose. Script access and live animation RPC methods are separate work.

## Sources

- [Bevy 0.20.0 animation player](https://github.com/bevyengine/bevy/blob/v0.20.0/crates/bevy_animation/src/lib.rs)
- [Bevy 0.20.0 glTF curves](https://github.com/bevyengine/bevy/blob/v0.20.0/crates/bevy_animation/src/gltf_curves.rs)
- [Godot 4.7 BoneAttachment3D](https://docs.godotengine.org/en/4.7/classes/class_boneattachment3d.html)
- [Godot 4.7 AnimationMixer](https://docs.godotengine.org/en/4.7/classes/class_animationmixer.html#class-animationmixer-property-callback-mode-process)
