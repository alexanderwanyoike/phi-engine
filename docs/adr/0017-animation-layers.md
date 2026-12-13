# ADR 0017: A list of animation layers, not a blend graph

- **Status**: Accepted
- **Date**: 2026-12-11

## Context

A character must play an upper-body clip, such as aim, fire or reload, over a walk or run clip. Each part needs its own clip, crossfade and weight. Bevy and Godot both give a graph or a tree of blend nodes that a game connects. Phi has a base clip with crossfades on each `Animator`, and one call to play a clip.

## Decision

An `Animator` has a base `Playback` and an ordered list of named layers. Each layer has a set of bones, a weight from 0 to 1 and its own `Playback`. The base and each layer use the same clip, crossfade and clock rules.

- A bone name selects the first node of the model with that name in depth-first order, as a bone attachment does. The layer moves that node and all the nodes below it that the same `Animator` moves. A node of another model, such as a rifle on a hand, is not in the layer.
- Layers apply in the order that the game adds them. The pose of the base, or of the layer below, is the rest pose for the sampling of a layer. So a bone with no track in the layer clip keeps the pose below, as in Bevy, where a missing curve does not change a target.
- The layer weight and the greedy crossfade weights of the layer multiply. The pose below gets the remainder. This is the filtered blend of Godot `AnimationNodeBlend2`.
- An outgoing clip of a layer can be nothing, the pose below. So a fade in from the pose below, a fade out to it after a stop, and an interrupted fade use the one greedy rule of a crossfade, as Godot `AnimationNodeOneShot` fades in and out. The base has no stop.
- A layer is run-time state, as the clip that plays is. The scene file does not change.

## Consequences

A script plays a clip on a layer with the same call and options as on the base. One list covers aim, fire and reload. A game that needs a free graph, additive clips or a blend space needs new work. An additive layer can be a new option next to the bones of a layer.

A layer replaces the pose of its bones. A character whose clips correct the hip sway in a low spine bone must start the layer above that bone. The Luko model of Lukos Path 2 starts the upper body at `Spine01` for this reason.

## Sources

- [Bevy 0.20.0 animation graph masks](https://github.com/bevyengine/bevy/blob/v0.20.0/crates/bevy_animation/src/graph.rs)
- [Bevy 0.20.0 animate_targets](https://github.com/bevyengine/bevy/blob/v0.20.0/crates/bevy_animation/src/lib.rs)
- [Godot 4.5 AnimationNodeBlend2](https://docs.godotengine.org/en/4.5/classes/class_animationnodeblend2.html)
- [Godot 4.5 AnimationNodeOneShot](https://docs.godotengine.org/en/4.5/classes/class_animationnodeoneshot.html)
- [Godot 4.5 AnimationNode filters](https://docs.godotengine.org/en/4.5/classes/class_animationnode.html#class-animationnode-method-set-filter-path)
