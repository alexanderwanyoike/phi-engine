# ADR 0004: WebGL2 First on the Web

- **Status**: Superseded by [ADR 0010](0010-select-the-browser-renderer-before-download.md)
- **Date**: 2026-12-02

## Context

[ADR 0001](0001-core-tech-stack.md) gives `wgpu` with WebGPU and WebGL2 as the web graphics back ends. The Browser games HLDD first chose WebGPU.

A test with a real GPU used the owner's Chrome 158 on Linux, on a computer with an Intel and an NVIDIA GPU. WebGPU started with no error and with the sRGB view, but the canvas was black. A plain WebGPU red clear, with no Phi code, was also black. A WebGL2 green clear on the same page was correct. The page cannot find this problem, because no error occurs. Lampwarden on WebGL2 showed the correct picture, at 8.94 ms for each frame.

## Decision

The [render levels](../RENDERING.md#graphics-start) replace the shared limits and the single web build in the initial decisions below. Standard keeps WebGL2 and its limits. Full uses WebGPU and the adapter limits.

1. The web build uses the `wgpu` `webgl` feature, and not the `webgpu` feature. The desktop keeps the default `wgpu` features.
2. All renderers ask for `Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits())`. A WebGL2 adapter has no storage buffers and no compute, so `downlevel_defaults()` fails on it. The texture sizes come from the adapter.
3. WebGPU comes later, after tests on more browsers and computers.

## Initial consequences

- The renderer cannot use storage buffers or compute shaders. The desktop uses the same limits, so the desktop tests find a pipeline change that WebGL2 cannot run.
- The HDR target is `Rgba16Float`. WebGL2 needs `EXT_color_buffer_float` to draw to it. The first browser tests must check this on each browser.
- The web files do not contain the WebGPU back end.
