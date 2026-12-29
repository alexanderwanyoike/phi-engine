# Phi Engine Architecture

## Overview

Phi Engine is built around a **tiny, dependency-light Entity Component System (ECS) core** (`phi_core`) and a **strict plugin architecture**. Nothing is hard-coded into the core. Input, scenes, the game interface, audio, scripting and netcode are plugins that register resources, systems, and events onto an `App`. `RenderPlugin` of `phi_render` adds only the extract step, which writes the `FrameDesc` of each frame. The renderer and the live tools (RPC and MCP) are not plugins. The live tools read and change the `World` of an `App` between its frames. The renderer does not read the `World`. It draws the `FrameDesc` (see [RENDERING.md](RENDERING.md#frame-description)).

## Crates

Each crate depends only on the crates in its row, so the graph has no cycles:

| Crate | Engine crates that it uses |
| :--- | :--- |
| `phi_core`, `phi_json`, `phi_names` | None |
| `phi_storage` | `phi_core`, `phi_json` |
| `phi_asset`, `phi_input`, `phi_net` | `phi_core` |
| `phi_audio` | `phi_core`, `phi_asset`, `phi_names` |
| `phi_scene` | `phi_core`, `phi_asset`, `phi_json`, `phi_names` |
| `phi_animation` | `phi_core`, `phi_asset`, `phi_scene` |
| `phi_physics` | `phi_core`, `phi_scene` |
| `phi_particles` | `phi_core`, `phi_asset`, `phi_scene` |
| `phi_ragdoll` | `phi_core`, `phi_scene` |
| `phi_ui` | `phi_core`, `phi_input`, `phi_names`, `phi_scene` |
| `phi_render` | `phi_core`, `phi_asset`, `phi_scene`, `phi_ui` |
| `phi_render_wgpu` | `phi_render`, `phi_core`, `phi_asset`, `phi_scene`, `phi_ui` |
| `phi_render_cpu` | `phi_render`, `phi_core`, `phi_asset`, `phi_scene`, `phi_ui` |
| `phi_script` | `phi_core`, `phi_asset`, `phi_scene`, `phi_input`, `phi_ui`, `phi_audio`, `phi_physics`, `phi_render`, `phi_storage` |
| `phi_rpc` | `phi_core`, `phi_asset`, `phi_json`, `phi_scene`, `phi_animation`, `phi_audio`, `phi_input`, `phi_physics`, `phi_ui`, `phi_render`, `phi_render_wgpu`, `phi_render_cpu`, `phi_storage` |
| `phi_mcp` | `phi_core`, `phi_json`, `phi_rpc` |
| `phi_engine` | All of the crates above. `phi_net`, `phi_rpc` and `phi_mcp` only with the `live_tools` feature |
| `phi_cli` | `phi_engine`, `phi_json`, `phi_rpc`, `phi_mcp` |
| `phi_web` | `phi_engine` without its default features |
| `phi_test_log` | None. Only the tests of the other crates use it |

The frame interface, extraction, primitive geometry, per-mesh light selection and the glyph outline masks live in `phi_render`, which has no GPU dependency. `phi_render` strokes the glyph curves with `swash` (MIT or Apache 2.0), the version that cosmic-text uses ([ADR 0006](adr/0006-one-cosmic-text-version.md)). The Full and Standard implementations, shader compiler, pipeline catalog and headless capture live in `phi_render_wgpu`. Cargo composes the built-in material from shared WESL templates and a default hook module. The forward template has the surface and light hooks. The depth template has the shadow and AO variants. The renderer loads the composed WGSL. The Basic renderer in `phi_render_cpu` draws 2D and 3D scenes through the same `FrameRenderer` interface without linking the GPU backend. The desktop window host selects it when the GPU is unavailable. The Basic web engine links `phi_render_cpu` instead of `phi_render_wgpu`. [ADR 0009](adr/0009-renderer-crate-boundary.md) records the boundary.

## Execution Lifecycle

Every `App` executes deterministic stages:

```text
Startup (runs once at boot)
   │
   ▼
┌──────────────── Main Frame Loop ─────────────────┐
│  1. PreUpdate:   Read the input, move the UI     │
│                  focus, the pause action, scene  │
│                  commands, the scene change and  │
│                  the script reload               │
│  2. FixedUpdate: Start the input step, scripts   │
│                  onFixedUpdate (fixed timestep,  │
│                  60 Hz), the netcode if an app   │
│                  adds NetServerPlugin, and the   │
│                  clip clocks and pose            │
│      FixedPostUpdate runs 3D and 2D physics and  │
│      the trigger hooks.                          │
│      FixedLast runs last in each fixed step.     │
│  3. Update:      Scripts, UI events and sampled  │
│                  render animation poses          │
│  4. PostUpdate:  End the input frame, move the   │
│                  vibration pulses on (headless), │
│                  the UI layout and draw list,    │
│                  the world transforms, audio,    │
│                  the particles and the extract   │
│                  step                            │
│  5. Render:      No system of the engine yet     │
└──────────────────────────────────────────────────┘
   │
   ▼
After the frame, the host draws the FrameDesc: the Full HDR scene or the Standard forward scene, bloom and then the interface. Full applies the tone map after bloom; Standard applies it in the scene pass.
```

`App` keeps one system list per stage in a fixed array. The systems of a stage run in the order that the plugins add them. Each fixed step runs `FixedUpdate`, `FixedPostUpdate` and then `FixedLast`. A system in `FixedLast` sees all the results of the step, such as the physics of `FixedPostUpdate` and the animation, with no rule about plugin order. The scripts run their `markers` phase there. Bevy has the same stage. See [ADR 0021](adr/0021-fixed-last-stage.md). The project loader adds the plugins in this order: asset store, input, interface, scene, audio, physics, scripts, animation, particles, render. The render plugin is last, so the `FrameDesc` has the changes of all the other systems of the frame.

While `Time::paused` is `Some`, the frame starts no fixed steps and `Time::elapsed` does not increase. If a system pauses the game in `FixedUpdate`, `FixedPostUpdate` and `FixedLast` still finish that step. If this is before the step limit, the time for later steps stays in the accumulator until the game resumes. The other frame stages still run, so menus and the interface work while the game is paused. The value of `paused` gives the `PauseReason`. `Time::fixed_fraction()` divides the time left by the duration of one fixed step. If a pause leaves one full step or more, the result is 1. After eight fixed steps in one frame, Phi discards the unused whole steps and keeps only the fraction. During slow frames the fixed simulation runs slower than real time and does not catch up later.

Because `App::tick(dt)` is completely decoupled from OS windowing, the exact same engine runs in four modes:
1. **Windowed Desktop Game** (`winit` + `wgpu` + QuickJS + `gilrs` + audio)
2. **WebAssembly Browser Game** (`winit` canvas and native browser JS, with WebGL2 on Standard, WebGPU on Full or a 2D canvas on Basic)
3. **Headless Dedicated Server** (planned: no renderer, no audio, only the simulation and the sockets)
4. **Headless Agentic / CI Mode** (offscreen `wgpu` Vulkan/lavapipe + `phi_mcp` stdio server for live inspection, screenshots, and automated playtesting)

## Core Concepts (`phi_core`)

* **`Entity`**: A small generational ID (`index: u32, generation: u32`). It prevents stale handles.
* **`World`**: Stores typed component maps (`TypeId -> Storage`), singleton **`Resources`** (e.g., `Time`, `InputState`, `PostProcessSettings`), and typed frame **`Events`**. Its maps use the fast hashers of `EntityHashMap` and `TypeIdMap`, from Bevy.
* **`System`**: Any `FnMut(&mut World) + 'static` function registered into a `Stage`.
* **`Plugin`**: Trait with `fn name(&self) -> &'static str` and `fn build(&self, app: &mut App)`.

## Game Assets (`phi_asset`)

The asset store uses the design of [Bevy AssetServer](https://docs.rs/bevy_asset/latest/bevy_asset/struct.AssetServer.html). One project path has one typed handle. Handles do not count users. The data stays in the store until the game ends.

`AssetServer::revision()` changes when a path appears or a load starts or finishes. This includes failures and retries. Each new server has a different revision. Each immutable `PrefabLibrary` has a revision that its clones share. Both counters follow the revision pattern of `UiTree`. Their numbers are not stable between runs. Do not store them in scene data or replays.

A loader registers its file extensions, requests file dependencies and sets the main asset and its labelled parts. The desktop reader reads and decodes on one worker thread. The asset plugin applies completed results in path order in `PreUpdate`. A failed reload keeps the previous data and reports the error. A successful reload replaces data at the same handle and raises its version. The render extract step shares the new view with the renderer. A sound that plays keeps its old decoded frames or Ogg file bytes. Its next playback uses the new data.

`MemoryReader` supplies files to headless tests. `DirReader` reads project files from `assets/`. `wait_ready` waits for a load without a game tick.

Scene and prefab documents collect their asset paths. `SceneDocument::asset_paths` takes the collision layer names and gives an error for a prefab with an unknown layer, as a scene load does. `world_asset_paths` gives the paths with the prefab library and the layer names of a `World`. `SceneDocument::prepare` prepares each prefab one time and takes the asset paths from these prepared prefabs. The entry scene waits before the first game step. A scene change keeps the old scene until each asset is ready or failed. The asset plugin updates the loading pause before input. It only clears its own pause. If a game or focus pause takes priority, Time keeps the loading owner and restores it on resume. The fixed-step gate still uses one pause reason.

The scene plugin registers the PNG and JPEG loader. An image holds RGBA8 mip levels and sampler values. It also registers `CubeMapLoader` for `.ktx2` files (`AssetKind::CubeMap`). The loader reads the file with the `ktx2` crate. The crate reads the header, the level index and the data format descriptor. It does no upload or decode, so it builds for wasm32. A `CubeMap` keeps its file path and the `Rgba16Float` bytes of each mip level with its six faces. Scenes use two cubes as a sky light file (see [RENDERING.md](RENDERING.md#the-sky-light-file)). The extract step shares an `Arc<RenderAssets>` in `FrameDesc`. It replaces the view when an image, mesh, skin, game material or cube map version changes. A change in the game material load errors also replaces the view.

`ScenePlugin` registers the glTF loader. It reads GLB and glTF files through the asset store.
A model contains a list of nodes in depth-first order with local transforms and paths to mesh primitives.
The store exposes the default model at the file path. Explicit scene labels use `#Scene0`. Mesh labels use `#Mesh0/Primitive0`. Material labels use `#Material0`, and image labels use `#Texture0`. A labelled material stores its base colour and emissive texture paths. When the engine places a model, it uses those paths to get typed image handles from the target asset store.
The loader reads external buffers and images as dependencies. It decodes buffer and image data URIs without a file read.
Mesh indices are 32-bit. The loader calculates flat normals when normals are absent. MikkTSpace makes tangents when a normal texture needs them. The loader reads glTF `COLOR_0` as optional linear RGBA values. It gives RGB colours an alpha value of one. Flat normal preparation and tangent splits keep the colour of each source vertex. GPU mesh preparation packs smooth normals and colours into the shared vertex buffer. Basic keeps the same material values.
Only triangle lists load. Morph targets, cameras and unsupported optional extensions give warnings. Unsupported required extensions prevent the load.
The loader keeps the glTF axes (+Y up, +Z front). Turn a model 180 degrees about Y to face -Z, the forward direction of `Quaternion.lookRotation()`.
The glTF loader reads skin joint indices, weights and inverse bind matrices. Each skin has at most 256 joints and each vertex has at most four weights. Weights that do not sum to one are normalized. The warning gives the changed vertex count.
A skin is a labelled asset: `#Skin0` for the default scene, or `#Scene1/Skin0` for an alternate scene. Its joint indices name nodes in that scene's depth-first model list. The mesh stores a local box for each joint that moves its vertices.
Each glTF animation loads as a labelled `AnimationClip` (`#Animation0`, `#Animation1`, and so on). `Model::clips` lists the names and labelled paths in file order. An unnamed clip gets the name `Animation{i}`. Each clip holds one track per animated name path, with translation, rotation and scale keys, and its length in seconds. STEP and LINEAR keys keep one value per time. CUBICSPLINE requires at least two keys and keeps the input tangent, value and output tangent for each time. Key times must be finite, nonnegative and strictly increasing. Values must be finite and match the key count. Rotation values must have unit length, with an allowance for normalized integer quantization. Cubic tangents are not rotation values. Invalid channels give an error with the file, label and animation name. Morph weight channels give the existing warning and do not load as transform tracks.
A `BonePathId` hashes the sequence of names from the glTF scene root with BLAKE3. The hash uses fixed-width lengths and 128 bits, so it is independent of node order, file name and platform. The display path separates names with slashes. A source node that appears in several scenes can have more than one root name path. Its clip contains the distinct paths. A node outside all declared scenes uses its name path from a parentless node. A clip cannot target an ambiguous name path within a scene; this is a labelled load error. A model without clips can still contain duplicate name paths. Binding a clip from another file must check that each matching target is unique.

The scene plugin loads mesh and screen materials. Desktop reads WESL. The browser reads the compiled variants for its level. The material loader reads the main shader and each extra pass shader from the dependency bytes. Image parameters use linked asset paths. The asset server gives them shared image handles and includes their loads when it holds a material. An explicit material file becomes a typed `Handle<GameMaterial>`. The project holds one `DefaultMaterial` handle across scenes.
Extraction uses that handle only on meshes without a file or a `StandardMaterial` marker.
Scene export preserves the choice. It omits the file for inheritance and writes `"standard"` for the marker.

The active scene can replace the project list of screen effects. The renderer uses two colour textures for each active stage.
It reads the shader bindings to decide if Full needs the depth and normal prepass or Standard needs sampleable depth.

The extract step shares the materials, load errors and mesh parameter overrides with the renderer. Naga gives the names, types and offsets of the uniforms. The game shader adds its parameter bindings to the material group. Each pass packs the shared parameter values at its own offsets. The renderer shares the default buffers and makes a separate set for each mesh with overrides. Forward, shadow and AO groups bind the texture slots that each pass reads. The pipeline cache checks asset versions and data identity. It validates the full pipeline set before it publishes a material as ready. The window host stores the renderer's `MaterialStates` snapshot in the world after each frame. The headless renderer can also give this snapshot.

Model inspection uses `phi_scene::inspect_gltf` for self-contained files and `inspect_gltf_with_reader` for files with external buffers. It reuses the loader's document validation, skin and mesh readers, weight normalization counts, animation channel reader and name-path binding. The report uses the source node tree and does not need a renderer or an AssetServer. The CLI and native RPC read local regular files through the asset folder reader. A model file and its data are not changed by inspection.

Scripts send a `preload` command for an asset or prefab path. The script layer expands prefab paths with `PrefabDocument::asset_paths()`, then holds the combined paths in the asset server. It updates the loading pause before the next fixed step. Each script session sends changed asset and prefab states at the start of a step. Only a successful step accepts that snapshot.


A scene or prefab can place a model node. Preparation checks the ready model and all its primitive assets before the scene changes. `ScenePrepareError::Assets` wraps `SceneError` from scene preparation or loading a prepared scene. Each instance root keeps a `ModelInstance` path. The loader makes one entity for each imported node. A node with multiple primitives gets child entities for them. Bones are ordinary node entities. Each skinned primitive has a separate `SkinnedMesh3D` component with its skin handle, model root and the joint entities of that instance. The export keeps the root overrides and omits the imported entities. Imported members keep the model root and original node name for export. The render extract step uses the propagated joint transforms and inverse bind matrices to give each visible skin a range of world-space joint matrices and posed bounds in the frame. The Basic renderer skins vertices from that range without a GPU dependency. Full and Standard upload the same matrices to one joint buffer, with a dynamic offset for each skinned draw. The forward, shadow and AO vertex stages share `material/vertex.wesl`. It calls `mesh_world` in `shaders/mesh_vertex.wesl`, then the material vertex hook.

Entity nodes can give `bone_attachment: { model, bone }`. The model is a named sibling model in the same scene or prefab. Before placement, preparation validates each reference and selects the first glTF node with the bone name in depth-first order. After placement, `set_parent(..., KeepTransform::Local)` makes the attached entity a child of that node. Its local 3D transform is an offset; when absent, the offset is the identity. The hierarchy propagates simulation and rendered bone poses to the attachment without another system. A mount cannot have a 2D transform, body or character body. The mount and its children despawn with the model.

Prefab expansion reorders the mirror to match the native child tree, including mounts. Scripts can also attach an entity with `setParent()`. Scene export puts each mount back beside its model, with its local offset and original file position. Imported model entities are not exported. A model attached directly by a script exports inside an entity mount.
If the model has skins or clips, the model root gets an `Animator` and each imported node gets an `AnimationTarget`. The target stores its animator entity, name path ID and rest transform. Synthetic primitive entities do not get targets. Clips from another ready file can bind to the same name path IDs. `SceneCommand::PlayAnimation` validates the clip, the speed, the loop flag and an optional time before it changes the animator. At least one clip track must match. Duplicate matching target paths give an error. Some unmatched paths give one warning per clip on each animator. Repeated play rechecks its binding when the clip asset version changes or its last matching target is removed.

A model placement can give markers in its `animator` field (scene version 23). Markers are names at clip times. `markers` holds the markers of the clips of the placed model, by clip name and then by marker name. `clip_files` holds the markers of the clips of other files, by file and then by clip name. These are the clips that `play` uses with `from`. A marker has one time or a list of times, in seconds. A prefab refuses a file, clip or marker name that it has two times. The model root gets an `AnimatorMarkers` component next to its `Animator`. The component keeps the markers of each clip in order of time and then of name. It also keeps a `MarkerSource`, which gives the prefab file or the current scene, and the JSON path of the placement. Before a scene changes, the scene and prefab loads check each marker against the ready clips. The clip must be in the file, and the time must be finite and from 0 to the clip length. A marker name must not be empty, and one marker must not have the same time two times. The placed model must have an `Animator`, and it must not be a key of `clip_files`. Each error gives the JSON path of the value. A prefab error also gives the prefab file. The asset paths of a scene or prefab hold each clip file, so a load waits for it. Scene export writes one time as a number and more times as a list. It leaves out clips and placements with no markers.

`AnimationPlugin` advances active clips at the end of `FixedUpdate`, after the scripts and before the physics step. So the physics step and the trigger hooks see the clip pose of the same step. See [ADR 0025](adr/0025-ragdolls-are-an-opt-in-plugin.md). A looped clip wraps; another clip holds its end pose. Speed zero holds the current time. Repeated play of a clip that is still playing updates its options and keeps its time. A clip that does not loop restarts at 0 when it has ended. If the call gives a time, use it. Hot reload keeps the clip handle. The next fixed step limits the clock to the new length. Missing channels use the target's rest transform. If sampling fails, that animator keeps its last simulation pose. Other animators continue. The engine gives one warning for each animator and clip.

The marker pass runs in each fixed step after the clocks move and before the poses. It writes `MarkerEvents`, the markers that the last fixed step passed. Each clock move gives a `ClockSpan` from the old time to the new time, with the number of wraps. There is no span at speed 0, for a clip of length 0 and for a finished clip that does not loop. A span includes its start. It includes its end only where a clip that does not loop reaches its end. A looped span fires the markers from its start to the clip end, all markers for each full cycle, then the markers before its end. Thus a looped clip fires its markers at 0 and at the end in each cycle, and a marker fires one time for each pass. A seek fires nothing for the skipped range, and a pause or a loading hold runs no fixed step. A marker after the end of a reloaded shorter clip does not fire, and a clip that a reload took away fires nothing. The pass gives one warning for each clip version or clip in these two cases. Events come in entity index order. In one clip they come in time order, and markers at the same time come in name order. A scene load clears `MarkerEvents`, as it clears `PhysicsEvents`. Only main clips fire. The base main clip and the main clip of each layer fire at any weight, and the outgoing clips of a crossfade fire nothing. A stopped layer has no main clip, so it fires nothing while it fades out. An event gives its layer name, or no name for the base. Its weight is the main clip weight times the layer weight, so a layer at weight 0 fires with weight 0. In one entity the base comes first, then the layers from the bottom to the top. The span rules come from Bevy 0.20.0 `bevy_animation`.

The main clip and the outgoing clips are in a `Playback`, which is `Animator::base`. A play of another clip with a positive crossfade moves the old main clip to the outgoing clips. Each outgoing clip keeps its own clock and speed. Its raw weight falls by one full weight per configured fade duration, as in Bevy. An interrupted main that starts fading at less than full weight thus reaches zero sooner. The countdown uses the remaining duration to avoid a residual weight at an exact fixed-step boundary. The latest outgoing clip takes its raw share of the remaining weight first, then the older outgoing clips do the same. The new main takes the remainder. A zero-duration transition removes all outgoing clips. Repeated play of a clip that still plays changes its options without a new transition. An ended clip that does not loop starts again. A positive crossfade blends its end pose into the new play. A new replay keeps the weight of earlier fades of that same end pose.

Each clip supplies its own pose, with rest transforms for missing tracks or channels. Translation and scale use the weighted sum. Rotations use a weighted quaternion sum with the signs matched to the first quaternion, then normalized. The render pose samples the same clips and interpolates their weights from the previous fixed step. An outgoing clip that reaches weight zero is removed from simulation but kept in the render history for that last step.

An `Animator` can also have named layers over its base. `SceneCommand::SetAnimationLayer` adds a layer or changes its bones or its weight from 0 to 1. Each bone name selects the first imported node with that name in depth-first order, as a bone attachment does. The `BoneMask` of the layer holds the target paths of those nodes and of all the nodes below them that the same animator moves. A model on a bone has its own animator, so it is not in the mask. `PlayAnimationArgs::layer` plays a clip on a layer with the same rules as on the base. At least one track of the clip must move a bone of the layer. Each layer has its own `Playback` and clock. For each target, the plugin samples the base, then each layer whose mask has the target, in the order that the layers were added. The pose below is the rest pose for the sampling of a layer, so a bone with no track keeps the pose below. The layer weight multiplies the clip weights of the layer, and the pose below gets the remainder. With no base clip, a bone of a layer starts from its rest pose. An outgoing clip of a layer can be nothing, which is the pose below. So the first clip of a layer fades in from the pose below, and `SceneCommand::StopAnimation` fades the clip out to it, with the same greedy weights as a crossfade. The clip that a stop or a play interrupts keeps its current weight. The greedy rule scales the older outgoing clips again, as in Bevy. When a layer stops with no base clip, its bones take the pose below in the next fixed step, so they do not keep the last pose of the layer. The base has no stop, and its first clip starts at full weight. The render pose mixes the layer weight between the last two fixed steps, as it does for the clip times and the fades. The animator state lists the layers. See [ADR 0017](adr/0017-animation-layers.md).

In `Update`, the plugin samples the clip at the simulation time minus the unused fraction of the last fixed step. It writes `RenderPose3D`, not the local transform. The one physics interpolation switch also controls animation interpolation. A pause or loading hold stops the clock and holds the render fraction. `phi_animation::write_poses` writes the exact simulation pose and removes the render poses for an immediate capture. See [ADR 0016](adr/0016-fixed-step-animation.md).

## Particles (`phi_particles`)

An effect file (`.vfx`) in `assets/` holds 1 to 16 named emitters. `EffectLoader` in `phi_scene` reads it into a `ParticleEffect` and checks each field. The `Particles` component of an entity holds the effect handle, `playing`, an optional seed, a `tint`, `despawn_when_done`, an `EmitterPatch` for each emitter by name and a private list of actions (`burst`, `clear`). A patch holds the values of one emitter for this entity only. Scene and prefab files keep the component as the `particles` field of an entity (scene version 21, see [RENDERING.md](RENDERING.md)). See [ADR 0019](adr/0019-cpu-particles-from-effect-files.md).

`ParticlesPlugin` adds `simulate_particles` to `PostUpdate`. It runs after `propagate_transforms` and before `extract_frame`, so it reads the world transforms of this frame. Its `dt` is `Time::delta`, or 0 while `Time::paused` is `Some`. Thus no particle ages or spawns in a pause. The `ParticleWorld` resource has one `EffectInstance` for each entity with `Particles` and a loaded effect. When the entity or its component goes, the instance goes in the same step. An `EffectInstance` has one `EmitterState` for each emitter. The `ParticleStore` of an emitter has one `Vec` for each particle field, as bevy_enoki. A stable removal keeps the spawn order.

One step of an effect does these things in this order:

1. The `clear` actions empty the stores.
2. Each emitter does steps 3 to 7.
3. **Prewarm.** An emitter is cold when it is new, and again when the effect does not play and the store of the emitter is empty. In the first step with time (not paused) in which the effect plays, a cold emitter runs for its `prewarm` seconds in equal steps of at most 1/30 s, as Godot `preprocess`. Godot runs one more step of 1/30 s, so its prewarm is a little longer than `prewarm`.
4. Each particle ages by `dt`. A particle goes when `age >= lifetime`.
5. The forces move each particle. With `diff = position - origin`, the force is `gravity + radial_acceleration * normalize(diff) + tangential_acceleration * normalize(cross(axis, diff))`, with a zero vector in place of a normal that has no length. Then `velocity += force * dt`, `velocity *= expf(-drag * dt)` and `position += velocity * dt`. Godot turns tangential acceleration around gravity and takes a fixed speed away for damping. Phi turns around `axis`, so sparks spiral with no gravity, and its exponential `drag` gives the same velocity at each step rate. Then `rotation += spin * spin_curve(life) * dt`, where `life` is `age / lifetime`.
6. If the effect plays and the emitter emits, the clock advances. A `duration` ends the emission, or `loop` starts a new cycle. A burst fires in the step that starts at or passes its time, so a burst at time 0 fires in the first step of each cycle. The rate gives `rate * active + remainder` particles, where `active` is the part of the step before the end of the duration. The fraction carries to the next step, as `spawn_remainder` of bevy_hanabi. Spawn `k` of `n` is born at `(k + 1) / n` of the active time and keeps the rest of the step as its age, as Godot `fract_delta`.

   **Path.** A moving emitter also gives `rate_per_unit * distance` particles, where `distance` is the part of its move in the active time. Each new particle starts from the pose of the emitter at its birth time, between the pose of the last step and the current pose. The position and the scale blend linearly, and the rotation blends by slerp. A transform with a scale of 0 or a shear, or a change to a mirror, keeps the current rotation and scale. So a fast emitter leaves an even line. A new `world` particle also gets `inherit_velocity` times the emitter velocity, `(current - previous) / dt`. `SceneCommand::SetWorldPosition`, `SceneCommand::ResetPhysicsInterpolation` and `SceneCommand::SetParent` with `keep_world: false` set a path reset on the `Particles` of the entity and of its descendants, and scripts reach these commands. A far jump with no reset fills the store to `max` at most, and a count that is not finite, from a jump of infinite distance, counts as 0. At the next step the previous pose is the current pose, so a teleport draws no line of particles and `rate_per_unit` counts no distance. A step with a `dt` of 0 has no path and no emitter velocity, so a move during a pause also counts no distance.
7. The `burst` actions spawn their counts at the end of the step, also when the emitter does not emit.
8. The step writes the `ParticlesState` component and the draws of the effect.

A new particle takes its lifetime, its start position in the emission shape, its direction, its speed, its start size, its start rotation and its start spin, in this order. Then the forces and the spin move it for its age, so a particle born inside a step moves for the rest of the step. The shape samplers copy Godot, with three changes. The sphere takes the cube root of a random value, so the ball is uniform, where Godot lerps from the centre. The ring has no height and no cone. The direction is uniform over the cap of the sphere within `spread_degrees` of `direction`, around the frame of Godot. Godot turns by two angles of up to `spread` each, which goes out of the cone at the corners.

**Space.** The simulation reads `GlobalTransform3D`, or `GlobalTransform2D` for a 2D entity. An entity with both uses `GlobalTransform3D`. The scale of the entity scales the shape. A `local` particle keeps its position and velocity in the space of the emitter, and `EffectInstance::transform` gives the world transform of the last step. So in local space `gravity` turns and scales with the entity, as in Godot. A `world` particle starts at the world transform of the emitter and then stays in the world. The full transform also changes its start velocity, so the scale of the entity scales the speed, and a scale that is not the same on each axis moves the velocity out of the cone of `spread_degrees`, as in Godot. The radial and tangential forces of a world particle use the world origin and axis of the emitter, and its `gravity` is a world vector, as in Godot. A new `space` from a new emitter value moves each live particle into the new space at the transform of the last step, with its velocity, size and 2D rotation, so the particles stay where they draw. An entity with a scale of 0 has no inverse transform, so its particles keep their values when they go back to `local`.

**2D.** On a 2D entity the particles use `x` and `y` at a `z` of 0, because the 2D `z` is a draw order. A sphere is a uniform disc, a sphere surface is a circle, a box is a rectangle and a ring lies in the screen plane. The spread turns the 2D direction by up to `spread_degrees` to each side, and a direction with no `x` and no `y` points along `x`, as in Godot. The axis is Z, and `gravity` has no Z.

No spawn makes the store hold more than `max` particles. A particle that ends inside its birth step does not go into the store, but it uses its seed. The file refuses a burst at or after the end of the `duration`. With no `duration`, the whole step is active and the clock stops after the last burst, so it keeps the precision of `dt`.

**Life values.** A curve blends linearly between its keys, and outside the keys the nearest key gives the value. A life value is the start value of a particle times its curve at `life`. A gradient blends each part of the colour in the same way.

**Outputs.** `ParticlesState` gives `playing`, `finished`, and the `name`, `emitting` and `count` of each emitter. An emitter can spawn again when the effect plays, the emitter emits and its `duration` did not end. An effect is `finished` when no emitter can spawn again and no particle lives. An emitter with no `duration` that emits can always spawn again, also with a `rate` of 0. So a one-shot burst effect needs a `duration` to finish. `SetParticles` with `playing: true` on a finished effect adds a `Restart` action. The next step then starts each emitter at the start of its cycle, with its prewarm, and the seeds of the next particles go on. When a finished effect has `despawn_when_done`, the step applies `SceneCommand::DespawnEntity`, and a refused command is a `SceneError` event, as in the scene command queue. The step skips an entity that the despawn of a finished parent removed. When the `Particles` component goes, its `ParticlesState` goes in the same step. When an instance starts, it takes the emitters of the effect with the patches of the entity, and each patched emitter gets the checks of an effect file. A patch for an emitter that the effect does not have, or a patch that makes a bad emitter, is not used. The first one goes to the log and to `ParticlesState.error`, with the entity name and id. `SetParticles` with `reset` removes all patches of the entity, also for unknown emitter names, so the error clears at the next step. The load error of the effect file comes before a patch error, with the entity name and id. When the file loaded, the first load error of its images comes next, from `AssetServer::linked_load_error`. After a failed reload the effect plays with the last good file, and the error stays until a load is ready. An effect that never loaded gets a `ParticlesState` with no emitters and its load error, and it draws nothing.

The `ParticleDraws` resource holds a `ParticleDraw` for each emitter with live particles, in entity and emitter order, and the `ParticleInstance` values of all draws. The instances of a draw are in spawn order and in world space, so the draw step applies the transform of the entity to `local` particles. A draw has the entity, the emitter index, the place (the `z` of a 2D entity or the world position of a 3D entity), the blend, the look (the shape, or the loaded image and its filter), the quad kind (`flat` with the unit X and Y axes of a 3D emitter, and a 2D `flat` as a billboard), the flipbook grid, `emissive` and its instance range. The extract step moves the resource into `FrameDesc.particles`, and sorts the instances of each `alpha` 3D draw far to near for the main camera (see [RENDERING.md](RENDERING.md#transparent-order)). The renderer puts the 2D draws between the sprites by `z`, then by entity (see [RENDERING.md](RENDERING.md#2d-particles)). An instance has the world position, the size, the colour (the gradient times `alpha` times `tint`) and the rotation in radians. The entity transform scales the size by the uniform scale with the same area (2D) or volume (3D), because a particle has one size. On a 2D entity the rotation of the entity also adds to the rotation of the particle. A `local` particle takes the scale and the 2D rotation of the entity in each step, as in Godot. A `world` particle takes them at its spawn, at the same time as its velocity, and keeps them. A `velocity` instance has the world velocity times `stretch` as its stretch axis, and each instance has its flipbook frame (see [RENDERING.md](RENDERING.md#flipbooks-streaks-and-flat-quads)). A `ribbon` draw gives its points with a tangent and a texture `u`, and no rotation and no flipbook frame (see [RENDERING.md](RENDERING.md#ribbons)).

**Same bits.** Each particle takes its random values in one fixed order from its own seed. `ParticleRng` copies `idhash` and `rand_from_seed` (Park-Miller) from Godot. The emitter seed is `idhash(entity seed + emitter index)`, and particle `n` gets `idhash(emitter seed + n)`. So a change of `rate` does not change the values of the other particles. An entity with no seed gets the next value of the `ParticleSeeds` counter of `phi_scene`. A scene or prefab gives it when it spawns the entity, in spawn order. A component that code adds gets it at the first step, in entity order. Export does not write this seed. So the time when an effect loads cannot change a seed, and a run repeats. The `f32` methods of `std` use the platform library on the desktop. So the shapes, the spread, the drag and the draw scale and rotation of the entity call the `libm` crate for `expf`, `sinf`, `cosf`, `cbrtf` and `atan2f`, as `phi_physics` does (see World Transforms). `sqrt` and `floor` are exact in IEEE 754, so `std` is safe for them. `crates/phi_particles/tests/simulation_bits.rs` states the bits of fixed cases.

## Scene Commands (`phi_scene`)

The RPC crate owns the schemas that validate the native methods and describe the MCP tools. The RPC server (`phi_rpc`) changes the scene through **`phi_scene::SceneCommand`**, so `phi rpc`, MCP (`phi_mcp`) and agents have the same operations. A later visual editor must use the same commands. The `audio.*` methods change the mixer through `phi_audio::apply_audio_command`, as scripts do (see the audio section below). A rejected command in the scene command queue sends a `SceneError` event. The `animation.play` method applies `SceneCommand::PlayAnimation` and returns the `AnimatorState`. With an explicit clip time, it calls `phi_animation::write_pose_for` and propagates transforms before it returns, with no simulation step. `animation.set_layer` and `animation.stop` apply `SetAnimationLayer` and `StopAnimation`. A stop with no crossfade also writes the pose at once. `animation.set_markers` applies `SetAnimationMarkers`, which makes the checks of a scene load and replaces the markers of one clip. `animation.markers` gives the markers with the file and the JSON path of their placement. A scene placement reads its file from `SceneSourcePath`. `animation.state` also gives `passed_markers` from `MarkerEvents`. An external clip file uses the same asset wait as a scene load and also waits for a reload. After a failed reload the last good data stays usable. The entity listing and tree give the animator state of each model root. The `particles.set`, `particles.clear`, `particles.set_emitter` and `particles.burst` methods apply `SetParticles`, `ClearParticles`, `SetParticleEmitter` and `BurstParticles`. `particles.set` with an effect file waits for the file as a scene load does. A command checks an emitter name and its new values only when the effect is loaded. `phi_particles` keeps the effect, the seed and the emitter values of each live effect. New emitter values change the live emitters and keep their particles. A new effect or a new seed starts the effect again. `phi_particles` also keeps the asset version of the effect file. On the desktop, `ProjectWatch` reloads a saved `.vfx`. A new version with the same emitter names changes the live emitters in the same way, and a new version with other emitter names or another order starts the effect again. The effect links its images, so a saved image reloads only the image, and the draw takes the new version. The entity listing and tree also give the `particles` field.

The scene loader does not use `SceneCommand` for each change, and the scripts spawn and remove their entities directly:

* `load_scene_into_world` checks the scene physics and replaces the scene in the `World`. Scene version 8 adds prefab placements. Version 13 adds sprite image paths, pixel regions and sampling filters. File paths resolve to image handles before a scene replaces the current world. Each root and child is a `SceneNode` that holds an entity, a prefab placement or a model placement. The loader links them with `set_parent` and sends `SceneLoaded` after all entities load. `SceneDocument` upgrades older scene files. An unknown field in any part of a scene file, such as the environment, a light, a transform, a script or a material, is an error that gives its path, so the engine does not ignore a misspelt or removed value. See [Scene File Versions](RENDERING.md#scene-file-versions).
* The loader checks all prefab paths and root properties before it removes the old scene. Placement overrides can change the fields of an existing Body, Collider2D, Collider3D, CharacterBody or Joint on the root. The loader checks the resulting physics fields and layer names before placement. It then places the prefab entities in depth-first order and marks each instance root with `PrefabInstance`.
* The bridge of `phi_script` spawns and removes the entities of the scripts in the `World`. Each change to the data of a script entity goes through `SceneCommand`. A spawn or a sync sends one `SceneCommand::SetComponents`. It has the name, the tag, the transforms, the sprite, the mesh, the lights and the views. The command resolves all of them before it changes the entity. So one refused component changes none. The mesh keeps the game material file of the entity. Physics, parents, main cameras and post-process use their own commands.
* Since script protocol 29, the wire sends sprite image paths, regions and filters in entity data, spawn and sync commands. Each step supplies the decoded image dimensions in `image_sizes`. The SDK uses these dimensions to check new regions.
* Script protocol 30 adds `play_animation`, the animator state (with its model path) in entity data, and a catalog of available clips. The bridge refreshes the catalog when the asset server revision changes. The catalog keeps the last good clips during a reload and after a failed reload. Live target path IDs travel with each animator when the targets change. Spawned prefabs give their model roots the same idle animator data and target IDs in the script mirror.
* Script protocol 31 sends sorted `dead_ids` for entities removed outside a script despawn and for spawns that Rust refused for a reason other than physics. It sends these IDs until a step succeeds. The runtime uses these changes to keep its set of Rust entity IDs.
* Script protocol 33 adds animation layers. The scripts send `set_animation_layer`, `stop_animation` and a `layer` in `play_animation`, and these go through `SceneCommand`. The animator state has its `layers` with a clip label for each layer, and the clip catalog has the node names of each model in `bones`, so the scripts check a bone at the call.
* Script protocol 34 combines removed entity IDs, animation layers and render textures. The shared `WireRenderData` fields serve entity snapshots, prefab nodes, spawn and sync commands. The script bridge checks the target and layer names before it changes entity data. The `views` step data gives scripts the two main cameras and the project view names. Main camera commands use the existing scene command bus with the optional layer selection.
* Script protocol 35 sends child links in place of world pose data. QuickJS and the browser use the same `__phiWorldTransform` call during the script phase. Rust keeps the global matrices for the phase. It converts a child pose on demand. The SDK shares the result between 2D and 3D reads until the next phase. A removed child can still read its last phase pose during `onDestroy`, even if the last update threw an error.
* Script protocol 36 adds `entity_updates`. Rust compares the world with a copy of the data that the scripts last had, and sends the transforms, render data and physics data that other tools changed ([ADR 0018](adr/0018-show-tool-changes-to-scripts.md)).
* Script protocol 37 adds the particles data. Entity data has `particles`, with the effect path, the play state, the tint, the state of each emitter and the error of a refused emitter patch. `particles_updates` sends the particles of the entities that changed since the last step, and `null` when an entity lost its particles. The scripts send `set_particles`, `clear_particles`, `set_particle_emitter` and `burst_particles`, and these go through `SceneCommand`.
* Script protocol 38 gives `clear` in place of `clear_color` in the main 2D camera data and in the 2D texture camera data. The value is `"sky"` or `{"color": ...}`, as for 3D cameras. Protocol 38 also adds `unlit` to the mesh data of spawn commands, sync commands and entity data.
* Script protocol 39 adds the `markers` phase. A `FixedLast` system of `ScriptPlugin` runs it when `MarkerEvents` has events. `marker_events` in the step data gives the events of the step, and the animator data gives the sorted marker names of each animator when they change.
* Script protocol 40 adds `font` to the interface data of texts and choices, a path of `[ui] fonts` or `null` for the engine font. The `size` of a text is a token or a letter height from 18 to 160. Layers have `bloom`, and texts have `emissive` and `outline` (`{ width, color }` or `null`).
* Script protocol 41 adds audio buses, the master volume and fades. `play_sound` has `bus` (a name of `[audio.buses]` or `null`) and `fade_in_seconds`, and `stop_sound` has `fade_seconds`. The scripts also send `set_sound_volume`, `set_audio_volume`, `set_bus` and `stop_bus`, and these go through `phi_audio::apply_audio_command`. The first step, each step after a change or after an audio command, and the step after a failed step have `audio` with the master volume, the buses and the sounds of the scripts. Each sound has `volume`, `playing` and `stopping` (true during a stop fade). A sound that ended is in the list one time with `playing: false`.
* Script protocol 42 adds the saves. `saves` in the step data has the names of the saves in `files` (also a save with no slot), all slots of the game in `slots`, the slots that changed in `changed`, and `unseen`, the saves that the store could not look for. The first step and each step after a change of the store have it, until a step succeeds. A changed slot has its state and, if the game can use its data, the version and the data as JSON text. The scripts send `write_save` and `delete_save`, and these go to the `Storage` resource (see [Files of the Player](#files-of-the-player-phi_storage)). After a step that failed, Rust calls `__phiTakeSaves()`, which gives these two commands of that step.
* Script protocol 43 adds the upgrades of saves. A slot in the first `saves` of a script session can have `backup`, with the state and the data that the slot gives without its main copy. The SDK runs the upgrade steps of the game. If a step fails, the SDK uses the backup and sends `mark_save_damaged` with the file, the slot and the reason. Rust logs the reason and calls `Storage::mark_damaged`. `__phiTakeSaves()` also gives this command.
* Script protocol 44 adds the save and the reset of the settings. `settings_save` in each step has the state of the last save (`none`, `saving`, `saved` or `failed` with a reason). The scripts send `save_settings` and `reset_settings`, and these call `SettingsActions`. `__phiTakeSaves()` also gives these two commands and `set_text_scale`, because a save writes the values that Rust has.
* Script protocol 45 adds the display. `display` in the step data has `supports`, `monitors`, `modes`, `current` and `change` of `DisplayControl`, with the names of the script API. The first step, each step after a change and the step after a failed step have it. A display call goes through `__phiDisplay` during the step. It changes a copy of `DisplayControl`, so the script gets the error at the call and reads the new state in the same step. The scripts also send `apply_display`, `confirm_display` and `revert_display`, and Rust runs these on the resource in the order of the commands, so a save after a confirm writes the new values. `__phiTakeSaves()` also gives these three commands, and `set_audio_volume` and `set_bus`, because a save also writes the volumes.
* Script protocol 46 adds the gamepad vibration. The scripts send `vibrate` with `low`, `high` and `seconds`, and `stop_vibration`. The SDK changes a `strength` into the two levels, so Rust has one form of a pulse. `vibration` in each step has the `status` and the `strength` of `Vibration`. A failed step loses both commands, because the SDK does not send them. The scripts also send `set_vibration` with the `strength` of the player. `VibrationStrength` checks it, and `__phiTakeSaves()` also gives it, because a save writes the strength that Rust has. `ScriptSession` stops the pulses after `onDestroy()` of a scene change and at a script reload.
* Script protocol 47 adds `windowMonitor` to `display`. It is `DisplayControl::window_monitor()`, the `id` of the item of `monitors` that has the window, or `null`. `DisplayControl` gives `null` for a monitor that is not in the list, so a script needs no check of its own.
* Script protocol 48 adds `body_poses_2d`. It has the ID, the position, the rotation and the velocities of each dynamic 2D body and each 2D character body under a parent, when they change. `body_poses` stays 3D. It also adds `interpolated_poses_2d`, with the ID and the last two positions of each root 2D body. `interpolated_poses` stays 3D. The scripts send `apply_impulse_2d` with an `impulse` of two numbers, and `at` with two numbers if the impulse acts at a point. `apply_impulse` has the same `at` with three numbers. They also send `reset_interpolation` for both dimensions.
* The interface commands of the scripts change `UiTree` (see "Game Interface" below).
* `Scene.change()` loads a scene from `SceneLibrary` at the start of the next frame (see "Projects in Memory" below).

`render.set_display`, `render.confirm_display` and `render.revert_display` of RPC and the display commands of the scripts change the `DisplayControl` resource of `phi_render` and use no `SceneCommand`. The display settings belong to the window of the player, not to the scene, and `phi_scene` cannot use the types of `phi_render`. `render.graphics` reads the game's `GraphicsSettings` resource. `render.set_graphics` changes the same resource, and the extract step copies it into `FrameDesc`. These settings are not scene data. `render.level` reads `RenderInfo` and can change `RenderSettings`. The window host makes the GPU device for the new level and puts its active information in the world. The host also writes the `FrameStats` resource after it submits a frame for presentation. The graphics query uses its adapter capabilities to report the effective sample count and FXAA setting. `render.stats` reads it, and the extract step gives the renderer a separate debug layer in `FrameDesc` when the player enables the stats overlay.

## Physics Data (`phi_scene`)

A scene file with physics fields must declare version 7. It can give an entity a `body`, a `character_body`, a `collider2d` or a `collider3d`. The loader puts these fields in the world as components, and the export writes them back. A missing field leaves the entity without that component.

A character body needs a collider and cannot share an entity with a body. An entity can have a collider in only one dimension. The collider must match the dimension of the transform when the entity has one transform. Physics values must be finite. Shape sizes must be positive. Collider material values, body damping and the character step and snap lengths can be zero or greater. The character safe margin must be positive. The maximum floor angle is from 0 to pi/2. The points of a polygon must follow the boundary of a convex area. Capsule and cylinder heights are full heights. A capsule needs a height at least equal to its diameter.

Each entity is in one physics world at most. `physics_dimension` gives this world:

| Entity | World |
| --- | --- |
| `collider2d`, with `transform2d` or no transform | 2D |
| `collider3d`, with `transform3d` or no transform | 3D |
| `collider2d`, with only `transform3d` | None. The loader refuses it. |
| `collider3d`, with only `transform2d` | None. The loader refuses it. |
| `collider2d` and `collider3d` | None. The loader and `scene.spawn` refuse it. |
| One collider and both transforms | The dimension of the collider. Physics does not touch the other transform. |
| A body with no collider and `transform3d` | 3D, also when it has both transforms |
| A body with no collider and only `transform2d` | 2D |
| A body with no collider and no transform | None |

Here, a body is a `body` or a `character_body`. `scene.spawn` gives each collider the transform of its dimension, so an entity with one collider and only the other transform gets both transforms. If Rust code or a tool makes a refused mix at run time, physics passes over the entity. It then logs one warning for the entity, with the path of names and what to change. The warning comes again only after the entity was correct in between. Only the 3D world gives the warning for both colliders, so a game with both physics worlds gives it one time.

A `collider2d` without its own body belongs to the nearest body above it in its chain of 2D transforms. It cannot join a 3D body. So the loader refuses a prefab or a scene in which this nearest body is 3D, for example because it has both transforms. The check of a scene sees the prefabs as the scene places them, because a placement can add a transform to the root. The error names the child and the body, and for a prefab also the file. `SceneCommand::SetBody`, `SetCharacterBody`, `SetCollider2D` and `SetCollider3D` check the bodies above the entity and the colliders below it with the same rule. A script, or a new parent, can still make this mix at run time, and `scene.export` then writes a file that the loader refuses. At run time, physics passes over the 3D body, so the child joins the next 2D body above it. Without such a body, the child is a static collider of its own. At run time, physics also logs one warning for each such collider. The warning gives the path of names to the collider, the body, and the same advice as the loader error. It does not come again in the next steps. It comes again only after the tree was correct in between. The same rule is true for a `collider3d` without its own body. It belongs to the nearest body above it in its chain of 3D transforms, and it cannot join a 2D body there, because a 2D body can have both transforms. The loader, the commands and the physics warning use this rule in the same way. Their advice is to give the collider its own body, or to move it below a 3D body.

The loader checks each collider's layer list and mask against `CollisionLayerNames`. `CollisionLayerNames::new` and the project loader reject invalid names with the same rules. The default layer is `default`. An empty layer list selects the first layer. An omitted mask selects all layers, and an empty mask selects none. A load error gives the path of the field, such as `entities[0].children[1].collider3d.mask[1]`.

### Joints

The `joint` field joins the body of its entity to the nearest body above it, in 2D or 3D. The other body can be a `body` or a `character_body`. The search goes up the chain of transforms, as for a collider without its own body. The 3D physics makes all four kinds. The 2D physics makes no joints yet, so a 2D joint holds no body today.

```json
{
  "name": "Panel",
  "transform3d": { "position": [0.6, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
  "body": { "kind": "dynamic" },
  "joint": { "kind": "hinge", "anchor": [-0.3, 0, 0], "axis": [0, 0, 1], "limits_degrees": [-80, 10] }
}
```

| Field | Kinds | Value |
| --- | --- | --- |
| `kind` | All | `fixed`, `hinge`, `ball` (only 3D) or `slider` |
| `enabled` | All | `false` for a broken joint. The default is `true`. |
| `anchor` | All | The joint point in the space of the entity: 3 numbers in 3D, 2 numbers in 2D. The default is the origin. |
| `axis` | 3D hinge, ball, slider | A direction in the space of the entity. Its length has no effect. A 3D hinge and a slider need it. A ball has `[0, 1, 0]` as the default. |
| `limits_degrees` | Hinge | The smaller and the larger angle, from -180 to 180 |
| `limits` | Slider | The smaller and the larger distance |
| `swing_degrees` | Ball | The largest angle between the two axes, from 1 to 180 |
| `twist_degrees` | Ball | The smaller and the larger angle around the axis, from -180 to 180 |
| `rest` | All | The pose with each angle and distance at 0: `position` and `rotation` in the form of the transform of the entity, in the space of the other body |

A joint without a limit moves freely. Without `rest`, the pose of the entity when it loads or spawns is the rest pose. `scene.export` writes `rest` only when the entity is not in this pose. So a door that is half open in the export keeps the zero of its limits. The rest pose does not count below another body, so an export after such a change has no `rest`. The world has the field as the components `Joint` and `JointRest` of `phi_scene`.

The loader, the spawn of a prefab and the commands check the joint and the two bodies. An error gives the path of the field, such as `entities[0].children[0].joint.limits_degrees`. A prefab can have a joint with its other body above the placement. So the check of a prefab file does not ask for the other body, but each placement and each spawn does. `SceneCommand::SetBody`, `SetCharacterBody`, `SetCollider2D` and `SetCollider3D` refuse a change that takes a body away from a joint. A script, a new parent or Rust code can still take one of the two bodies away in a running game. The joint then has no effect, a 3D joint logs one warning, and `scene.export` writes a file that the loader refuses. It works again when a body comes back.

Each physics step first sets the rest poses, then the joints (`phi_physics/src/dim3/joints.rs`):

* The rest pose belongs to one other body. If a joint gets another body above it, or if Rust code adds a `Joint` with no `JointRest`, the pose of that moment is the new rest pose.
* A new joint holds the two bodies where they are at that moment, so it gives them no speed. The rest pose gives only the zero of the free angles and distances. The same is true for a joint that a game sets to `enabled: false` and on again: it does not pull the bodies together. If the pose is outside a limit, the joint moves the bodies back to the limit in some steps.
* A new limit changes the joint and keeps its place. A new kind, anchor, axis, other body or scale makes a new joint, and the two bodies keep their poses.
* A change wakes the two bodies. A joint with no change lets them sleep.
* The anchor, the axis and the limits of a slider are in the space of the entity, so they include its scale and its mirror.
* One of the two bodies must be dynamic. Two bodies that physics does not move get no Rapier joint.
* Joined bodies never touch each other (see below).
* Each body with a joint gets 4 more solver iterations, because a chain of light and heavy bodies needs them.

Some pairs of bodies never touch (`phi_physics/src/shared/excepted_pairs.rs`): the two bodies of each enabled joint, and each body with the bodies in its `CollisionExceptions`. An engine plugin writes this component of `phi_scene`. It has no form in a scene file or in a script. The rules are:

* Each sync reads the pairs, in 2D and 3D. A change of a pair wakes its bodies.
* The physics step reads them in a contact hook of Rapier. Only the colliders of these bodies have the hook flag. The hook is also necessary for joints, because the sweep of Rapier for fast bodies does not look at a joint. Rapier calculates all contacts of these bodies again in each step. For a body of 15 parts, this costs about 0.01 ms.
* `moveAndSlide()` does not see the other body of a pair. It is no wall, no floor and no platform for the character.
* Rays, shape casts, overlaps and sensors find both bodies.

### Physics rigs

A model placement in a scene or a prefab can have a `physics_rig` field. It gives bodies with joints on the bones of the model, for hit boxes and ragdolls. Today the parts are kinematic hit boxes that follow the clip. Each prefab has its own copy of its rig for now.

```json
{
  "name": "Body",
  "model": "assets/models/characters/harrow.glb",
  "physics_rig": {
    "layers": ["enemy_parts"],
    "mask": ["world", "enemy_parts"],
    "parts": [
      { "bone": "Hips", "shape": { "capsule": { "radius": 0.16, "height": 0.44 } }, "mass": 14 },
      {
        "bone": "LeftArm",
        "shape": { "capsule": { "radius": 0.06, "height": 0.4 } },
        "offset": [0, 0.2, 0],
        "mass": 2.5,
        "joint": { "kind": "ball", "swing_degrees": 105, "twist_degrees": [-125, 15] }
      }
    ]
  }
}
```

| Field | Value | Default |
| --- | --- | --- |
| `layers` | The collision layers of the parts, one or more | Required |
| `mask` | The layers that the parts touch. It can be empty. | Required |
| `linear_damping` | 0 or more | 0.4 |
| `angular_damping` | 0 or more | 1.7 |
| `parts` | The list of parts. It can be empty. | Required |
| `parts[].bone` | The name of a node of the model | Required |
| `parts[].shape` | A shape of `collider3d` | Required |
| `parts[].offset` | The centre of the shape in the space of the bone | `[0, 0, 0]` |
| `parts[].mass` | More than 0, in kilograms | Required |
| `parts[].joint` | A 3D `joint` with no `rest` and not broken. It joins the part to the nearest bone above it that has a part. | None |

A bone name selects the first node of the model with that name in depth-first order, as a bone attachment does. A heavy robot and a rag need different damping, so the damping values are fields.

The load of a scene, the spawn of a prefab and `spawn_model` check the field with the loaded model, before an entity of the scene or the prefab exists. An error gives the path of the field, such as `prefab prefabs/enemies/harrow.pfb: root.children[0].physics_rig.parts[3].bone: assets/models/characters/harrow.glb has no bone LeftArn. Did you mean LeftArm?`. Two parts on one bone, a joint on a part with no part above it, a mass of 0, a wrong shape or joint, no layers and an unknown layer are errors too. A rig with parts needs `ragdoll = true` in `[plugins]` of `phi.toml`, because `RagdollPlugin` inserts the resource `RagdollsEnabled` that the checks read. The field needs scene version 24. The model root keeps the field and the file and JSON path of its placement in the component `PhysicsRig`, and `scene.export` writes it back.

When Phi places the model, each bone with a part gets these components, before a script or a system sees the bone:

* `Body` with `kind: kinematic` and the damping of the rig. The physics sync moves it to the pose of the bone, so it follows the clip in the same step.
* `Collider3D` with the shape, the offset, the layers and the mask of the rig.
* `Joint` if the part has one. Its rest is the pose of the model at the placement, and its other body is the nearest bone above with a part. Two kinematic parts get no Rapier joint, but the joint makes them a pair that never touches (see [Joints](#joints)).
* `RigPart { model, mass }`, with the model root and the mass of the part.

A part keeps its mass at each scale. The physics world gives the collider of a part the mass of `RigPart` in place of its density, so the inertia follows the mass and the scaled shape, also when the scale of the model changes in a running game. A collider on a bone with no body, such as a helmet, joins the body of the nearest part at or above its bone. It keeps its own density, so the body has the mass of the part and the mass of the helmet.

A ray with the layer of the parts gives the bone entity. The expanded nodes of a prefab have the same components, so a script sees the parts in the phase of its `spawnPrefab()`. A script, RPC or MCP cannot change the physics of a part. A change gives `entity 12.body: entity 12 is the part LeftArm of a physics rig. Change the physics_rig field of its model.` A value with no change passes, because a script sends the values of a new prefab back. The density of a part has no effect, so a change of it is also an error. `scene.export` writes the model node with `physics_rig` and never the components of the parts.

## Fixed-Step Physics (`phi_physics`)

The files in `src/shared` have no dimension. They use the neutral names of a module `dim`, for example `Vect` and `Collider`, and never name a Rapier crate or a type of one dimension. `src/dim/dim_2d.rs` and `src/dim/dim_3d.rs` are this module for each dimension. They have all that differs between 2D and 3D: the types, the Rapier crate (`rapier2d` or `rapier3d`), the shapes, the maths of the transform chain, and the name of the character call in errors. `src/dim2.rs` and `src/dim3.rs` compile the shared files with their `dim` and have the unit tests of their dimension. The project settings are one file for the crate. `lib.rs` gives the public types the names of their dimension, for example `PhysicsWorld2D` and `PhysicsWorld3D`. The 3D errors `PhysicsQueryError` and `CharacterMoveError` have no dimension in their names. The 2D errors are `PhysicsQueryError2D` and `CharacterMoveError2D`.

The project loader adds `Physics3DPlugin` and then `Physics2DPlugin` before the scripts on the desktop and in the browser. The two worlds do not see each other. The text below names the 3D types. Where it gives no rule for 2D, the 2D world does the same with the 2D types.

In 2D, bodies fall, collide, rest and write their transforms, sensors give their events, and scripts move characters with `CharacterBody2D.moveAndSlide()`. The scripts send the request of a 2D character move as `{ "2d": { "op": "move_and_slide", ... } }`, with a position of two numbers and a rotation of one angle in radians. `phi_script` reads it with the request types that it compiles for each dimension.

A rectangle takes the scale of each axis. A circle takes the larger of the two. A capsule takes the x scale for its radius and the y scale for its height, and it is never shorter than two radii. A polygon multiplies each point by the scale. The order of its points can be with or against the clock. A point on a straight edge has no effect. The default rectangle has `half_extents` of `[1.0, 1.0]`, and the default radius of a circle is 1. A sprite with an image goes from -1 to 1 at a scale of 1. So the default rectangle covers it, and the default circle touches its edges. A sprite with a shape and no image draws smaller (see [RENDERING.md](RENDERING.md)).

A game can turn a sprite around with a negative scale. A rectangle, a circle and a capsule then keep their collider, and it only moves to its new place. A polygon gets a new collider if its scale has another sign. In both cases, a sensor gives no event if the entity stays inside it.

A polygon has no collider if its scale makes it as thin as a line, for example a scale of `[1, 0]`. It gives one warning, and a new one only after the collider was correct or absent in between. Its body stays, and with no other collider it has a mass of 1.

A 2D body keeps the angle that the game gave until it turns, for example 3 pi / 2. After a turn, physics writes the angle from -pi to pi, so the number can change by a full turn in one step. A difference of up to 1e-4 radians counts as no turn. Most bodies that fall or that something hits do turn a little, so give `lock_rotation` to a body that must keep its angle.

Before and after `FixedUpdate`, the plugin collects entities with `Collider3D`, `Body` or `CharacterBody`. It reads each candidate once and uses the current parent chain. It inserts bodies into Rapier in entity index order.
It steps Rapier in `FixedPostUpdate`. A static child follows its parent at each sync, without velocity. A kinematic child moved in a fixed script phase uses the next kinematic position, so its motion can push other bodies. A kinematic body below a bone attachment does the same when the clip pose of `FixedUpdate` moves the bone. Phase-start edits are teleports and queries see the new pose. Movement inherited from a simulated ancestor after writeback remains the next kinematic target instead. Dynamic and character children keep their independent world poses. The plugin multiplies local rotation quaternions from the root down, even under shear. A negative scale mirrors each rotation below it, so a rotation `R` below a mirror `M` counts as `M R M`. It writes local transforms from the parent inverse, with parents before children, then puts the poses in `BodyPoses3D` in entity index order. The script session sends the changed poses and velocities in its next phase, in `body_poses` for 3D and in `body_poses_2d` for 2D. The runtime updates the shared values before it calls the game scripts. A singular parent disables its 3D physics child until the parent has an invertible transform. Each disabled body gives one warning. It gives one more only if its parent becomes invertible and then singular again. Impulses for a disabled body are rejected or cancelled if the parent became singular after the command.
`SceneCommand::SetPhysics` checks the physics fields of a script spawn or sync. `SceneCommand::ApplyImpulse` checks the entity and puts the impulse in `BodyImpulses3D` until the next fixed step. `SceneCommand::ApplyImpulse2D` does the same with `BodyImpulses2D` for a 2D body. Each impulse can have a point in the world. The physics plugin updates mass properties and applies the impulses after sync and before Rapier steps, at the point or at the centre of mass. It cancels an impulse if the body is gone or is no longer dynamic. `SetBody`, `SetCharacterBody`, `SetCollider2D` and `SetCollider3D` set one whole component or remove it. They refuse what a scene file cannot keep, such as the physics of a model. A rejected physics spawn sends its script ID in the next accepted step so the runtime removes that entity.
A 3D collider without a body joins the nearest ancestor 3D body in its 3D transform chain as a separate collider on that rigid body. The collider keeps its entity ID, shape, layers and sensor flag. It uses the relative pose to the body and its world scale. A group without a 3D transform stops the chain. The body-frame stretch keeps unchanged child parts stable during rigid ancestor movement. When a part is removed, its collider is removed without replacing the body or the other parts. Rapier calculates mass from all parts. A body without any parts has unit mass.
Before a script phase, the session syncs the two physics worlds with the scene. It takes both worlds and the entity ID maps into the call slot. The host installs `__phiPhysics(requestJson)` in QuickJS or in the page. A request has its dimension on the outside, for example `{"2d": {"op": "intersect_ray", ...}}`, and it goes to the world of this dimension. `physics_calls/dim2.rs` and `physics_calls/dim3.rs` compile one file with the request types, as `phi_physics` does. The session puts both worlds back after the phase, also if the script fails.

The typed `PhysicsWorld3D::intersect_ray` method uses Rapier's query pipeline. The query BVH uses current collider bounds and does not change the simulation's collision pairs. The first query builds this BVH from the collider handles. Queries reuse it across phases and fixed steps. Adding or removing a body, changing its kind or pose, or editing a collider invalidates the tree. Damping and gravity changes alone keep it. A scene load discards the tree. Ray and shape queries share their layer and entity filter. Shape overlaps give unique entities in entity index order. The script bridge maps its entity IDs to world IDs and back.

The caller of a query gives the name of its call. So an error names `Physics.intersectRay` for a script and `physics.ray_cast` for a tool. The query tools of `phi_rpc` sync the physics world with the scene before each query, and they run no step. They also work in a paused game and in a game with no scripts. `physics/dim2.rs` and `physics/dim3.rs` compile one file, as in `phi_script`. `physics.apply_impulse` uses the same scene commands as the scripts. `physics.set_settings` replaces the `PhysicsSettings` resource of the running game and does not write `phi.toml`.

Each moving root 3D body has an `InterpolatedPose3D` component with its last two fixed poses, and each moving root 2D body has an `InterpolatedPose2D`. Physics records the initial pose before the first fixed move. It advances the pose history after each fixed step. It does not change the authoritative simulation pose for rendering.

`Time::fixed_fraction()` is the ratio of the remaining frame time to the fixed step time. The render transform pass uses this fraction to blend the two poses when interpolation is enabled. The script session sends eligible root body poses and the interpolation setting with the fraction. Thus the scripts can read the same render position without a physics transform change. `SceneCommand::UpdateEntity` resets both poses when it changes the position or the rotation of the body. A script that teleports a body calls the reset itself. `SceneCommand::SetPhysics`, `SetBody`, `SetCharacterBody`, `SetCollider2D` and `SetCollider3D` remove the poses of a body that no longer moves. An explicit reset marks a physics teleport until the next fixed step. The physics sync clears kinematic velocity for that move.
The same call slot runs Rapier's kinematic character controller during a fixed script phase. The request gives the current local script position and rotation, world velocity and character settings. Steps and ground snap use the current settings in engine units. The scene and movement request share one settings type and validation. Rust uses the parent snapshot to move and collide in world space. The controller casts the collider without changing the snapshot. Each cast goes through `cast_with_margin`, which keeps the safe margin along the normal of the surface (see [ADR 0013](adr/0013-rapier-physics.md)). A character with `motion_mode` floating does not use the controller for its move. The controller only pushes it out of an overlap, with no step and no snap. Then `crates/phi_physics/src/shared/floating.rs` moves it with the rules of Godot's `_move_and_slide_floating`: each hit is a wall, the velocity does not change, and one move has up to 4 slides in 2D and 6 in 3D. Both moves return the new local position, world velocity and typed world-space slide collisions. The runtime applies the result to its entity before the script continues. The normal entity sync sends the position to the world.


A direct edit to a body sets its pose and clears its velocity. A body that changes from kinematic to dynamic is the exception. It keeps the velocity of its last step, also after an edit of its pose before the next step. A change that the sync before `onFixedUpdate` sees gives it the world pose of its transform. In the sync of the step, it keeps its last world pose if its parent and its local pose are the same, because its velocity has the motion of the parent. `PhysicsTeleport3D` and `PhysicsTeleport2D` of an entity also count for the kinematic bodies below it, and for each body below it that became dynamic or left its parent after the last step. These bodies get the new pose and no velocity. The teleport does not count for a character body below the entity. A script that moves a kinematic body in the fixed step sets its next Rapier pose. Rapier gives that body a velocity for the step.
A scene load clears the 2D and 3D body poses and pending impulses and changes the scene revision. Physics starts a new Rapier world when the revision changes.

```toml
[physics]
gravity = [0.0, -9.81, 0.0]
gravity_2d = [0.0, -9.81]
layers = ["world", "props"]
```

`gravity` is for the 3D bodies and `gravity_2d` is for the 2D bodies. They default to the values above. A change of `gravity` or `gravity_2d` in a running game applies from the next step, and it wakes the dynamic bodies of that dimension. A root with a 3D collider is fixed by default. With no transform, it starts at the origin.
The entity scale changes the collision shape. A negative scale is a mirror. It also mirrors the collider offset, and the position and the turn of each entity below it, so a collider stays at the place of its mesh or its sprite. A shape cannot have a shear, so with a shear the collider is only near its mesh. A body that turns keeps its collider if each entity above it has the same scale on each axis. The signs can be different. Below a parent with different scales on its axes, a turn of the body, or of an entity between the body and that parent, changes the shape of the body. A turn of only that parent does not. Then the body gets a new collider in each step of the turn and loses its contacts, so it possibly does not come to rest. Give such a scale to the entity with the mesh and the collider, and not to a parent of a body that turns. A 3D dynamic body without a collider has unit mass.
The names in `layers` select up to 32 bits in order. The default is `["default"]`.
Rapier uses a symmetric collision rule. The mask of each collider must include a layer of the other collider.
Sensors enable all active collision types and collision events. Rapier's `ChannelEventCollector` gives the events of each fixed step. Phi keeps old collider handles until Rapier gives the exit events, maps them to live entities, and sorts by kind and entity index. `PhysicsEvents` holds the resulting events. The physics plugin clears it in `FixedUpdate` and only adds events in its step, so an event that another system adds between the two stays for that step. The script plugin calls its physics phase in `FixedPostUpdate` only when that resource has events. It sends each event to the two entities. A scene load clears the event resource and the collector.
See [ADR 0013](adr/0013-rapier-physics.md) for the Rapier version and the determinism settings.

## Render texture and view layer declarations

The project manifest can declare render textures and view layers in `phi.toml`.

```toml
[render]
view_layers = ["portal", "minimap"]

[render_textures.portal-view]
scale = 1.0

[render_textures.minimap]
size = [256, 256]
```

A render texture has one size rule. Set a window fraction from 0.1 to 2 or two positive pixel dimensions. The default scale is 1. A texture cannot have both rules. `RenderTextures` in `phi_scene` assigns project-local IDs in sorted name order.

`LayerNames` checks the names of both collision and view layers. `ViewLayerNames` reserves bit 0 for `default` and assigns the next bits in manifest order. A project can add up to 31 unique view layer names.

The project inserts both resources on desktop and web. `phi types` gives the names to TypeScript as `RenderTextureName` and `ViewLayerName`. A `TextureCamera2D` or `TextureCamera3D` component draws into a named texture. Phi changes the names in scene and prefab files to texture IDs and view layer masks. A material map or sprite image can hold an image handle or a render texture ID. The prepared scene checks that the texture settings and view layer names did not change before it loads.

A `ViewLayer` stores one project-local layer index. A model placement gives its layer to each imported mesh. An entity without this component uses `default`. The file cameras use `ViewLayerSelection` and the live cameras use `LayerMask`. Each file and live camera share the same definition of their other fields.

`FrameDesc` extracts active views in camera order and entity ID order. It carries the texture size rules so the renderer can apply them to the actual output size. The extract step gives each mesh and sprite its layer bit and each camera its mask. Each view draws only meshes or sprites with a bit in its mask. Lights ignore view layers. The GPU renderer keeps hidden shadow casters in the main buffers for the shared shadow atlas. Visible meshes get buffer space first. Material and sprite groups bind image or render texture views. A change in a texture view replaces its cached group. After the layer filter, a texture view skips meshes and sprites that sample its target. The extract step supplies the entity names for this error. The GPU renderer uses separate camera and instance buffers for each view. The `ViewCamera` type selects the 2D or 3D pass in one draw loop. A 3D texture camera can have a world `ClipPlane`. The extract step makes a camera-space `ViewClipPlane`. `TextureView3D::projection` applies the plane to the shared perspective with depth from 0 to 1. Invalid planes skip their view. See [3D texture cameras](RENDERING.md#3d-texture-cameras), [2D texture cameras](RENDERING.md#2d-texture-cameras) and [View layers](RENDERING.md#view-layers).

RPC `render.textures` reads the ordered frame views and size rules. The optional `render_texture` in `render.capture` selects the target readback in the headless GPU renderer. It uses the shared tone map and PNG encoder. MCP and the CLI send the same arguments to RPC.

## The Entity Tree (`phi_scene`)

An entity can have a parent and children, in 2D and 3D. [ADR 0012](adr/0012-entity-tree-and-prefabs.md) records the design. The tree is scene data, so it is in `phi_scene` and not in `phi_core`.

* **`ChildOf`** is on each entity that has a parent. **`Children`** is on each entity that has children, in their order. Other crates can read the two components. Only the functions of the `hierarchy` module of `phi_scene` can make them, and other code cannot clone them. Other code must not move them with `World::remove_component` and `World::insert_component`. Thus a parent always has each of its children in `Children`, and each child has a `ChildOf` that points to its parent.
* **`set_parent(world, child, parent, KeepTransform::Local)`** puts the child at the end of the children of the parent, also when the parent is the same as before. A parent of `None` makes the child a root. The function refuses a parent that is the child or one of its descendants (`HierarchyError::Cycle`), a child that does not exist (`EntityNotFound`) and a parent that does not exist (`ParentNotFound`). `KeepTransform::Local` keeps the local transform of the child. `KeepTransform::World` keeps its world transform. Rust calculates a new local transform from the inverse of the world transform of the new parent. If that world transform or the world transform of the child has a scale of zero, or a scale so small that the matrix cannot be inverted, the function refuses the change (`SingularTransform`), and the tree and the transforms stay as they were.
* **`despawn_tree(world, entity)`** removes the entity, all its descendants and the link from its parent. It removes each child before its parent.
* **`ancestors(world, entity)`** and **`descendants(world, entity)`** walk the tree without recursion, so a deep tree cannot overflow the stack. `descendants` gives the entities depth-first, in child order.

Each engine crate must remove an entity with `despawn_tree`. `SceneCommand::DespawnEntity` (and thus RPC and MCP), the `despawn` command of the scripts and the scene loader use it. `World::despawn` of `phi_core` removes only one entity. If code removes a parent with `World::despawn`, its children stay. The hierarchy functions skip a parent or a child that is not alive, so the children of a removed parent are roots for `ancestors`.

The script step includes the parent ID of each new entity. Rust assigns the script IDs in depth-first child order. The SDK links the entities before their components start. Script blueprints can create new trees. A script queues `SceneCommand::SetParent` after its local transform changes. Rust uses the same hierarchy operation for all callers.

### World Transforms

Rust is the only place that calculates world transforms ([ADR 0012](adr/0012-entity-tree-and-prefabs.md)). The design comes from Bevy's `bevy_transform`.

* **`GlobalTransform3D(Affine3A)`** is the world transform of an entity with a `Transform3D`. It is an affine matrix, so a rotated child of a parent with a non-uniform scale gets its shear.
* **`GlobalTransform2D { affine: Affine2, z }`** is the world transform of an entity with a `Transform2D`. The world `z` is the sum of the `z` values on the path from the root.
* **`propagate_transforms(world)`** writes both components from the roots down. It substitutes the blended local render poses of interpolated bodies, so every child follows the shown parent. It removes a world transform when its local transform is gone. `ScenePlugin` runs propagation in `PostUpdate`, after the UI and before audio and frame extraction. The extract step reads the world transforms from this pass. The scene loader also runs propagation before the first frame.
* **The chain stops** at an ancestor without a transform of the same kind, or that is not alive. A 3D entity under a parent without a `Transform3D` is a root for its 3D world transform. Give a group entity a transform, so that its children move with it.
* **`world_transform_3d(world, entity)`** and **`world_transform_2d(world, entity)`** calculate the world transform now, from the local transforms of the entity and its ancestors, as Bevy's `TransformHelper` does. Use them where the world changed after the last `propagate_transforms`. They never use interpolation. Both traversals multiply from the root down.
* **`ScriptSession::step`** calls `propagate_transforms` before fixed update and update. The runtime gets changed child transforms as positions, rotations and scales. `SceneCommand::SetWorldPosition` uses the current parent's inverse to set the local position. It keeps the local rotation and scale.
* **A reparent with `KeepTransform::World`** cannot keep a shear, because a local transform has no shear. A rotated child under a parent with a non-uniform scale has a shear in its world transform. After the reparent, such a child can change its shape and its area, not only lose the shear. The kept rotation is a unit quaternion. A matrix shows only if the number of its mirrors is odd, not on which axes they are. So the new local scale gets its signs from the transform chains, as the 2D and 3D physics do. On each axis, the sign is the world sign of the child times the world sign of the new parent. A world sign is the product of the signs of the local scales from the entity to its root, and a zero is no mirror. Thus a child with a scale of (1, -1) keeps (1, -1) and its angle, and does not get (-1, 1) and a half turn. With no mirror, or with a mirror only on x, the result has the bits of the glam decomposition.

The desktop and the browser must give the same bits for each transform, so the workspace turns on two features of `glam`:

* **`scalar-math`**, because the SSE2 and NEON code of `glam` adds the terms of a quaternion product in another order than the scalar code of the web build. The affine products, the inverse and the split into scale, rotation and translation give the same bits in the two codes.
* **`libm`**, because the platform libraries (glibc, macOS, MSVC) give other bits of `sin`, `cos` and `atan2` than the `libm` crate of the web build.

`crates/phi_scene/tests/world_transform_bits.rs` states the bits of fixed cases on the desktop.

## Game Interface (`phi_ui`)

`phi_ui` depends on `phi_core`, `phi_input` for UI actions and `phi_scene` for texture links. It uses `taffy` (MIT) for layout and `cosmic-text` (MIT or Apache 2.0) for text. It also uses `unicode-script` (MIT or Apache 2.0) for the `Script` type of the cosmic-text `Fallback` trait, because cosmic-text 0.19 does not export it. It is the version that cosmic-text uses. `serde` reads the element properties of script commands. It does not use `wgpu`, so all its tests run without a GPU.

* **`UiTree`**: The resource that holds the interface elements. Each tree starts at a layer. A layer has an anchor, an offset, a draw order, and the flags `modal` and `visible`. The tree refuses more than 4,096 elements with a clear error.
* **Units**: A UI unit is one pixel on a 1920 by 1080 window. The scale is the larger of min(width / 1920, height / 1080) and 0.75 times the display scale. Layers stay 32 UI units from the edges.
* **`UiFonts`**: The resource that holds the one `cosmic_text::FontSystem` of the interface, with the bundled Hanken Grotesk fonts and the fonts in `phi.toml`. The project loader of `phi_engine` makes it from `phi.toml` and adds `UiPlugin`. A font file that cannot be used stops the project (see [RENDERING.md](RENDERING.md), "Interface Text").
* **`UiLayout`**: In `PostUpdate`, `taffy` lays out the rows and columns of each visible layer in physical pixels. A measure function gives each text element the size of its text, and the layout keeps the shaped text in an `Arc`. Phi then puts each layer at its anchor. Layout runs only after a change that can move or resize an element (a new element, a new text, a new size or a hidden layer), or after the window size or the text scale changed. A new value or colour, such as the fill of a bar, or a new draw order, makes only a new draw list.
* **Controls**: `button`, `toggle`, `slider` and `choice` elements hold their label as children. A toggle, a slider and a choice also have a value part after the label: the box of a toggle, the track of a slider, and the arrows and the selected option of a choice. The layout gives the value part a taffy node of its own, and `UiLayout::part()` gives its rectangle. A choice gets the width of its widest option, so it does not change its size when the player selects another option. The layout keeps the shaped selected option as the text of the choice element. `UiTree` refuses a slider with a wrong range or value and a choice with no options or a wrong selection.
* **`UiDrawList`**: The graphics and text areas of each visible layer in physical pixels, from the lowest draw order to the highest. `UiGraphic` holds a shape or an image in draw order. The GPU and Basic renderers draw each layer's graphics before its text.
* **Images**: An `ImageProps` has a texture link, a width, a height and a tint. The tree stores the live `TextureLink`. Script commands use the same properties with a file path or a project render texture name. `ScriptUi` checks the source before it changes the tree. A new source or tint changes only the draw list. The image pass draws after the scene tone map (see [RENDERING.md](RENDERING.md#interface-pass)).
* **`UiStatus`**: The last text error of the renderer, such as a glyph atlas that cannot become larger. The renderer keeps it because it does not write to the world. Read it with `HeadlessRenderer::ui_status()` or `CpuRenderer::ui_status()`. A frame that draws all its text clears it.
* **`UiFocus`**: In `PreUpdate`, after the input of the frame, it moves the focus with the UI actions and the mouse, and puts the press and change events in `UiEvents` for the scripts. Left and right change a focused slider or choice. A change event has the new value, and the element keeps its old value until the scripts set it. It uses the layout of the last frame, which is the picture that the player sees. The mouse moves the focus only when `InputState::mouse_moves()` changes. The window host gives the position of a still pointer with `place_mouse_ndc`, which is not a move: in the batch of events where the pointer enters the window or the window gets the focus, and after a new window size. X11 sends such a position when the window moves under a still pointer. Windows and Wayland can send a normal move, which the host cannot tell from a move of the player. A visible modal layer keeps the focus and holds back the game actions. At startup it binds each UI action that the game does not bind. Add `UiPlugin` after `InputPlugin`, because the systems of a stage run in the order that the plugins add them, and the focus must read the input after `InputPlugin` reads the devices. The `pause` action pauses and resumes the game while no modal layer is visible.
* **Checks**: `UiLayout::overflow_report()` finds elements outside the screen. `UiTree::contrast_report()` finds text, bars and controls with less contrast than WCAG requires.
* **Frame time**: CI measures the largest interface work of a Lampwarden HUD frame: a full layout with the text shaping, and the draw list. A frame does this work only when a text or a size of the HUD changes. It fails if the median frame uses more than 0.5 ms. `crates/phi_engine/benches/hud_frame_time.rs` gives the method.
* **`UiViewport`**: The window size in physical pixels, the display scale and the text scale. `set_text_scale()` accepts a scale from 1 to 2. A new window size keeps the text scale, and the scripts do not own it, so it stays when the scripts reload or the scene changes. The window host sets it from the window and its display scale. `phi run --screenshot` sets it from the picture size (`--size`), and the MCP mode sets it from the window size in `phi.toml`.
* **Scripts**: `phi_script` depends on `phi_ui`. It applies the `ui_create`, `ui_update` and `ui_remove` commands of the scripts to `UiTree` and the `set_text_scale` command to `UiViewport`, gives the events of `UiEvents` to the scripts once, and checks each command (see [SCRIPTING.md](SCRIPTING.md), "Interface Elements"). The element properties derive `serde`, so a command and the tree use the same names.

## Native vs. WebAssembly Matrix

| Subsystem | Desktop (Win / Mac / Linux) | WebAssembly (Browser) |
| :--- | :--- | :--- |
| Graphics | `wgpu` (Vulkan / DX12 / Metal, then OpenGL off macOS), then Basic on the CPU | WebGL2 on Standard, WebGPU on Full or a CPU-rendered 2D canvas on Basic |
| Windowing | `winit` | `winit` (`<canvas>`) |
| Game Logic | TypeScript → JS in embedded QuickJS (`rquickjs`) | TypeScript → JS in browser's native JS engine (`wasm-bindgen`) |
| Gamepads | `gilrs` | `gilrs`, which reads the browser Gamepad API. A browser shows a gamepad only after the player presses a button on it |
| Audio | `kira` 0.12 on `cpal`, with WAV and Ogg Vorbis and headless fallback | WebAudio through kira / cpal. The first key or mouse press starts the output |
| Netcode | UDP sockets (LAN, and dedicated servers later) | Not in the web build (`live_tools` is off). Later: WebTransport / WebSocket bridge to same server |
| RPC and MCP Server | Embedded stdio / opt-in, authenticated local TCP JSON-RPC 2.0 | Not in the web build (`live_tools` is off) |

`GamepadBackend` in `phi_input` is the resource that reads the gamepads with `gilrs` in `PreUpdate`. Tests remove it to give their own gamepad state.

The audio loader decodes a WAV (hound) into kira frames before it makes a typed handle ready. An Ogg Vorbis file ends at the granule position of its last page. The file must end with a complete page whose granule position is 0 or more. Else the file is a load error on the desktop and in the browser. A file whose audio ends before that length is also a load error, except for a long file, which streams and stops at play. An Ogg of 10 s or less plays from decoded frames, as a WAV does. On the desktop, kira starts one decode thread for each streamed sound, and a stream is silent until that thread has frames. In the browser, each play of a stream decodes again in the audio callback. So short effects do not stream. A longer Ogg keeps its file bytes, and the loader reads only the headers and the last page. As in Godot and Unity, the long file streams from its bytes. On the desktop, kira decodes it with lewton on its own thread, so a long music loop does not keep its frames in memory. A decode error in the middle of a streamed file stops the sound, and Phi logs a warning with the path, on the desktop and in the browser. So the load finds a damaged short Ogg, and a damaged long Ogg stops when it plays. A seek starts again at the first frame, because Phi seeks only to the start of a file. A kira stream needs a thread, so it cannot play in the browser. There, a long Ogg plays as a pulled Ogg (`pulled_ogg.rs`), a kira `Sound` that decodes the next Vorbis packet in its own `process` call. cpal runs the kira mixer on the main thread, in the `ended` listener of each WebAudio buffer of 2048 frames, so the decode is in that listener. The pulled Ogg copies the resampling loop and the stop fade of the kira stream (kira 0.12.6). A loop rewinds the decoder after the last frame, and the rewind parses the Vorbis headers again. In Chromium, a 108 s loop starts in 11 ms, and the wasm memory grows by 7.4 MB during the load and the first play. This is the file bytes and one copy of them into an `Arc`. A full decode at load took 603 ms and 80.4 MB. The longest audio callback was 1.3 ms with one long track, 0.9 ms at a loop seam, and 1.4 ms with two long tracks at the same time. A buffer plays for about 43 ms. The mixer shares the main thread with the game, so a game frame that is longer than about two buffers gives a gap in the sound. `musicLoop.spec.ts` gives the start time, the memory growth and the callback times of one track in the CI job log. The times at a loop seam and with two tracks come from a manual run in Chromium. A test-hooks build gives the frame count of each pulled Ogg, so the test checks that the music position follows the audio clock. A mono file gives the same sample on the left and the right, and a file with more channels plays its front left and front right channels. Each file playback is one kira sound on desktop and in the browser. A loop repeats the whole file. A stop fades the sound out over 10 ms. The master track and each bus track have room for 1024 sounds at the same time (kira gives 128 by default). Past that, a play logs one warning for each path, and the sound is silent. The mixer keeps the sound, so the state of the game does not depend on the device. See [ADR 0023](adr/0023-a-frame-clock-mixer-drives-kira.md). Each playback has a new ID from `SoundIds`. Headless runs keep the sounds in the mixer and count the plays without an audio device. The last sound in the stats is a file path. A sound file that does not load gives one error line from the asset server, with its path and the reason. A play of that file gives no second line. A sound request that arrives before its data is ready waits without pausing the game. Phi logs one warning for each path of a late one-shot, because a late effect, such as a hit, is a fault that the author must see. A loop that waits gives no warning, because it loses nothing when it starts late. A stop request also removes a waiting sound. Script-local playback IDs map to engine sound IDs. A project gives the scripts its sound inventory with the first step. It sends the `sound_paths` field again only after the inventory changes. The names watch updates the inventory on the desktop. The browser uses the asset paths from the packaged game. A script reload stops the sounds of the old session. Scene changes do not stop them.

The browser opens the kira manager, which starts the cpal stream, during the first real key or mouse press in the game canvas. This gives WebAudio the user gesture it needs. Before that, the audio system drops one-shot requests and keeps loop requests until the device starts. A stop can cancel a waiting loop. The output makes the master and bus tracks at their current volumes when the device starts, so a loop that waited starts at the volume of the mixer, also after a fade before the press.

The `AudioMixer` resource is the one truth for the master volume, the buses and the sounds. `AudioPlugin` makes it from the `AudioSettings` resource, which the project gives from `[audio.buses]` of `phi.toml`. The output volume of a sound is its level times the level of its bus (0 when the bus is muted) times the master volume. A sound waits for its file and for the output, then plays, and a stop with a fade ends it at the end of the fade. A one-shot ends at the duration of its file on the frame clock, also with no device, and `is_sound_active` reads the mixer. `update_mixer` runs in `PostUpdate` on `Time.delta`, the frame time, so fades also run while the game is paused. A fade from `a` to `b` over `T` seconds follows the equal power curve `sqrt(a² (1 - s) + b² s)` with `s = sin²(π t / 2)` and `t = elapsed / T`. A fade out from a volume and a fade in to the same volume over the same time keep the sum of their powers constant, so a crossfade has no dip. The curve is the Firewheel `EqualPower3dB` curve in its power form. Unreal `EAudioFaderCurve`, the Unity Audio Mixer and Bevy `GlobalVolume` were sources for the design, and Phi copies no code from them. A set of a volume ends its fade, and a new fade starts from the current value. `apply_audio_command` is the one command path that changes the mixer, as `SceneCommand` is for the scene. Scripts and the `audio.*` methods of `phi_rpc` use it, so that all callers get the same checks. For this, `phi_rpc` depends on `phi_audio`, as it depends on `phi_animation`. Audio is not scene data, so it has its own path. An `AudioCommand` plays or stops a sound, sets the volume of a sound, sets the master volume, sets the volume or the mute of a bus, or stops all sounds of a bus. It changes the mixer at once, so a getter after the command gives the new value. A bus that `phi.toml` does not name gives `AudioError::UnknownBus`, whose message names the buses of `phi.toml` and the nearest name. A stop or a volume change of a sound that ended does nothing, and a volume change of a stopping sound does nothing, because the stop fade has priority. An app with no `AudioPlugin` has no mixer, so a command does nothing there. `sync_output` runs after `update_mixer` and makes the kira output follow the mixer. The master volume is on a master track under the kira main track, each bus has a track under the master track, and a sound plays on the track of its bus (or on the master track) at its own level. kira makes each track at the volume of its builder with no ramp, and a later `set_volume` moves the volume across a render block. The kira main track is made when the manager opens, before the output has a mixer volume, so Phi keeps it at 0 dB and makes the master and bus tracks from the mixer when the output starts. Each frame, kira gets only the volumes that changed, in decibels, with a tween of one frame. A volume of 0.001 or less is -60 dB, the silence of kira. An explicit stop or the end of a stop fade stops the kira sound with the 10 ms kira tween. When a one-shot ends at the duration of its file, the output only drops the kira handle, because kira starts a sound at the next audio callback, and a stop there would cut its tail.

## `phi_engine` Features

`phi_engine` has one default feature, `live_tools`. It adds `phi_rpc`, `phi_mcp` and `phi_net`, the RPC server of the game window (`phi run --rpc`) and the MCP mode (`phi run --mcp`). These tools open network ports or let other programs control a running game, so a game in a browser must not contain them. See [ADR 0005](adr/0005-live-tools-feature.md).

* `phi_cli` uses the default features, so the desktop CLI has all the live tools.
* The web crate, `phi_web`, uses `phi_engine` with `default-features = false`.
* The `web` CI job checks the Full, Standard and Basic dependency trees separately with `scripts/check-web-dependencies.sh`. No build includes live tools. Each GPU build has only its own back end. Basic has no GPU code. Then it builds the web crates for `wasm32-unknown-unknown`, runs Clippy on them, and runs the browser tests (`yarn test:web`).

## Opt-in Plugins

Most games need no ragdolls, so a game turns the plugin on in the `[plugins]` table of `phi.toml`:

```toml
[plugins]
ragdoll = true
```

The default of each key is `false`. An unknown key stops the load with the line, as for each other table. The project loader adds `RagdollPlugin` of `phi_ragdoll` after `AnimationPlugin` only if `ragdoll` is `true`. Without it, the app has none of the systems of the crate, and a `physics_rig` with parts is a load error (see [Physics rigs](#physics-rigs)). The `phi` binary and the web engine contain the crate in both cases. See [ADR 0025](adr/0025-ragdolls-are-an-opt-in-plugin.md).

## Projects in Memory

`LoadedProject::from_sources(manifest, scenes, prefabs, fonts, scripts)` reads the manifest, scenes and prefabs as text. It takes fonts as bytes and scripts as a `ScriptSource`. The source maps use project paths as keys. A missing entry scene gives `ProjectError::MissingScene` with its path. A missing prefab gives `ProjectError::MissingPrefab` with the scene and prefab paths. A missing font from the `[ui]` table gives `ProjectError::MissingFont` with its path. The web build lists each prefab by project path in `files.json`. The browser fetches these files before the game starts and supplies them to the same project loader. `ProjectSources.assets` lists project asset paths without reading their bytes.

* On the desktop, `LoadedProject::load(folder)` reads `phi.toml`, each `.scn` file in the folder of the entry scene, and each font file in the `[ui]` table. Each of these scenes must be valid JSON, and the entry scene must be there. Phi does not read the old `.scene.json` extension. `phi_scene::check_scene_file` is the one check of the extension. A `.scene.json` file in that folder gives `ProjectError::SceneFile`, and an `entry_scene` in `phi.toml` that does not end in `.scn` gives `ProjectError::EntryScene`. For a `.scene.json` path, the message tells the developer to rename the file to `.scn`. `phi build --web` reads the files with `ProjectSources`, and the web start reads `phi.toml` with the same function, so they give the same errors. A font file that cannot be read gives `ProjectError::Io` with the full path and the cause. `ScriptSource::require_tools` checks Bun first, so a game without Bun 1.1.30 or later stops with `ProjectError::ScriptTools` before its window opens. Then it calls `from_sources` with `ScriptSource::Watched`, so the desktop and the web use one code path.
* `parse_manifest` is the one reader of `phi.toml`. It parses the text with `toml_edit`, which keeps the place of each key, and reads the types with `ManifestValue`. Its error type is `ManifestFieldError`. Its message for an unknown name has the names of the table and the nearest name from `phi_names`. Each table of `phi.toml` refuses an unknown name with `deny_unknown_fields`. The tables of names from the game, such as the input actions, the render textures and the audio buses, are maps, so they take each name. An error gives `ProjectError::Manifest` with the line, the table path and the cause. The message for an unknown name in a binding of an input action has no nearest name.
* `build_app` puts all the scenes in the `SceneLibrary` resource of `phi_scene`. `SceneLibrary::get` finds a scene by its path in the project. It checks the path with `ProjectPath` and `check_scene_file`, which are also the path rules of `scene.load` in RPC. Thus `Scene.change()` and `scene.load` accept only a `.scn` file. A `.scene.json` path gives the rename error, and a path with another extension gives an error. `Scene.change()` of the scripts uses the library, so a scene change is the same on the desktop and on the web.
* On the desktop, `ProjectSources::read` reads the `.pfb` files under `prefabs/` and its subfolders. It skips symbolic links. If the folder is absent, the project has no prefabs. Each file is a JSON object with a `version` and one `root`. Prefab versions start at 4 and use the scene entity format. Prefab nodes cannot refer to another prefab. The physics fields need prefab version 7 or later. Each prefab node gets the same physics checks as a scene entity. The project checks the layer names of all prefabs, also prefabs that no scene places. A prefab parse error gives its project path. `build_app` puts the parsed files in `PrefabLibrary`. The library uses normalized paths and keeps the same files until the next start. Tools that need only the manifest, scenes and fonts use `ProjectSources::read_without_prefabs`.
* The post-process table of `phi.toml` changes only the values it gives in each scene. The other scene values stay.
* `build_app` puts a `DisplayControl` with the `DisplaySettings` of the `[display]` table in the world. A desktop window then applies the settings file of the player, and a page applies its saved settings, which have only the window mode of the display. A run with no window does not read it, unless `--saves` gives a folder (see [RENDERING.md](RENDERING.md#display-settings)).
* On the desktop, `write_names_file(folder)` writes `phi-names.d.ts` from `ProjectSources`. `check_names_file(folder)` compares the file with that text. Both functions give a `NamesFileState` (see [SCRIPTING.md](SCRIPTING.md#the-names-of-the-game)).
* `LoadedProject::load` writes the names file before the scripts load. On desktop, `build_app` adds one `ProjectWatch` system in `PreUpdate` that reads native file events from the [Notify debouncer](https://docs.rs/notify-debouncer-mini/0.8.0/notify_debouncer_mini/). It watches the project and scene folders, so an editor can replace `phi.toml` when it saves. It also watches `assets/` and `prefabs/` and their subfolders. It also watches the folder of the script entry and its subfolders, and records each script change in `ScriptChanges`, a resource of `phi_script`. The script runtime loads the scripts again when the count of changes is new, so the scripts need no watcher of their own. The first watch reads the project again to catch changes made during startup. Each update reads the manifest and scene paths, including the prefab paths, collision layers and asset paths. For TypeScript projects, Phi replaces the declaration after it writes the full new text. The game keeps its input map and scenes until the next start. A desktop asset reload replaces data at the existing handle and a failed reload keeps old data.
* `phi new` generates the names file from the copied project. The binary excludes the generated files from the templates.
* In a browser, `phi_web` gets the text from the page and uses `ScriptSource::Page`. A page gives no font files yet, so a font in `phi.toml` stops a web game with the `missing-file` error.

### Name hints of error messages

`phi_names` has `nearest_name` and `known_names_hint`. They give the name a user most likely meant and the text that lists the known names, with `strsim`. `phi_names` is a small crate with no engine dependencies and no plugin, as `phi_json` is, so the errors of `phi_scene`, `phi_audio` and `phi_ui` give the same hint. They are not in `phi_core`, because the kernel keeps only the ECS, resources, events, schedules, math and the `Plugin` trait. `phi_scene` re-exports `nearest_name`.

`phi_test_log` captures the log of a test: `log_text` gives the text that a closure logs on its thread, and `with_default` runs a closure with a test subscriber, for example a layer that counts events. tracing keeps one interest for each log line, for all threads. With only one subscriber, a thread with no subscriber that reaches a line first can turn the line off for the capture of another thread ([tracing issue 2874](https://github.com/tokio-rs/tracing/issues/2874)). So `phi_test_log` sets a global subscriber one time, before the first capture, and the tests do not call `tracing::subscriber::with_default` directly.

### JSON files of the project

Each JSON file of a project goes through `phi_scene::parse_json_file`, which is `phi_json::parse`. `phi_json` is a small crate with no engine dependencies and no plugin, so each crate that reads JSON can use it. The files are scenes, prefabs, `.vfx` effects, `.mat` materials, the shader variants of the web build and the `package.json` of a template. serde_json keeps the last value of a key that an object has two times and gives no error, so a typo or a bad merge would lose a value. `parse_json_file` first refuses such a key, then parses the typed value. The error gives the JSON path, the key and the line, such as `entities[0].name: the object has the key "name" two times at line 4 column 12`. A typed error gives its path in the same form. A key with a dot, a bracket or a quote, or an empty key, has quotes in brackets, such as `clip_files["assets/models/moves.glb"].Crush`.

The check is for JSON that a person or an outside tool writes. The requests of the RPC port and of the stdio MCP server use it (see the error codes in [MCP_SPEC.md](MCP_SPEC.md#error-codes-of-the-tcp-port)), and so do the JSON arguments of `phi rpc`, such as the markers of `set-markers`. JSON that Phi writes does not use it. For example, the script runtime writes its commands with `JSON.stringify`, which cannot give a key two times, and the engine reads them in each step.

## Files of the Player (`phi_storage`)

`phi_storage` owns the files that a game writes for its player. It has no plugin. [ADR 0024](adr/0024-one-crate-owns-the-files-of-the-player.md) gives the reasons. The scripts use it through `SaveFile` (see [SCRIPTING.md](SCRIPTING.md#save-the-data-of-the-player)).

`Storage` keeps the save slots and the settings of one game. A slot has a save name and a slot name, such as `progress` and `main`. `Storage::open` reads all slots of the game, `load` gives the data that the game can use, `write` replaces the data of a slot and `delete` removes it. `StorageTarget` selects where the data is:

* `Memory` is the default. It writes no file, and the data goes away with the store.
* `Folders` uses the two folders of the user that the caller gives, `config` for the settings and `data` for the saves. The store does not look for the real folders itself, so a test uses a temporary folder. A web build does not have it.
* `GameFolder` uses one folder for one game, with `settings.toml` and the saves in `saves`. It is for `phi run --saves <dir>`. A web build does not have it.
* `NoUserFolder` is for a user with no home folder. The data is in memory, and each save gives the state `Failed` with this reason.
* `Browser` uses `localStorage` of the page. Only a web build has it. See [The saves of a page](#the-saves-of-a-page).

`Storage` is a resource of the world. `ScriptPlugin` adds a store in memory and calls `poll` at the start of each frame. Only three callers replace this store before the first frame. `build_window_app` of `phi_engine` opens the folders of the user, `LoadedProject::use_page_storage` opens `Browser`, and `phi run --saves <dir>` opens `GameFolder` in each mode. So `phi run --screenshot` and `phi run --mcp` with no `--saves`, and a test, cannot change the files of a player. At their end, these two runs also wait for all writes.

`Storage::revision` goes up with each change of a slot, and `changed_since` gives the slots that changed after a revision. The script session keeps the revision of the last step that did not fail and sends only later changes. Thus a step that fails gets the same changes again. `Storage::unseen` gives the saves that the store could not look for, so a script does not see a new player there.

The save tools of `phi_rpc` use the same store and thus the same checks as `SaveFile`. `Storage::state` gives the state of a slot, such as `loaded` or `failed`, to the scripts and to the tools.

Each target has a type of its own (`memory_saves.rs`, `file_saves.rs` and `browser_saves.rs`) behind the trait `BackEnd`. `Storage` has the rules that are the same for all of them.

### The folder of a game

A slot is the file `phi/games/<game>/saves/<save>/<slot>.json` in the folder of the user. `<game>` is the name in `phi.toml` as one correct folder name (`game_folder`):

* Each character other than a letter, a digit, a space, `-` and `_` becomes `_`.
* The name of a Windows device gets a `_` at its end, so `CON` becomes `CON_`.

Thus the games `a/b` and `a_b` share one folder, and also their saves and settings. The games `CON` and `CON_` also share one. On Windows and macOS, names that differ only in upper and lower case, such as `Pip` and `pip`, share one too. Each game needs a name of its own.

A save name and a slot name have 1 to 64 letters, digits, `-` and `_`, and cannot be the name of a Windows device. A name that differs from an existing name only in upper and lower case is an error for `write` and for `delete`, because Windows and macOS would use one file for the two names. The store also knows the folders with no slot, because a delete does not remove the folder. A person can copy two such files to a disk on Linux. Then each of them is a slot, and the store can save and delete it. These rules are the same on each system.

### The file of a slot

```json
{
  "phi_save": 1,
  "version": 2,
  "data": { "highestLevel": 4, "bestSeconds": [81.2, 95.0] }
}
```

`phi_save` is the version of this form and `version` is the version of the game data. The store does not change the text of `data`, so a number such as `9007199254740993` stays exact. A person can edit the file, so `phi_json::parse` reads it.

* **Phi writes only what it can read.** Before a write, the same parse checks the complete file. It refuses a key that an object has two times, half of an emoji, a number that is too large and data with too many levels (the parse stops at a depth of 128).
* **The size limit** is 1 MiB of JSON for each slot (`SaveData::MAX_BYTES`).
* **A save with a lower `version`** than the slot is an error. `delete` makes the slot free.
* **A file that the store did not read at its start** stays. A different copy of the game can make it, or its drive can connect later. A save gives the state `Failed`, a `delete` gives an error, and the next start of the game loads the file.
* **A folder that Phi cannot list at the start** can have good saves that the store does not know. If it is `saves`, each write and each delete is an error. If it is the folder of one save, this is so only for that save. A link to a drive that is not connected is also such a folder. If `saves` does not exist, the game has no saves yet.
* **The texts of the errors** give the file inside the folder of the game. The log gives the full path, which can have the name of the user.

### A safe write

The folder of one save has these files:

| File | Meaning |
| :--- | :--- |
| `main.json` | The last save |
| `main.bak.json` | The last good save before it |
| `main.bad.json`, `main.bad-2.json` and so on | A save that the game could not use |

A sync to the disk can take longer than a frame, so one thread writes the saves and the settings (`writer.rs`). Each slot has at most one write in progress and one save that waits, and a newer save replaces the one that waits. The new data is in memory at once. `SaveSlot::write` has the state of the write, `Storage::poll` gives the results of the thread to the slots, and `Storage::finish` waits for all writes. The window host calls `finish` in `exiting`, which winit calls for each way out of the event loop. So a game that saves and quits in the same frame keeps the save. `crates/phi_cli/tests/window_exit.rs` closes a game in each of these ways in a virtual X11 screen. CI runs it in the `check-and-test` job.

The thread does these steps in this order (`safe_write.rs`):

1. It writes a temporary file in the folder of the slot, and syncs it. If the folder is new, it also syncs the parent of each folder that it makes.
2. It reads the files of the slot again, because a different copy of the game can write them. If they are newer, if it cannot read them, or if the store never read them, it writes nothing. The state is then `Newer` or `Failed`.
3. It copies each save that the game could not use to the first free `.bad` name. These are a damaged `main.json`, and each file with a mark of `Storage::mark_damaged`, also the backup. A backup that is only damaged, with no mark, gets no copy. If a copy fails, the files stay and the state is `Failed`. Each later save tries the copy again first. Then it renames a good `main.json` to `main.bak.json`.
4. It renames the temporary file to `main.json`. If this fails, it removes each `.bad` copy of step 3 whose file is still in its place. A copy from an earlier write stays.
5. On Unix, it syncs the folder.

Thus a crash at any point leaves the last good save in `main.json` or in `main.bak.json`. A very short time between step 2 and step 4 stays open. Two copies of the game must save in that time to lose a save. On Windows, a virus scanner can lock a new file, so each rename and each remove tries again for about 1 second.

A crash can leave a temporary file (`.tmp` and random letters). The store ignores it.

`delete` waits for the write of the slot that is in progress. Then it removes the backup first and `main.json` last, so a crash between the two does not bring the old backup back. On Unix, it also syncs the folder. The `.bad` files stay. If the delete fails, the store writes the save that waited. `delete` runs in the thread of the game, and its description in `storage.rs` gives the longest time.

### The copy that a game gets

`Storage::load` looks at `main.json` first. It uses the backup only if `main.json` is damaged or absent.

| `main.json` | Backup | Result | Next save |
| :--- | :--- | :--- | :--- |
| Good | Any | `Good` with the last save | Yes |
| Newer `phi_save` | Any | `Newer` | No, until a delete |
| Phi cannot read it | Any | `Failed` with the reason | No, in this run |
| Damaged or absent | Good | `Good` with the backup, and a warning in the log | Yes |
| Damaged or absent | Newer `phi_save` | `Newer` | No, until a delete |
| Damaged or absent | Phi cannot read it | `Failed` with the reason | No, in this run |
| Damaged | Damaged or absent | `Recovered` | Yes |
| Absent | Damaged | `Recovered` | Yes |

If Phi could not list the folder of the save, the result is `Failed` with the reason. A name that differs from an existing name only in case is an error. So a game does not take such a save as new. `Storage::slots` does not show the saves in a folder that Phi could not list. A link to a place that is not there counts as a folder that Phi could not list, also for the folder `saves` and its parents.

A file over the size limit counts as a file that Phi cannot read, because a later Phi can have a higher limit. `Storage::mark_damaged` is for a game that cannot use its data, such as after an upgrade that failed. The next `load` then uses the backup, and after a second call no copy. The files stay in their place until the first save, so a corrected game can load them again. That save copies each marked file to a `.bad` name, because the save after it replaces the backup.

A mark is for one save. If it comes during a write, it is for the new save and stays after that write. The thread tells the store which save is the backup after each write, so `load` then uses the save before the marked one. Before the write ends, `load` uses the backup from before the write. If a write fails before it changes a file, `main.json` still has the save from before it. After a mark on the new save, `load` uses the backup and not that file, although the file is newer. No file is lost, because the next save makes that file the backup.

### The settings file

The settings are one text, `settings.toml`. It is next to `saves` in a `GameFolder`, and in the configuration folder of the user in `Folders`. Two crates share the work:

* `phi_storage` owns the file. `load_settings` gives the text that the file had at the start, and `write_settings` starts a write. `settings_state` gives the state of the last save, with the reason of an error. `side_file` gives a small file of the engine next to `settings.toml`, which writes at once and not on the thread.
* `phi_engine` owns the form (`player_settings.rs`), because only this crate knows the display, the graphics, the audio and the interface together. One typed struct, `PlayerSettings`, has all tables. The store gets the parse of this struct as a function, so it can see a damaged or a newer file with no TOML code of its own.

The resource `SettingsActions` has the functions `read`, `save` and `reset` for the crates that cannot use `phi_engine`, such as `phi_script` and `phi_rpc`.

The volumes go through `apply_audio_command`, as the volumes of a script do, before the first step. `reset` takes the start volumes from the `AudioSettings` resource. `Vibration` in `phi_input` owns the vibration strength, and `player_settings.rs` only reads and sets it, as for the text scale.

The write has the steps of a safe write with two differences. There is no backup, because the rename replaces the file in one step, so a crash leaves the old settings or the new ones. The thread reads the file again before the rename. If the game cannot use the file, the thread copies it to the first free name (`settings.bad.toml` or `settings.newer.toml`), also if the file came while the game ran. If the game could not use the file at the start, the first save of the run copies the file also when it is good now, because a person can correct it while the game runs. If a copy fails, the file stays and the state is `Failed`. A good file from a second copy of the game is replaced, so the last save wins.

If Phi cannot read the file at the start, each save in this run is an error, also if Phi can read the file later. The player did not see the settings of the file, so a save could replace them with the values of `phi.toml`. A link to a drive that is not connected is also such a file. Before a write, the store checks the new text with the same parse, so the next start can use it.

[RENDERING.md](RENDERING.md#the-settings-file) gives the names of the file and what the player sees.

### The settings of a page

A web build keeps the settings as one value of `localStorage`, with the same TOML text as the file. `<game>` is the folder name of the game, as for the saves.

| Key | Meaning |
| :--- | :--- |
| `phi/<game>/settings` | The settings of the player |
| `phi/<game>/settings.bad`, `settings.bad-2` and so on | Damaged settings that a save replaced |
| `phi/<game>/settings.newer`, `settings.newer-2` and so on | Settings of a newer version that a save replaced |

`LoadedProject::use_page_storage` opens the storage of the page and applies the settings. The page calls it before it starts the window host, so the first script step and the first frame have them.

`browser_settings.rs` has the rules of the settings file, and `value_replace.rs` writes the settings and the saves of a page. A save ends at once, so the state is never `Saving`. A full or a blocked storage gives `Failed` with the reason, and the old value stays. Two tabs of one game each read the settings at their start, and the last save wins, as for two copies of a game on the desktop.

`PlayerSettings::for_page` removes the table `[render]` and all values of `[display]` but `window_mode` before a page applies or saves the settings. A page can change no other display value, and its loader selects the render level. The graphics stay, because a save writes each value that the page uses.

`tests/web/scriptSettings.spec.ts` checks these rules in Chrome. The rules with a storage in memory are in `browser_settings/tests.rs`.

### The saves of a page

A web build keeps each slot as one value of `localStorage`, with the same text as the file of a slot. `<game>` in the key is the folder name of the game, because all games on one web origin share the storage.

| Key | Meaning |
| :--- | :--- |
| `phi/<game>/saves/<save>/<slot>` | The last save |
| `phi/<game>/saves/<save>/<slot>.bad`, `<slot>.bad-2` and so on | A save that the game could not use |

`localStorage` replaces a value at once, and completely or not at all. So there is no backup and no writer thread, `write` gives the state `Saved` or `Failed` at once, and `poll` and `finish` do nothing. A `write` in the `pagehide` event of a page is still there at the next start. But a script has no step in that event, so `SaveFile.save()` gives an error there.

The rules are those of the files. Before each write, the store reads the value again. It writes nothing over a value that is newer, that it cannot read, or that it did not read at the start of the game. It copies a damaged value to the first free `.bad` key and then replaces it. After a failed write, the key still has the save from before it. If the game then marks the new data as damaged, the next save also copies that old save to a `.bad` key, because a page has no backup. A `.bad` copy of a value from a different program is not always exact, because the bridge to Rust changes half of an emoji to U+FFFD.

* **Two tabs of one game** each read the saves at their start, and the last save wins. If one tab makes a new slot, the other tab does not know it. A save there then gives `Failed`, and the save of the first tab stays.
* **A full storage** gives `Failed`, and the old value stays. If a damaged value has no space for its copy, it stays in its key. Each later save tries the copy again first. A browser gives one origin about 5 MiB for all of its games.
* **A storage that the browser blocks**, such as in an iframe with no access to it, does not stop the game. `load` gives `Failed` with the reason and not `New`, because the player can have a save there. A save gives `Failed` and stays in memory, so the game can load it until the page closes. A `delete` is an error. If the browser starts to block the storage while the game runs, a save and a delete give the same reason.
* **A private window** keeps the saves until the player closes it. A page cannot find this out.
* **A loss of power** just after a save can lose it, because the browser writes to the disk later. The page cannot start a sync.

`tests/web/saves.spec.ts` checks these rules in Chrome. The rules with a storage in memory are in `browser_saves/tests.rs`.

## Window Host

One window host (`windowed_host.rs`) runs the game on the desktop and in a browser. Only the start is different:

* The desktop start (`desktop_start.rs`) opens an OS window and runs `EventLoop::run_app`.
* The web start (`start_in_canvas` in `web_start.rs`) uses the canvas of the page and `EventLoop::spawn_app`, and returns at once. The page sets the size of the canvas. A page starts one game. Each engine attempt starts one event loop in its own WebAssembly instance.

The renderer starts as a future (see [RENDERING.md](RENDERING.md#graphics-start)). An `EventLoopProxy` event gives it to the host when it is ready. On the desktop, the game starts then. On the web, the host submits a frame from the initial scene before it reports the start or steps the game's scripts. A `HostListener` gets the start and each error that stops the game. After the first frame, a render error that does not stop the game, such as an image whose pixels the renderer cannot restore, gives one warning. The host logs it again only when its text changes or after a good frame. Before the first frame, each render error stops the game, because none of them ends by itself and the page would show its progress with no end (`frame_error_stops.rs`). The exception is a surface that gives no frame for a moment (timeout, out of date or lost). It does not stop the game, except a lost WebGPU canvas before the first frame. A render texture above the limit of the GPU always stops the game. On the web, an uncaught script error stops the game, because a page has no script reload. An error from a destroy hook is recoverable and stops neither the phase nor the game.

`Focused(false)` and `Occluded(true)` release all keys, mouse buttons and gamepad input, and pause the game with `PauseReason::Focus` (`focus_pause.rs`). On the web, winit sends these events when the canvas loses the focus and when the page is hidden. `InputState` ignores the gamepads until the window has the focus again, also when the pause has another reason. A key or gamepad button that is down when the focus comes back counts again only after a release and a new press. When the window is visible and has the focus again, the host resumes the game, but only from a focus pause. A game pause stays. A new window that never had the focus does not pause, because it did not lose the focus. For example, winit sends `Focused(false)` for a new window in Xvfb without a window manager, and agents run games there. A game that runs with `phi run --rpc` never takes a focus pause, because the RPC client steps it from another window. A lost focus still releases its input.

Each frame asks for the next frame (`frame_requests.rs`). While winit says that the window is hidden (`Occluded(true)`), or while the window has no size, the host asks for no frames, and the desktop event loop waits for the next event (`ControlFlow::Wait`). On macOS, `wgpu` 30 gives no frame at once for a hidden window and does not wait, so a host that still asked for frames would use a full CPU core. winit 0.30 sends `Occluded` on X11, macOS and the web. It does not send it on Windows and Wayland. Windows gives a minimized window the size 0 x 0, so the size rule covers it. On Wayland the host cannot find a hidden window, so it still asks for frames there. When the window is visible again, the host asks for one frame, and the frames continue. A hidden window takes no steps of its own, so its game time, its systems and its netcode stop until the window is visible again. A hidden game of `phi run --rpc` still answers each request. The RPC server sends an `EventLoopProxy` event for each request, and the host then answers the requests. Thus `playtest.step` still steps it. On X11, winit gives the events of the window before these events, so an answer uses them. A normal frame answers no requests, because it first waits for the frame limit, and the host does not know the events of this wait yet. A request that comes while the game has no renderer gets its answer when the renderer is ready.

Before each frame on the desktop, the host applies the present mode for `vsync` and the frame limit (`frame_pacer.rs`) of the `DisplayControl` resource if they changed. Then it waits for the frame limit. It applies the window mode with its video mode (`window_modes.rs`) one time in each iteration of the event loop, in `about_to_wait`. Thus a window with no frames changes too, and the check of a mode change always reads the events of the change first. At the end, it gives the desktop its video mode back. `window_start.rs` opens the window with the saved size on the saved monitor, `window_watch.rs` finds the changes of the player, and `start_guard.rs` finds a saved mode that ended the last start. When the display scale changes, the host gives the interface the new scale at once (`window_metrics.rs`). [RENDERING.md](RENDERING.md#display-settings) gives the settings.

An `AxisConfig` can map a gamepad axis to a named input axis. `invert_gamepad_axis` reverses only the analog contribution after its deadzone. Digital bindings, raw stick directions and synthetic axis values do not change.

`InputState` keeps each press and release of a key, a mouse button, a gamepad button and a synthetic action, also when the two come before one frame update. Each frame shows at most one change of a button, and a later change of that button waits for the next frame (`button_states.rs`). Thus a quick tap is pressed and just pressed in its frame, and just released in the next frame. At most one tap of each button waits, so the taps of a long frame, for example a load, are one tap and do not press a menu that opens later. Bevy (`ButtonInput`) and Godot (`Input`) also keep such a tap, but they show the press and the release in the same frame, and the action is not pressed in that frame. Phi shows them in two frames, because the actions, the axes and the UI directions read the level of the button. The gamepad backend gives the state of the gamepads after each button event of gilrs. In a browser, gilrs reads `navigator.getGamepads()` once in each frame, so a gamepad tap must last until the next frame. Keys and mouse buttons come from browser events, so a browser keeps their taps. A synthetic action comes from a test, a replay or `playtest.input` of RPC, and the game reads it in the next frame update, as the input of a device. Thus an agent can press the buttons of a menu.

`InputState` also keeps the input of the fixed steps (`fixed_step_input.rs`): a second set of button states (`step_buttons.rs`), with the same rules: each fixed step shows at most one change of a button, and at most one tap waits. The first fixed step of a frame takes the level of each action (after the UI hold-back) and each key of the frame. If a frame has no fixed step, `end_frame` takes the levels in `PostUpdate`, and the next fixed step gets them. Thus each press and release of a frame reaches the fixed steps once, also when a frame has two fixed steps or none, and a tap between two steps gives a press step and then a release step. `InputPlugin` calls `begin_fixed_step` in its `FixedUpdate` system. It adds 1 to the step counter (`step`), ends the last step and gives the new step the collected levels. For each button, it records the step that showed the last press and the last release (`step_action`, `step_key`), so that a hold time is a whole number of fixed steps. A frame gives its levels to the fixed steps only if the game is not paused when the input system runs. The asset plugin sets the loading pause before input. The first system of `InputPlugin` in `PreUpdate` reads `Time::paused` and calls `evaluate_frame` or `evaluate_paused_frame`. The doc comment of `FixedStepInput` gives the reason and each case of a pause inside a frame. The counter and the records do not reset when the scene changes or the scripts reload. `InputState::snapshot(phase)` gives the input that the scripts and RPC read. `InputPhase::FixedStep` gives the button facts of the last fixed step (`step_action`, `step_key`), and `InputPhase::Frame` gives the frame states with the press and release steps of the fixed steps. `phi_script` sends the fixed step view in the `fixed_update` and `physics` phases and the frame view in the `update` and `end_scene` phases. `playtest.input` of RPC gives the frame view.

`InputState` also sums the mouse movement, in pixels with +x to the right and +y down. `add_mouse_motion` adds the movement of the mouse device, and `add_synthetic_mouse_motion` adds the movement of a replay or a test. Both make the mouse the last device when the movement is not zero. A window without the focus drops the device movement, as it drops the gamepads, but it keeps the synthetic movement. The doc comment of `add_synthetic_mouse_motion` gives the reason. `evaluate_frame` moves the movement that came since the last frame to the movement of the frame (`mouse_delta`). The fixed steps take the movement of the frame with the levels of the buttons, and with the same pause rule. The first fixed step of a frame takes all the movement that no step took yet (`step_mouse_delta`), and a second step in the same frame gets zero. A frame with no fixed step keeps its movement for the next step. The doc comment of `FixedStepInput` gives the rule for the sum of the step movement. A frame that starts paused has no movement, and no fixed step gets its movement. Thus movement in a pause does not turn a camera, also not in the first step after the pause. `hold_back_actions` also sets the movement of the frame, the movement that waits and the movement of the last step to zero. Thus the game sees no movement while a modal layer is visible. Bevy (`AccumulatedMouseMotion`) and Godot give only the movement of each frame. Phi also gives the movement of each fixed step, because scripts read the input in `onFixedUpdate` and in `onUpdate`. `InputSnapshot` sends both `mouse_delta` and `step_mouse_delta` in each phase. The SDK selects the frame sum for `onUpdate` and the step sum for `onFixedUpdate`.

`WindowedHost::device_event()` gives `DeviceEvent::MouseMotion` to `InputState::add_mouse_motion()` on the desktop and in the browser. `InputState` drops device movement while the window has no focus. `CursorMoved` remains separate and gives the absolute mouse position. The window host ignores it while the cursor is locked.

The `Cursor` resource in `phi_input` keeps the requested mode and the actual state. It stays across scene changes and script reloads. By default, headless games confirm a lock without a window. A window host can take a lock request once and then report the result. The state gives `free` while a modal menu is open if the game enables that rule. In `PreUpdate`, `UiPlugin` gives the cursor the modal state of the same focus scope that keeps the game input back. The desktop window tries a locked grab and then a confined grab. If neither works, it hides the cursor and keeps raw motion available. A pending lock does not accept device movement. A player press that starts a lock holds back the actions and axes that were held or queued at that time. Later presses can reach the game after the player releases the held-back input. The next frame does not get mouse movement. Escape and a lost focus end the desktop lock. The host releases the actual grab at once. A new click or key press is necessary to confirm the lock again. `InputSnapshot::of` reads both the input and cursor resources for each script step and RPC response.

On the web, `WebFullscreen` keeps the request for fullscreen until the browser permits it, and `DisplayControl::follow_page` follows the real state (see [RENDERING.md](RENDERING.md#fullscreen-in-a-browser)). `WebPointerLock` listens for player input on the canvas and lock events on its document. It asks for raw movement and retries without that option if the browser does not support it. The host confirms the lock through `HostEvent::PointerLock`. A focused, visible canvas gives one Escape tap when a lock ends without a release request. The host drops Escape key events while locked and in the frame where the lock ends. A lost focus gives only the focus pause. See [ADR 0015](adr/0015-browser-pointer-lock.md).

On the web, winit prevents the default action of all keys on the canvas, and that includes Tab. The web start turns this off with `with_prevent_default(false)`. `loader.js` of the web build then prevents the default action only for the keys that `capturedKeys()` gives, so the game keys do not scroll the page and Tab still leaves the canvas. This filter is only in `loader.js`. The test page in `tests/web` does not have it.

## Vibration (`phi_input`)

The `Vibration` resource keeps the rules of the gamepad vibration: the live pulses, the strength of the player, the status of the active gamepad and a log. It has no device, so a test can check each rule with no gamepad. A test calls `set_pad(VibrationStatus::Ready)`, plays pulses and reads the commands of `advance`, `motors()` and `log()`. `InputPlugin` adds it.

* **`Pulse`**: The levels of the two motors (`MotorLevels`, each from 0 to 1) and a time of more than 0 and at most 5 seconds. `Pulse::new` checks the values, so a script, a tool or a Rust game cannot make a wrong pulse. `VibrationStrength` is from 0 to 1.
* **`vibrate(world, pulse)` and `stop_vibration(world)`**: The only two ways to start and stop pulses. Each pulse goes in the log with the fixed step of the call (`InputState::step`), its levels before the strength and the status at the call. The log keeps the last 256 pulses (`PulseLog::CAPACITY`). A pulse plays only if the status is `Ready` and the gate is not `Closed`.
* **The mix**: The live pulses add their levels for each motor, up to 1, as in Bevy (`GamepadRumbleRequest`) and the gilrs effect mixer. Then the strength multiplies the sum. A new strength changes the live pulses at once, and the strength 0 ends all.
* **`advance(elapsed, gate)`**: Moves the pulses on and gives a `MotorCommand` only when the output must change. `Start` is the first command of a mix, and `Change` replaces it when the levels change or the longest time becomes longer. Each command has the time that is left of the longest pulse. When the last pulse ends at its time, `advance` gives nothing, because the effect on the gamepad ends at the same time. A `Stop` comes only when the pulses end before their time. A new pulse loses no time in its first `advance`, because that call has the time of the frame before the pulse.
* **`status()`**: `Unsupported`, `NoGamepad`, `NoMotors`, `Off` or `Ready`, in this order when more than one is true. `set_pad` gets the status of the gamepad, and `status()` gives `Off` for a ready gamepad with the strength 0. `pad_lost()` ends all pulses with no command and no error.

`PulseGate::of(world)` gives the gate from `Time` and `InputState::is_focused()`. `Open` permits all pulses. `GamePause` (a game pause) ends the pulses from before the pause, and a new pulse, for example of a pause menu, plays to its end also after the game resumes. `Closed` (no focus, a focus pause or a held load, also in a game pause) ends all pulses, and none starts. `Time::paused` keeps the reason `Game` when a load starts in a game pause, so the gate also reads `Time::loading_held`. `Vibration` keeps the last gate, and `vibrate` and `advance` first compare it with the present gate. Thus in one step, a pulse before `Game.pause()` ends and a pulse after it plays.

A headless app has no window host, so a `PostUpdate` system of `InputPlugin` calls `advance` with `Time::delta`. A test with a fixed frame time thus always gets the same result. After `Vibration::use_window_host()`, this system does nothing, because the window host moves the pulses on itself.

`GamepadBackend` reads the gamepads and plays the commands on them. On the desktop, `DesktopMotors` keeps these rules:

* **The active gamepad**: `ActivePad` gets the events of the pads in the order of gilrs. A button press makes a pad active. A stick makes it active when it goes from below 0.5 to 0.5 or more, as for `InputState::last_device`, so a stick that the player holds does not count again. Before any input, and after the active pad disconnects, the first connected pad is active.
* **The status**: In each frame, the backend gives `Vibration` the status of the active pad, but only after `use_window_host()`. So a pad on the desk of a developer cannot change a headless test. The status is `Ready` for a pad with force feedback, `NoMotors` for a pad with none and `NoGamepad` with no pad. On macOS it is always `Unsupported`, because gilrs has no force feedback there.
* **`apply(command)`**: `Start` plays the mix on the active pad, and first stops the pad of the last mix if that is another pad. `Change` keeps the pad of the mix, so a mix stays on its pad when another pad becomes active. `Stop` stops it. When the pad of the mix disconnects, the backend calls `Vibration::pad_lost()`.
* **The gilrs effect**: `GilrsDevices` keeps one gilrs effect. Each `Start` and `Change` makes a new effect with a `Strong` part for the low motor and a `Weak` part for the high motor. The new effect plays before the old one drops, so the pad has no tick with no level. If the gilrs thread reads the two messages in two ticks, one tick of 50 ms plays the sum of both. Each part has `play_for` of the time of the command and `with_delay` of 2 ticks, and the effect has `Repeat::For` of the same time. gilrs stops an effect one tick after its time and still calculates the level in that tick, so the delay keeps the level 0 there. gilrs rounds a time up to its tick of 50 ms, and a time under 1 ms plays for one tick.

A test gives the backend a fake `GamepadDevices`, so no test moves a real motor. Only a window host calls `apply`.

The window host, on the desktop and on a page, calls `Vibration::use_window_host()` when it starts, and `MotorOutput` connects it to the gamepads:

* **The real time**: At the start and at the end of each turn of the event loop, `VibrationClock` calls `advance` with the real time since its last call, and `MotorOutput` gives the command to `apply`. So a slow frame does not make a pulse longer, and the wait before a frame does not make a pulse of that frame shorter.
* **The focus**: The gate is `Closed` when the window is hidden or has no focus. On the desktop, a window that never had the focus also has a closed gate, but for `InputState::is_focused()` it counts as focused. Agents and tests run games in Xvfb, where a window often gets no focus, and a real gamepad on the same computer must not vibrate then. `FocusPause::has_window_focus()` keeps this rule in one place. The rule does not depend on `--rpc`, because a person can play a game while an agent is connected. So when an agent or a test gives the window the focus, a real gamepad can vibrate.
* **The exit**: Each way out of the game goes through `exiting` of the window host: a quit of the scripts, the close button, a quit of an RPC tool and an error. There `MotorOutput::leave` stops the mix, then finishes the last saves, and then waits for the rest of `GILRS_STOP_WAIT` (100 ms) after the last stop that dropped a gilrs effect. The gilrs thread writes 0 to the pad in its next tick after the drop, so the wait keeps a motor from staying on. gilrs counts the time of an effect in its own ticks, which can come late, so the backend keeps the effect of a mix that ended at its time (`GamepadBackend::holds_mix()`), and the exit stops it and waits the full 100 ms. With no mix since a stop more than 100 ms ago, the exit does not wait.

When the process cannot stop the motors:

| Event | Linux | Windows |
| --- | --- | --- |
| The process is killed or crashes | The motor stops by itself after at most 100 ms, because each write of gilrs has a length of 100 ms. | The motor can stay on until the pad disconnects or another program sets it. |
| The game hangs | The gilrs thread writes the last levels until the end of the pulse. A pulse is at most 5 seconds. | The same as on Linux. |

### Browser output

gilrs has no vibration on a page, so on `wasm32` `GamepadBackend` gives the commands to `BrowserMotors`, which uses the Gamepad API of the page. web-sys has this API only with the build flag `web_sys_unstable_apis`, so `WebPads` has its own `wasm-bindgen` bindings. A test gives `BrowserMotors` a fake `BrowserPads`, so no test reads a real gamepad.

* **The pad**: The connected pad with the newest `timestamp` is the pad of a new mix. `Change` keeps the pad of the mix. Before a mix on another pad, the backend resets the actuator of the old pad. The pad of the mix is lost when no connected pad has its `index`.
* **The commands**: `Start` and `Change` call `vibrationActuator.playEffect("dual-rumble", { duration, strongMagnitude, weakMagnitude })`, with the time in milliseconds, `low` as `strongMagnitude` and `high` as `weakMagnitude`. A new effect replaces the effect that plays. `Stop` calls `reset()`.
* **The status**: The checks go in this order. A browser with no `Gamepad.prototype.vibrationActuator` is `Unsupported`. With no connected pad, the status is `NoGamepad`. A pad whose actuator is `null` is `NoMotors`. An actuator whose `effects` do not have `dual-rumble` is `Unsupported`. An actuator with no `effects` list counts as one with `dual-rumble`, as older browsers give it.
* **The results**: The promise results `complete` and `preempted` are normal. Another result or a rejected promise gives one debug line and no page error.
* **The focus**: On a page, `FocusPause::has_window_focus()` uses the focus of the game, so a page that never had the focus can play a pulse. A player can start a browser game with only the gamepad, and the browser shows a gamepad to a page only after a press on it while the page is visible.
* **The exit**: `GameHandle::stop()` and the first script error go through `exiting`, so `MotorOutput::leave` resets the actuator of the mix. A page cannot block, so the exit does not wait. When the player closes the tab, the page becomes hidden, and the browser stops the effects of its gamepads.
* **The rate**: A script that changes the levels in each frame gives one `playEffect` in each frame. The engine has no limit for this.

## Browser Start (`phi_web`)

`phi_web` is a `cdylib` with one function for the page:

```ts
start(canvas: HTMLCanvasElement, files: GameFiles, callbacks: GameCallbacks): Promise<GameHandle>
```

* `GameFiles` has `manifest` (the text of `phi.toml`), `scenes` (the text of each scene by project path), and `prefabs` (the text of each prefab by project path). It has no font files yet.
* The page must load the script bundle of the game with a `<script>` tag before `start`. The bundle is CommonJS, so the page first loads the shim that sets `module` and `exports`.
* The promise gives a `GameHandle` with `stop()` and `capturedKeys()` when the renderer submits its first frame. `capturedKeys()` gives the `KeyboardEvent.code` of each key in the input map, but never Tab.
* The promise rejects with an `Error` that has a `kind`: `missing-file` (with the path), `no-graphics`, `script` or `engine`. After the start, `callbacks.onError` gets each error that stops the game. A Rust panic goes to the console and has the `engine` kind. Before the start, it rejects the promise. After the start, it goes to `onError`.
* The engine writes its `tracing` events to the console. An error goes to `console.error` and a warning to `console.warn`. Each line has the target, the message and the fields, for example `phi_storage::storage: The saved settings are damaged, so the game does not use them place=phi/Game A/settings reason=...`. The lower levels stay hidden. `setLogLevel(name)` shows the lines down to `info`, `debug` or `trace`, and `warn` sets the default again. An unknown name gives one warning for each engine that loads, and the level does not change. After a fallback, the loader loads a second engine, so it gives a second warning. The shipped page and the test page call it for `?log=<name>`. The subscriber is set one time, when the page loads the engine module, so a second start on the page uses the same subscriber.
* Only the `tracing` events go to the console. wgpu and naga write with the `log` crate, and a bridge would give lines to a normal game, so their lines do not show. A GPU error that stops the game goes to `onError` as before. A panic does not go through the log, so the panic hook writes it to the console one time.

`tests/web` has a test page and Playwright tests that start Lampwarden in Chromium with Standard and Basic. `phi build --web` makes the page files. `scripts/build-web-test-hooks.sh` builds Standard with hooks by default. Use its `basic` argument to build Basic with hooks.

### Test Hooks (`test_hooks`)

The `test_hooks` feature of `phi_web` (and of `phi_engine`) adds functions for the browser tests. The test page loads Standard with hooks at `?hooks`, Basic with hooks at `?backend=basic&hooks` and Full with hooks at `?backend=full&hooks`. It also reads `?log=<level>`, as the loader page does. A browser test checks that the shipped `phi_web.js` and `phi_web_bg.wasm` omit the hook names.

* `startStepped(canvas, files, callbacks)` starts a game as `start` does, but the game takes no steps of its own. The host still draws each frame. A stepped game never takes a focus pause.
* `new TestStorage(game)` opens the saves of a game in the page, with no start of a game. `load` and `save` use one slot of them.
* `stepFixed(input)` gives the game only this synthetic input (`ReplayInput`) and steps one fixed update. An uncaught script error rejects the promise. A recoverable destroy hook error does not. `ReplayInput` can carry `mouse_delta`, two pixel values that count once in both phases. A zero movement is absent from the recording.
* `state()` gives `GameState`: the world position of each named entity (Z zero for a 2D-only entity), the 2D world position of each named entity with a 2D transform, the 3D world affine matrix of each named child with a 3D transform, the intensity of each named point light, and the texts and bar values of the visible interface layers. An entity with a unique name is in the state by its name. Entities that share a name, such as the parts of a prefab that a scene places more than once, are in the state by the path of their named ancestors and their own name, for example `LampStand1/LampBase`. `duplicates` counts the entities that still share a key, and their values are not in the state. Only entities with a position or a light count. The key of an entity changes to its path when a second entity with its name appears during the game, so give unique names to the entities that a test reads. It also gives `audio`, the `AudioStats` of the game.
* `audioState()` gives the `phi_audio::AudioState` that the `audio.state` tool gives on the desktop. Thus a browser test reads the volumes of the buses and sounds with the same values as a desktop test. `state()` does not give it, because a replay test compares the full `state()` of each step.
* `capture()` draws a frame and gives it as a PNG file. Standard reads the frame back from a GPU texture. Basic encodes the pixels from the CPU renderer.

Each hook runs in the event loop of the page (`GameControl::run_test_hook`), so each hook gives a promise.

`crates/phi_engine/tests/lampwarden/replay.rs` records a careful player who starts Lampwarden at the title and wins it: the input and the `GameState` of each fixed update, in `tests/replay/lampwarden.jsonl`. The player presses the buttons of the menus with the synthetic `ui_accept` action. The desktop test plays the recorded input and requires the same text for each state. `PHI_RECORD_REPLAY=1` records again, for example after a change to the rules of the game. `tests/web/replay.spec.ts` plays the same input with `stepFixed` and compares each state with the limits in `replayComparison.ts`. [SCRIPTING.md](SCRIPTING.md#the-same-game-on-both-targets) gives the rules that keep the two targets equal.

`crates/phi_engine/tests/jump_buffer.rs` checks a 2D project in `tests/replay/jump-buffer`. A press nine fixed steps before landing expires. A press five fixed steps before landing makes the player jump again. `PHI_RECORD_JUMP_BUFFER=1` writes the desktop recording to `tests/replay/jump-buffer.jsonl`. The browser test `tests/web/jump-buffer.spec.ts` plays all 24 steps on Standard and Basic and requires exact equality of each state.

## Web Build (`phi build --web`)

`phi build --web <project> --out <dir>` in `phi_cli` makes a folder of static files:

* `phi_web_bg.wasm` and `phi_web.js`: the Standard engine (WebGL2) and its bindings.
* `full/phi_web_bg.wasm` and `full/phi_web.js`: the Full engine (WebGPU) and its bindings.
* `basic/phi_web_bg.wasm` and `basic/phi_web.js`: the Basic engine (2D canvas) and its bindings.
* `game/phi.toml`, the scene files under `game/scenes/`, the prefab files under `game/prefabs/`, and the font files in the `[ui]` table: the project files, read by `ProjectSources` as the desktop reads them. A font in the asset folder is written once.
* The license files of the project fonts. The family of a font is its file name up to the first `-`, and the build copies `<family>-OFL.txt` and `<family>-LICENSE.txt` from the folder of the font, if they are there. So the faces of one family share one license, and two families in one folder each keep their own.
* `engine/fonts/HankenGrotesk-OFL.txt`: `BUNDLED_FONT_LICENSE` of `phi_ui`, because the engine file has the bundled fonts. It is outside `game/`, so it cannot have the path of a game file. The build writes each path one time, and a second write to a path stops it with `WebBuildError::SameOutputPath`.
* `game/scripts.js`: the minified Bun bundle, with the same options as the desktop. The command loads it in QuickJS first, so a `phi-engine` package of another script protocol stops the build.
* `game/shim.js`: `COMMONJS_SHIM`, the same CommonJS globals that QuickJS gets.
* `index.html`, `loader.js`, `render-level.js` and `loader.css`: the loader page (see below). The command writes the name of the game and a table of its controls from the input map into `index.html`. The name of each action and axis is its label in the `[input.labels]` table of `phi.toml`, such as "Hold to light a lamp" for `light`. An action or axis without a label shows its name, with `move_x` as "Move x".
* `screenshot.webp`: the picture that the loader page shows before Play. The project gives it in its root folder, and the build stops if it is missing. The developer chooses a frame that shows the game. A frame at a fixed time can show a title or a dark start. The build also needs no graphics device, and a lossy WebP is much smaller than the lossless WebP that the `image` crate can write. The picture is part of the download.
* `game/assets/`: the non-hidden files of the asset folder, with the same names and bytes. A symbolic link can name a visible file or directory inside the asset folder. Links outside the folder, hidden targets and links that repeat an ancestor directory are not included.
* `game/composed/` holds one WGSL file for each use and level of a game shader. A JSON index for each source and level gives the original names and vertex hook flags. The browser reads the binding layout and frame inputs from WGSL with Naga.
* `files.json`: the path and size of each other file. The scene, prefab and font entries also have a kind, so an asset with the same extension is not mistaken for a game scene. It also marks the folder as a web build, so a later build can replace it. The command does not write to a folder with other files.

Before the build, the command checks for Bun 1.1.30 or later and the `phi-engine` package, and says what to install. Then it checks `phi-names.d.ts` with `check_names_file`. A missing or stale file stops the build with the message of `phi types --check`. The check leaves the names file as it was. A `phi` that compiles the engine also checks for `wasm-opt` and the `wasm-bindgen` version. After the build, it shows the gzip size of each file, the total size of the assets, and a separate package total for Full, Standard and Basic. Each total includes all shared files and only the engine of that level. A browser may not request all packaged files. The build does not have a size limit. `phi.toml` has no `[web]` table, so the old `max_gzip_kb` setting stops the desktop game and the web build with the unknown name error. Desktop game loading checks the same asset inventory. It reads the files on demand. The engine no longer exports the Rust `WebMeta` type or the `ProjectManifest.web` field. Remove references to them. CI puts the size report of the Lampwarden web build in the job summary of each PR, including the gzip size of each engine `.wasm` file and the total for each level. The Meshy-sized fixture also reports the asset size.

### Engine files

`EngineFiles` in `phi_cli` gives the engine files that match this `phi`. It has two values:

* `Embedded`: a release `phi` has the `prebuilt-web-engine` Cargo feature. `include_bytes!` puts all three engine pairs from `crates/phi_cli/web-engine/` (Standard at the root, Full in `full/` and Basic in `basic/`) into the binary, and the command writes them. Thus a release `phi` needs only Bun, and it needs no repository.
* `Source`: a `phi` without the feature compiles `phi_web` from the repository that `phi` was built from, so that a change to the engine source is in the next build. It uses `cargo build --profile web-release --no-default-features` with exactly one renderer feature: `webgl` for Standard, `webgpu` for Full or `basic` for Basic. It also uses the `wasm-bindgen` CLI at the version of the crate in `Cargo.lock`, and `wasm-opt -Oz`. The `web-release` profile in the root `Cargo.toml` has `opt-level = "z"`, fat LTO and one codegen unit. These settings make the engine file much smaller than the `release` profile does. The desktop release build does not use it. Each shipped build and each build with test hooks uses a separate Cargo target directory. Builds of different variants cannot replace each other's raw engine while wasm-bindgen reads it.

`scripts/build-web-engine.sh <folder>` makes the engine files of a release `phi`. It runs `phi build-web-engine <folder>`, a command that is not in the usage text. That command compiles the engine with the same code as `Source`, so the script and `phi build --web` cannot use different arguments. Git ignores `crates/phi_cli/web-engine/`. To build a release `phi`:

```bash
scripts/build-web-engine.sh crates/phi_cli/web-engine
cargo build --release -p phi_cli --features prebuilt-web-engine
```

The web test builds of `yarn test:web:build` run `phi` through `scripts/phi.sh`. With no `PHI_CLI_FEATURES`, each build compiles the engine from the source. In CI, the `web-engine` job runs `scripts/build-web-engine.sh` one time for each run. The `browser-tests` and `release-build` jobs put its files in `crates/phi_cli/web-engine`, and `browser-tests` sets `PHI_CLI_FEATURES=prebuilt-web-engine`. Thus all test projects use the engine files of the commit, and the release build uses the same files. The `web-test-engines` job compiles the engines with test hooks (`yarn test:web:hooks`) at the same time, on a separate runner. Locally, `yarn test:web:browser` builds the engines with test hooks and then runs Playwright, as before.

The tests of the feature use the small fixture files in `crates/phi_cli/tests/fixtures/web_engine`. Copy that folder with its subfolders to `crates/phi_cli/web-engine/` before you run `cargo test -p phi_cli --features prebuilt-web-engine`. Then remove the folder, because a `phi` that you build with the feature after the tests has the fixture files in place of the engine.

### Loader page

The source of the loader page is in `crates/phi_cli/web`. `phi build --web` puts it in the build with `include_str!`. After Play, the loader chooses the engine before it downloads it.

* Before Play, the page shows the screenshot, the name of the game, a Play button and the controls. It loads no engine or game file.
* On a device with no fine pointer (`any-pointer: fine` is false), the page shows the screenshot and says that the game needs a keyboard or a gamepad. It does not show Play.
* Outside Linux, the loader first asks for a WebGPU adapter with `powerPreference: "high-performance"`. On Linux it skips WebGPU unless the URL specifies `?level=full`. The loader next probes WebGL2, then uses Basic if no GPU level can start. `?level=standard` and `?level=basic` set a lower maximum.
* `?log=<level>` sets the level of the engine log in the console when the engine loads: `warn` (the default), `info`, `debug` or `trace`. For example, `?play&log=debug` starts the game at once and shows the debug lines.
* After Play, the progress gets the focus, because Play is hidden. The page reads `files.json` and downloads only the selected engine pair, `phi.toml`, the scenes, the prefabs and the fonts. It runs `shim.js` and `scripts.js` with `<script>` elements. The progress shows the bytes from `files.json`, with no animation. The page also gives Rust the asset paths from the file list. It does not download their bytes. The Rust `FetchReader` fetches each named file on request. Then the page starts the game and gives the focus to the canvas.
* If an engine pair cannot load, or its start reports `no-graphics`, the loader tries the next level. After a failed renderer start it replaces the canvas, because [a canvas cannot change its context kind](https://html.spec.whatwg.org/multipage/canvas.html#dom-canvas-getcontext). It keeps the common game files and does not run the scripts again. Game file and script errors stop the start.
* A file that does not load, and a `files.json` that does not list the files, give a `missing-file` error. A script that throws when it loads gives a `script` error.
* An error shows its kind, its message and a Reload button over the last frame of the game, or over the screenshot before the start. The Reload button gets the focus.
* A `meta` tag sets the content security policy of the Browser games HLDD. So the page has no inline script or style, and the browser runs no code from text.
* `loader.js` and `render-level.js` are JavaScript with JSDoc types. The shipped files are the checked files, so the build needs no TypeScript compiler. `tsc -p crates/phi_cli/web` checks them, and the root ESLint and Prettier check them too.
