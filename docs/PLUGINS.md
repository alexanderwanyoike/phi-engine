# Plugin Architecture Guide

Everything in Phi Engine beyond the small ECS core is a **Plugin**. Most subsystems are plugins. The project loader adds the same plugins to each game.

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

A plugin adds each system to a `Stage`. The systems of one stage run in the order that the plugins add them. Each fixed step runs `FixedUpdate`, `FixedPostUpdate` and then `FixedLast`. Put a system in `FixedLast` when it must see all the results of the fixed step, such as the physics of `FixedPostUpdate` and the animation. See [ARCHITECTURE.md](ARCHITECTURE.md).

## Why the Core Kernel Is *Not* a Plugin

`phi_core` (`App`, `World`, `Entity`, `Time`, `Stage`, and the `Plugin` trait itself) is the **non-plugin kernel**. It is the small host that everything else plugs into. Making the kernel itself a plugin would add indirection without benefit; keeping it small means every optional capability cleanly extends it via `app.add_plugin(...)`.

## Engine Plugins

There are no plugin bundles. The project loader (`LoadedProject::build_app`) adds these plugins in this order: `AssetPlugin`, `InputPlugin`, `UiPlugin`, `ScenePlugin`, `AudioPlugin`, `Physics3DPlugin`, `Physics2DPlugin`, `ScriptPlugin`, `AnimationPlugin`, `RagdollPlugin` (only with `ragdoll = true` in `[plugins]` of `phi.toml`), `ClothPlugin` (only with `cloth = true`), `ParticlesPlugin` and `RenderPlugin`. RPC and MCP are not plugins. `phi_net` has `NetServerPlugin`, but the project loader does not add it.

* **`AssetPlugin`**: The shared store for project assets. The project loader adds it before input. It applies completed loads and updates the loading pause in `PreUpdate`.
* **`InputPlugin`**: The keyboard, mouse and gamepad state, and the actions and axes of the `[input]` map in `phi.toml`.
* **`UiPlugin`**: The game interface: layout, text, focus and the HUD.
* **`ScenePlugin`**: Text-first scene schema, camera, environment (the sky material, the sky light file, ambient light and fog), post-processing settings, unified Editor/MCP command bus, and the world transforms of the entity tree in `PostUpdate`.
* **`AudioPlugin`**: Registers WAV and Ogg Vorbis asset loaders. `apply_audio_command` changes the mixer at once. `AudioPlugin` makes the `AudioMixer` from the `AudioSettings` resource (the project inserts it from `[audio]` in `phi.toml`), and `update_mixer` advances the mixer in PostUpdate on the frame time. Then `sync_output` makes the kira output follow the mixer. Headless output keeps the play stats and the mixer without starting a device.
* **`Physics3DPlugin`**: Simulates 3D bodies and their [joints](ARCHITECTURE.md#joints), and collects trigger and contact events in `FixedPostUpdate`. The project loader adds it before the script plugin and sets its gravity, interpolation flag and collision layers from `[physics]` in `phi.toml`. The script plugin uses its typed 3D ray query API during each script phase. It records the two most recent fixed poses for moving root 3D bodies and for dynamic 3D bodies on an enabled joint. When the debug view is on, it gives the renderer collider, joint and cloth lines in `PostUpdate`.
* **`Physics2DPlugin`**: The same for 2D bodies and their joints, with `gravity_2d` from `[physics]`. Scripts query it with `Physics2D` and move 2D characters with `CharacterBody2D.moveAndSlide()`. All render levels draw its collider and joint lines with `debug_view`. See [Fixed-Step Physics](ARCHITECTURE.md#fixed-step-physics-phi_physics).
* **`ScriptPlugin`**: Runs the TypeScript components of the game in each script phase. See [SCRIPTING.md](SCRIPTING.md).
* **`AnimationPlugin`**: Advances clip clocks and writes the simulation bone transforms at the end of `FixedUpdate`, before the physics step (ADR 0025). Samples separate render poses in `Update` when interpolation is on. The project loader adds it after scripts and before rendering on the desktop and in the browser.
* **`RagdollPlugin`**: Ragdolls on the bones of a model. Most games need no ragdolls, so the project loader adds it only if `phi.toml` has `ragdoll = true` in `[plugins]`. It comes after `AnimationPlugin`, because its systems in `FixedUpdate` must see the clip pose of the same step. Its system in `FixedUpdate` finds the parts of each new rig that overlap in the rest pose and writes their `CollisionExceptions`, before the first physics step of the rig. It costs nothing in a step with no new rig. It inserts the resource `RagdollsEnabled` of `phi_scene`, so the scene checks accept a `physics_rig` with parts. See [ADR 0025](adr/0025-ragdolls-are-an-opt-in-plugin.md).
* **`ClothPlugin`**: Cloth on a grid of bones of a model. Most games need no cloth, so the project loader adds it only if `phi.toml` has `cloth = true` in `[plugins]`. It comes after `RagdollPlugin`, because its systems in `FixedUpdate` must see the clip pose and the ragdoll targets of the same step. It inserts the resource `ClothEnabled` of `phi_scene`, for the checks of a rig with cloth. Its systems give each new model with cloth its rest shapes and its `ClothBody`, with the layers and the mask of each piece, and each piece the pins of the clip pose of this step. After the physics step, they put the free bones at their particles. The 3D physics gives each piece a surface collider, which no query and no trigger sees. See [ADR 0026](adr/0026-cloth-is-an-opt-in-plugin-on-the-physics-world.md).
* **`ParticlesPlugin`**: Simulates the particles of each entity with a `particles` component in `PostUpdate`, after the world transforms and before the extract step. It writes `ParticlesState` and the `ParticleDraws` that the renderers draw. See [PARTICLES.md](PARTICLES.md).
* **`RenderPlugin`**: The extract step of `phi_render`, which writes the `FrameDesc` that the windowed and the headless renderers draw. It also gives the world an empty `MaterialStates` resource for the renderer to update. The project loader (`LoadedProject::build_app`) adds it after all the other plugins. Register `PostUpdate` systems that write local transforms before `ScenePlugin` so that propagation includes their changes. See [Frame description](RENDERING.md#frame-description).

The `live_tools` feature of `phi_engine` is on by default. It adds the RPC server, MCP and netcode (`phi_rpc`, `phi_mcp`, `phi_net`). The web crate, `phi_web`, turns it off with `default-features = false`. See [ARCHITECTURE.md](ARCHITECTURE.md#phi_engine-features).

## Rules for Authoring a Plugin

1. **Idempotent & Self-Contained**: Declare required resources in `build()`. Don't assume another optional plugin is installed — use `world.get_resource::<T>()` gracefully.
2. **Headless-Safe**: Never panic if no GPU window or audio output device is present.
3. **WASM-Aware**: Isolate OS-native crates behind `#[cfg(not(target_arch = "wasm32"))]`.
   A crate that opens network ports, or lets other programs control a running game, is a live tool. `phi_engine` adds it only with the `live_tools` feature, so it is not in the web build.
4. **Agent-Discoverable**: If a plugin introduces tunable runtime settings (like bloom, gravity, audio volume, or network lag simulation), expose them through serializable structs so `phi_mcp` can inspect and modify them live.
