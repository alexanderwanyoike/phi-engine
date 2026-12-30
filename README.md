# Phi Engine

> [!WARNING]
> Phi is experimental. Its APIs and file formats change often. It is not tested on all platforms. Do not use it for production games yet.

A minimal, plugin-based **2D and 3D game engine** written in **Rust**. It runs on **Windows, macOS and Linux**, and in **web browsers** through WebAssembly.

Game projects live in clean directories (`phi.toml`, `scenes/*.scn`, and object-oriented TypeScript `Component` classes) and run directly through the unified `phi` CLI with zero Rust boilerplate.

![A Gloom beside the warden in Lampwarden, a game made with Phi](site/public/lampwarden/chase.webp)

## Install Phi

One command installs the `phi` command. It needs no Rust.

```bash
# Linux and macOS
curl --proto '=https' --tlsv1.2 -fsSL https://github.com/alexanderwanyoike/phi-engine/releases/latest/download/install.sh | sh
```

```powershell
# Windows
powershell -c "irm https://github.com/alexanderwanyoike/phi-engine/releases/latest/download/install.ps1 | iex"
```

Phi also needs [Bun](https://bun.com/docs/installation), [Node.js](https://nodejs.org/) and [Yarn 1](https://classic.yarnpkg.com/en/docs/install). The [guide](https://alexanderwanyoike.github.io/phi-engine/guide#install-phi) gives the versions, the shell files that the installer changes, a given version, update and removal, and how to check a download with `gh attestation verify`.

```bash
phi new my-game --template 3d   # 2d by default; phi new --list shows the templates
cd my-game
yarn install
phi run .
```

## Build from the Repository

To work on Phi itself, build it with Rust:

```bash
# Link the phi-engine SDK package that the example scripts import (once, and after a change to a package.json)
yarn install

# Run all tests (ECS, data-driven InputMap, UDP netcode, TCP RPC, 2D+3D Vulkan HDR, and the examples)
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Play Example #1: Neon Survivors (2D top-down shooter, TypeScript components)
cargo run -p phi_cli -- run examples/neon_survivors

# Play Example #2: Crystal Runner 3D (3D hovercraft game, PBR + dynamic point lights)
cargo run -p phi_cli -- run examples/crystal_runner_3d

# Play Lampwarden (light all five lamps before your oil runs out)
cargo run -p phi_cli -- run examples/lampwarden

# See the particle effects in 3D and 2D (Space changes the scene)
cargo run -p phi_cli -- run examples/particle_gallery

# See the skies and materials in 3D and 2D (Space changes the scene)
cargo run -p phi_cli -- run examples/material_gallery

# See animation markers in 3D and in a side view (Space changes the scene)
cargo run -p phi_cli -- run examples/animation_gallery

# Install the phi command from the repository
cargo install --locked --path crates/phi_cli
phi --version
```

## How a Phi Game Is Structured

Every game is a plain project directory with no Rust crate required:

```text
examples/crystal_runner_3d/
├── phi.toml                      # Window, HDR post-processing, and data-driven InputMap
├── scenes/
│   └── main.scn                  # Declarative entities, transforms, sprites/meshes, lights, scripts
└── scripts/
    ├── index.ts                  # Registers Component classes
    ├── HoverCraftController.ts   # onStart / onFixedUpdate / onUpdate
    ├── CraftHud.ts
    ├── EnergyShard.ts
    ├── PatrolSentinel.ts
    └── ArenaManager.ts
```

## Live RPC, CLI, and MCP

A normal `phi run` window does not open a port. To control a game from other tools, start it with `--rpc`. The game then opens a JSON-RPC 2.0 port on `127.0.0.1` and saves its address and a new secret token in `<project>/.phi/rpc.json`. On Linux and macOS, only you can read that file. Git ignores the folder. While the game runs, it holds a lock on `.phi/rpc.lock`, and `phi rpc` connects only when a game holds that lock. See [ADR 0003](docs/adr/0003-opt-in-authenticated-rpc.md).

```bash
phi run examples/neon_survivors --rpc

# In a second terminal. The commands read the session file of the project.
phi rpc --project examples/neon_survivors state
phi rpc --project examples/neon_survivors bloom 0.65
phi rpc --project examples/neon_survivors capture live_frame.png
phi rpc --project examples/neon_survivors render-textures
phi rpc --project examples/neon_survivors capture minimap.png --render-texture minimap

# Attach an MCP host directly to a running game window
phi rpc --project examples/neon_survivors mcp-bridge

# Or run a project headlessly as an embedded MCP stdio server
phi run examples/neon_survivors --mcp
```

## Workspace Crates

```text
phi-engine/
├── sdk/                  # TypeScript SDK modules: scene, math, game, input, audio, render, ui, physics, animation and assets
├── crates/
│   ├── phi_core/         # Non-plugin ECS kernel, resources, events, deterministic stages, Plugin trait
│   ├── phi_json/         # Checked JSON parse that refuses a key two times and gives the JSON path
│   ├── phi_names/        # Name hints of error messages: the nearest known name and the list of names
│   ├── phi_storage/      # Save slots and settings of a game, in memory, files or a page
│   ├── phi_asset/        # Asset store, typed handles and file loaders
│   ├── phi_scene/        # Declarative 2D/3D .scn loader/exporter + unified SceneCommand bus
│   ├── phi_input/        # Raw keyboard/mouse/gamepad state + data-driven InputMap actions & axes
│   ├── phi_audio/        # Plays WAV and Ogg Vorbis files with kira. Works headless with no audio device
│   ├── phi_animation/    # glTF clip playback, crossfades and layers
│   ├── phi_physics/      # 2D and 3D physics with Rapier
│   ├── phi_ragdoll/      # Ragdolls on the bones of a model, an opt-in plugin
│   ├── phi_cloth/        # Cloth on a grid of bones of a model, an opt-in plugin
│   ├── phi_ui/           # Game interface: layout, text, focus and HUD
│   ├── phi_render/       # Backend-independent frame description and renderer interface
│   ├── phi_render_wgpu/  # GPU rendering, shaders, bloom, grading and interface drawing
│   ├── phi_render_cpu/   # Basic desktop software renderer
│   ├── phi_script/       # Multi-file TypeScript bundling (bun build) + QuickJS OOP Component runtime
│   ├── phi_net/          # Authoritative UDP dedicated server/client + LAN discovery
│   ├── phi_rpc/          # Local TCP JSON-RPC 2.0 server & client
│   ├── phi_mcp/          # Thin MCP adapter over phi_rpc
│   ├── phi_web/          # Browser start point of the web engine
│   ├── phi_engine/       # phi.toml project loader, window host, headless runner
│   └── phi_cli/          # Unified `phi` CLI (`phi run`, `phi new`, `phi rpc`, `phi build --web`, `phi types`, `phi asset inspect`, `phi rig make`, `phi --version`)
├── examples/
│   ├── neon_survivors/   # Playable 2D arcade game (pure phi.toml + JSON scene + TypeScript)
│   ├── crystal_runner_3d/# Playable 3D hovercraft game (pure phi.toml + JSON scene + TypeScript)
│   ├── lampwarden/       # Playable 3D game with three nights, lamps, Glooms and barrels to push
│   ├── particle_gallery/ # Particle effects in a 3D scene and a 2D scene
│   ├── material_gallery/ # Skies, unlit surfaces and material maps in a 3D scene and a 2D scene
│   └── animation_gallery/# Animation markers in a 3D scene and a side view
├── docs/                 # Architecture, rendering, scripting, RPC/MCP, netcode, ADRs
└── site/                 # Documentation site (https://alexanderwanyoike.github.io/phi-engine/)
```

## Documentation

- **Website & Game Creation Guide**: https://alexanderwanyoike.github.io/phi-engine/
- [Game Guide](https://alexanderwanyoike.github.io/phi-engine/guide)
- [SDK Reference](https://alexanderwanyoike.github.io/phi-engine/sdk)
- [AGENTS.md](AGENTS.md)

## License

Phi has two licenses, the [MIT License](LICENSE-MIT) and the [Apache License 2.0](LICENSE-APACHE). You can use Phi under the license that you choose. The software comes "as is", with no warranty.

If you send a contribution to Phi, you give it under the same two licenses, with no extra terms. If you want other terms, say so in your contribution.
