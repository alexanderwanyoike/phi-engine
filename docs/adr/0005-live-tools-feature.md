# ADR 0005: A live_tools Feature Keeps RPC, MCP and Netcode Out of the Web Build

- **Status**: Accepted
- **Date**: 2026-12-02

## Context

The Browser games HLDD lets a player run a Phi game in a web browser. `phi_engine` holds the project loader, the window host and the runner. It also always included `phi_rpc`, `phi_mcp` and `phi_net`. These crates open network ports, or let other programs control a running game ([ADR 0003](0003-opt-in-authenticated-rpc.md)). A game in a browser must not contain them.

The HLDD gave two choices:

1. A default feature in `phi_engine` that adds the live tools.
2. A new crate for the project loader and the window host, without the live tools.

## Decision

1. `phi_engine` has one default feature, `live_tools`. It adds `phi_rpc`, `phi_mcp` and `phi_net`, the RPC window of the runner (`RunMode::WindowedWithRpc`) and the MCP mode (`RunMode::McpStdio`).
2. `phi_cli` uses the default features. The web crate (`phi_web`) will use `default-features = false`.
3. The `web` CI job checks with `cargo tree` that the engine without the feature has no `phi_rpc`, `phi_mcp`, `phi_net`, `rquickjs` or `rodio`.

The owner approved choice 1 in the HLDD. It needs no new crate, and the loader and the host stay in one place.

## Consequences

- Cargo turns the feature on for all crates in a workspace build when one crate needs it. Thus the public API must not change shape with the feature in a way that breaks a crate without it. `WindowConfig` has no `rpc_server` field, and the window host keeps the server private.
- `RunMode` and `ProjectError` are `#[non_exhaustive]`, because the feature adds variants to them.
- CI runs Clippy on the engine tests without the feature, because the web job does not compile tests.
