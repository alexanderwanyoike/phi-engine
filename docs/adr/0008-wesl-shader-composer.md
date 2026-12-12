# ADR 0008: WESL Composes the Engine Shaders

- **Status**: Accepted
- **Date**: 2026-12-03 (accepted by the owner on 2026-12-04)

## Context

The Renderer foundation HLDD gives each render pass a variant for each level and feature set (`RenderCaps`). The engine shaders must share code across passes, for example the lighting functions. The HLDD also says that the engine shaders are composed at build time, so a web build does not need a shader composer at run time. The Materials and shaders feature (M2) will let a game supply its own shaders with engine hooks and hot reload. That feature uses the same composer.

[ADR 0007](0007-own-wgpu-renderer.md) lets Phi use a shader composer as a focused library. The HLDD left two candidates open: `naga_oil` (the Bevy composer) and WESL (`wesl-rs`). This ADR gives the result of a one-day trial of both.

### The trial

The code is on the branch `spike/shader-composer-trial` in `spike/shader-composer` (do not merge). It is a separate crate with `naga` 30.0.2, so it does not change the engine workspace or its `wgpu` 23. Step 1 of the HLDD build order upgrades `wgpu` 23 to 30, so the trial uses `naga` 30.

1. The trial splits `crates/phi_render/src/shaders/pbr3d.wgsl` into a `lighting` module (`PointLightGpu`, GGX, Smith, Fresnel and `eval_pbr_light`) and the main shader, which imports three items.
2. One level define selects where the point lights are. On Full, they are in a storage buffer. On Standard (WebGL2), they are in the uniform buffer, because WebGL2 has no storage buffers.
3. Both composers make the Standard and Full variants in `build.rs` (build time) and from sources in memory (run time).
4. `naga` 30.0.2 validates each output with no extra capabilities and writes GLSL ES 3.00 for WebGL2.
5. A `wasm32` build of each path, after `wasm-opt -Oz` and `gzip -9`, gives the web cost. Node runs each `wasm32` build to check that it works. The script `measure-web.sh` in the trial folder does these steps.
6. Broken copies of the shaders show the error messages.

The measurements are from the owner's laptop, with Rust 1.96.1 and two build jobs, because only one Cargo build can run at a time on that computer.

## Options

1. **`naga_oil` 0.23.0.** Bevy made it. It reads WGSL with `#import`, `#define_import_path`, `#ifdef` and `#if`, and makes a `naga` module.
2. **WESL, with the `wesl` crate 0.6.0.** A community standard for WGSL with `import` and `@if`. It writes WGSL text, which `wgpu` then reads with its own `naga`.

## Facts

### Maintenance and license

| Fact | `naga_oil` | WESL (`wesl`) |
| --- | --- | --- |
| License | MIT or Apache-2.0 | MIT or Apache-2.0 |
| State | Archived on 2026-10-21. Its README says that it is unmaintained and that Bevy moved to WESL. | Maintained. Commits on 2026-12-02. Releases 0.4.0 (2026-05-19), 0.5.0 (2026-09-13) and 0.6.0 (2026-10-04). 28 contributors. |
| Users | Bevy up to 0.19 (0.19 uses `naga_oil` 0.22, with WESL as an option) | Bevy 0.20.1 (`bevy_shader` uses `wesl` 0.6.0 with `naga-ext`) |
| `naga` and `wgpu` 30 | Needs `naga` 30 (`^30`). Each `wgpu` major version needs a new `naga_oil` release, and no new release will come. | No `naga` dependency. The output is WGSL text, so a `wgpu` upgrade does not need a new `wesl` release. |
| Minimum Rust | 1.84 | 1.97.1. Rust 1.96.1 builds it with `--ignore-rust-version`. At the time of this decision, CI used stable Rust. See `rust-toolchain.toml` for the current pin. |

### Language

