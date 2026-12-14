# Phi Engine Roadmap

The [Phi Project in Notion](https://app.notion.com/p/429b86307d1c8172b171d280de39d656) is the record of the plan. This file gives the same milestones and the current state.

Milestones (M1 to M5) group the features. Each milestone has a goal, exit criteria and a proof. A milestone ends when its last feature is released to `main` and the owner accepts the result. Milestone names do not use version numbers, because each feature release changes the version.

## Current state (2026-12-07)

- **Released:** v0.1.0, v0.2.0, v0.3.0 and v0.4.0 are on `main`. Lampwarden plays on the Phi website.
- **In development:**
  - Script API. Scripts can read the entity tree with protocol 9.
  - Core development experience (M1). The current work is Install Phi with one command. Its PRD and HLDD are approved. It adds `install.sh`, `install.ps1` and the release files for each system. Then a developer can use `phi` without Rust.
  - Renderer foundation (M2). The PRD and the HLDD are approved. The engine uses `wgpu` 30 (the first card), and the renderer draws from one `FrameDesc` that the extract step makes (the second card). On the desktop, a player can turn vsync off, set a frame limit and use fullscreen, and the game draws at the physical pixels of high-DPI displays. Each scene sets its own sky, ambient light and fog in an `Environment`, and RPC can change it while the game runs. The 3D shader has no neon grid and no fixed colours of a game. The engine has no 2D arena grid. Neon Survivors and the 2D template supply grid sprites in their scenes. Scene file version 3 removes the old camera grid field. The GPU selection uses the adapter limits on Full and the WebGL2 limits on Standard. Standard draws the scene in one forward pass with 8-bit color and smaller bloom targets. The renderer prepares its scene and text pipelines at startup. If the primary GPU backend fails, the desktop tries OpenGL. The player can select a maximum level in the project, the player settings, the CLI and RPC. The F3 overlay shows the active renderer and frame statistics. Cargo uses WESL to compose and validate the engine shaders for Full and Standard at build time ([ADR 0008](adr/0008-wesl-shader-composer.md)). The web engine does not link the composer. The Basic desktop CPU renderer draws half-size 2D and 3D scenes with bloom and interface drawing. The browser build packages Full, Standard and Basic. Basic draws on a 2D canvas. The loader chooses a level before download. If the renderer cannot start, it tries the next level. The screenshot workflow compares the render levels on Linux and Windows. macOS checks Basic and checks the GPU levels when Metal opens.
  - Scene hierarchy and prefabs. Desktop projects read their `.pfb` files at startup. Scene version 8 places prefabs and changes their root fields. Prefab versions 7 and later keep the bodies and colliders of their entities.
  - Skeletal animation. glTF models load skins and joint entities. All render levels draw the pose of each skin and use its posed bounds for local lights. Full and Standard use the same pose for shadows; Full also uses it for ambient occlusion. glTF clips load by bone name path, including the three key interpolations. Models can play a clip from their own file or another ready file with a fixed-step clock, speed, a loop flag and an explicit time. Render poses interpolate between steps. Clips can crossfade with independent clocks, greedy weights and rest poses for missing channels. Scripts can get an Animator by model path, play clips and read the fixed-step state through protocol 30. Generated names give TypeScript the clip names of each model and check the source file on play. Bone attachments in scene version 17 follow the simulation and render poses, and export beside their models. CLI and agent tools can inspect model files, including skin, mesh, clip and preparation warnings. Agents can play a clip at an exact time, inspect the animator state and capture the pose without a game step. A browser fixture plays two independently posed skins and checks the poses and a bone mount against desktop captures on Standard and Basic.
  - Website and guide (M1).
  - Pro look (M3). The game sets graphics options, scenes have spot lights, and lit materials use the Bevy light formulas. Scene file version 5 adds a choice of ACES, Khronos PBR Neutral or TonyMcMapface on all three render levels. Scene file version 6 adds a vignette strength on all three levels.
  - Render to texture (in progress). Base colour and emissive maps draw on Full and Standard. glTF materials, scene and prefab files use the same image links. Basic draws the material factors. Projects declare render texture names and size rules, and view layers with typed script names. Scene version 19 adds 2D and 3D texture cameras. Texture cameras draw linear colour into their targets on Full and Standard. A sprite or an interface image can show a render texture. The Neon Survivors HUD shows a minimap. Material maps can sample named render textures with mesh UVs or screen coordinates. The renderer skips a draw if its material or sprite samples the target of its camera. A 3D texture camera can clip at a world-space plane. Basic skips the texture views. View layers filter meshes and sprites on all render levels. Each texture camera has its own layer mask. Scripts can read typed view data, material and sprite links and main camera snapshots. Script protocol 34 combines view data, removed entity IDs and animation layers. Scripts can set the main camera layer mask. Agents can list the render textures and capture one with its scene tone map. Chrome on WebGL2 compares the portal centre and object colours with desktop Standard captures.
  - Materials and shaders. Full and Standard use one material template with default vertex, surface and light hooks. Shadow and AO passes share the vertex hook. Meshes give the hook smooth normals and vertex colours within the WebGL2 attribute limit. Scene version 20 adds mesh material files. Desktop Full and Standard compose game surface, light and vertex functions and prepare their pipelines. The vertex hook runs after skinning and can project into the active view. Material files supply typed defaults and each mesh can override them. Projects can set a default mesh shader for shapes and glTF models. Screen shaders run before or after tone mapping on Full. Standard runs both stages after the scene. The web build validates mesh, pass and screen shaders. The browser loads WGSL for its active level. Extra passes draw after opaque and masked meshes with a separate cull mode for each pass. On desktop, a failed game shader draws with the built-in values and gives the original file and error in the material states.
- **Next:** Game assets and Editor core (M2), and the remaining Pro look cards (M3).
- **Parked:** Multiplayer (M5), until the owner changes its phase.

## M1: Make and ship a web game (in progress)

**Goal:** A developer can make a small game with Phi and put it on the web.

**Proof:** Lampwarden on the Phi website.

| Feature | State |
| --- | --- |
| Browser games | Released (v0.3.0) |
| Text and game interface | Released (v0.3.0) |
| Project templates | Released (v0.2.0) |
| Complete example game (Lampwarden) | Released (v0.1.0 to v0.3.0) |
| Reliable project workflow | Released (v0.1.0 and v0.2.0) |
| Safe live control | Released (v0.1.0) |
| Website and guide | In development |
| Core development experience | In development |

Released work:

- `phi_core` (the ECS kernel), `phi_scene` (JSON scenes and the command bus), `phi_input`, `phi_audio` and `phi_script` (TypeScript on QuickJS, with hot reload).
- `phi_render`: the shared frame description, extraction and renderer interface.
- `phi_render_wgpu`: the GPU pipeline with bloom, color grading, 2D and 3D passes and headless capture.
- `phi_ui`: text with `glyphon`, a HUD, menus and the `phi-engine/ui` script API.
- RPC and MCP that a developer must turn on, with authentication ([ADR 0003](adr/0003-opt-in-authenticated-rpc.md)).
- `phi_web` and `phi build --web`: Lampwarden in a browser through WebGL2, with Playwright tests in CI.
- `phi new` with project templates that CI checks.

Exit criteria:

- [ ] Lampwarden is playable on the Phi website in current Chrome, Edge, Firefox and Safari.
- [x] The RPC security bug is closed (released in v0.1.0).
- [ ] `phi new` makes a project from a template that CI checks, and the guide works from start to end.
- [x] Text, a HUD and menus work on the desktop and in a browser (released in v0.3.0).
- [ ] The owner accepts the core development experience.
- [ ] The last feature of this milestone is released to `main`, and the owner accepts the result.

## M2: Renderer foundation (in progress)

**Goal:** Rendering works on all target platforms and browsers, it is fast, and games supply their own shaders and materials in 2D and 3D. The first editor lets the owner direct, review and tune agent work.

**Proof:** Lampwarden on all three rendering levels, a 2D sprite scene and a 3D material scene, in all target browsers.

| Feature | State |
| --- | --- |
| Renderer foundation | In development |
| Materials and shaders | Built-in templates, packed mesh inputs, desktop surface and light hooks and typed material values complete. |
| Game assets | Asset store, typed handles, held scene loads, web asset packaging, PNG/JPEG decode and GPU texture uploads, desktop and browser sound files, glTF model decoding, script preloads and desktop asset reload complete. Scripts set sprite images. Image sprites draw on Full, Standard and Basic. Scene and script prefab model placement complete. Meshy-sized model verification complete. Remaining agent APIs to do. |
| Editor core | To do |

The Full, Standard and Basic renderers draw child entities at their world transforms.

Exit criteria:

- [ ] One web release runs in Chrome, Edge, Firefox and Safari on Windows, macOS and Linux. The desktop build runs on all three systems.
- [ ] On the desktop, the engine uses Vulkan, Metal or DirectX 12, then OpenGL, then a CPU level. In the browser, it uses WebGPU where it is safe, then WebGL2, then the CPU level. The game can show its level and its GPU.
- [ ] On the desktop, a player can turn vsync off, set a frame rate limit and use fullscreen. A high refresh rate display is not capped at 60 Hz. No pipeline compiles during play.
- [ ] Lampwarden on the desktop with Vulkan runs at 500 fps or more on the NVIDIA GPU of the owner's laptop. On the Intel GPU, it runs at about 330 fps or more.
- [ ] The engine asks for the high-performance GPU on every level.
- [ ] Lampwarden never misses a display refresh up to 144 Hz. In the browser on the Intel GPU of the owner's laptop, it runs at 144 fps or more.
- [ ] Each web build shows its size.
- [ ] A game supplies WGSL shaders and JSON material files, with hot reload. The engine shaders contain no game content.
- [ ] A game loads PNG textures, sprite atlases and glTF static meshes, and sees changes without a restart.
- [ ] CI runs tests on Windows, macOS and Linux, runs a mode with the WebGL2 limits, and compares screenshots for each level.
- [ ] Each change from an agent or a person goes through the command bus as a named transaction with an author, and undo can reverse it. Undo covers scenes and assets, but not script files.
- [ ] The editor shows a viewport, an outliner, an inspector, the change list with undo, and gizmos. Play mode runs in a separate process.
- [ ] A user can select objects or an area, and the agent can read that selection and a marked screenshot through MCP.
- [ ] The last feature of this milestone is released to `main`, and the owner accepts the result.

## M3: Pro look (in progress)

Full and Standard use cascades for soft sun shadows. Lampwarden turns on moon shadows in the courtyard. Mesh markers can skip casting or receiving a shadow. Point and spot lights cast soft shadows on Full and Standard. The two GPU levels use four-sample MSAA when the adapter permits it. FXAA is a live setting and a fallback. Full uses screen-space ambient occlusion with a single-sample prepass and four quality settings when the adapter permits it. Full and Standard use cached procedural sky light with diffuse irradiance and roughness-dependent reflections. Sky files are still in Game assets scope.

**Goal:** 3D and 2D scenes look better than Godot 4 at the frame budget.

**Proof:** The approved visual target scene and a lit 2D tilemap scene, at the frame budget on the reference machines.

**Features:** UE4-level visuals, 2D lighting, Tilemaps.

Exit criteria:

- [ ] The owner approves the visual target scene, and Phi matches it.
- [ ] 3D has many lights, sun shadows, a sky with image-based light, ambient occlusion, anti-aliasing and post-process materials.
- [ ] The WebGL2 level keeps the same look with fewer costly extras.
- [ ] 2D has lights, shadows, normal-mapped sprites and tilemaps from an external editor.
- [ ] The target scenes keep the frame budget on the reference machines.
- [ ] The editor has light and color handles, a before and after compare, and a live tuning panel with saved tuning sets.
- [ ] The last feature of this milestone is released to `main`, and the owner accepts the result.

## M4: Worlds and motion (not started)

**Goal:** Games can have physics, large outdoor worlds, animated characters and effects.

**Proof:** A small 3D game and a small 2D game that use all four features.

**Features:** Physics and collisions, Landscapes, Skeletal animation, Particles.

Version 7 scenes can store body, collider and character settings. The project loader runs fixed-step physics for 3D bodies, including children under moving parents. Full and Standard can show collider outlines in captures. Projects can set named collision layers and masks. Scripts read physics data and dynamic poses, and can apply impulses to 3D bodies. Scripts receive trigger enter and exit events. Scripts can cast 3D rays and shapes in each phase. A 3D character can move and slide, climb steps, follow slopes and snap to the floor. Render poses interpolate between fixed steps for root 3D bodies, and child entities follow the interpolated render pose.

Exit criteria:

- [ ] Rigid bodies, joints, a character controller and scene queries work in 2D and 3D, on the desktop and in the browser.
- [ ] Landscapes have sculpted height, painted material layers, grass, levels of detail and a collider.
- [ ] Skinned glTF characters play and blend animations with state machines. 2D games use sprite-sheet animation.
- [ ] Particles make fire, smoke and sparks in 2D and 3D on all rendering levels.
- [ ] The editor has terrain and foliage brushes on edit layers, a 2D tile brush, an animation frame strip and live particle tuning.
- [ ] The last feature of this milestone is released to `main`, and the owner accepts the result.

## M5: Multiplayer (not started, parked)

**Goal:** Players play together over a network, on the desktop and in the browser.

**Proof:** The M4 3D game with desktop clients, browser clients and a dedicated server.

**Feature:** Multiplayer.

Exit criteria:

- [ ] A dedicated server runs the same game code as the clients.
- [ ] Clients use prediction and interpolation, and the server uses lag compensation.
- [ ] Desktop clients and browser clients play in the same match.
- [ ] Automated tests run a match with many clients.
- [ ] The last feature of this milestone is released to `main`, and the owner accepts the result.

## Not in a milestone

- Ray tracing (Later).
