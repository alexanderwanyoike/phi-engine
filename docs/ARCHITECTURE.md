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
| Netcode | UDP sockets (LAN & dedicated servers) | Not in the web build (`live_tools` is off). Later: WebTransport / WebSocket bridge to same server |
| RPC and MCP Server | Embedded stdio / opt-in, authenticated local TCP JSON-RPC 2.0 | Not in the web build (`live_tools` is off) |

## `phi_engine` Features

`phi_engine` has one default feature, `live_tools`. It adds `phi_rpc`, `phi_mcp` and `phi_net`, the RPC server of the game window (`phi run --rpc`) and the MCP mode (`phi run --mcp`). These tools open network ports or let other programs control a running game, so a game in a browser must not contain them. See [ADR 0005](adr/0005-live-tools-feature.md).

* `phi_cli` uses the default features, so the desktop CLI has all the live tools.
* The web crate, `phi_web`, uses `phi_engine` with `default-features = false`.
* The `web` CI job checks that `cargo tree -p phi_web --target wasm32-unknown-unknown -e normal` does not list `phi_rpc`, `phi_mcp`, `phi_net`, `rquickjs` or `rodio` (`scripts/check-web-dependencies.sh`). Then it builds the web crates for `wasm32-unknown-unknown`, runs Clippy on them, and runs the browser tests (`yarn test:web`).

## Projects in Memory

`LoadedProject::from_sources(manifest, scenes, scripts)` makes a project from the text of `phi.toml`, the text of each scene by project path, and a `ScriptSource`. The scenes must include the entry scene, or the result is `ProjectError::MissingScene` with its path.

* On the desktop, `LoadedProject::load(folder)` reads `phi.toml` and each `.scene.json` file in the folder of the entry scene. Then it calls `from_sources` with `ScriptSource::Watched`, so the desktop and the web use one code path.
* In a browser, `phi_web` gets the text from the page and uses `ScriptSource::Page`.

## Window Host

One window host (`windowed_host.rs`) runs the game on the desktop and in a browser. Only the start is different:

* The desktop start (`desktop_start.rs`) opens an OS window and runs `EventLoop::run_app`.
* The web start (`start_in_canvas` in `web_start.rs`) uses the canvas of the page and `EventLoop::spawn_app`, and returns at once. The page sets the size of the canvas. A page can start one game, because winit makes one event loop for each page.

The renderer starts as a future (see [RENDERING.md](RENDERING.md#graphics-start)). An `EventLoopProxy` event gives it to the host when it is ready, and the game starts then. A `HostListener` gets the start and each error that stops the game. On the web, a script error stops the game, because a page has no script reload and a player has no console.

## Browser Start (`phi_web`)

`phi_web` is a `cdylib` with one function for the page:

```ts
start(canvas: HTMLCanvasElement, files: GameFiles, callbacks: GameCallbacks): Promise<GameHandle>
```

* `GameFiles` has `manifest` (the text of `phi.toml`) and `scenes` (the text of each scene by project path).
* The page must load the script bundle of the game with a `<script>` tag before `start`. The bundle is CommonJS, so the page sets `module` and `exports` first.
* The promise gives a `GameHandle` with `stop()` and `capturedKeys()` when the graphics are ready. `capturedKeys()` gives the `KeyboardEvent.code` of each key in the input map.
* The promise rejects with an `Error` that has a `kind`: `missing-file` (with the path), `no-graphics`, `script` or `engine`. After the start, `callbacks.onError` gets each error that stops the game. A Rust panic goes to the console and to `onError` as `engine`.

`tests/web` has a test page and Playwright tests that start Lampwarden in Chromium through WebGL2. `scripts/build-web-test.sh` builds the page files.
