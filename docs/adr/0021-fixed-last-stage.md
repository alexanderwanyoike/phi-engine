# ADR 0021: A FixedLast stage ends each fixed step

- **Status**: Accepted. Amended by [ADR 0025](0025-ragdolls-are-an-opt-in-plugin.md), which moves the clip pose before the physics step. `onMarker` stays in `FixedLast`
- **Date**: 2026-12-20

## Context

Animation markers call the `onMarker` callbacks of the scripts. A callback must run in the same fixed step as the animation step that passed the marker, so a hit lands on the step of its frame. The animation step runs in `FixedPostUpdate`. The systems of one stage run in plugin order, and the project loader adds the scripts before the animation. So a script system in `FixedPostUpdate` runs before the animation step and cannot see its markers. Phi has no labels to order systems in one stage.

## Decision

`Stage` gets `FixedLast`. `App::tick` runs it in each fixed step, after `FixedPostUpdate`. A paused game and a loading hold run no fixed step, so `FixedLast` does not run either. A pause in a fixed step lets `FixedLast` finish that step, as it does for `FixedPostUpdate`.

## Consequences

A system that must see all the results of a fixed step goes in `FixedLast`, with no rule about plugin order. The order of the plugins stays as it is. The kernel gets one more stage and no ordering labels. No system uses the stage at first. A later card of the Animation events feature adds the marker phase of the scripts there.

## Sources

- [Bevy 0.18.1 `FixedLast`](https://docs.rs/bevy_app/0.18.1/bevy_app/struct.FixedLast.html), the last schedule of each fixed step
- Animation events HLDD, section "The fixed stages (phi_core)", in the Phi Project in Notion
