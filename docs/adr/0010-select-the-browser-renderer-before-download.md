# ADR 0010: Select the browser renderer before download

- **Status**: Accepted
- **Date**: 2026-12-04
- **Supersedes**: [ADR 0004](0004-webgl2-first-on-the-web.md)

## Context

The engine ships separate WebGPU, WebGL2 and CPU builds. The browser should download only the engine it needs. In Chrome on Linux, a WebGPU canvas can stay blank without an error.

## Decision

Ask for a high-performance WebGPU adapter before selecting Full. Reject fallback adapters in the loader probe and when the engine requests its device. On desktop Linux, probe WebGPU only when the player enables it in the loader or opens `?level=full`. Select Standard if a WebGL2 context opens. Select Basic when neither GPU option is available. The build reads the project render level from `phi.toml` and stores it in the start page. A lower project level or URL setting caps the choice.

Wait for the first frame submission before the loader accepts the engine. If the renderer reports a startup graphics error, try the next level with a new canvas and reuse the game files. A game content or script error stops startup.

## Consequences

There is no probe for a silent blank frame. A first frame submission can succeed even when the browser does not present it. Standard stays the Linux default. See the [first-frame checks](../RENDERING.md#webgpu-first-frame-check).
