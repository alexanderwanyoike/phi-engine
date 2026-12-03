# Phi Engine Roadmap

The Phi Project board in Notion is the record of the plan. This file gives the same milestones and the current state.

Milestones (M1 to M5) group the features. Each milestone has a goal, exit criteria and a proof. A milestone ends when its last feature is released to `main` and the owner accepts the result. Milestone names do not use version numbers, because each feature release changes the version.

## Current state (2026-12-03)

- **Released:** v0.1.0, v0.2.0 and v0.3.0 are on `main`. Lampwarden plays on the Phi website.
- **In development:**
  - Core development experience (M1). The current work is the install with one command: an install script and the release files for each system, so that a developer can use `phi` without Rust.
  - Renderer foundation (M2). The PRD and the HLDD are approved. The first cards are the `wgpu` 30 upgrade and the shader composer choice.
  - Website and guide (M1).
- **Next:** Materials and shaders, Game assets and Editor core (M2), and UE4-level visuals (M3).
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
- `phi_render`: the HDR pipeline with bloom and colour grading, the 2D shapes, a 3D PBR pass and headless capture.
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
| Materials and shaders | To do |
| Game assets | To do |
| Editor core | To do |

Exit criteria:

- [ ] One web release runs in Chrome, Edge, Firefox and Safari on Windows, macOS and Linux. The desktop build runs on all three systems.
- [ ] On the desktop, the engine uses Vulkan, Metal or DirectX 12, then OpenGL, then a CPU level. In the browser, it uses WebGPU where it is safe, then WebGL2, then the CPU level. The game can show its level and its GPU.
- [ ] On the desktop, a player can turn vsync off, set a frame rate limit and use fullscreen. No pipeline compiles during play.
- [ ] Lampwarden on the desktop with Vulkan runs at 500 fps or more on the NVIDIA GPU and at about 330 fps or more on the Intel GPU of the owner's laptop.
- [ ] The engine asks for the high-performance GPU on every level.
- [ ] In the browser on the Intel GPU of the owner's laptop, Lampwarden runs at 144 fps or more.
- [ ] Each web build shows its size.
- [ ] A game supplies WGSL shaders and JSON material files, with hot reload. The engine shaders contain no game content.
- [ ] A game loads PNG textures, sprite atlases and glTF static meshes, and sees changes without a restart.
- [ ] CI runs tests on Windows, macOS and Linux, runs a mode with the WebGL2 limits, and compares screenshots for each level.
- [ ] Each change from an agent or a person goes through the command bus as a named transaction, and undo can reverse it.
- [ ] The editor shows a viewport, an outliner, an inspector, the change list with undo, and gizmos. Play mode runs in a separate process.
- [ ] The last feature of this milestone is released to `main`, and the owner accepts the result.

## M3: Pro look (not started)

**Goal:** 3D and 2D scenes look better than Godot 4 at the frame budget.

**Proof:** The approved visual target scene and a lit 2D tilemap scene, at the frame budget on the reference machines.

**Features:** UE4-level visuals, 2D lighting, Tilemaps.

Exit criteria:

- [ ] The owner approves the visual target scene, and Phi matches it.
- [ ] 3D has many lights, sun shadows, a sky with image-based light, ambient occlusion, anti-aliasing and post-process materials.
- [ ] The WebGL2 level keeps the same look with fewer costly extras.
- [ ] 2D has lights, shadows, normal-mapped sprites and tilemaps from an external editor.
- [ ] The editor has light and colour handles, a before and after compare, and a live tuning panel.
- [ ] The last feature of this milestone is released to `main`, and the owner accepts the result.

## M4: Worlds and motion (not started)

**Goal:** Games can have physics, large outdoor worlds, animated characters and effects.

**Proof:** A small 3D game and a small 2D game that use all four features.

**Features:** Physics and collisions, Landscapes, Skeletal animation, Particles.

Exit criteria:

- [ ] Rigid bodies, joints, a character controller and scene queries work in 2D and 3D, on the desktop and in the browser.
- [ ] Landscapes have sculpted height, painted material layers, grass, levels of detail and a collider.
- [ ] Skinned glTF characters play and blend animations. 2D games use sprite-sheet animation.
- [ ] Particles make fire, smoke and sparks in 2D and 3D on all rendering levels.
- [ ] The editor has terrain and foliage brushes, a 2D tile brush, an animation frame strip and live particle tuning.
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
