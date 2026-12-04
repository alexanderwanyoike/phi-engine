# Third-Party Designs and Code

Phi copies designs and code only from projects with a permissive license. Each entry gives the source, its license and the Phi files that use it. The code also has a notice at the place of the copy.

| Source | License | What Phi uses | Phi files |
| :--- | :--- | :--- | :--- |
| [Bevy](https://github.com/bevyengine/bevy) `DistanceFog` (`bevy_pbr`) | MIT or Apache 2.0 | The exponential distance fog, and the alpha of the fog colour as the part of the colour that the fog gives at a very large distance | `crates/phi_scene/src/environment.rs`, `crates/phi_render/src/shaders/pbr3d.wgsl` |
| [Godot](https://github.com/godotengine/godot) `Environment` | MIT | One scene resource for the sky, the ambient light and the fog | `crates/phi_scene/src/environment.rs` |