| Fact | `naga_oil` | WESL |
| --- | --- | --- |
| Import | `#define_import_path phi::lighting` and `#import phi::lighting::{a, b}` | `import package::lighting::{a, b};` with the file path as the module path |
| Conditions | `#ifdef`, `#ifndef`, `#if NAME == value`, `#else`, `#endif`. Bool and integer values. Text substitution with `#NAME`. | `@if(flag)`, `@elif` and `@else` on declarations, struct members and statements. Bool flags only. Number values come from the `constants` virtual module. |
| Output for the PBR shader | 7962 bytes (Standard), from the `naga` WGSL writer. Imported names change to forms such as `eval_pbr_lightX_naga_oil_mod_XOBUGSOR2NRUWO2DUNFXGOX`. | 6519 bytes (Standard). The output keeps the source form. Imported names change to forms such as `package_lighting_PointLightGpu`. |

### Results on the PBR shader

| Check | `naga_oil` | WESL |
| --- | --- | --- |
| One shared import and one level define | Pass | Pass |
| `naga` 30.0.2 validates Standard and Full | Pass | Pass |
| GLSL ES 3.00 for Standard (WebGL2) | Pass | Pass |
| GLSL ES 3.00 for Full | Fails as expected, because Full has a storage buffer | Fails as expected, because Full has a storage buffer |
| Composition in `build.rs` (debug build script), Standard and Full | 51 to 56 ms. This includes the `naga_oil` validation of each module, a second validation and the `naga` WGSL writer. | 18 to 21 ms. This includes the `naga` parse and validation of the output. |
| Composition at run time (release, median of 21, two runs), Standard and Full | 6.2 to 7.0 ms to a validated `naga` module | 2.3 to 3.5 ms to a validated `naga` module (WESL alone is 1.4 to 1.6 ms) |
| Clean debug compile time | 7.5 s on top of `naga` (13 more crates) | 41.3 s from nothing (61 crates). 35.8 s on top of `naga`, `serde` and `thiserror`, which Phi already builds. |
| Web cost when composed at build time | 0 kB | 0 kB |
| Web cost when composed at run time (gzip, over a 345.7 kB `naga` base that parses, validates and writes GLSL ES) | +403.9 kB | +254.8 kB |

The Renderer choice spike measured +363 kB gzip for `naga_oil` at run time in the Lampwarden web build. The trial value (+403.9 kB) is near this value. The spike used `wgpu` 23 with an older `naga_oil` and `naga`.

### Error messages

| Error | `naga_oil` | WESL (files on disk, as in `build.rs`) |
| --- | --- | --- |
| Unknown function in the main shader | File, line, column and the source line | Line and the source line. No file name ("in unknown module"). |
| Unknown function in the imported module | File, line, column and the source line | The correct message and function name, but the source lines of the main shader and "in unknown module" |
| Type error in the imported module | File, line and the source line, because `naga_oil` validates each module with `naga` | No error from WESL. `naga` finds the error in the composed WGSL, at a line of the output (`wgsl:165`) with the changed name. |
| Call to an imported item that the module does not have | File, line and the source line | The module and the item name. No line. Sources in memory give the same message. |

The `wesl-rs` issue 362 ("map output spans to source spans", open since 2026-11-21) tracks the problem of `naga` errors that point to the composed output. The wrong source lines for an error in an imported module look like a separate bug. A possible cause is in the WESL source map, which keeps the changed name while the error has the original name.

## Decision

1. **Phi uses WESL** with the `wesl` crate as its shader composer. The main reason is maintenance. `naga_oil` is archived and is fixed to `naga` 30, so the next `wgpu` upgrade would need a fork. WESL has no `naga` version lock, it is maintained and Bevy uses it. In the trial it also composes faster and costs less in a web build.
2. **Engine shaders are composed at build time.** The engine shaders become `.wesl` files. The `build.rs` of the renderer crate composes one WGSL string for each variant key and checks each one with `naga`. The engine includes the strings. The engine shaders never need a composer at run time, and no web build contains one.
3. **Game shaders.** On the desktop, the engine can compose game shaders at run time with WESL, for hot reload. For the web, the proposal is that `phi build --web` composes the game shaders, so the web build also has no composer. The Materials and shaders HLDD makes the final decision. If a web game must compose at run time, the cost is about 255 kB gzip.
4. **Errors.** Phi validates each composed engine variant with `naga` in `build.rs` and in CI, so an engine shader error stops the build. Before the Materials and shaders feature shows shader errors to game developers, the error locations must point to the `.wesl` files. The Materials and shaders HLDD plans this work, for example a change to `wesl-rs` for issue 362. Phi also reports the wrong source lines for errors in an imported module to `wesl-rs`. Phi sends a change or a bug report to `wesl-rs` only after the owner approves it.
5. **Version.** The workspace sets one `wesl` version in `[workspace.dependencies]`. A `wesl` upgrade is its own card, because the API changes between minor versions before 1.0. The card that adds `wesl` also sets `rust-version` in the workspace to the minimum Rust of `wesl`.

