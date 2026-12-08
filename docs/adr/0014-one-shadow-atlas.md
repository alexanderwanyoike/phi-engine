# ADR 0014: Use one shadow atlas on both GPU levels

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

The Pro look design needs shadow maps for the sun and for local lights. Standard must work on WebGL2. Bevy uses depth texture arrays for the sun and cube arrays for point lights. WebGL2 does not support cube arrays.

## Decision

Use a single 2D depth texture with square slots. Each receiver uses one comparison sampler. Full defaults to 4096 by 4096 pixels. Standard defaults to 2048 by 2048 pixels. A graphics setting can change the size.

Full uses four sun slots in the top quarter of the texture. Standard uses two sun slots in the top half. This leaves a rectangle for the point and spot light maps. The depth pass clears the atlas once, then draws each cascade and each point light face into its slot. Full uses ten columns of local slots below the sun slots. Standard uses eight columns. Six slots per selected point light leave room for spot lights. Each spot light has one reserved slot after the point light slots.

Each filter tap stays inside its slot so it cannot read from a different shadow map. The shadow pass writes depth before the main 3D pass reads it. The Basic renderer skips shadows.

## Consequences

Full and Standard use the same format, sampler and lighting code. The Standard layout works within the WebGL2 binding limits. Its atlas has fewer sun slots. The texture can stay allocated between frames while its size and bindings remain valid.

The compatibility renderer of [Godot 4.5.1](https://github.com/godotengine/godot/blob/4.5.1-stable/drivers/gles3/storage/light_storage.cpp) uses the atlas pattern. [Bevy 0.18.1](https://github.com/bevyengine/bevy/tree/v0.18.1/crates/bevy_pbr/src/render) supplies the filter and bias.
