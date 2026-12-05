# ADR 0007: Phi Grows Its Own wgpu Renderer

- **Status**: Accepted
- **Date**: 2026-12-03

## Context

The Renderer foundation PRD asks for three rendering levels (Full, Standard and Basic), the high-performance GPU, desktop display control, no shader compile stalls during play and small web builds. The Renderer choice spike had to find if Phi must use an open source renderer or build the missing parts of its own `wgpu` renderer.

The research part of the spike is complete (2026-12-03). The owner stopped the hands-on part early to save usage, so some numbers are not measured (see Consequences). The partial hands-on results found no measured problem that needs another renderer. The gaps are in Phi's own work.

| Renderer | License | Result of the research |
| --- | --- | --- |
| Bevy 0.20.1 | MIT or Apache-2.0 | It has all M3 effects and uses `wgpu` 30, but it breaks five rules of the PRD (see below). |
| Fyrox | MIT | Full feature set, but the renderer depends on the Fyrox scene. Its `wgpu` back end is not published. |
| three-d | MIT | OpenGL and WebGL2 only. |
| re_renderer (Rerun) | MIT or Apache-2.0 | Made for visualization. Its quality levels are a good model. |
| blade | MIT | Does not use `wgpu`. No DirectX 12 and no WebGPU. |
| renderling | MIT or Apache-2.0 | Alpha. |
| rend3, kajiya, Ambient | Not checked | Not maintained. |

Bevy breaks five rules of the PRD:

1. Desktop OpenGL has not worked upstream for years. WebGL2 needs a separate build, and a contributor expects WebGL2 to leave the core renderer soon.
2. It has no CPU level.
3. Its published wasm files are several MB. The Phi budget was 1.5 MB with gzip.
4. It does not keep a pipeline cache between starts.
5. The renderer runs only inside the Bevy ECS. Phi would need a second ECS and a copy of all render data in each frame.

No maintained crate with a permissive license draws 3D on the CPU. Thus Phi must write the 3D path of the Basic level in all cases.

## Decision

1. **Own renderer.** Phi grows its own renderer on `wgpu`. Phi does not use a full renderer from another project.
2. **Focused libraries.** Phi uses focused libraries for separate parts, for example `wgpu` 30, `glyphon` with `cosmic-text`, `wgpu-profiler`, a shader composer, `lyon`, `vello_cpu`, `softbuffer` and `egui-wgpu`. Each library must be maintained and have a permissive license. The card that adds a library gives the reason.
3. **Copy with credit.** Phi can copy code and techniques from projects with a permissive license (for example MIT, Apache-2.0, BSD or Zlib). Examples are Bevy, Fyrox, three-d and renderling. Phi can also implement techniques from papers. Each copy gets a notice at the code with the source, the license and the version or commit. Each copy also gets an entry in a `THIRD_PARTY` list. The first card that copies code makes this list.
4. **No copy from copyleft code.** From GPL or MPL projects, Phi only implements the idea again. It does not copy the code.

The owner approved the copy rules and the Renderer foundation HLDD, which builds on this decision, on 2026-12-03.

```mermaid
flowchart LR
    W[wgpu 30] --> R[Phi renderer]
    L[Focused libraries: glyphon, wgpu-profiler, shader composer, softbuffer and others] --> R
    C[Code and techniques from Bevy, Fyrox, three-d, renderling and papers] -->|notice at the code and THIRD_PARTY entry| R
    R --> FULL[Full level]
    R --> STD[Standard level]
    R --> BASIC[Basic level, CPU]
```

## Consequences

- Phi owns all renderer work. The spike estimates the M3 effects at about 4 to 6 months of work for one person. This estimate has no measured case study.
- No renderer choice fixes the two problems of today: the Lampwarden frame time in WebGL2 and the small space under the web size limit at the time of this decision. The size limit was removed on 2026-12-04. The Standard level measures of the Renderer foundation HLDD and the web build for each level are Phi's own work.
- The renderer reads a plain frame description (`FrameDesc`), not the ECS world. The Renderer foundation HLDD defines it. This removes the direct world access from the renderer and gives the editor and the tests one place to see a frame.
- The spike did not measure Bevy (frame time and wasm size), `wgpu` 30, or the frame times in a browser. The first renderer cards measure the desktop speed. If the own renderer cannot reach the budgets of the PRD, the owner hears it then and can open this decision again.
- A `wgpu` upgrade is its own card, at most once a quarter, because `wgpu` has a new major version about every quarter.
