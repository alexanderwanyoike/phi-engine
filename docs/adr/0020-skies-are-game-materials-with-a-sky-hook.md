# ADR 0020: Skies are game materials with a sky hook

- **Status**: Accepted
- **Date**: 2026-12-19

## Context

Games need their own skies: a space sky with stars and a planet, a storm, a sunset. Today the engine draws one sky gradient from the colours of the `Environment`. The sky look must come from the game, not from the engine. A sky must work in 3D and 2D views, on Full and Standard, on the desktop and in the browser, and agents and scripts must change it with the same commands as other scene data.

## Decision

A sky is a `.mat` file with `"kind": "sky"`. Its WESL shader supplies `fn sky(input: SkyInput) -> vec3<f32>`. A sky material cannot set `stage` or `passes`. `GameMaterial::kind()` gives `MaterialKind::Sky`.

A scene names the sky in `environment.sky` as `"gradient"` or `{ material, params }`. `Environment` is `Copy` and holds only colours and numbers, so the sky path goes into `EnvironmentFile.sky`, as `screen_effects` does, and the live sky goes into the `Sky` resource. The extract step copies it into `FrameDesc.sky`. A mesh material as the sky gives `ExpectedSky`, and a sky material on a mesh gives `ExpectedMesh`.

The engine calls the hook for each view with the ray of that view, and for the sky light cubes when the sky changes, with `light_pass` true. The gradient of today is the default hook and gives the same pixels.

## Consequences

Skies reuse the material params, the shader layout reflection, the web shader check, `MaterialStates` and hot reload of mesh and screen materials. The engine holds no sky look. A sky material that loads draws the gradient, as a loading mesh material draws the built-in material. After a broken save, the sky and its light keep the last good version, as mesh and screen materials do. [RENDERING.md](../RENDERING.md#hot-reload-of-materials) gives the limits. A sky material that failed with no last good version draws the gradient.

The cards of the feature add this in steps. The first card adds the file form, the scene field, the load wait, export and `FrameDesc.sky`. A later card adds the web shader check for skies.

## Sources

- [Godot 4 sky shaders](https://docs.godotengine.org/en/stable/tutorials/shaders/shader_reference/sky_shader.html) (`EYEDIR`, `SCREEN_UV`, `POSITION`, `TIME`, `LIGHT0_DIRECTION`, `AT_CUBEMAP_PASS`)
- Material maps and sky files HLDD in the Phi Project in Notion
