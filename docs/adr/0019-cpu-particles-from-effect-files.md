# ADR 0019: CPU particles from effect files

- **Status**: Accepted
- **Date**: 2026-12-18

## Context

Games need sparks, smoke, hit bursts and trails in 2D and 3D. The Neon Survivors hit bursts and the Lukos Path 2 rift sparks use script code and many small entities. The effect must look the same on Full, Standard and Basic, on the desktop and in the browser. WebGL2 has no compute shaders and no storage buffers in the vertex stage. Agents and scripts must change effects with the same commands as other scene data.

## Decision

An effect is a text file (`.vfx`) in `assets/` with 1 to 16 named emitters. `phi_scene` holds the file data (`ParticleEffect`, `EmitterDesc`), its loader, the `Particles` component and, in later cards, the scene field, the commands and the outputs. `EntityNode` and `SceneCommand` are closed types, so another crate cannot add a field or a command.

The new crate `phi_particles` simulates the particles on the CPU on all levels and targets. It depends on `phi_core`, `phi_asset` and `phi_scene`, and only `phi_engine` depends on it. `ParticlesPlugin` adds `simulate_particles` to `PostUpdate`, after `propagate_transforms` and before `extract_frame`. The project adds it after `AnimationPlugin` and before `RenderPlugin`.

Each particle takes its random values from its own seed with the `idhash` and `rand_from_seed` functions of Godot. The emitter seed is `idhash(entity seed + emitter index)`, and particle `n` gets `idhash(emitter seed + n)`. The later parts of the simulation (emission shapes and forces) call the `libm` crate for `expf`, `sinf`, `cosf` and `cbrtf`, so the desktop and the browser give the same bits.

Full and Standard draw each emitter with one instanced draw, and each emitter has at most one ribbon (later cards).

## Consequences

Full, Standard, Basic and the browser show the same particles, because the CPU gives finished instances to all renderers. The same seed and steps give the same particles, so headless tests and agents can check them. A change of the rate or of another particle does not change the values of a particle.

The CPU cost grows with the particle count. `max` limits each emitter. A GPU path can come later behind the same files, when a game plays badly.

## Sources

- [Godot 4.5 `cpu_particles_3d.cpp`](https://github.com/godotengine/godot/blob/4.5-stable/scene/3d/cpu_particles_3d.cpp)
- [bevy_hanabi 0.20.0 `spawn.rs`](https://github.com/djeedai/bevy_hanabi/blob/v0.20.0/src/spawn.rs)
- [bevy_enoki 0.8.0 `update.rs`](https://github.com/Lommix/bevy_enoki/blob/f8ba122d010e2c37dc5c96af1137d3fe666637f7/crates/enoki2d/src/update.rs)
- Particles HLDD in the Phi Project in Notion
