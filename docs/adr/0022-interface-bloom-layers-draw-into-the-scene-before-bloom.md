# ADR 0022: Interface bloom layers draw into the scene before bloom

- **Status**: Accepted
- **Date**: 2026-12-20

## Context

The owner asked for a bloom option on interface layers, so that a title or a callout glows with the bloom of the scene. The interface pass draws after the tone map, the post pass and FXAA, so no interface pixel gets to bloom. A game can only fake a glow with soft shapes. Unity has the same choice: a canvas in "Screen Space - Overlay" mode draws after the post effects, and a canvas in "Screen Space - Camera" mode is part of the camera picture, so its bloom applies. Godot 4 does the same for 2D: with the `Canvas` background mode of an `Environment`, the canvas layers up to `background_canvas_max_layer` get glow, and the higher layers draw over the picture after it. With HDR 2D on, their colours can be above 1.

## Decision

`LayerProps` gets `bloom`. On Full and Standard, a bloom layer draws into the scene picture after the scene passes and the screen effects before the tone map, and before bloom. The interface pass draws it straight into the scene, with its own draw site in the scene format (`Rgba16Float` on Full, the 8-bit sRGB scene on Standard). Its shapes, images and text blend with alpha blending, as in a normal layer. The pass draws into the resolved single-sample scene, so it works with and without MSAA. On the direct Standard path (no bloom and no screen effects), the scene is the output. The scene fragments apply the grade and the vignette there, and the bloom layer draws after them, so it gets no grade and no vignette, as a normal layer. With bloom on, the composite pass applies the grade and the vignette to the scene and to the bloom layer in it.

Bloom layers draw under all layers without bloom on every level. `LayerProps::draw_key` gives `(!bloom, order)`, and the draw list and the focus scope both sort the layers by it with a stable sort. Thus the top modal layer for the focus is the top modal layer in the picture. Basic has no bloom, so it draws bloom layers as normal layers in the same sorted order.

Glyphon colours have 8 bits, so a text cannot be brighter than 1. A later card adds `emissive` to text: for each value other than 1, an add pass puts (value - 1) times the colour of its texts into the scene.

## Consequences

A bloom layer glows with the bloom settings of the scene, and the tone map, the grade, the vignette, the exposure, the effects after the tone map and FXAA change its pixels, as they change a sprite. On the direct Standard path, the grade and the vignette do not apply to it. On Full, white text in a bloom layer is a little darker than in a normal layer, because the tone map maps 1 below 1. Standard applies the tone map in its scene shaders, so a bloom layer draws there with its own colours, and its halo is weaker than on Full. A glowing heading cannot be inside a menu panel of a layer without bloom, because the bloom layer draws under it. An interface with no bloom layer draws as before. The scene site adds one set of interface pipelines and one glyph atlas, made at start.

Rejected options:

- The whole interface before bloom. It changes all old captures, and all interface text gets the tone map.
- A fork of glyphon with HDR colours. It replaces a proven library.
- Signed distance field text. It replaces glyphon.
- A mask texture of emissive values. It also brightens the shapes under a text.

## Sources

- [Unity canvas render modes](https://docs.unity3d.com/Packages/com.unity.ugui@2.0/manual/UICanvas.html), "Screen Space - Camera"
- [Godot 4 `Environment.background_canvas_max_layer`](https://docs.godotengine.org/en/stable/classes/class_environment.html#class-environment-property-background-canvas-max-layer), the canvas layers that get glow, and the `rendering/viewport/hdr_2d` project setting
- Project fonts HLDD, section "Bloom layers and emissive (phi_render_wgpu)", in the Phi Project in Notion
