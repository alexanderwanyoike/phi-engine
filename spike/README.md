# Renderer choice spike: hands-on measurements

Throwaway code for the hands-on part of the Renderer choice spike (December 2026). This branch is never merged. The results are on the Notion spike page.

## What each file measures

| File | What it measures |
| --- | --- |
| `crates/phi_render/src/spike.rs` | Adapter choice by environment variable (`PHI_SPIKE_BACKEND`, `PHI_SPIKE_ADAPTER`), the log of every adapter that wgpu sees, the saved Vulkan pipeline cache (`PHI_SPIKE_PIPELINE_CACHE`), the present mode (`PHI_SPIKE_PRESENT`) and the GPU time of each pass |
| `crates/phi_render/src/pipeline_hdr.rs` (SPIKE parts) | wgpu-profiler 0.19 timestamp queries around the 3D, 2D, bloom, tonemap and interface passes, and around the whole frame |
| `crates/phi_render/src/spike_cpu.rs` | A CPU renderer for the Basic level: z-buffer, light at the vertices, sky, quarter size bloom, ACES tonemap, interface shapes and text. One thread |
| `crates/phi_render/src/ui_text_stub.rs` | A text pass with no glyphon, to measure the wasm size of glyphon |
| `crates/phi_engine/src/bench.rs` | `phi run <project> --bench <seconds> [--size WxH] [--window] [--bench-screenshot f.png]`: plays Enter at 3 s, measures from 9 s, writes median, p95, p99 and worst of the CPU time, GPU time (each pass) and frame interval, the time to the first frame and the long frames of the first 60 s. `PHI_SPIKE_CPU=1` uses the CPU renderer |
| `crates/phi_engine/src/cpu_window.rs` | The Basic level window: the CPU renderer shown with softbuffer (desktop) or `putImageData` (web). Feature `phi_engine/basic` |
| `crates/phi_web/src/spike_probe.rs` | Size probes: naga_oil at run time, vello_cpu, vello (GPU). Features `probe_*` |
| `spike/run-bench.sh` | Runs the bench N times and keeps each result with the load average and the busiest processes |
| `spike/summary.py` | The median of the runs of each measurement |
| `spike/web-variant.sh`, `spike/sizes.py` | Builds one web engine variant (Basic, Full, no glyphon, probes) and gives raw, gzip and Brotli sizes |
| `tests/web/spikeMeasure.ts` | The web frame time of the Standard (WebGL2), Full (WebGPU) and Basic (2D canvas) builds: CPU time, WebGL2 GPU time, intervals, time to the first frame, long frames, adapter and whether wgpu-profiler gives pass times |

The Bevy 0.20.1 comparison (a Lampwarden-like shapes scene and the minimal 2D and 3D wasm apps) is in a separate Cargo project in the spike scratch folder, copied here under `spike/bevy/`.

## Third-party code

No code is copied from other projects. The libraries come from crates.io: wgpu-profiler (MIT or Apache-2.0), softbuffer (MIT or Apache-2.0), naga_oil (MIT or Apache-2.0), vello and vello_cpu (MIT or Apache-2.0), Bevy (MIT or Apache-2.0).
