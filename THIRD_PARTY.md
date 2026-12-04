# Third-Party Code and Techniques

Phi can copy code and techniques from projects with a permissive license ([ADR 0007](docs/adr/0007-own-wgpu-renderer.md)). Each entry gives the source, the license, the version and the place in Phi. A notice at the code points to this list.

## Godot Engine

- **What**: the light list of each object from the Compatibility renderer. Phi copies the design, not the code.
- **Source**: `drivers/gles3/rasterizer_scene_gles3.cpp` (`GeometryInstanceGLES3::pair_light_instances` and the omni light indices of each draw) and `drivers/gles3/shaders/scene.glsl` at the tag `4.4-stable` of <https://github.com/godotengine/godot>.
- **License**: MIT. Copyright (c) 2014-present Godot Engine contributors. Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.
- **In Phi**: `crates/phi_render/src/light_list.rs`, `crates/phi_render/src/pass_3d.rs` and `crates/phi_render/src/shaders/pbr3d.wgsl`. [RENDERING.md](docs/RENDERING.md#light-lists) gives the differences.