The owner accepted this ADR on 2026-12-04. The cards for build-time shaders and shader variants can start.

```mermaid
flowchart LR
    ES[Engine .wesl files] --> BR[build.rs: wesl for each variant key]
    BR --> V[naga validates each variant]
    V --> S[WGSL strings in the renderer]
    S --> W[wgpu: naga to SPIR-V, MSL, HLSL or GLSL ES, or WGSL to WebGPU]
    GS[Game .wesl files] --> D{Platform}
    D -->|Desktop| RT[wesl at run time, with hot reload]
    D -->|Web| PB[phi build --web composes them]
    RT --> W
    PB --> W
```

## Consequences

- A `wgpu` upgrade does not wait for a composer release.
- No web build pays for a composer at run time, if `phi build --web` composes the game shaders.
- WESL is before version 1.0. Each `wesl` upgrade can change the API, so each upgrade is a small card of its own.
- Integer defines are not available. A shader uses separate flags or the `constants` module for number values.
- A clean build takes longer, by about 36 s of debug compile on two jobs. An incremental build does not compile `wesl` again. The engine shaders use `wesl` only in the build script. A desktop build also links `wesl` for game shaders (decision 3).
- `wesl` 0.6.0 asks for Rust 1.97.1. Developers need Rust 1.97.1 or newer. The local toolchain of the owner's laptop is 1.96.1 today.
- The error locations of WESL are weaker than those of `naga_oil` today. Engine shader errors stop the build, but the developer must sometimes find the line in the composed WGSL. The game shader errors need the work in decision 4.

## Implementation note (2026-12-11)

Desktop mesh shaders use the `shader-composer` feature of `phi_render_wgpu`. The composer uses virtual modules for the engine and the game file. A generated shim selects the vertex, surface and light functions. Each game function replaces its own default. The depth templates use the vertex function with the active view. The resolver gives the hook types one module identity for both sources.

A WESL parse error gives the original file, line and column. For a Naga error, Phi finds the enclosing declaration in the composed WGSL. The WESL source map gives its original function and module, so Phi can show the line of that function in the game file. This meets the game error rule in decision 4 without a change to WESL. The desktop catches pipeline validation errors and uses the built-in material. Web game composition and last-good reload are later cards.

## Sources

- `naga_oil` repository, archived, with the maintenance warning: https://github.com/bevyengine/naga_oil
- `naga_oil` 0.23.0 on crates.io (license, `naga` ^30, minimum Rust 1.84): https://crates.io/crates/naga_oil/0.23.0
- `wesl-rs` repository: https://github.com/webgpu-tools/wesl-rs
- `wesl` 0.6.0 on crates.io (license, dependencies, minimum Rust 1.97.1): https://crates.io/crates/wesl/0.6.0
- WESL specification (imports and conditional translation): https://github.com/webgpu-tools/wesl-spec
- `wesl-rs` issue 362, source maps for output spans: https://github.com/webgpu-tools/wesl-rs/issues/362
- Bevy `bevy_shader` with `wesl` 0.6.0 (v0.20.1) and with `naga_oil` 0.22 (v0.19.0): https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_shader/Cargo.toml and https://github.com/bevyengine/bevy/blob/v0.19.0/crates/bevy_shader/Cargo.toml
- Trial code and results: branch `spike/shader-composer-trial`, folder `spike/shader-composer`
