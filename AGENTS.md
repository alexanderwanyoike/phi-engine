# AGENTS.md — Multi-Agent Collaboration Guide for Phi Engine

Welcome! If you are an AI agent working on **Phi Engine**, read this file and [CONTRIBUTING.md](CONTRIBUTING.md) before you change code. `CONTRIBUTING.md` contains the required planning, branch, test and review rules.

## Project Philosophy

1. **Zero Hacks or Workarounds**: Never patch around root causes with regex hacks, brittle sleep loops, swallowed errors, or ad-hoc glue. Always fix design issues properly at the right architectural layer.
2. **Minimal Non-Plugin Kernel, Maximum Plugins**: `phi_core` is the tiny non-plugin kernel (ECS, resources, events, schedules, math, `Plugin` trait). Never bloat `phi_core` with rendering, audio, networking, or scripting dependencies — every subsystem belongs in its own crate as a plugin.
3. **RPC-First Wire Protocol, Thin MCP Adapter, One Command Bus**: RPC, MCP and the CLI change scenes through `phi_scene::SceneCommand` and audio through `phi_audio::AudioCommand`. A later visual editor must use the same commands. The engine speaks clean JSON-RPC 2.0 over an opt-in, authenticated local TCP port (`phi_rpc`, ADR 0003), while `phi_mcp` and `phi_cli` are thin adapters on top. The scene loader does not use `SceneCommand` for each change, and the script bridge spawns and removes its entities directly (see `docs/ARCHITECTURE.md`).
4. **Headless-First Testability**: Every subsystem (renderer, audio, input, scripting, netcode) must work headlessly without requiring an active display server (`DISPLAY` / `WAYLAND_DISPLAY`) or audio hardware. On Linux, `wgpu` renders headlessly via Vulkan/lavapipe so agents can visually inspect frames via `render.capture`.
5. **Cross-Platform Including WASM**: Avoid desktop-only assumptions in shared engine crates. Gate OS-specific backends (`rquickjs`, UDP sockets, filesystem watchers) behind `#[cfg(not(target_arch = "wasm32"))]`. Use a trait only when one build needs more than one implementation.
6. **Text-First, Diff-Friendly Formats**: Scenes, materials, prefabs, and project settings are serialized as clean JSON/TOML. Never introduce opaque binary scene formats.
7. **Dogfood Everything with Clean Examples**: Every new engine feature is exercised by clean, modular, boilerplate-free games in `examples/` and covered by automated tests.

## Documentation Map

Always keep these docs in sync when changing architecture or APIs:
- `docs/ARCHITECTURE.md` — Core ECS, stages, and crate dependency graph
- `docs/PLUGINS.md` — Plugin contract and checklist
- `docs/RENDERING.md` — `wgpu` HDR pipeline, bloom, color grading, 2D/3D passes
- `docs/PHYSICS_RIGS.md`: Physics rigs, ragdolls and joints for game makers
- `docs/SCRIPTING.md` — TypeScript API surface & QuickJS / browser JS bridge
- `docs/API_STYLE.md`: the rules for each public name of the script API. Each PRD, HLDD and review follows them.
- `docs/RELEASING.md`: how to make a release.
- `docs/MCP_SPEC.md` — JSON-RPC 2.0 MCP tool definitions and schemas
- `docs/NETCODE.md` — Socket protocol for LAN, dedicated servers, and WASM clients
- [Phi Project in Notion](https://app.notion.com/p/429b86307d1c8172b171d280de39d656): the only source for the plan, status and next tasks.
- `docs/adr/` — Architecture Decision Records (add a new numbered ADR for major design decisions)

## Crate Dependency Rules (Strict Acyclic Graph)

```text
phi_core         (no internal deps: ECS, math, Plugin trait)
phi_json         (no internal deps: the checked JSON parse, no plugin)
phi_names        (no internal deps: the name hints of error messages, no plugin)
phi_test_log     (no internal deps: the log capture of the tests, only a dev-dependency, no plugin)
phi_storage      phi_core, phi_json (the files of the player, no plugin; localStorage on wasm32)
phi_asset        phi_core
phi_input        phi_core
phi_net          phi_core
phi_scene        phi_core, phi_asset, phi_json, phi_names
phi_audio        phi_core, phi_asset, phi_names
phi_animation    phi_core, phi_asset, phi_scene
phi_physics      phi_core, phi_scene (one plugin for 2D with rapier2d, one for 3D with rapier3d)
phi_particles    phi_core, phi_asset, phi_scene (only phi_engine depends on it; phi_render_wgpu uses it in tests)
phi_ragdoll      phi_core, phi_scene, phi_physics (only phi_engine depends on it; a game turns it on in [plugins], ADR 0025)
phi_cloth        phi_core, phi_scene (only phi_engine depends on it; a game turns it on in [plugins], ADR 0026)
phi_ui           phi_core, phi_input, phi_names, phi_scene
phi_render       phi_core, phi_asset, phi_scene, phi_ui (no GPU backend)
phi_render_wgpu  phi_core, phi_asset, phi_scene, phi_ui, phi_render
phi_render_cpu   phi_core, phi_asset, phi_scene, phi_ui, phi_render (no GPU backend)
phi_script       phi_core, phi_asset, phi_scene, phi_input, phi_audio, phi_physics, phi_render, phi_storage, phi_ui
phi_rpc          phi_core, phi_asset, phi_json, phi_scene, phi_animation, phi_audio, phi_input,
                 phi_physics, phi_ui, phi_render, phi_render_wgpu, phi_render_cpu, phi_storage
phi_mcp          phi_core, phi_json, phi_rpc
phi_engine       the crates above: project loader, window host, runner and browser start.
                 phi_net, phi_rpc and phi_mcp only with live_tools (default).
                 On wasm32: phi_render_wgpu only with webgl or webgpu, phi_render_cpu only with basic.
phi_cli          phi_engine, phi_json, phi_rpc, phi_mcp (binary: phi)
phi_web          phi_engine (default-features = false)
```

## Verification Checklist Before Finishing a Task

1. Run the commands in [CONTRIBUTING.md](CONTRIBUTING.md#check-and-review-the-change). All the checks must pass.
2. If modifying `phi_render`, `phi_render_wgpu`, `phi_render_cpu` or `examples/neon_survivors`, generate a headless screenshot (`cargo run -p phi_cli -- run examples/neon_survivors --screenshot /tmp/verify.png --frames 60`) and visually inspect the output image.
3. Update the relevant design docs if you changed a public interface. Update the Notion card when its status changes.
