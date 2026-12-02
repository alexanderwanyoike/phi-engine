# Phi Engine Architecture

## Overview

Phi Engine is built around a **tiny, dependency-light Entity Component System (ECS) core** (`phi_core`) and a **strict plugin architecture**. Nothing is hard-coded into the core — rendering, audio, input, scripting, physics, netcode, visual editing, and the MCP server are all plugins that register resources, systems, and events onto an `App`.

## Execution Lifecycle

Every `App` executes deterministic stages:

```text
Startup (runs once at boot)
   │
   ▼
┌─────────────── Main Frame Loop ───────────────┐
│  1. PreUpdate  — Poll input, network packets, │
│                  hot-reload scripts, MCP cmds │
│  2. FixedUpdate— Physics & deterministic sim  │
│                  (fixed timestep, e.g. 60 Hz) │
│  3. Update     — Gameplay logic & TypeScript  │
│  4. PostUpdate — Transform propagation,       │
│                  camera sync, audio update    │
│  5. Render     — Submit 2D/3D draw lists to   │
│                  wgpu HDR + Bloom pipeline    │
└───────────────────────────────────────────────┘
```

While `Time::paused` is `Some`, a frame runs no `FixedUpdate` and the game time (`Time::elapsed`) does not increase. If a system pauses the game during the fixed steps of a frame, the other steps of that frame do not run. The fixed update time that is left stays for the frames after the pause. Thus a pause does not change the result of the fixed updates. The other stages still run, so menus and the interface work while the game is paused. The value of `paused` gives the `PauseReason`.

Because `App::tick(dt)` is completely decoupled from OS windowing, the exact same engine runs in four modes:
1. **Windowed Desktop Game** (`winit` + `wgpu` + QuickJS + `gilrs` + audio)
2. **WebAssembly Browser Game** (`winit` web canvas + `wgpu` WebGL2 + native browser JS)
3. **Headless Dedicated Server** (no renderer, no audio — pure simulation + sockets)
4. **Headless Agentic / CI Mode** (offscreen `wgpu` Vulkan/lavapipe + `phi_mcp` stdio server for live inspection, screenshots, and automated playtesting)

## Core Concepts (`phi_core`)

* **`Entity`**: Lightweight generational ID (`id: u32, generation: u32`) preventing stale-handle bugs.
* **`World`**: Stores typed component maps (`TypeId -> Storage`), singleton **`Resources`** (e.g., `Time`, `InputState`, `PostProcessSettings`), and typed frame **`Events`**.
* **`System`**: Any `FnMut(&mut World) + Send + 'static` function registered into a `Stage`.
* **`Plugin`**: Trait with `fn name(&self) -> &'static str` and `fn build(&self, app: &mut App)`.

## Unified Command Bus (`phi_scene`)

All scene mutations — whether triggered by:
* a human clicking in the visual editor,
* an AI agent calling an MCP tool (`phi_mcp`),
* a TypeScript game script (`phi_script`), or
* loading a `.scene.json` file

flow through **`phi_scene::SceneCommand`**. This guarantees 100% parity between human editing and agentic editing, and sets up clean undo/redo history for free.

## Native vs. WebAssembly Matrix

| Subsystem | Desktop (Win / Mac / Linux) | WebAssembly (Browser) |
| :--- | :--- | :--- |
| Graphics | `wgpu` (Vulkan / DX12 / Metal) | `wgpu` (WebGL2 first, WebGPU after tests on more devices) |
| Windowing | `winit` | `winit` (`<canvas>`) |
| Game Logic | TypeScript → JS in embedded QuickJS (`rquickjs`) | TypeScript → JS in browser's native JS engine (`wasm-bindgen`) |
| Gamepads | `gilrs` | Browser Gamepad API |
| Audio | `cpal` / `rodio` (with headless fallback) | Web Audio API |
| Netcode | UDP sockets (LAN & dedicated servers) | WebTransport / WebSocket bridge to same server |
| MCP Server | Embedded stdio / opt-in, authenticated local TCP JSON-RPC 2.0 | Optional WebSocket bridge during dev |
