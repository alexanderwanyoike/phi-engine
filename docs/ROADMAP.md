# Phi Engine Roadmap & Dogfooding Plan

We harden Phi Engine by **building real games** at every milestone.

---

## Milestone 0 — Core Foundation & Agentic Infrastructure (Completed)
- [x] Workspace setup, `AGENTS.md`, `docs/` architecture bible, ADR 0001
- [x] `phi_core`: Minimal non-plugin ECS kernel (`World`, generational `Entity`, resources, events, deterministic stages, `Plugin` trait, `App`, transforms/math)
- [x] `phi_scene`: Text-first JSON scene representation + unified Editor/MCP `SceneCommand` bus
- [x] `phi_input`: Unified keyboard/mouse/gamepad (`gilrs`) input + action map + synthetic playtest injection
- [x] `phi_audio`: Procedural neon synth audio engine (`rodio`) + graceful headless fallback
- [x] `phi_render`: `wgpu` HDR pipeline (`Rgba16Float`) + 5-level mip-chain Bloom + ACES/Vibrance/Saturation color grading + 2D instanced SDF/sprite renderer + headless PNG capture
- [x] `phi_script`: TypeScript/JS scripting plugin (embedded QuickJS on desktop + `bun` TS transpilation + hot-reload)
- [x] `phi_mcp`: Live MCP JSON-RPC 2.0 server (`engine_get_state`, `scene_*`, `render_set_post_process`, `render_capture_viewport`, `playtest_*`)
- [x] Opt-in, authenticated RPC port: `phi run --rpc` and `phi rpc --project <dir>` (ADR 0003)

## Milestone 1 — Dogfood Game #1: *Neon Survivors* (2D Arcade) (Initial Playable Vertical Slice Complete)
- [x] Playable windowed 2D top-down neon arena shooter/survivors in `examples/neon_survivors`
- [x] Gameplay written in hot-reloading TypeScript components (`scripts/`)
- [x] Neon bloom + vibrant color saturation verified visually via headless `wgpu` Vulkan screenshot
- [x] Keyboard + Gamepad (`gilrs`) controls + procedural neon SFX (shoot, hit, explosion, pickup, dash, level_up)
- [x] Live `--mcp` stdio mode + automated headless MCP render & scene mutation tests
- [ ] HUD and text (score, wave, HP bar) + enemy collision damage / game-over restart loop
  - [x] `phi_ui`: interface tree, `taffy` layout of rows and columns, scale rule, draw list, overflow and contrast reports
  - [x] Interface pass in `phi_render` for the shapes of each layer, and `phi run --screenshot --size`
  - [x] Text with `glyphon`: bundled Hanken Grotesk fonts, fonts from `phi.toml`, size tokens, text measuring in the layout
  - [x] Script bridge: `phi-engine/ui` with `Layer`, `Row`, `Column`, `Text`, `Bar`, `Icon`, `Spacer` and `Theme`, change-only updates, and the viewport from the window and `--size`
  - [x] Lampwarden, Neon Survivors and Crystal Runner show their HUD with `phi-engine/ui`. `HudOverlay`, `Hud.setBars()`, `hud.wgsl` and the status in the window title are removed
  - [x] Focus, `Button`, UI actions, mouse, key repeat, modal layers, the focus ring, the pause action, `Game.quit()` and `Input.lastDevice`
  - [x] `Toggle`, `Slider`, `Choice` and `Settings.textScale` from 1 to 2
  - [x] Menu scenes: `Scene.change()` ends the scene at the start of the next frame and loads another scene of the project. The Lampwarden title scene (delivery item 10) is the first game that uses it
  - [x] Lampwarden starts at a title scene with Start, Settings and Quit on the desktop. It has a pause menu, the text size setting, dawn, win and loss screens, control help for the last device and a prompt with a bar to light a lamp. The `[input.labels]` table of `phi.toml` names the controls on the page of a web build
  - [x] CI fails when the interface work of the Lampwarden HUD uses more than 0.5 ms in the median frame (`cargo bench -p phi_engine --bench hud_frame_time`). The website guide shows a HUD, a pause menu and a menu scene with the code of Lampwarden
- [ ] Texture & spritesheet support alongside analytical SDF shapes

## Milestone 2 — Dogfood Game #2: *Stylized 3D Arena* + Visual Editor
- [x] 3D PBR pass in `phi_render` for the built-in meshes, with a directional light, point lights and a hemisphere ambient light. It uses the same HDR bloom and color grading passes as 2D
- [ ] glTF 2.0 mesh & texture loader, directional shadows, clustered point and spot lights
- [ ] `phi_physics`: Optional `rapier2d` and `rapier3d` plugins
- [ ] `phi_editor`: Docked `egui` visual editor plugin (live viewport, hierarchy, inspector, bloom/saturation sliders, live TCP MCP attach)
- [x] Browser JS bridge: `phi_web` runs Lampwarden and its scripts in a page through WebGL2, and Playwright checks it in CI
- [x] Browser keys, focus and gamepads: Tab leaves the canvas, the game keys do not scroll the page, `gilrs` reads browser gamepads, and a lost focus pauses the game on the web and the desktop, but not under `phi run --rpc`
- [x] `phi build --web` makes the static files of a web game, and CI checks the gzip size of Lampwarden
- [x] `yarn measure:web-frame` measures the CPU and GPU time of each frame of a web build on the GPU of the computer. [RENDERING.md](RENDERING.md) (Frame Work on the Web) gives the results of Lampwarden
- [x] Loader page with Play, progress, errors and the content security policy
- [x] Test hooks (`stepFixed`, `state`, `capture`): CI plays the recorded desktop input of Lampwarden in a browser until the win and compares each state with the desktop
- [x] The home page opens Lampwarden in a frame after Play. The site build makes the web build of the game, and a Playwright test starts it on the built site before each deployment
- [ ] Give the font files of `phi.toml` to a web game at its start (`phi build --web` already copies them and `OFL.txt`)
- [x] The engine uses `wgpu` 30, `glyphon` 0.12 and `cosmic-text` 0.19. Lampwarden, Neon Survivors, Crystal Runner and the templates look and play the same as before (step 1 of the Renderer foundation build order)

## Milestone 3 — Dogfood Game #3: *LAN & Dedicated Server Multiplayer*
- [ ] `phi_net`: UDP socket transport + LAN discovery + WebSocket/WebTransport bridge for WASM
- [ ] Headless dedicated server binary sharing 100% of game simulation code
- [ ] Client-side prediction, snapshot interpolation, and automated multi-client soak tests

## Milestone 4 — Production Polish & Future Extensions
- [ ] Asset pipeline (textures, spritesheets, audio banks, glTF hot-reload)
- [ ] Cross-platform export templates (Windows `.exe`, macOS `.app`, Linux binary, WebAssembly bundle)
- [ ] Built-in profiler overlay + MCP performance metrics
- [ ] Optional `RayTracingPlugin` (hardware `wgpu` ray queries / compute SDF GI plugging into the shared HDR target)
