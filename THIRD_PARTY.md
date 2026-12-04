# Third-Party Designs and Code

Phi copies designs and code only from projects with a permissive license. Each entry gives the source, its license and the Phi files that use it. The code also has a notice at the place of the copy.

| Source | License | What Phi uses | Phi files |
| :--- | :--- | :--- | :--- |
| [Bevy](https://github.com/bevyengine/bevy) `DistanceFog` (`bevy_pbr`) | MIT or Apache 2.0 | The exponential distance fog, and the alpha of the fog colour as the part of the colour that the fog gives at a very large distance | `crates/phi_scene/src/environment.rs`, `crates/phi_render_wgpu/src/shaders/pbr3d.wesl` |
| [Godot](https://github.com/godotengine/godot) `Environment` | MIT | One scene resource for the sky, the ambient light and the fog | `crates/phi_scene/src/environment.rs` |
| [Godot](https://github.com/godotengine/godot) Compatibility renderer (`drivers/gles3/rasterizer_scene_gles3.cpp` and `drivers/gles3/shaders/scene.glsl`, tag `4.4-stable`) | MIT | The light list of each object, and a light loop with a fixed bound that stops at the light count. [RENDERING.md](docs/RENDERING.md#light-lists) gives the differences. | `crates/phi_render/src/light_list.rs`, `crates/phi_render_wgpu/src/pass_3d.rs`, `crates/phi_render_wgpu/src/shaders/pbr3d.wesl` |
| [Godot 4.4](https://docs.godotengine.org/en/4.4/tutorials/rendering/renderers.html) renderer fallback | MIT | If the primary GPU backend fails, try OpenGL Compatibility as a separate backend. | `crates/phi_render_wgpu/src/gpu_fallback.rs` |
| [Godot 4.4 Compatibility](https://github.com/godotengine/godot/blob/4.4-stable/drivers/gles3/shaders/scene.glsl) (`scene.glsl` and `rasterizer_scene_gles3.cpp`) | MIT | Tone mapping in the scene fragment before writing to an sRGB target. Phi keeps this path when bloom is enabled, instead of moving the tone map to a later pass as Godot does. | `crates/phi_render_wgpu/src/pipeline_hdr.rs`, `crates/phi_render_wgpu/src/shaders/scene_color.wesl` |
| [Bevy 0.17.3](https://github.com/bevyengine/bevy/blob/v0.17.3/crates/bevy_render/src/render_resource/pipeline_specializer.rs) `SpecializedRenderPipelines` | MIT or Apache 2.0 | A variant key selects a cached pipeline before the renderer creates a new one. Phi creates its variants at startup instead of queuing them. | `crates/phi_render_wgpu/src/pipeline_catalog.rs` |
| [tiny-skia](https://github.com/RazrFalcon/tiny-skia) | BSD-3-Clause | CPU path rasterization, sprite coverage masks, and shape drawing | `crates/phi_render_cpu/src/scene_2d.rs`, `crates/phi_render_cpu/src/ui_pass.rs` |
| [Mesa 25.3.0 llvmpipe](https://gitlab.freedesktop.org/mesa/mesa/-/blob/mesa-25.3.0/src/gallium/drivers/llvmpipe/lp_setup_tri.c) | MIT | Linear edge equations for triangle coverage | `crates/phi_render_cpu/src/rasterizer.rs` |
| [softbuffer](https://github.com/rust-windowing/softbuffer) | MIT or Apache 2.0 | Presents the software-rendered image to the native window | `crates/phi_render_cpu/src/windowed.rs` |
