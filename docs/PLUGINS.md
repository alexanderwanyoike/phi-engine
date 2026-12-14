# Plugin Architecture Guide

Everything in Phi Engine beyond the tiny ECS core is a **Plugin**. Plugins let games stay lean — a 2D game doesn't pay for 3D physics, and a dedicated server doesn't link a GPU renderer.

## The `Plugin` Trait

```rust
use phi_core::{App, Plugin, Stage};

pub struct MyAwesomePlugin {
    pub gravity: f32,
}

impl Plugin for MyAwesomePlugin {
    fn name(&self) -> &'static str {
        "my_awesome_plugin"
    }

    fn build(&self, app: &mut App) {
        app.insert_resource(Gravity(self.gravity));
        app.add_system(Stage::FixedUpdate, apply_gravity_system);
    }
}
```

## Why the Core Kernel Is *Not* a Plugin

`phi_core` (`App`, `World`, `Entity`, `Time`, `Stage`, and the `Plugin` trait itself) is the **non-plugin kernel** — the tiny host that everything else plugs into. Making the kernel itself a plugin would add indirection without benefit; keeping it as a rock-solid ~300-line foundation means every optional capability cleanly extends it via `app.add_plugin(...)`.

## Plugin Bundles

Games can either register individual plugins or use a preset bundle from `phi_engine`:

* **`AssetPlugin`**: The shared store for project assets. The project loader adds it before input. It applies completed loads and updates the loading pause in `PreUpdate`.
* **`ScenePlugin`**: Text-first scene schema, camera, environment (sky, ambient light and fog), post-processing settings, unified Editor/MCP command bus, and the world transforms of the entity tree in `PostUpdate`.
* **`AudioPlugin`**: Registers WAV and Ogg Vorbis asset loaders and handles `PlaySound` and `StopSound` in PostUpdate. Headless output keeps the play stats and loop IDs without starting a device.
* **`Game2DPlugins`**: `ScenePlugin` + `InputPlugin` + `AudioPlugin` + `ScriptPlugin` (plus `phi_render` for extraction and `phi_render_wgpu` for windowed or headless rendering).
* **`Physics3DPlugin`**: Simulates 3D bodies and collects trigger events in `FixedPostUpdate`. The project loader adds it before the script plugin and sets its gravity, interpolation flag and collision layers from `[physics]` in `phi.toml`. The script plugin uses its typed 3D ray query API during each script phase. It records the two most recent fixed poses for moving root 3D bodies. When the debug view is on, it gives the renderer collider lines in `PostUpdate`.
* **`AnimationPlugin`**: Advances clip clocks and writes the simulation bone transforms in `FixedPostUpdate`. Samples separate render poses in `Update` when interpolation is on. The project loader adds it after scripts and before rendering on the desktop and in the browser.
* **`RenderPlugin`**: The extract step of `phi_render`, which writes the `FrameDesc` that the windowed and the headless renderers draw. It also gives the world an empty `MaterialStates` resource for the renderer to update. The project loader (`LoadedProject::build_app`) adds it after all the other plugins. Register `PostUpdate` systems that write local transforms before `ScenePlugin` so that propagation includes their changes. See [Frame description](RENDERING.md#frame-description).
* **`AgenticPlugins`**: Adds `McpPlugin` (JSON-RPC 2.0 server + headless viewport capture + synthetic input injection).
* **`Game3DPlugins`** *(M2 to M4)*: Adds 3D PBR mesh renderer, directional/point shadows, glTF loader, and `rapier3d`.
* **`EditorPlugins`** *(M2)*: Adds `egui` docked viewport, hierarchy, inspector, and live post-processing sliders.
* **`RayTracingPlugin`** *(Future Extension)*: Plugs hardware (`wgpu` ray queries / Vulkan RT / DXR / Metal RT) or software SDF ray-traced lighting/reflections directly into the shared HDR render target before Bloom & Color Grading.

The `live_tools` feature of `phi_engine` is on by default. It adds the RPC server, MCP and netcode (`phi_rpc`, `phi_mcp`, `phi_net`). The web crate (`phi_web`, a later card) will turn it off with `default-features = false`. See [ARCHITECTURE.md](ARCHITECTURE.md#phi_engine-features).

## Rules for Authoring a Plugin

1. **Idempotent & Self-Contained**: Declare required resources in `build()`. Don't assume another optional plugin is installed — use `world.get_resource::<T>()` gracefully.
2. **Headless-Safe**: Never panic if no GPU window or audio output device is present.
3. **WASM-Aware**: Isolate OS-native crates behind `#[cfg(not(target_arch = "wasm32"))]`.
   A crate that opens network ports, or lets other programs control a running game, is a live tool. `phi_engine` adds it only with the `live_tools` feature, so it is not in the web build.
4. **Agent-Discoverable**: If a plugin introduces tunable runtime settings (like bloom, gravity, audio volume, or network lag simulation), expose them through serializable structs so `phi_mcp` can inspect and modify them live.
