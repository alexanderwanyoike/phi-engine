# Shader composer trial (throwaway, do not merge)

This crate tries `naga_oil` 0.23.0 and WESL (`wesl` 0.6.0) on the Phi PBR shader. ADR 0008 gives the results.

- `shaders/naga_oil` and `shaders/wesl` split `crates/phi_render/src/shaders/pbr3d.wgsl` into a `lighting` module and the main shader. The level define (`FULL_LEVEL` or `full_level`) puts the point lights in a storage buffer on Full and in the uniform buffer on Standard.
- `build.rs` composes the Standard and Full variants with both composers at build time.
- `src/main.rs` checks the four outputs with `naga` 30.0.2 and the GLSL ES 3.00 writer, measures run-time composition and prints the error messages for broken shaders.
- The `cdylib` with one feature (`oil`, `wesl` or none) gives the web cost.

The crate has its own `[workspace]`, so it does not change the engine workspace or its `wgpu` version.

```sh
cargo run --release --features oil,wesl --ignore-rust-version
cargo build --lib --target wasm32-unknown-unknown --profile wasm --features wesl --ignore-rust-version
```

`wesl` 0.6.0 asks for Rust 1.97.1. `--ignore-rust-version` lets Rust 1.96.1 build it.
