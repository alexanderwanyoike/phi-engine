# Neon Survivors (2D Dogfood Example)

A 2D top-down neon arena shooter written in **hot-reloading TypeScript** (`scripts/`) on top of **Phi Engine**.

## Controls
- **Move**: `WASD` / Arrow Keys / Gamepad Left Stick
- **Fire**: Auto-aims nearest threat, or hold `Space` / Left Click / Gamepad A
- **Dash**: `Shift` / Right Click / Gamepad B
- **Live Bloom Tune**: `+` / `-` keys (or via `phi_cli bloom 0.8`)

## Running
```bash
# Play windowed (also exposes live JSON-RPC at 127.0.0.1:7742)
cargo run -p neon_survivors

# Edit scripts/config.ts or scripts/systems.ts and save to hot-reload live!

# Render a headless 1280x720 HDR+Bloom screenshot
cargo run -p neon_survivors -- --screenshot neon_survivors.png --frames 110

# Run as an embedded headless MCP server
cargo run -p neon_survivors -- --mcp
```
