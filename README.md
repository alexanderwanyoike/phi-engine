# Phi Engine

A minimalistic, plugin-first **2D & 3D video game engine** written in **Rust**, targeting **Windows, macOS, Linux, and WebAssembly** — engineered from day one to be **deeply agentic via native JSON-RPC + MCP**.

![Neon Citadel 3D PBR + HDR Bloom](site/assets/neon_citadel_3d.png)

## Core Pillars

1. **Minimal Non-Plugin Kernel, Composable Plugins**: `phi_core` is a tiny ~300-line ECS kernel (`App`, `World`, generational `Entity`, `Stage`, `Plugin` trait). Rendering, audio, controllers, scripting, netcode, RPC, and MCP are all mix-and-match plugins. Drop the renderer and audio plugins and the exact same binary runs as a headless dedicated server.
2. **Potato-Friendly UE4-Tier 2D + 3D Visuals**: Built on `wgpu` (Vulkan / DX12 / Metal / WebGPU / WebGL2) with a shared `Rgba16Float` HDR render target, **3D Forward+ PBR** (GGX metallic/roughness, directional sun, hemisphere ambient, 16 dynamic point lights), **2D analytical SDF sprites**, **5-level mip-chain bloom**, and **ACES filmic tonemapping + vibrance/saturation color grading** — architecturally ready for an optional future `RayTracingPlugin`.
3. **Hot-Reloading TypeScript Gameplay**: Write gameplay in clean multi-file TypeScript (`sdk/phi.d.ts`) bundled via `bun build` into embedded **QuickJS** on desktop (and browser-native JS on WebAssembly). Save any `.ts` file to hot-reload live.
4. **RPC-First, Deeply Agentic (`phi_rpc` + `phi_mcp` + `phi_cli`)**: Every running game exposes a live local TCP JSON-RPC 2.0 server (`127.0.0.1:7742`) driven by `phi_scene::SceneCommand`. Connect `phi_cli`, automated playtesters, or any MCP AI host (`phi_cli mcp-bridge` or `--mcp`) to inspect/spawn 2D & 3D entities, tune bloom/saturation, step frames, and capture headless GPU PNGs.
5. **Socket Netcode Included (`phi_net`)**: Authoritative UDP dedicated servers + LAN discovery (`LanBeacon`), trait-abstracted for WebTransport/WebSocket WASM clients. No Steam lock-in.

## Workspace Layout

```text
phi-engine/
├── AGENTS.md                 # Multi-agent engineering rules (zero hacks!)
├── sdk/phi.d.ts              # Official TypeScript gameplay SDK types
├── docs/                     # Architecture, Rendering, Scripting, MCP, Netcode, ADRs
├── site/                     # GitHub Pages documentation & tutorials site
├── crates/
│   ├── phi_core/             # Minimal non-plugin ECS kernel, math, Plugin trait
│   ├── phi_scene/            # Text-first 2D/3D JSON scene + unified SceneCommand bus
│   ├── phi_render/           # wgpu 2D SDF + 3D PBR + HDR Mip-Chain Bloom + ACES Grading + HUD
│   ├── phi_input/            # Keyboard, mouse, gamepad (gilrs) + synthetic playtest input
│   ├── phi_audio/            # Procedural neon synth SFX (rodio) with headless fallback
│   ├── phi_script/           # Multi-file TypeScript -> QuickJS runtime + hot-reload
│   ├── phi_net/              # LAN discovery + UDP authoritative dedicated server/client
│   ├── phi_rpc/              # Live local TCP JSON-RPC 2.0 engine wire protocol
│   ├── phi_mcp/              # Thin MCP adapter (embedded headless or live TCP proxy)
│   ├── phi_cli/              # Terminal CLI & stdio MCP-to-RPC bridge
│   └── phi_engine/           # Umbrella crate + zero-boilerplate GameConfig/run_game runner
└── examples/
    ├── neon_survivors/       # 2D Neon Top-Down Survivors (modular TypeScript + HUD + Audio)
    └── neon_citadel_3d/      # 3D Stylized PBR Citadel + Orbiting Point Lights + HDR Bloom
```

## Quick Start

```bash
# Verify all 13 crates (unit, UDP netcode, live TCP RPC, QuickJS, 2D+3D Vulkan HDR tests)
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Play Example #1: Neon Survivors (2D TypeScript + HDR Bloom + Procedural Audio)
cargo run -p neon_survivors

# Explore Example #2: Neon Citadel 3D (Forward+ PBR + Dynamic Point Lights + HDR Bloom)
cargo run -p neon_citadel_3d

# While either game is open, control it live from another terminal via phi_cli!
cargo run -p phi_cli -- state
cargo run -p phi_cli -- bloom 0.85
cargo run -p phi_cli -- saturation 1.35
cargo run -p phi_cli -- capture live_frame.png

# Or attach any MCP AI host directly to the running game window:
cargo run -p phi_cli -- mcp-bridge
```

## Documentation & Live Site

- **Docs Site**: Hosted via GitHub Pages from `site/`
- [AGENTS.md](AGENTS.md) — Engineering standards & agent collaboration rules
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) · [docs/PLUGINS.md](docs/PLUGINS.md) · [docs/RENDERING.md](docs/RENDERING.md) · [docs/SCRIPTING.md](docs/SCRIPTING.md) · [docs/MCP_SPEC.md](docs/MCP_SPEC.md) · [docs/NETCODE.md](docs/NETCODE.md) · [docs/ROADMAP.md](docs/ROADMAP.md)
