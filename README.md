# Phi Engine

A minimal, plugin-based **2D and 3D game engine** written in **Rust** targeting **Windows, macOS, Linux, and WebAssembly**.

Game projects live in clean directories (`phi.toml`, `scenes/*.scene.json`, and object-oriented TypeScript `Component` classes) and run directly through the unified `phi` CLI with zero Rust boilerplate.

![A Gloom beside the warden in Lampwarden, a game made with Phi](site/public/lampwarden/chase.webp)

## Quick Start

```bash
# Run all tests (ECS, data-driven InputMap, UDP netcode, TCP RPC, 2D+3D Vulkan HDR, and the examples)
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Play Example #1: Neon Survivors (2D top-down shooter, TypeScript components)
cargo run -p phi_cli -- run examples/neon_survivors

# Play Example #2: Crystal Runner 3D (3D hovercraft game, PBR + dynamic point lights)
cargo run -p phi_cli -- run examples/crystal_runner_3d

# Play Example #3: Lampwarden (light all five lamps before your oil runs out)
cargo run -p phi_cli -- run examples/lampwarden

# Scaffold a brand-new 2D or 3D game project
cargo run -p phi_cli -- new my_game
cargo run -p phi_cli -- new my_3d_game --3d
```

## How a Phi Game Is Structured

Every game is a plain project directory with no Rust crate required:

```text
examples/crystal_runner_3d/
├── phi.toml                      # Window, HDR post-processing, and data-driven InputMap
├── scenes/
│   └── main.scene.json           # Declarative entities, transforms, sprites/meshes, lights, scripts
└── scripts/
    ├── index.ts                  # Registers Component classes
    ├── HoverCraftController.ts   # onStart / onFixedUpdate / onUpdate / onDestroy
    ├── EnergyShard.ts
    ├── PatrolSentinel.ts
    └── ArenaManager.ts
```

## Live RPC, CLI, and MCP

Every running `phi run` window exposes a local TCP JSON-RPC 2.0 server at `127.0.0.1:7742`:

```bash
cargo run -p phi_cli -- rpc state
cargo run -p phi_cli -- rpc bloom 0.65
cargo run -p phi_cli -- rpc saturation 1.30
cargo run -p phi_cli -- rpc capture live_frame.png

# Attach an MCP host directly to a running game window
cargo run -p phi_cli -- rpc mcp-bridge

# Or run a project headlessly as an embedded MCP stdio server
cargo run -p phi_cli -- run examples/neon_survivors --mcp
```

## Workspace Crates

```text
phi-engine/
├── sdk/                  # Object-oriented TypeScript SDK (Component, Entity, Input, Audio, Camera, Hud)
├── crates/
│   ├── phi_core/         # Non-plugin ECS kernel, resources, events, deterministic stages, Plugin trait
│   ├── phi_scene/        # Declarative 2D/3D .scene.json loader/exporter + unified SceneCommand bus
│   ├── phi_input/        # Raw keyboard/mouse/gamepad state + data-driven InputMap actions & axes
│   ├── phi_audio/        # Procedural synth SFX over rodio with headless fallback
│   ├── phi_render/       # wgpu 2D SDF + 3D Forward+ PBR + 5-level HDR bloom + ACES grading + HUD
│   ├── phi_script/       # Multi-file TypeScript bundling (bun build) + QuickJS OOP Component runtime
│   ├── phi_net/          # Authoritative UDP dedicated server/client + LAN discovery
│   ├── phi_rpc/          # Local TCP JSON-RPC 2.0 server & client
│   ├── phi_mcp/          # Thin MCP adapter over phi_rpc
│   ├── phi_engine/       # phi.toml project loader, window host, headless runner
│   └── phi_cli/          # Unified `phi` CLI (`phi run`, `phi new`, `phi rpc`)
├── examples/
│   ├── neon_survivors/   # Playable 2D arcade game (pure phi.toml + JSON scene + TypeScript)
│   ├── crystal_runner_3d/# Playable 3D hovercraft game (pure phi.toml + JSON scene + TypeScript)
│   ├── lampwarden/       # Playable 3D game with three nights, lamps and Glooms
│   └── still_life/       # 3D scene for the website guide
├── docs/                 # Architecture, rendering, scripting, RPC/MCP, netcode, ADRs
└── site/                 # Documentation site (https://alexanderwanyoike.github.io/phi-engine/)
```

## Documentation

- **Website & Game Creation Guide**: https://alexanderwanyoike.github.io/phi-engine/
- [Game Guide](https://alexanderwanyoike.github.io/phi-engine/guide)
- [SDK Reference](https://alexanderwanyoike.github.io/phi-engine/sdk)
- [AGENTS.md](AGENTS.md)
