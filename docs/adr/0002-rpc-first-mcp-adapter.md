# ADR 0002: RPC-First Wire Protocol with Thin MCP & CLI Adapters

- **Status**: Accepted. [ADR 0003](0003-opt-in-authenticated-rpc.md) replaces the default port and adds authentication.
- **Date**: 2026-12-01

## Context

In ADR 0001 we exposed live engine tooling through an embedded `stdio` MCP server. While `stdio` MCP is ideal for plug-and-play AI host discovery, using `stdio` MCP as the *only* wire protocol introduces real limitations:
1. `stdio` MCP requires the AI host to own the engine child process, preventing a persistent windowed game/editor from staying open independently while multiple agents or tools connect and disconnect.
2. High-frequency tooling (CLI scripts, profilers, automated playtesters, and future visual editors) should not pay MCP protocol or LLM tool-schema overhead.

## Decision

1. **Native Engine Protocol (`phi_rpc`)**: Phi Engine speaks clean JSON-RPC 2.0 over a local TCP server (`127.0.0.1:7742` by default) built directly on `phi_scene::SceneCommand`. Requests arrive on lightweight I/O threads and drain synchronously on the engine's main frame loop — requiring zero coarse locks on `World`.
2. **Thin MCP Adapter (`phi_mcp`)**: `phi_mcp` delegates 100% of execution to `phi_rpc`, supporting both embedded headless mode (`--mcp`) and live remote attach (`phi_cli mcp-bridge`) to an already-running windowed game.
3. **Developer & Agent CLI (`phi_cli`)**: Provides direct terminal access to the exact same RPC port (`state`, `list`, `export`, `bloom`, `saturation`, `capture`, `step`).

## Consequences

- Games stay running interactively in their own OS window while humans, CLI scripts, and AI agents co-edit the exact same live scene concurrently.
- Zero MCP-specific logic leaks into `phi_core`, `phi_scene`, or `phi_render`.
