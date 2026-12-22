# ADR 0006: phi_ui and glyphon Share One cosmic-text Version

- **Status**: Accepted
- **Date**: 2026-12-02
- **Amended**: 2026-12-20 (decision 4, the direct `swash` dependency of `phi_render`)

## Context

The Text and game interface HLDD puts the text layout in `phi_ui` and the text drawing in `phi_render`.

- `phi_ui` measures each text element with `cosmic-text` during the taffy layout. The layout keeps the shaped `cosmic_text::Buffer` of each text element. The `UiFonts` resource holds the one `cosmic_text::FontSystem` of the interface.
- `phi_render_wgpu` draws the text with `glyphon` 0.12. `glyphon` takes a `&mut FontSystem` and a `&Buffer` of its own `cosmic-text` dependency.

Cargo can build two versions of a crate in one program. Then `phi_ui` and `glyphon` would have two different `FontSystem` and `Buffer` types, and the renderer could not give the buffers of the layout to `glyphon`. Each crate would also shape the same text again, with a separate font cache.

## Decision

1. The workspace `Cargo.toml` sets the `cosmic-text` version (0.19) and the `glyphon` version (0.12) in `[workspace.dependencies]`. `phi_ui`, `phi_render` and `phi_render_wgpu` use these entries.
2. `phi_ui` and `glyphon` share one `FontSystem` (in `UiFonts`) and the text buffers (in `UiLayout`). The renderer does not shape text.
3. A change to the `cosmic-text` version or the `glyphon` version changes both entries in one commit. The `cosmic-text` version must be the version that the `glyphon` version uses.
4. `phi_render` strokes the glyph curves for text outlines with `swash`, the rasterizer of cosmic-text, and turns on the cosmic-text `swash` feature for `Font::as_swash`. The workspace `swash` entry is the version that cosmic-text uses (0.2.10 in `Cargo.lock`), so `Cargo.lock` gets no new crate. A `cosmic-text` upgrade also checks this entry.

## Consequences

- `crates/phi_render/tests/one_font_stack_version.rs` fails if `Cargo.lock` has more than one version of `cosmic-text`, `swash` or `skrifa`.
- `Cargo.lock` has one `cosmic-text` package. If the two versions do not agree, `phi_render_wgpu` does not compile, because the types are different. Thus the problem cannot reach a game.
- `glyphon` 0.12 needs `wgpu` 30. A `wgpu` upgrade also needs a `glyphon` upgrade, and then a `cosmic-text` upgrade in `phi_ui`.
- `cosmic-text` 0.19 and `swash` (which `glyphon` uses) both read fonts with `skrifa`. `Cargo.lock` must have one `skrifa` version. Two versions put two copies of `skrifa`, `read-fonts` and `font-types` in the web engine (about 26 kB with gzip). After a `cargo update`, check that `Cargo.lock` has one `skrifa` package.
- `phi_ui` turns off the default features of `cosmic-text`, so it does not need `fontconfig` or `swash`. `glyphon` turns them on in a build with `phi_render_wgpu`, and `phi_render` turns on `swash`, because Cargo joins the features of one package. `UiFonts` never reads the fonts of the computer, so `fontconfig` has no effect.
