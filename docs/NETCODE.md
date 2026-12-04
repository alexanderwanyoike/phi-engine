# Netcode Architecture (`phi_net`, M5 Multiplayer)

## Requirements

* **No platform lock-in** (no Steamworks dependency required).
* **LAN discovery + Direct IP** for quick local multiplayer testing.
* **Headless Dedicated Servers**: The exact same Rust game binary runs as a dedicated server by omitting `RenderPlugin` and `AudioPlugin`.
* **Cross-Play Between Native & WASM**: Desktop clients and browser (WASM) clients can play in the exact same match.

The web build does not have `phi_net` now, because the `live_tools` feature of `phi_engine` is off there (see [ARCHITECTURE.md](ARCHITECTURE.md#phi_engine-features)). A later card adds the browser transport below.

## Transport Layer

```text
Desktop Client (Win/Mac/Linux) ──[ Reliable/Unreliable UDP ]──┐
                                                               ▼
Browser Client (WASM) ───────────[ WebTransport / WebSocket ]─▶ Dedicated Server
                                                                (Headless Phi App)
```

* **Native Transport**: Lightweight UDP sockets with two channel types:
  * *Unreliable / Unordered* (high-frequency entity snapshots, movement inputs — no head-of-line blocking).
  * *Reliable / Ordered* (join/leave, chat, round start, spawn events).
* **WASM Transport**: WebTransport (when TLS cert is available) with automatic WebSocket fallback — multiplexed into the exact same `NetTransport` trait on the server.
* **LAN Discovery**: UDP broadcast beacon on a configurable port (`phi_net::lan::discover()`) so local players find LAN lobbies instantly.

## Synchronization Model

1. **Server-Authoritative Simulation**: Clients send compact `PlayerInputFrame` packets; the server runs `FixedUpdate` at 30–60 Hz and broadcasts delta-compressed `WorldSnapshot` packets.
2. **Client-Side Prediction & Interpolation**: Local player responds immediately with zero felt lag; remote entities interpolate smoothly between recent snapshots.
3. **Agentic Netcode Testing**: Because `phi_core::App` is self-contained, a single Rust integration test (or MCP tool) can spin up 1 headless server + 4 simulated clients in-process with artificial packet loss and latency to harden netcode automatically.
