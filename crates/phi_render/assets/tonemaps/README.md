# Tone map data

## TonyMcMapface

- Author: Tomasz Stachowiak. The MIT license is in `tony_mc_mapface.LICENSE-MIT`.
- Source: [Bevy 0.18.1 KTX2 lookup texture](https://github.com/bevyengine/bevy/blob/v0.18.1/crates/bevy_core_pipeline/src/tonemapping/luts/tony_mc_mapface.ktx2).
- Format: 48 x 48 x 48 RGB9E5, one level, X changes fastest.
- The engine data file is the exact decompressed KTX2 level, not a new lookup table. The source has one Zstandard-compressed level at byte 116 of length 354092. Decompress that level to get 442368 bytes.
- Source SHA-256: `053e5adc519b1d733c819a625199e61cf138549db1358e533811d45df3227f84`
- Decompressed SHA-256: `6bb781fa43ac0620b04d5ca3b1656182d11dd0aad6d68be83c58b3441867886f`

## PBR Neutral

The Rust and WESL functions are translations of the [Khronos reference GLSL](https://github.com/KhronosGroup/ToneMapping/blob/f5dc101149fc5c85c0f9852fe2ba438853e8a7d1/PBR_Neutral/pbrNeutral.glsl), Apache-2.0. The license is in `pbr_neutral.LICENSE-APACHE`.

The CLI includes both license texts in the `licenses/` folder of each web game and standalone web engine package.
