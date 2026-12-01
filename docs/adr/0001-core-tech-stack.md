# ADR 0001: Core Technology Stack & Agentic Design

- **Status**: Accepted
- **Date**: 2026-12-01

## Context

We are building **Phi Engine**, a cross-platform (Windows, macOS, Linux, WebAssembly) 2D & 3D game engine that:
1. Runs smoothly on modest ("potato") hardware while achieving vibrant UE4-era visuals with high color saturation and bloom.
2. Uses a minimalistic plugin architecture.
3. Is deeply agentic (MCP-first, with visual editor parity).
4. Enables rapid iteration through dogfooding games without requiring gameplay authors to master Rust or GPU programming.

## Decisions

1. **Engine Core**: Lean custom ECS (`phi_core`) in Rust rather than wrapping Bevy.
   - *Rationale*: Keeps compile times fast, dependencies minimal, and gives us total control over deterministic stepping, headless mode, and MCP command-bus integration.
2. **Graphics Backend**: `wgpu` targeting Vulkan, DX12, Metal, WebGPU, and WebGL2 with an HDR (`Rgba16Float`) render target, physically-based mip-chain bloom, and ACES filmic tonemapping + vibrance/saturation color grading.
   - *Rationale*: Single shader language (WGSL) across all 4 target platforms, works headlessly via Vulkan/lavapipe for automated agent visual verification (`capture_viewport`).
3. **Gameplay Scripting Language**: TypeScript.
   - *Desktop*: Embedded QuickJS (`rquickjs`) executing transpiled JS with file-watching hot-reload.
   - *WebAssembly*: Direct binding to the browser's native JS engine (`wasm-bindgen`).
   - *Rationale*: Strongest language for both rapid human iteration and AI code generation, instant hot-reload, and zero JS-runtime overhead in WASM builds.
4. **First Dogfooding Game**: 2D Neon Top-Down Survivors (`examples/neon_survivors`).
   - *Rationale*: Immediately exercises 2D rendering, HDR bloom, high color saturation, gamepad/keyboard input, procedural audio, TypeScript hot-reload, and MCP live control in a compact, fun vertical slice.
