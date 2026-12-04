# Third-party code

This list gives the code in this repository that comes from other projects. Each entry gives the source, the licence and the reason. Each copied folder keeps the licence files of its project.

## wgpu-types and wgpu-hal 30.0.2

- **Folders**: `third_party/wgpu-types` and `third_party/wgpu-hal`. Each folder has a `PHI_NOTICE.md`.
- **Source**: the crates.io packages `wgpu-types` 30.0.2 and `wgpu-hal` 30.0.2 of the [wgpu project](https://github.com/gfx-rs/wgpu).
- **Licence**: MIT OR Apache-2.0. See `LICENSE.MIT` and `LICENSE.APACHE` in each folder.
- **Change**: a new `GlBackendOptions::webgl_power_preference` option. The WebGL2 back end gives it to the browser as `powerPreference` when it makes the context. The change is in `src/backend.rs` of `wgpu-types` and in `src/gles/web.rs` of `wgpu-hal`. All other files are the same as in the packages.
- **Reason**: `wgpu` 30 makes the WebGL2 context without `powerPreference`, so a laptop with two GPUs can use the weaker GPU for a web game. `[patch.crates-io]` in `Cargo.toml` uses these folders in place of the packages. `docs/RENDERING.md` (GPU Choice in the Browser) gives the details.
- **Removal**: when a `wgpu` release has the option, update `wgpu` to that release, remove the two `[patch.crates-io]` entries and these two folders, and remove this entry.
