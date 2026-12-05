# ADR 0009: Separate the frame interface from the GPU backend

- **Status**: Accepted
- **Date**: 2026-12-04

## Context

The approved Renderer foundation HLDD requires a Basic CPU renderer that can build for the web without `wgpu`. Full and Standard use the same frame description, but the Basic renderer must not carry GPU dependencies for a shared interface.

## Decision

- `phi_render` provides `FrameDesc`, the extract step, level rules, display settings, frame statistics and `FrameRenderer`. It has no GPU, shader compiler or window backend dependency.
- `phi_render_wgpu` depends on `phi_render`. It implements Full and Standard, including the passes, shaders, device capability checks and readback.
- The backend reports its errors through the trait's associated error type. A capture uses a callback with RGBA pixels or an error. This also works with asynchronous browser readback. The frame crate re-exports `RgbaImage` without enabling image codecs. Existing screenshot entry points still encode PNG.
- The facade `phi_engine::render` retains access to the existing GPU types. New code can use the frame interface and GPU backend separately.

## Consequences

The Basic renderer in `phi_render_cpu` uses the frame interface and no GPU backend. An isolated CI check builds the frame interface and Basic crate separately and checks their dependency trees. The desktop can choose the Basic renderer. The Basic browser build uses the CPU renderer and a 2D canvas. CI also checks that this build has no GPU dependencies. The Full and Standard browser builds use the GPU backend.
