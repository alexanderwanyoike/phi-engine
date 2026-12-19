# Phi Engine Architecture

## Overview

Phi Engine is built around a **tiny, dependency-light Entity Component System (ECS) core** (`phi_core`) and a **strict plugin architecture**. Nothing is hard-coded into the core. Input, scenes, the game interface, audio, scripting and netcode are plugins that register resources, systems, and events onto an `App`. `RenderPlugin` of `phi_render` adds only the extract step, which writes the `FrameDesc` of each frame. The renderer and the live tools (RPC and MCP) are not plugins. The live tools read and change the `World` of an `App` between its frames. The renderer does not read the `World`. It draws the `FrameDesc` (see [RENDERING.md](RENDERING.md#frame-description)).

## Crates

Each crate depends only on the crates in its row, so the graph has no cycles:

| Crate | Engine crates that it uses |
| :--- | :--- |
| `phi_core` | None |
| `phi_asset`, `phi_input`, `phi_net` | `phi_core` |
| `phi_audio` | `phi_core`, `phi_asset` |
| `phi_scene` | `phi_core`, `phi_asset` |
| `phi_animation` | `phi_core`, `phi_scene` |
| `phi_physics` | `phi_core`, `phi_scene` |
| `phi_particles` | `phi_core`, `phi_asset`, `phi_scene` |
| `phi_ui` | `phi_core`, `phi_input`, `phi_scene` |
| `phi_render` | `phi_core`, `phi_asset`, `phi_scene`, `phi_ui` |
| `phi_render_wgpu` | `phi_render`, `phi_core`, `phi_asset`, `phi_scene`, `phi_ui` |
| `phi_render_cpu` | `phi_render`, `phi_core`, `phi_asset`, `phi_scene`, `phi_ui` |
| `phi_script` | `phi_core`, `phi_asset`, `phi_scene`, `phi_input`, `phi_ui`, `phi_audio`, `phi_physics` |
| `phi_rpc` | `phi_core`, `phi_asset`, `phi_scene`, `phi_animation`, `phi_input`, `phi_ui`, `phi_render`, `phi_render_wgpu`, `phi_render_cpu` |
| `phi_mcp` | `phi_core`, `phi_rpc` |
| `phi_engine` | All of the crates above. `phi_net`, `phi_rpc` and `phi_mcp` only with the `live_tools` feature |
| `phi_cli` | `phi_engine`, `phi_rpc`, `phi_mcp` |
| `phi_web` | `phi_engine` without its default features |

The frame interface, extraction, primitive geometry and per-mesh light selection live in `phi_render`, which has no GPU dependency. The Full and Standard implementations, shader compiler, pipeline catalog and headless capture live in `phi_render_wgpu`. Cargo composes the built-in material from shared WESL templates and a default hook module. The forward template has the surface and light hooks. The depth template has the shadow and AO variants. The renderer loads the composed WGSL. The Basic renderer in `phi_render_cpu` draws 2D and 3D scenes through the same `FrameRenderer` interface without linking the GPU backend. The desktop window host selects it when the GPU is unavailable. The Basic web engine links `phi_render_cpu` instead of `phi_render_wgpu`. [ADR 0009](adr/0009-renderer-crate-boundary.md) records the boundary.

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
│                  60 Hz), and the netcode if an   │
│                  app adds NetServerPlugin        │
│      FixedPostUpdate runs 3D physics, events     │
│      and advances the animation clips.          │
│  3. Update:      Scripts, UI events and sampled  │
│                  render animation poses         │
│  4. PostUpdate:  End the input frame, the UI     │
│                  layout and draw list, the world │
│                  transforms, audio, the          │
│                  particles and the extract step  │
│  5. Render:      No system of the engine yet     │
└──────────────────────────────────────────────────┘
   │
   ▼
After the frame, the host draws the FrameDesc: the Full HDR scene or the Standard forward scene, bloom and then the interface. Full applies the tone map after bloom; Standard applies it in the scene pass.
```

`App` keeps one system list per stage in a fixed array. The systems of a stage run in the order that the plugins add them. The project loader adds the plugins in this order: asset store, input, interface, scene, audio, physics, scripts, animation, particles, render. The render plugin is last, so the `FrameDesc` has the changes of all the other systems of the frame.

While `Time::paused` is `Some`, the frame starts no fixed steps and `Time::elapsed` does not increase. If a system pauses the game in `FixedUpdate`, `FixedPostUpdate` still finishes that step. If this is before the step limit, the time for later steps stays in the accumulator until the game resumes. The other frame stages still run, so menus and the interface work while the game is paused. The value of `paused` gives the `PauseReason`. `Time::fixed_fraction()` divides the time left by the duration of one fixed step. If a pause leaves one full step or more, the result is 1. After eight fixed steps in one frame, Phi discards the unused whole steps and keeps only the fraction. During slow frames the fixed simulation runs slower than real time and does not catch up later.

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

A loader registers its file extensions, requests file dependencies and sets the main asset and its labelled parts. The desktop reader reads and decodes on one worker thread. The asset plugin applies completed results in path order in `PreUpdate`. A failed reload keeps the previous data and reports the error. A successful reload replaces data at the same handle and raises its version. The render extract step shares the new view with the renderer. A sound that plays keeps its old encoded byte stream. Its next playback reads the new data.

`MemoryReader` supplies files to headless tests. `DirReader` reads project files from `assets/`. `wait_ready` waits for a load without a game tick.

Scene and prefab documents collect their asset paths. The entry scene waits before the first game step. A scene change keeps the old scene until each asset is ready or failed. The asset plugin updates the loading pause before input. It only clears its own pause. If a game or focus pause takes priority, Time keeps the loading owner and restores it on resume. The fixed-step gate still uses one pause reason.

The scene plugin registers the PNG and JPEG loader. An image holds RGBA8 mip levels and sampler values. The extract step shares an `Arc<RenderAssets>` in `FrameDesc`. It replaces the view when an image, mesh, skin or game material version changes. A change in the game material load errors also replaces the view.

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

`AnimationPlugin` advances active clips in `FixedPostUpdate` after scripts. A looped clip wraps; another clip holds its end pose. Speed zero holds the current time. Repeated play of a clip that is still playing updates its options and keeps its time. A clip that does not loop restarts at 0 when it has ended. If the call gives a time, use it. Hot reload keeps the clip handle. The next fixed step limits the clock to the new length. Missing channels use the target's rest transform. If sampling fails, that animator keeps its last simulation pose. Other animators continue. The engine gives one warning for each animator and clip.

The main clip and the outgoing clips are in a `Playback`, which is `Animator::base`. A play of another clip with a positive crossfade moves the old main clip to the outgoing clips. Each outgoing clip keeps its own clock and speed. Its raw weight falls by one full weight per configured fade duration, as in Bevy. An interrupted main that starts fading at less than full weight thus reaches zero sooner. The countdown uses the remaining duration to avoid a residual weight at an exact fixed-step boundary. The latest outgoing clip takes its raw share of the remaining weight first, then the older outgoing clips do the same. The new main takes the remainder. A zero-duration transition removes all outgoing clips. Repeated play of a clip that still plays changes its options without a new transition. An ended clip that does not loop starts again. A positive crossfade blends its end pose into the new play. A new replay keeps the weight of earlier fades of that same end pose.

Each clip supplies its own pose, with rest transforms for missing tracks or channels. Translation and scale use the weighted sum. Rotations use a weighted quaternion sum with the signs matched to the first quaternion, then normalized. The render pose samples the same clips and interpolates their weights from the previous fixed step. An outgoing clip that reaches weight zero is removed from simulation but kept in the render history for that last step.

An `Animator` can also have named layers over its base. `SceneCommand::SetAnimationLayer` adds a layer or changes its bones or its weight from 0 to 1. Each bone name selects the first imported node with that name in depth-first order, as a bone attachment does. The `BoneMask` of the layer holds the target paths of those nodes and of all the nodes below them that the same animator moves. A model on a bone has its own animator, so it is not in the mask. `PlayAnimationArgs::layer` plays a clip on a layer with the same rules as on the base. At least one track of the clip must move a bone of the layer. Each layer has its own `Playback` and clock. For each target, the plugin samples the base, then each layer whose mask has the target, in the order that the layers were added. The pose below is the rest pose for the sampling of a layer, so a bone with no track keeps the pose below. The layer weight multiplies the clip weights of the layer, and the pose below gets the remainder. With no base clip, a bone of a layer starts from its rest pose. An outgoing clip of a layer can be nothing, which is the pose below. So the first clip of a layer fades in from the pose below, and `SceneCommand::StopAnimation` fades the clip out to it, with the same greedy weights as a crossfade. The clip that a stop or a play interrupts keeps its current weight. The greedy rule scales the older outgoing clips again, as in Bevy. When a layer stops with no base clip, its bones take the pose below in the next fixed step, so they do not keep the last pose of the layer. The base has no stop, and its first clip starts at full weight. The render pose mixes the layer weight between the last two fixed steps, as it does for the clip times and the fades. The animator state lists the layers. See [ADR 0017](adr/0017-animation-layers.md).

In `Update`, the plugin samples the clip at the simulation time minus the unused fraction of the last fixed step. It writes `RenderPose3D`, not the local transform. The one physics interpolation switch also controls animation interpolation. A pause or loading hold stops the clock and holds the render fraction. `phi_animation::write_poses` writes the exact simulation pose and removes the render poses for an immediate capture. See [ADR 0016](adr/0016-fixed-step-animation.md).

## Particles (`phi_particles`)

An effect file (`.vfx`) in `assets/` holds 1 to 16 named emitters. `EffectLoader` in `phi_scene` reads it into a `ParticleEffect` and checks each field. The `Particles` component of an entity holds the effect handle, `playing`, an optional seed, a `tint`, `despawn_when_done` and a private list of actions (`burst`, `clear`). See [ADR 0019](adr/0019-cpu-particles-from-effect-files.md).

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

**Space.** The simulation reads `GlobalTransform3D`, or `GlobalTransform2D` for a 2D entity. An entity with both uses `GlobalTransform3D`. The scale of the entity scales the shape. A `local` particle keeps its position and velocity in the space of the emitter, and `EffectInstance::transform` gives the world transform of the last step. So in local space `gravity` turns and scales with the entity, as in Godot. A `world` particle starts at the world transform of the emitter and then stays in the world. The full transform also changes its start velocity, so the scale of the entity scales the speed, and a scale that is not the same on each axis moves the velocity out of the cone of `spread_degrees`, as in Godot. The radial and tangential forces of a world particle use the world origin and axis of the emitter, and its `gravity` is a world vector, as in Godot.

**2D.** On a 2D entity the particles use `x` and `y` at a `z` of 0, because the 2D `z` is a draw order. A sphere is a uniform disc, a sphere surface is a circle, a box is a rectangle and a ring lies in the screen plane. The spread turns the 2D direction by up to `spread_degrees` to each side, and a direction with no `x` and no `y` points along `x`, as in Godot. The axis is Z, and `gravity` has no Z.

No spawn makes the store hold more than `max` particles. A particle that ends inside its birth step does not go into the store, but it uses its seed. The file refuses a burst at or after the end of the `duration`. With no `duration`, the whole step is active and the clock stops after the last burst, so it keeps the precision of `dt`.

**Life values.** A curve blends linearly between its keys, and outside the keys the nearest key gives the value. A life value is the start value of a particle times its curve at `life`. A gradient blends each part of the colour in the same way.

**Outputs.** `ParticlesState` gives `playing`, `finished`, and the `name`, `emitting` and `count` of each emitter. An emitter can spawn again when the effect plays, the emitter emits and its `duration` did not end. An effect is `finished` when no emitter can spawn again and no particle lives. An emitter with no `duration` that emits can always spawn again, also with a `rate` of 0. So a one-shot burst effect needs a `duration` to finish. When a finished effect has `despawn_when_done`, the step applies `SceneCommand::DespawnEntity`, and a refused command is a `SceneError` event, as in the scene command queue. The step skips an entity that the despawn of a finished parent removed. When the `Particles` component goes, its `ParticlesState` goes in the same step.

The `ParticleDraws` resource holds a `ParticleDraw` for each emitter with live particles, in entity and emitter order, and the `ParticleInstance` values of all draws. The instances of a draw are in spawn order and in world space, so the draw step applies the transform of the entity to `local` particles. A draw has the entity, the emitter index, the place (the `z` of a 2D entity or the world position of a 3D entity), the blend, the look (the shape, or the loaded image and its filter), the quad kind (`flat` with the unit X and Y axes of a 3D emitter, and a 2D `flat` as a billboard), the flipbook grid, `emissive` and its instance range. The extract step moves the resource into `FrameDesc.particles`, and sorts the instances of each `alpha` 3D draw far to near for the main camera (see [RENDERING.md](RENDERING.md#transparent-order)). The renderer puts the 2D draws between the sprites by `z`, then by entity (see [RENDERING.md](RENDERING.md#2d-particles)). An instance has the world position, the size, the colour (the gradient times `alpha` times `tint`) and the rotation in radians. The entity transform scales the size by the uniform scale with the same area (2D) or volume (3D), because a particle has one size. On a 2D entity the rotation of the entity also adds to the rotation of the particle. A `local` particle takes the scale and the 2D rotation of the entity in each step, as in Godot. A `world` particle takes them at its spawn, at the same time as its velocity, and keeps them. A `velocity` instance has the world velocity times `stretch` as its stretch axis, and each instance has its flipbook frame (see [RENDERING.md](RENDERING.md#flipbooks-streaks-and-flat-quads)). A `ribbon` draw gives its points with a tangent and a texture `u`, and no rotation and no flipbook frame (see [RENDERING.md](RENDERING.md#ribbons)).

**Same bits.** Each particle takes its random values in one fixed order from its own seed. `ParticleRng` copies `idhash` and `rand_from_seed` (Park-Miller) from Godot. The emitter seed is `idhash(entity seed + emitter index)`, and particle `n` gets `idhash(emitter seed + n)`. So a change of `rate` does not change the values of the other particles. An entity with no seed gets the next value of a counter in entity order. The `f32` methods of `std` use the platform library on the desktop. So the shapes, the spread, the drag and the draw scale and rotation of the entity call the `libm` crate for `expf`, `sinf`, `cosf`, `cbrtf` and `atan2f`, as `phi_physics` does (see World Transforms). `sqrt` and `floor` are exact in IEEE 754, so `std` is safe for them. `crates/phi_particles/tests/simulation_bits.rs` states the bits of fixed cases.

## Scene Commands (`phi_scene`)

The RPC crate owns the schemas that validate the native methods and describe the MCP tools. The RPC server (`phi_rpc`) changes the scene through **`phi_scene::SceneCommand`**, so `phi rpc`, MCP (`phi_mcp`) and agents have the same operations. A later visual editor must use the same commands. A rejected command in the scene command queue sends a `SceneError` event. The `animation.play` method applies `SceneCommand::PlayAnimation` and returns the `AnimatorState`. With an explicit clip time, it calls `phi_animation::write_pose_for` and propagates transforms before it returns, with no simulation step. `animation.set_layer` and `animation.stop` apply `SetAnimationLayer` and `StopAnimation`. A stop with no crossfade also writes the pose at once. An external clip file uses the same asset wait as a scene load and also waits for a reload. After a failed reload the last good data stays usable. The entity listing and tree give the animator state of each model root.

The scripts and the scene loader do not use `SceneCommand` for each change:

* `load_scene_into_world` checks the scene physics and replaces the scene in the `World`. Scene version 8 adds prefab placements. Version 13 adds sprite image paths, pixel regions and sampling filters. File paths resolve to image handles before a scene replaces the current world. Each root and child is a `SceneNode` that holds an entity, a prefab placement or a model placement. The loader links them with `set_parent` and sends `SceneLoaded` after all entities load. `SceneDocument` upgrades older scene files. An unknown field in any part of a scene file, such as the environment, a light, a transform, a script or a material, is an error that gives its path, so the engine does not ignore a misspelt or removed value. See [Scene File Versions](RENDERING.md#scene-file-versions).
* The loader checks all prefab paths and root properties before it removes the old scene. Placement overrides can change the fields of an existing Body, Collider2D, Collider3D or CharacterBody on the root. The loader checks the resulting physics fields and layer names before placement. It then places the prefab entities in depth-first order and marks each instance root with `PrefabInstance`.
* The bridge of `phi_script` spawns, changes and removes the entities of the scripts in the `World`. It sends scene commands for main camera and post-process changes.
* Script protocol 31 sends sorted `dead_ids` for entities removed outside a script despawn and for spawns that Rust refused for a reason other than physics. It sends these IDs until a step succeeds. The runtime uses these changes to keep its set of Rust entity IDs.
* Script protocol 33 adds animation layers. The scripts send `set_animation_layer`, `stop_animation` and a `layer` in `play_animation`, and these go through `SceneCommand`. The animator state has its `layers` with a clip label for each layer, and the clip catalog has the node names of each model in `bones`, so the scripts check a bone at the call.
* Script protocol 30 adds `play_animation`, the animator state (with its model path) in entity data, and a catalog of available clips. The bridge refreshes the catalog when the asset server revision changes. The catalog keeps the last good clips during a reload and after a failed reload. Live target path IDs travel with each animator when the targets change. Spawned prefabs give their model roots the same idle animator data and target IDs in the script mirror.
* Script protocol 36 adds `entity_updates`. Rust compares the world with a copy of the data that the scripts last had, and sends the transforms, render data and physics data that other tools changed ([ADR 0018](adr/0018-show-tool-changes-to-scripts.md)).
* Script protocol 35 sends child links in place of world pose data. QuickJS and the browser use the same `__phiWorldTransform` call during the script phase. Rust keeps the global matrices for the phase. It converts a child pose on demand. The SDK shares the result between 2D and 3D reads until the next phase. A removed child can still read its last phase pose during `onDestroy`, even if the last update threw an error.
* Script protocol 34 combines removed entity IDs, animation layers and render textures. The shared `WireRenderData` fields serve entity snapshots, prefab nodes, spawn and sync commands. The script bridge checks the target and layer names before it changes entity data. The `views` step data gives scripts the two main cameras and the project view names. Main camera commands use the existing scene command bus with the optional layer selection.
* Since script protocol 29, the wire sends sprite image paths, regions and filters in entity data, spawn and sync commands. Each step supplies the decoded image dimensions in `image_sizes`. The SDK uses these dimensions to check new regions.
* The interface commands of the scripts change `UiTree` (see "Game Interface" below).
* `Scene.change()` loads a scene from `SceneLibrary` at the start of the next frame (see "Projects in Memory" below).

`render.set_display` of RPC changes the `DisplaySettings` resource of `phi_render` and uses no `SceneCommand`. The display settings belong to the window of the player, not to the scene, and `phi_scene` cannot use the types of `phi_render`. `render.graphics` reads the game's `GraphicsSettings` resource. `render.set_graphics` changes the same resource, and the extract step copies it into `FrameDesc`. These settings are not scene data. `render.level` reads `RenderInfo` and can change `RenderSettings`. The window host makes the GPU device for the new level and puts its active information in the world. The host also writes the `FrameStats` resource after it submits a frame for presentation. The graphics query uses its adapter capabilities to report the effective sample count and FXAA setting. `render.stats` reads it, and the extract step gives the renderer a separate debug layer in `FrameDesc` when the player enables the stats overlay.

## Physics Data (`phi_scene`)

A scene file with physics fields must declare version 7. It can give an entity a `body`, a `character_body`, a `collider2d` or a `collider3d`. The loader puts these fields in the world as components, and the export writes them back. A missing field leaves the entity without that component.

A character body needs a collider and cannot share an entity with a body. An entity can have a collider in only one dimension. The collider must match the dimension of the transform when the entity has one transform. Physics values must be finite. Shape sizes must be positive. Collider material values, body damping and the character step and snap lengths can be zero or greater. The character safe margin must be positive. The maximum floor angle is from 0 to pi/2. The points of a polygon must follow the boundary of a convex area. Capsule and cylinder heights are full heights. A capsule needs a height at least equal to its diameter.

The loader checks each collider's layer list and mask against `CollisionLayerNames`. `CollisionLayerNames::new` and the project loader reject invalid names with the same rules. The default layer is `default`. An empty layer list selects the first layer. An omitted mask selects all layers, and an empty mask selects none. A load error gives the path of the field, such as `entities[0].children[1].collider3d.mask[1]`.

## Fixed-Step Physics (`phi_physics`)

The project loader adds `Physics3DPlugin` before the scripts on the desktop and in the browser.
Before and after `FixedUpdate`, the plugin collects entities with `Collider3D`, `Body` or `CharacterBody`. It reads each candidate once and uses the current parent chain. It inserts bodies into Rapier in entity index order.
It steps Rapier in `FixedPostUpdate`. A static child follows its parent at each sync, without velocity. A kinematic child moved in a fixed script phase uses the next kinematic position, so its motion can push other bodies. Phase-start edits are teleports and queries see the new pose. Movement inherited from a simulated ancestor after writeback remains the next kinematic target instead. Dynamic and character children keep their independent world poses. The plugin multiplies local rotation quaternions from the root down, even under shear. It writes local transforms from the parent inverse, with parents before children, then puts the poses in `BodyPoses3D` in entity index order. The script session sends the changed poses and velocities in its next phase. The runtime updates the shared values before it calls the game scripts. A singular parent disables its 3D physics child until the parent has an invertible transform. Impulses for a disabled body are rejected or cancelled if the parent became singular after the command.
`SceneCommand::SetPhysics` checks the physics fields of a script spawn or sync. `SceneCommand::ApplyImpulse` checks the entity and puts the impulse in `BodyImpulses3D` until the next fixed step. The physics plugin updates mass properties and applies the impulses after sync and before Rapier steps. It cancels an impulse if the body is gone or is no longer dynamic. A rejected physics spawn sends its script ID in the next accepted step so the runtime removes that entity.
A 3D collider without a body joins the nearest ancestor 3D body in its 3D transform chain as a separate collider on that rigid body. The collider keeps its entity ID, shape, layers and sensor flag. It uses the relative pose to the body and its world scale. A group without a 3D transform stops the chain. The body-frame stretch keeps unchanged child parts stable during rigid ancestor movement. When a part is removed, its collider is removed without replacing the body or the other parts. Rapier calculates mass from all parts. A body without any parts has unit mass.
Before a script phase, the session syncs the physics world with the scene. It takes the physics world and its entity ID maps into the call slot. The host installs `__phiPhysics(requestJson)` in QuickJS or in the page. The slot restores the resources after the phase, also if the script fails.

The typed `PhysicsWorld3D::intersect_ray` method uses Rapier's query pipeline. The query BVH uses current collider bounds and does not change the simulation's collision pairs. The first query builds this BVH from the collider handles. Queries reuse it across phases and fixed steps. Adding or removing a body, changing its kind or pose, or editing a collider invalidates the tree. Damping and gravity changes alone keep it. A scene load discards the tree. Ray and shape queries share their layer and entity filter. Shape overlaps give unique entities in entity index order. The script bridge maps its entity IDs to world IDs and back.

Each moving root 3D body has an `InterpolatedPose3D` component with its last two fixed poses. Physics records the initial pose before the first fixed move. It advances the pose history after each fixed step. It does not change the authoritative simulation pose for rendering.

`Time::fixed_fraction()` is the ratio of the remaining frame time to the fixed step time. The render transform pass uses this fraction to blend the two poses when interpolation is enabled. The script session sends eligible root body poses and the interpolation setting with the fraction. Thus the scripts can read the same render position without a physics transform change. A teleport resets both poses. An explicit reset marks a physics teleport until the next fixed step. The physics sync clears kinematic velocity for that move.
The same call slot runs Rapier's kinematic character controller during a fixed script phase. The request gives the current local script position and rotation, world velocity and character settings. Steps and ground snap use the current settings in engine units. The scene and movement request share one settings type and validation. Rust uses the parent snapshot to move and collide in world space. The controller casts the collider without changing the snapshot. It returns the new local position, world velocity and typed world-space slide collisions. The runtime applies the result to its entity before the script continues. The normal entity sync sends the position to the world.


A direct edit to a body sets its pose and clears its velocity. A script that moves a kinematic body in the fixed step sets its next Rapier pose. Rapier gives that body a velocity for the step.
A scene load clears the body poses and pending impulses and changes the scene revision. Physics starts a new Rapier world when the revision changes.

```toml
[physics]
gravity = [0.0, -9.81, 0.0]
layers = ["world", "props"]
```

Gravity defaults to the value above. A root with a 3D collider is fixed by default. With no transform, it starts at the origin.
The entity scale changes the collision shape. A 3D dynamic body without a collider has unit mass.
The names in `layers` select up to 32 bits in order. The default is `["default"]`.
Rapier uses a symmetric collision rule. The mask of each collider must include a layer of the other collider.
Sensors enable all active collision types and collision events. Rapier's `ChannelEventCollector` gives the events of each fixed step. Phi keeps old collider handles until Rapier gives the exit events, maps them to live entities, and sorts by kind and entity index. `PhysicsEvents` holds the resulting events. The script plugin calls its physics phase in `FixedPostUpdate` only when that resource has events. It sends each event to the two entities. A scene load clears the event resource and the collector.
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
* **A reparent with `KeepTransform::World`** cannot keep a shear, because a local transform has no shear. A rotated child under a parent with a non-uniform scale has a shear in its world transform. After the reparent, such a child can change its shape and its area, not only lose the shear. The kept rotation is a unit quaternion.

The desktop and the browser must give the same bits for each transform, so the workspace turns on two features of `glam`:

* **`scalar-math`**, because the SSE2 and NEON code of `glam` adds the terms of a quaternion product in another order than the scalar code of the web build. The affine products, the inverse and the split into scale, rotation and translation give the same bits in the two codes.
* **`libm`**, because the platform libraries (glibc, macOS, MSVC) give other bits of `sin`, `cos` and `atan2` than the `libm` crate of the web build.

`crates/phi_scene/tests/world_transform_bits.rs` states the bits of fixed cases on the desktop.

## Game Interface (`phi_ui`)

`phi_ui` depends on `phi_core`, `phi_input` for UI actions and `phi_scene` for texture links. It uses `taffy` (MIT) for layout and `cosmic-text` (MIT or Apache 2.0) for text. `serde` reads the element properties of script commands. It does not use `wgpu`, so all its tests run without a GPU.

* **`UiTree`**: The resource that holds the interface elements. Each tree starts at a layer. A layer has an anchor, an offset, a draw order, and the flags `modal` and `visible`. The tree refuses more than 4,096 elements with a clear error.
* **Units**: A UI unit is one pixel on a 1920 by 1080 window. The scale is the larger of min(width / 1920, height / 1080) and 0.75 times the display scale. Layers stay 32 UI units from the edges.
* **`UiFonts`**: The resource that holds the one `cosmic_text::FontSystem` of the interface, with the bundled Hanken Grotesk fonts and the fonts in `phi.toml`. The project loader of `phi_engine` makes it from `phi.toml` and adds `UiPlugin`. A font file that cannot be used stops the project (see [RENDERING.md](RENDERING.md), "Interface Text").
* **`UiLayout`**: In `PostUpdate`, `taffy` lays out the rows and columns of each visible layer in physical pixels. A measure function gives each text element the size of its text, and the layout keeps the shaped text in an `Arc`. Phi then puts each layer at its anchor. Layout runs only after a change that can move or resize an element (a new element, a new text, a new size or a hidden layer), or after the window size or the text scale changed. A new value or colour, such as the fill of a bar, or a new draw order, makes only a new draw list.
* **Controls**: `button`, `toggle`, `slider` and `choice` elements hold their label as children. A toggle, a slider and a choice also have a value part after the label: the box of a toggle, the track of a slider, and the arrows and the selected option of a choice. The layout gives the value part a taffy node of its own, and `UiLayout::part()` gives its rectangle. A choice gets the width of its widest option, so it does not change its size when the player selects another option. The layout keeps the shaped selected option as the text of the choice element. `UiTree` refuses a slider with a wrong range or value and a choice with no options or a wrong selection.
* **`UiDrawList`**: The graphics and text areas of each visible layer in physical pixels, from the lowest draw order to the highest. `UiGraphic` holds a shape or an image in draw order. The GPU and Basic renderers draw each layer's graphics before its text.
* **Images**: An `ImageProps` has a texture link, a width, a height and a tint. The tree stores the live `TextureLink`. Script commands use the same properties with a file path or a project render texture name. `ScriptUi` checks the source before it changes the tree. A new source or tint changes only the draw list. The image pass draws after the scene tone map (see [RENDERING.md](RENDERING.md#interface-pass)).
* **`UiStatus`**: The last text error of the renderer, such as a glyph atlas that cannot become larger. The renderer keeps it because it does not write to the world. Read it with `HeadlessRenderer::ui_status()` or `CpuRenderer::ui_status()`. A frame that draws all its text clears it.
* **`UiFocus`**: In `PreUpdate`, after the input of the frame, it moves the focus with the UI actions and the mouse, and puts the press and change events in `UiEvents` for the scripts. Left and right change a focused slider or choice. A change event has the new value, and the element keeps its old value until the scripts set it. It uses the layout of the last frame, which is the picture that the player sees. A visible modal layer keeps the focus and holds back the game actions. At startup it binds each UI action that the game does not bind. Add `UiPlugin` after `InputPlugin`, because the systems of a stage run in the order that the plugins add them, and the focus must read the input after `InputPlugin` reads the devices. The `pause` action pauses and resumes the game while no modal layer is visible.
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
| Audio | `cpal` / `rodio` 0.23 with WAV and Ogg Vorbis streaming and headless fallback | WebAudio through rodio / cpal. The first key or mouse press starts the output |
| Netcode | UDP sockets (LAN, and dedicated servers later) | Not in the web build (`live_tools` is off). Later: WebTransport / WebSocket bridge to same server |
| RPC and MCP Server | Embedded stdio / opt-in, authenticated local TCP JSON-RPC 2.0 | Not in the web build (`live_tools` is off) |

`GamepadBackend` in `phi_input` is the resource that reads the gamepads with `gilrs` in `PreUpdate`. Tests remove it to give their own gamepad state.

Sound files retain their source bytes. The audio loader checks WAV and Ogg Vorbis headers before it makes a typed handle ready. Each file playback has its own rodio Player (sink) on desktop and in the browser. The PostUpdate system applies play and stop events. Each playback has a new ID. A stop for an ID in the same frame as a play cancels that playback. Headless runs track loop IDs and play counts without an audio device. The last sound in the stats is a file path. A sound request that arrives before its data is ready waits without pausing the game. Phi logs one warning per late path. A stop request also removes a waiting sound. Script-local playback IDs map to engine sound IDs. A project gives the scripts its sound inventory with the first step. It sends the `sound_paths` field again only after the inventory changes. The names watch updates the inventory on the desktop. The browser uses the asset paths from the packaged game. A script reload stops the sounds of the old session. Scene changes do not stop them.

The browser opens and starts the rodio device sink during the first real key or mouse press in the game canvas. This gives WebAudio the user gesture it needs. Before that, the audio system drops one-shot requests and keeps loop requests until the device starts. A stop can cancel a waiting loop.

## `phi_engine` Features

`phi_engine` has one default feature, `live_tools`. It adds `phi_rpc`, `phi_mcp` and `phi_net`, the RPC server of the game window (`phi run --rpc`) and the MCP mode (`phi run --mcp`). These tools open network ports or let other programs control a running game, so a game in a browser must not contain them. See [ADR 0005](adr/0005-live-tools-feature.md).

* `phi_cli` uses the default features, so the desktop CLI has all the live tools.
* The web crate, `phi_web`, uses `phi_engine` with `default-features = false`.
* The `web` CI job checks the Full, Standard and Basic dependency trees separately with `scripts/check-web-dependencies.sh`. No build includes live tools. Each GPU build has only its own back end. Basic has no GPU code. Then it builds the web crates for `wasm32-unknown-unknown`, runs Clippy on them, and runs the browser tests (`yarn test:web`).

## Projects in Memory

`LoadedProject::from_sources(manifest, scenes, prefabs, fonts, scripts)` reads the manifest, scenes and prefabs as text. It takes fonts as bytes and scripts as a `ScriptSource`. The source maps use project paths as keys. A missing entry scene gives `ProjectError::MissingScene` with its path. A missing prefab gives `ProjectError::MissingPrefab` with the scene and prefab paths. A missing font from the `[ui]` table gives `ProjectError::MissingFont` with its path. The web build lists each prefab by project path in `files.json`. The browser fetches these files before the game starts and supplies them to the same project loader. `ProjectSources.assets` lists project asset paths without reading their bytes.

* On the desktop, `LoadedProject::load(folder)` reads `phi.toml`, each `.scn` file in the folder of the entry scene, and each font file in the `[ui]` table. Each of these scenes must be valid JSON, and the entry scene must be there. Phi does not read the old `.scene.json` extension. `phi_scene::check_scene_file` is the one check of the extension. A `.scene.json` file in that folder gives `ProjectError::SceneFile`, and an `entry_scene` in `phi.toml` that does not end in `.scn` gives `ProjectError::EntryScene`. For a `.scene.json` path, the message tells the developer to rename the file to `.scn`. `phi build --web` reads the files with `ProjectSources`, and the web start reads `phi.toml` with the same function, so they give the same errors. A font file that cannot be read gives `ProjectError::Io` with the full path and the cause. `ScriptSource::require_tools` checks Bun first, so a game without Bun 1.1.30 or later stops with `ProjectError::ScriptTools` before its window opens. Then it calls `from_sources` with `ScriptSource::Watched`, so the desktop and the web use one code path.
* `build_app` puts all the scenes in the `SceneLibrary` resource of `phi_scene`. `SceneLibrary::get` finds a scene by its path in the project. It checks the path with `ProjectPath` and `check_scene_file`, which are also the path rules of `scene.load` in RPC. Thus `Scene.change()` and `scene.load` accept only a `.scn` file. A `.scene.json` path gives the rename error, and a path with another extension gives an error. `Scene.change()` of the scripts uses the library, so a scene change is the same on the desktop and on the web.
* On the desktop, `ProjectSources::read` reads the `.pfb` files under `prefabs/` and its subfolders. It skips symbolic links. If the folder is absent, the project has no prefabs. Each file is a JSON object with a `version` and one `root`. Prefab versions start at 4 and use the scene entity format. Prefab nodes cannot refer to another prefab. The physics fields need prefab version 7 or later. Each prefab node gets the same physics checks as a scene entity. The project checks the layer names of all prefabs, also prefabs that no scene places. A prefab parse error gives its project path. `build_app` puts the parsed files in `PrefabLibrary`. The library uses normalized paths and keeps the same files until the next start. Tools that need only the manifest, scenes and fonts use `ProjectSources::read_without_prefabs`.
* The post-process table of `phi.toml` changes only the values it gives in each scene. The other scene values stay.
* `build_app` puts the `DisplaySettings` of the `[display]` table in the world. A desktop window then applies the settings file of the player (see [RENDERING.md](RENDERING.md#display-settings)).
* On the desktop, `write_names_file(folder)` writes `phi-names.d.ts` from `ProjectSources`. `check_names_file(folder)` compares the file with that text. Both functions give a `NamesFileState` (see [SCRIPTING.md](SCRIPTING.md#the-names-of-the-game)).
* `LoadedProject::load` writes the names file before the scripts load. On desktop, `build_app` adds one `ProjectWatch` system in `PreUpdate` that reads native file events from the [Notify debouncer](https://docs.rs/notify-debouncer-mini/0.8.0/notify_debouncer_mini/). It watches the project and scene folders, so an editor can replace `phi.toml` when it saves. It also watches `assets/` and `prefabs/` and their subfolders. It also watches the folder of the script entry and its subfolders, and records each script change in `ScriptChanges`, a resource of `phi_script`. The script runtime loads the scripts again when the count of changes is new, so the scripts need no watcher of their own. The first watch reads the project again to catch changes made during startup. Each update reads the manifest and scene paths, including the prefab paths, collision layers and asset paths. For TypeScript projects, Phi replaces the declaration after it writes the full new text. The game keeps its input map and scenes until the next start. A desktop asset reload replaces data at the existing handle and a failed reload keeps old data.
* `phi new` generates the names file from the copied project. The binary excludes the generated files from the templates.
* In a browser, `phi_web` gets the text from the page and uses `ScriptSource::Page`. A page gives no font files yet, so a font in `phi.toml` stops a web game with the `missing-file` error.

## Window Host

One window host (`windowed_host.rs`) runs the game on the desktop and in a browser. Only the start is different:

* The desktop start (`desktop_start.rs`) opens an OS window and runs `EventLoop::run_app`.
* The web start (`start_in_canvas` in `web_start.rs`) uses the canvas of the page and `EventLoop::spawn_app`, and returns at once. The page sets the size of the canvas. A page starts one game. Each engine attempt starts one event loop in its own WebAssembly instance.

The renderer starts as a future (see [RENDERING.md](RENDERING.md#graphics-start)). An `EventLoopProxy` event gives it to the host when it is ready. On the desktop, the game starts then. On the web, the host submits a frame from the initial scene before it reports the start or steps the game's scripts. A `HostListener` gets the start and each error that stops the game. On the web, an uncaught script error stops the game, because a page has no script reload and a player has no console. An error from a destroy hook is recoverable and stops neither the phase nor the game.

`Focused(false)` and `Occluded(true)` release all keys, mouse buttons and gamepad input, and pause the game with `PauseReason::Focus` (`focus_pause.rs`). On the web, winit sends these events when the canvas loses the focus and when the page is hidden. `InputState` ignores the gamepads until the window has the focus again, also when the pause has another reason. When the window is visible and has the focus again, the host resumes the game, but only from a focus pause. A game pause stays. A new window that never had the focus does not pause, because it did not lose the focus. For example, winit sends `Focused(false)` for a new window in Xvfb without a window manager, and agents run games there. A game that runs with `phi run --rpc` never takes a focus pause, because the RPC client steps it from another window. A lost focus still releases its input.

Each frame asks for the next frame (`frame_requests.rs`). While winit says that the window is hidden (`Occluded(true)`), or while the window has no size, the host asks for no frames, and the desktop event loop waits for the next event (`ControlFlow::Wait`). On macOS, `wgpu` 30 gives no frame at once for a hidden window and does not wait, so a host that still asked for frames would use a full CPU core. winit 0.30 sends `Occluded` on X11, macOS and the web. It does not send it on Windows and Wayland. Windows gives a minimized window the size 0 x 0, so the size rule covers it. On Wayland the host cannot find a hidden window, so it still asks for frames there. When the window is visible again, the host asks for one frame, and the frames continue. A hidden window takes no steps of its own, so its game time, its systems and its netcode stop until the window is visible again. A hidden game of `phi run --rpc` still answers each request. The RPC server sends an `EventLoopProxy` event for each request, and the host then answers the requests. Thus `playtest.step` still steps it.

Before each frame on the desktop, the host applies each value of the `DisplaySettings` resource that changed: the present mode for `vsync`, the frame limit (`frame_pacer.rs`) and the window mode (`fullscreen.rs`). Then it waits for the frame limit. It applies the window mode also when the window opens. When the display scale changes, the host gives the interface the new scale at once (`window_metrics.rs`). [RENDERING.md](RENDERING.md#display-settings) gives the settings.

An `AxisConfig` can map a gamepad axis to a named input axis. `invert_gamepad_axis` reverses only the analog contribution after its deadzone. Digital bindings, raw stick directions and synthetic axis values do not change.

`InputState` keeps each press and release of a key, a mouse button, a gamepad button and a synthetic action, also when the two come before one frame update. Each frame shows at most one change of a button, and a later change of that button waits for the next frame (`button_states.rs`). Thus a quick tap is pressed and just pressed in its frame, and just released in the next frame. At most one tap of each button waits, so the taps of a long frame, for example a load, are one tap and do not press a menu that opens later. Bevy (`ButtonInput`) and Godot (`Input`) also keep such a tap, but they show the press and the release in the same frame, and the action is not pressed in that frame. Phi shows them in two frames, because the actions, the axes and the UI directions read the level of the button. The gamepad backend gives the state of the gamepads after each button event of gilrs. In a browser, gilrs reads `navigator.getGamepads()` once in each frame, so a gamepad tap must last until the next frame. Keys and mouse buttons come from browser events, so a browser keeps their taps. A synthetic action comes from a test, a replay or `playtest.input` of RPC, and the game reads it in the next frame update, as the input of a device. Thus an agent can press the buttons of a menu.

`InputState` also keeps the input of the fixed steps (`fixed_step_input.rs`): a second set of button states (`step_buttons.rs`), with the same rules: each fixed step shows at most one change of a button, and at most one tap waits. The first fixed step of a frame takes the level of each action (after the UI hold-back) and each key of the frame. If a frame has no fixed step, `end_frame` takes the levels in `PostUpdate`, and the next fixed step gets them. Thus each press and release of a frame reaches the fixed steps once, also when a frame has two fixed steps or none, and a tap between two steps gives a press step and then a release step. `InputPlugin` calls `begin_fixed_step` in its `FixedUpdate` system. It adds 1 to the step counter (`step`), ends the last step and gives the new step the collected levels. For each button, it records the step that showed the last press and the last release (`step_action`, `step_key`), so that a hold time is a whole number of fixed steps. A frame gives its levels to the fixed steps only if the game is not paused when the input system runs. The asset plugin sets the loading pause before input. The first system of `InputPlugin` in `PreUpdate` reads `Time::paused` and calls `evaluate_frame` or `evaluate_paused_frame`. The doc comment of `FixedStepInput` gives the reason and each case of a pause inside a frame. The counter and the records do not reset when the scene changes or the scripts reload. `InputState::snapshot(phase)` gives the input that the scripts and RPC read. `InputPhase::FixedStep` gives the button facts of the last fixed step (`step_action`, `step_key`), and `InputPhase::Frame` gives the frame states with the press and release steps of the fixed steps. `phi_script` sends the fixed step view in the `fixed_update` and `physics` phases and the frame view in the `update` and `end_scene` phases. `playtest.input` of RPC gives the frame view.

`InputState` also sums the mouse movement, in pixels with +x to the right and +y down. `add_mouse_motion` adds the movement of the mouse device, and `add_synthetic_mouse_motion` adds the movement of a replay or a test. Both make the mouse the last device when the movement is not zero. A window without the focus drops the device movement, as it drops the gamepads, but it keeps the synthetic movement. The doc comment of `add_synthetic_mouse_motion` gives the reason. `evaluate_frame` moves the movement that came since the last frame to the movement of the frame (`mouse_delta`). The fixed steps take the movement of the frame with the levels of the buttons, and with the same pause rule. The first fixed step of a frame takes all the movement that no step took yet (`step_mouse_delta`), and a second step in the same frame gets zero. A frame with no fixed step keeps its movement for the next step. The doc comment of `FixedStepInput` gives the rule for the sum of the step movement. A frame that starts paused has no movement, and no fixed step gets its movement. Thus movement in a pause does not turn a camera, also not in the first step after the pause. `hold_back_actions` also sets the movement of the frame, the movement that waits and the movement of the last step to zero. Thus the game sees no movement while a modal layer is visible. Bevy (`AccumulatedMouseMotion`) and Godot give only the movement of each frame. Phi also gives the movement of each fixed step, because scripts read the input in `onFixedUpdate` and in `onUpdate`. `InputSnapshot` sends both `mouse_delta` and `step_mouse_delta` in each phase. The SDK selects the frame sum for `onUpdate` and the step sum for `onFixedUpdate`.

`WindowedHost::device_event()` gives `DeviceEvent::MouseMotion` to `InputState::add_mouse_motion()` on the desktop and in the browser. `InputState` drops device movement while the window has no focus. `CursorMoved` remains separate and gives the absolute mouse position. The window host ignores it while the cursor is locked.

The `Cursor` resource in `phi_input` keeps the requested mode and the actual state. It stays across scene changes and script reloads. By default, headless games confirm a lock without a window. A window host can take a lock request once and then report the result. The state gives `free` while a modal menu is open if the game enables that rule. In `PreUpdate`, `UiPlugin` gives the cursor the modal state of the same focus scope that keeps the game input back. The desktop window tries a locked grab and then a confined grab. If neither works, it hides the cursor and keeps raw motion available. A pending lock does not accept device movement. A player press that starts a lock holds back the actions and axes that were held or queued at that time. Later presses can reach the game after the player releases the held-back input. The next frame does not get mouse movement. Escape and a lost focus end the desktop lock. The host releases the actual grab at once. A new click or key press is necessary to confirm the lock again. `InputSnapshot::of` reads both the input and cursor resources for each script step and RPC response.

On the web, `WebPointerLock` listens for player input on the canvas and lock events on its document. It asks for raw movement and retries without that option if the browser does not support it. The host confirms the lock through `HostEvent::PointerLock`. A focused, visible canvas gives one Escape tap when a lock ends without a release request. The host drops Escape key events while locked and in the frame where the lock ends. A lost focus gives only the focus pause. See [ADR 0015](adr/0015-browser-pointer-lock.md).

On the web, winit prevents the default action of all keys on the canvas, and that includes Tab. The web start turns this off with `with_prevent_default(false)`. `loader.js` of the web build then prevents the default action only for the keys that `capturedKeys()` gives, so the game keys do not scroll the page and Tab still leaves the canvas. This filter is only in `loader.js`. The test page in `tests/web` does not have it.

## Browser Start (`phi_web`)

`phi_web` is a `cdylib` with one function for the page:

```ts
start(canvas: HTMLCanvasElement, files: GameFiles, callbacks: GameCallbacks): Promise<GameHandle>
```

* `GameFiles` has `manifest` (the text of `phi.toml`), `scenes` (the text of each scene by project path), and `prefabs` (the text of each prefab by project path). It has no font files yet.
* The page must load the script bundle of the game with a `<script>` tag before `start`. The bundle is CommonJS, so the page first loads the shim that sets `module` and `exports`.
* The promise gives a `GameHandle` with `stop()` and `capturedKeys()` when the renderer submits its first frame. `capturedKeys()` gives the `KeyboardEvent.code` of each key in the input map, but never Tab.
* The promise rejects with an `Error` that has a `kind`: `missing-file` (with the path), `no-graphics`, `script` or `engine`. After the start, `callbacks.onError` gets each error that stops the game. A Rust panic goes to the console and has the `engine` kind. Before the start, it rejects the promise. After the start, it goes to `onError`.

`tests/web` has a test page and Playwright tests that start Lampwarden in Chromium with Standard and Basic. `phi build --web` makes the page files. `scripts/build-web-test-hooks.sh` builds Standard with hooks by default. Use its `basic` argument to build Basic with hooks.

### Test Hooks (`test_hooks`)

The `test_hooks` feature of `phi_web` (and of `phi_engine`) adds functions for the browser tests. The test page loads Standard with hooks at `?hooks` and Basic with hooks at `?basic&hooks`. A browser test checks that the shipped `phi_web.js` and `phi_web_bg.wasm` omit the hook names.

* `startStepped(canvas, files, callbacks)` starts a game as `start` does, but the game takes no steps of its own. The host still draws each frame. A stepped game never takes a focus pause.
* `stepFixed(input)` gives the game only this synthetic input (`ReplayInput`) and steps one fixed update. An uncaught script error rejects the promise. A recoverable destroy hook error does not. `ReplayInput` can carry `mouse_delta`, two pixel values that count once in both phases. A zero movement is absent from the recording.
* `state()` gives `GameState`: the world position of each named entity (Z zero for a 2D-only entity), the 2D world position of each named entity with a 2D transform, the 3D world affine matrix of each named child with a 3D transform, the intensity of each named point light, and the texts and bar values of the visible interface layers.
* `capture()` draws a frame and gives it as a PNG file. Standard reads the frame back from a GPU texture. Basic encodes the pixels from the CPU renderer.

Each hook runs in the event loop of the page (`GameControl::run_test_hook`), so each hook gives a promise.

`crates/phi_engine/tests/lampwarden/replay.rs` records a careful player who starts Lampwarden at the title and wins it: the input and the `GameState` of each fixed update, in `tests/replay/lampwarden.jsonl`. The player presses the buttons of the menus with the synthetic `ui_accept` action. The desktop test plays the recorded input and requires the same text for each state. `PHI_RECORD_REPLAY=1` records again, for example after a change to the rules of the game. `tests/web/replay.spec.ts` plays the same input with `stepFixed` and compares each state with the limits in `replayComparison.ts`. [SCRIPTING.md](SCRIPTING.md#the-same-game-on-both-targets) gives the rules that keep the two targets equal.

`crates/phi_engine/tests/jump_buffer.rs` checks a 2D project in `tests/replay/jump-buffer`. A press nine fixed steps before landing expires. A press five fixed steps before landing makes the player jump again. `PHI_RECORD_JUMP_BUFFER=1` writes the desktop recording to `tests/replay/jump-buffer.jsonl`. The browser test `tests/web/jump-buffer.spec.ts` plays all 24 steps on Standard and Basic and requires exact equality of each state.

## Web Build (`phi build --web`)

`phi build --web <project> --out <dir>` in `phi_cli` makes a folder of static files:

* `phi_web_bg.wasm` and `phi_web.js`: the Standard engine (WebGL2) and its bindings.
* `full/phi_web_bg.wasm` and `full/phi_web.js`: the Full engine (WebGPU) and its bindings.
* `basic/phi_web_bg.wasm` and `basic/phi_web.js`: the Basic engine (2D canvas) and its bindings.
* `game/phi.toml`, the scene files under `game/scenes/`, the prefab files under `game/prefabs/`, and the font files in the `[ui]` table: the project files, read by `ProjectSources` as the desktop reads them. The web start cannot give the fonts to the engine yet.
* `game/fonts/OFL.txt`: `BUNDLED_FONT_LICENSE` of `phi_ui`, because the engine file has the bundled fonts.
* `game/scripts.js`: the minified Bun bundle, with the same options as the desktop. The command loads it in QuickJS first, so a `phi-engine` package of another script protocol stops the build.
* `game/shim.js`: `COMMONJS_SHIM`, the same CommonJS globals that QuickJS gets.
* `index.html`, `loader.js`, `render-level.js` and `loader.css`: the loader page (see below). The command writes the name of the game and a table of its controls from the input map into `index.html`. The name of each action and axis is its label in the `[input.labels]` table of `phi.toml`, such as "Hold to light a lamp" for `light`. An action or axis without a label shows its name, with `move_x` as "Move x".
* `screenshot.webp`: the picture that the loader page shows before Play. The project gives it in its root folder, and the build stops if it is missing. The developer chooses a frame that shows the game. A frame at a fixed time can show a title or a dark start. The build also needs no graphics device, and a lossy WebP is much smaller than the lossless WebP that the `image` crate can write. The picture is part of the download.
* `game/assets/`: the non-hidden files of the asset folder, with the same names and bytes. A symbolic link can name a visible file or directory inside the asset folder. Links outside the folder, hidden targets and links that repeat an ancestor directory are not included.
* `game/composed/` holds one WGSL file for each use and level of a game shader. A JSON index for each source and level gives the original names and vertex hook flags. The browser reads the binding layout and frame inputs from WGSL with Naga.
* `files.json`: the path and size of each other file. The scene and prefab entries also have a kind, so an asset with the same extension is not mistaken for a game scene. It also marks the folder as a web build, so a later build can replace it. The command does not write to a folder with other files.

Before the build, the command checks for Bun 1.1.30 or later and the `phi-engine` package, and says what to install. Then it checks `phi-names.d.ts` with `check_names_file`. A missing or stale file stops the build with the message of `phi types --check`. The check leaves the names file as it was. A `phi` that compiles the engine also checks for `wasm-opt` and the `wasm-bindgen` version. After the build, it shows the gzip size of each file, the total size of the assets, and a separate package total for Full, Standard and Basic. Each total includes all shared files and only the engine of that level. A browser may not request all packaged files. The build does not have a size limit. A web build of a project with the obsolete `max_gzip_kb` setting in the `[web]` table gives an error that tells the developer to remove the setting. Desktop game loading checks the same asset inventory. It reads the files on demand. The engine no longer exports the Rust `WebMeta` type or the `ProjectManifest.web` field. Remove references to them. CI puts the size report of the Lampwarden web build in the job summary of each PR, including the gzip size of each engine `.wasm` file and the total for each level. The Meshy-sized fixture also reports the asset size.

### Engine files

`EngineFiles` in `phi_cli` gives the engine files that match this `phi`. It has two values:

* `Embedded`: a release `phi` has the `prebuilt-web-engine` Cargo feature. `include_bytes!` puts all three engine pairs from `crates/phi_cli/web-engine/` (Standard at the root, Full in `full/` and Basic in `basic/`) into the binary, and the command writes them. Thus a release `phi` needs only Bun, and it needs no repository.
* `Source`: a `phi` without the feature compiles `phi_web` from the repository that `phi` was built from, so that a change to the engine source is in the next build. It uses `cargo build --profile web-release --no-default-features` with exactly one renderer feature: `webgl` for Standard, `webgpu` for Full or `basic` for Basic. It also uses the `wasm-bindgen` CLI at the version of the crate in `Cargo.lock`, and `wasm-opt -Oz`. The `web-release` profile in the root `Cargo.toml` has `opt-level = "z"`, fat LTO and one codegen unit. These settings make the engine file much smaller than the `release` profile does. The desktop release build does not use it. Each shipped build and each build with test hooks uses a separate Cargo target directory. Builds of different variants cannot replace each other's raw engine while wasm-bindgen reads it.

`scripts/build-web-engine.sh <folder>` makes the engine files of a release `phi`. It runs `phi build-web-engine <folder>`, a command that is not in the usage text. That command compiles the engine with the same code as `Source`, so the script and `phi build --web` cannot use different arguments. Git ignores `crates/phi_cli/web-engine/`. To build a release `phi`:

```bash
scripts/build-web-engine.sh crates/phi_cli/web-engine
cargo build --release -p phi_cli --features prebuilt-web-engine
```

The tests of the feature use the small fixture files in `crates/phi_cli/tests/fixtures/web_engine`. Copy that folder with its subfolders to `crates/phi_cli/web-engine/` before you run `cargo test -p phi_cli --features prebuilt-web-engine`. Then remove the folder, because a `phi` that you build with the feature after the tests has the fixture files in place of the engine.

### Loader page

The source of the loader page is in `crates/phi_cli/web`. `phi build --web` puts it in the build with `include_str!`. After Play, the loader chooses the engine before it downloads it.

* Before Play, the page shows the screenshot, the name of the game, a Play button and the controls. It loads no engine or game file.
* On a device with no fine pointer (`any-pointer: fine` is false), the page shows the screenshot and says that the game needs a keyboard or a gamepad. It does not show Play.
* Outside Linux, the loader first asks for a WebGPU adapter with `powerPreference: "high-performance"`. On Linux it skips WebGPU unless the URL specifies `?level=full`. The loader next probes WebGL2, then uses Basic if no GPU level can start. `?level=standard` and `?level=basic` set a lower maximum.
* After Play, the progress gets the focus, because Play is hidden. The page reads `files.json` and downloads only the selected engine pair, `phi.toml`, the scenes and the prefabs. It runs `shim.js` and `scripts.js` with `<script>` elements. The progress shows the bytes from `files.json`, with no animation. The page also gives Rust the asset paths from the file list. It does not download their bytes. The Rust `FetchReader` fetches each named file on request. Then the page starts the game and gives the focus to the canvas.
* If an engine pair cannot load, or its start reports `no-graphics`, the loader tries the next level. After a failed renderer start it replaces the canvas, because [a canvas cannot change its context kind](https://html.spec.whatwg.org/multipage/canvas.html#dom-canvas-getcontext). It keeps the common game files and does not run the scripts again. Game file and script errors stop the start.
* A file that does not load, and a `files.json` that does not list the files, give a `missing-file` error. A script that throws when it loads gives a `script` error.
* An error shows its kind, its message and a Reload button over the last frame of the game, or over the screenshot before the start. The Reload button gets the focus.
* A `meta` tag sets the content security policy of the Browser games HLDD. So the page has no inline script or style, and the browser runs no code from text.
* `loader.js` and `render-level.js` are JavaScript with JSDoc types. The shipped files are the checked files, so the build needs no TypeScript compiler. `tsc -p crates/phi_cli/web` checks them, and the root ESLint and Prettier check them too.
