# Netcode Architecture (`phi_net`, M5 Multiplayer)

`phi_net` is an early crate. This page tells what it does now and what is planned.

## Requirements

* **No platform lock-in** (no Steamworks dependency required).
* **LAN discovery + Direct IP** for quick local multiplayer testing.
* **Headless dedicated servers** (planned): `phi` runs a game as a headless dedicated server, with no renderer and no audio.
* **Cross-play between desktop and browser clients** (planned): desktop clients and browser clients play in the same match.

The web build does not have `phi_net` now, because the `live_tools` feature of `phi_engine` is off there (see [ARCHITECTURE.md](ARCHITECTURE.md#phi_engine-features)). No project loader adds `NetServerPlugin` yet.

## Transport Layer

```text
Desktop Client (Win/Mac/Linux) ──[ UDP, one JSON message per packet ]──┐
                                                                        ▼
Browser Client (planned) ────────[ WebTransport / WebSocket ]──────▶ Dedicated Server
                                                                     (planned headless Phi app)
```

* **Desktop transport (now)**: `UdpTransport` sends each JSON message as one UDP packet. `NetTransport` has `send_to` and `try_recv`. There is no reliable channel yet.
* **Browser transport (planned)**: browser clients use WebTransport, or WebSocket as a fallback, through the same `NetTransport` trait on the server.
* **LAN discovery (now)**: a client sends `NetMessage::LanDiscover`. The server answers with `LanAnnounce` in `NetServer::step`.

## Synchronization Model

1. **Server-authoritative simulation (now)**: clients send `PlayerInput`. The server sends a full `WorldSnapshot` each fixed step.
2. **Planned**: client-side prediction, interpolation of remote entities, delta compression of snapshots, and tests with packet loss and latency.
3. **Tests**: `phi_core::App` is self-contained, so one Rust test can run a server and clients in one process. The current test syncs two clients on localhost.
