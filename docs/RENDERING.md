# Rendering Pipeline (Potato-Friendly UE4-Era Visuals)

## Visual Goals

Phi Engine targets **clean, vibrant, UE4-era graphics** that run smoothly on integrated GPUs and in web browsers:
1. **Rich Color Saturation**: Crisp, vibrant hues without muddy blown-out whites.
2. **Silky Bloom Lighting**: Emissive neon elements, projectiles, magic, and bright specular highlights glow smoothly without harsh boxy artifacts.
3. **Unified 2D & 3D Post-Processing**: Both 2D and 3D games use bloom and filmic color grading. Full keeps the HDR scene. Standard uses an 8-bit scene.

Phi grows its own renderer on `wgpu` and uses focused libraries, not a full renderer from another project. [ADR 0007](adr/0007-own-wgpu-renderer.md) gives the reason and the rules to copy code with credit.

## Image Assets

Phi decodes PNG and JPEG files to RGBA8 and generates mip levels with a 2 x 2 box filter. Each GPU renderer owns a texture store by handle, version and color space. It uploads a texture when a draw requests it, not when an unused image loads. The first mip that fits the device texture limit is the base level. Color uses sRGB and data uses linear formats.

GPU uploads release decoded CPU pixels. The compressed source stays with the image, so a later renderer or a fallback can decode the same data. Basic keeps decoded pixels. The shared frame view does not change when only the upload state changes.

A sprite in a scene or prefab can name a PNG or JPEG file. Its optional region gives pixel coordinates in the original image. The filter is `smooth` or `pixelated`. An image requires shape `quad`. The transform controls the sprite size. At a scale of 1, an image goes from -1 to 1 on each axis, so it is 2 units wide and high. A shape without an image uses `shape_half_size`, which is 1 when the file does not give it. At a scale of 1, a quad goes from `-shape_half_size` to `shape_half_size` on each axis and has round corners. A circle has a radius of `shape_half_size`, and the four points of a diamond touch the same square. The outer edge of a ring is at 0.96 of `shape_half_size`. The tip of a triangle points to -X. The triangle goes from -0.97 to 0.48 of `shape_half_size` on X and from -0.84 to 0.84 on Y. The renderer draws the quad of a shape 1 / 0.82 times larger than `shape_half_size`, because the glow needs space around the shape. A sprite with an image does not use `shape_half_size`, and `shape_half_size` must be a finite number above 0. The step to scene version 24 writes 0.82 into each shape sprite with no image of an older scene or prefab, so the shape keeps the size that it had before. `color` and `emissive` modify the sampled pixels. Full and Standard batch adjacent sprites with the same image and filter without changing the draw order. Basic uses tiny-skia patterns of the image region with nearest or bilinear filtering and blends the tinted pixels into the HDR scene. It retains CPU pixel data. The tiny-skia alpha pattern provides coverage. The renderer samples straight linear RGB at the same coordinates in float precision to preserve dark emissive gradients before blending. It drops cached regions that were not drawn in the previous frame.

Example sprite in a scene:

```json
{
  "color": { "r": 1, "g": 1, "b": 1, "a": 1 },
  "emissive": 1,
  "shape": "quad",
  "visible": true,
  "image": "assets/images/sheet.png",
  "region": { "x": 0, "y": 0, "width": 32, "height": 32 },
  "filter": "pixelated"
}
```

## Mesh Assets

A scene file gives either a built-in `shape` or a glTF `mesh` path on a `mesh3d` component. The path names one primitive, for example `assets/models/crate.glb#Mesh0/Primitive0`. The other fields of the component do not change.

Full and Standard use the same vertex layout for both sources. Each vertex has a position, normal, UV0, smooth normal, tangent and colour. The GPU keeps built-in index buffers as 16-bit values. It uploads 32-bit index buffers for loaded meshes and replaces them when their asset data or version changes.

Mesh preparation for the GPU calculates smooth normals when it makes the vertex buffer. The built-in shapes use the same calculation. Sphere poles and closed rings use exact shared positions. It adds face normals for each exact position with weights equal to the corner angles, then makes each sum a unit normal. Positive and negative zero give the same position. If a group has no direction, it uses the first vertex normal or the positive Y axis. The original vertex normals do not change. The two octahedral coordinates of the smooth normal share location 11 with UV0. Location 10 holds the linear RGBA vertex colour. The [glTF colour attribute](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#meshes) supplies the colour. A mesh with no colour attribute gets white. The instance flags at location 13 are four words. The first word holds the alpha mode in bits 0 and 1, the mirror flag in bit 2, the screen mapping flag in bit 3, the unlit flag in bit 4 and the normal map flag in bit 5. The second word holds the normal scale as f32 bits. The third word holds the occlusion strength as f32 bits. The fourth word holds the light count. This layout fits the 16 attributes of WebGL2, including the two skin attributes, so a new material flag goes into a free bit of the first word.

Basic reads the shared mesh data and draws the triangles with the material's base colour. It does not sample textures. Light selection and shadow depth bounds use the box of a rigid mesh. A mesh that is not ready does not draw.

For a visible skinned mesh, extraction writes the world transform of each joint times its inverse bind matrix to `FrameDesc::joint_matrices`. The instance has a `SkinDesc` with that range and a world-space box. This box is the union of its transformed joint boxes, so local light lists track the pose of the mesh. The instance transform is identity because the joint matrices already include the model placement.

Basic uses `skin_vertices` in `phi_render` to compute world positions and normals before rasterization. It blends the four joint matrices by vertex weight, then transforms normals by the inverse transpose of the blended matrix. Extraction skips a skin when its asset, a joint transform or the data for the posed box is unavailable or invalid. If a model reload changes the joint count or order, the engine skips the skin and gives one warning. The new bone bindings apply at the next scene load. The vertex helper reports a typed error for missing or mismatched attributes or an out-of-range joint index. The range accessor also reports an error for an invalid frame range. Full and Standard use the same joint matrices in the forward, shadow and Full AO prepass. A separate vertex buffer stores four joint indices (u16) and four weights (f32) at locations 14 and 15. A rigid mesh has no skin vertex buffer.

The maximum joint count for a skin on every level is 256. Full requires a dynamic storage binding in the vertex stage. A device without it uses Standard. Each visible skinned instance has one draw and one offset in a shared joint buffer. Each range starts at a 256-byte boundary. Standard uses a 16 KiB uniform block of 256 matrices, and Full uses a read-only storage array. Both bind a 16 KiB range at the offset in group 0 and reserve a full 16 KiB block after the packed data. Only the actual joint matrices and alignment padding are uploaded. GPU mesh preparation checks required skin attributes and the joint indices against each draw range. For loaded skinned meshes, GPU preparation uses the same skinning error types as Basic. On all levels, a failed skin draw gives one warning and does not stop the other draws. Transparent skins sort with the other transparent meshes by the centre of the posed world box.

The rigid and skinned shader variants use one vertex step, `mesh_world` in `shaders/mesh_vertex.wesl`. It transforms positions and normals in the forward, shadow and AO passes. The renderers use the sign of the model root world matrix to choose the front face of a skinned mesh, since its own instance transform is identity. The pipelines are created at warm-up.

The metallic and roughness values of glTF materials are linear, as are their base and emissive colours. The glTF loader keeps the alpha mode, cutoff and double-sided flag. It registers each texture image with its wrap and filter modes. The PBR material has five optional texture links: `base_color_texture`, `emissive_texture`, `metallic_roughness_texture`, `occlusion_texture` and `normal_texture`. A scene or prefab stores image paths such as `assets/surface.png` or labelled glTF textures such as `assets/crate.glb#Texture0`. A render texture name uses an object such as `{"render_texture": "portal-view"}`. The live mesh stores a typed image handle or render texture ID. The loader keeps the base, emissive, metal and rough, occlusion and normal maps from glTF with UV set 0, the occlusion strength and the normal scale. Other UV sets give a warning and the loader skips their maps. Full and Standard multiply the linear base and emissive factors by the sampled colours. The metal comes from the blue channel and the roughness from the green channel, multiplied by their factors. The occlusion is `1 + occlusion_strength * (red - 1)`. `occlusion_strength` goes from 0 to 1, and the default is 1. The occlusion multiplies only the indirect light: the hemisphere ambient, the ambient specular and the sky light. Full uses the smaller of this occlusion and the screen space AO, as [Bevy 0.18.1](https://github.com/bevyengine/bevy/blob/v0.18.1/crates/bevy_pbr/src/render/pbr_fragment.wgsl) `pbr_fragment.wgsl` does. Standard uses this occlusion only. The formulas come from the [glTF 2.0 specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#materials). Base and emissive image files use sRGB. The metal and rough map, the occlusion map and the normal map are linear data, so one packed image in two of these slots uploads one time. A render texture gives linear colour on both GPU levels. Basic ignores the maps and draws the factors. The `tests/web/fixtures/material-maps` project has a plane with both new maps, a plane with only the occlusion map and a plain plane. Its web tests compare Chrome WebGL2 and WebGPU with the desktop Standard and Full captures.

Normal maps hold linear tangent space normals with green up, as glTF says. Each map normal is `2 * texel - 1`, and `normal_scale` multiplies its x and y. The default scale is 1, a scale of 0 gives the normal of the mesh, and a negative scale turns the bumps inside out. A scale that is not finite is an error. Full and Standard build the tangent frame and apply the map as [Bevy 0.18.1](https://github.com/bevyengine/bevy/blob/v0.18.1/crates/bevy_pbr/src/render/pbr_functions.wgsl) `calculate_tbn_mikktspace` and `apply_normal_mapping` do. The bitangent is `w * cross(normal, tangent)`, and the interpolated normal and tangent are not normalized. A back face negates the mapped normal. The surface hook gets the mapped normal in `Surface.normal`, and `SurfaceInput.normal` stays the face normal. A mesh with no normal map skips this step by bit 5 of the instance flags, so its normal does not change. The shadow and AO passes use the face normal.

The tangent is at location 12 of the vertex buffer. `mesh_world` turns it with the model or skin basis, as [Bevy 0.18.1](https://github.com/bevyengine/bevy/blob/v0.18.1/crates/bevy_pbr/src/render/mesh_functions.wgsl) `mesh_tangent_local_to_world` does. It multiplies `w` by the sign of the basis determinant, so a mirrored mesh keeps its bumps. A vertex hook that bends the normal does not turn the tangent, as in Bevy. The glTF loader keeps a `TANGENT` attribute. Each other primitive with UV0 gets MikkTSpace tangents at load, so a scene can add a normal map to any model. The glTF import of Godot 4.4 does the same with `ensure_tangents`. glTF puts the UV origin at the top left, so its bitangent points to smaller v. MikkTSpace gives the other sign, so the loader negates `w`. A Blender glTF export with tangents has the same sign. The built-in shapes use this sign too. A primitive with no UV0 and no `TANGENT` keeps the fallback tangent of `Vertex3D::from_mesh`. If such a mesh gets a normal map, the render plugin gives one warning for each mesh path: `assets/models/crate.glb#Mesh0/Primitive0 has a normal map but no UV0, so it has no tangents. Add UV coordinates to the model.` The `tests/web/fixtures/meshy` project has the Meshy-sized model with a grooved normal map. Its web tests compare Chrome WebGL2 and WebGPU with the desktop Standard and Full captures.

The forward mesh pass binds scene data and skin joints at group 0, the Standard tone map at group 1, shadow data and the Full AO visibility texture at group 2, and the five material maps and their samplers at group 3, bindings 0 to 9. A missing map uses a white 1 x 1 texture, so a material with no map keeps its factors. Both GPU levels use nine sampled textures in the forward fragment shader: the shadow atlas, the two sky light cubes, the Full AO visibility or the Standard tone map table, and the five maps. A game material adds at most four textures at bindings 11 to 14. WebGL2 allows 16 sampled textures in one stage, so the `build.rs` guard allows at most 9 engine textures, and a test makes a Standard pipeline layout for a game material with four textures. Opaque mesh batches share geometry, culling and the five texture links. Each batch draws in the order in which the frame first gives a mesh of that batch, in the main view and in the shadow views. Thus, when two surfaces have the same depth, the same surface shows in each frame, and two captures of one scene are equal. A new image version or a change in render texture size replaces the cached material bind group.

Full and Standard draw opaque and mask meshes first. Mask fragments below the cutoff do not write colour or depth. Blend meshes draw back to front without writing depth. The shadow and AO passes exclude blend meshes. Basic draws blend meshes as opaque. Each level culls back faces unless the material is double-sided. A mirrored transform reverses the front face. Double-sided back faces use their reversed normals.

### Mesh visibility on Full and Standard

The renderer prepares one box per mesh from the asset bounds and world transform. A skin uses its posed world box. Each view tests these boxes against its own projection. A texture camera includes its oblique clip plane. A box that touches a plane stays visible. Missing bounds and game vertex hooks keep the mesh eligible because a hook can change its position.

The main view and shadow passes share instance data. A mesh outside the main view can still cast a shadow. Each sun cascade, point face and spot map selects its own instance ranges. The box test follows the frustum design in [Bevy Camera](https://docs.rs/bevy_camera/latest/src/bevy_camera/primitives.rs.html).

#### Model fixture and texture memory

The Meshy model test generates a 30,000-triangle GLB with 90,000 indexed vertices. It has normals, UVs, four 256 x 256 JPEG maps and no tangents. The test checks the generated tangent frame, the texture mip chains and the base and emissive maps on both GPU levels. The same GLB draws on Full, Standard and Basic. The web test build writes it to the test project and captures it in Chrome.

The optional `lukos_texture_memory` test uploads the three source maps of the Lukos Path 2 player model through `TextureStore`. Each map is 2048 x 2048. Set these variables to the base colour, packed metallic and roughness, and normal PNG files.

```sh
PHI_LUKOS_BASE_COLOUR=/path/base.png \
PHI_LUKOS_METALLIC_ROUGHNESS=/path/packed.png \
PHI_LUKOS_NORMAL=/path/normal.png \
cargo test -p phi_render_wgpu --test lukos_texture_memory -- --ignored --nocapture
```

The Intel UHD Graphics (TGL GT1) Vulkan backend reported 76,582,116 bytes (73.03 MiB) of texture allocations. The RGBA mip chains contained 67,108,860 bytes (64 MiB). All three images released their decoded CPU pixels after upload.

This measures the player model's textures, not the whole game. The Phi game project does not yet have these model files, and the metallic, roughness and normal maps remain in the Pro look cards.

## Full: HDR Scene Pipeline

Normally, colors on your monitor go from `0.0` (black) to `1.0` (full brightness). If we draw directly to the screen, a "glowing neon laser" and a "white paper sheet" both top out at `1.0` — the GPU can't tell which one should glow!

Full solves this with a 4-stage **HDR (High Dynamic Range)** pipeline in `phi_render_wgpu`, and then draws the game interface over the result:

```text
┌────────────────────────────────────────────────────────────────┐
│ Stage 1: HDR Scene Pass (Rgba16Float texture)                  │
│   Sprites & 3D meshes render with emissive colors > 1.0        │
│   (e.g., neon cyan laser = [0.2, 3.5, 4.0]).                   │
└───────────────────────────────┬────────────────────────────────┘
                                │
                                ▼
┌────────────────────────────────────────────────────────────────┐
│ Stage 2: Bloom Prefilter + Downsample Mip Chain (5 levels)     │
│   Extract pixels brighter than `bloom_threshold` (soft knee)   │
│   and smoothly blur down through half-res mip levels.          │
└───────────────────────────────┬────────────────────────────────┘
                                │
                                ▼
┌────────────────────────────────────────────────────────────────┐
│ Stage 3: Bloom Additive Upsample Chain                         │
│   Walk back up the mip chain using a 9-tap tent filter,        │
│   blending tight inner glow + wide atmospheric halo.           │
└───────────────────────────────┬────────────────────────────────┘
                                │
                                ▼
┌────────────────────────────────────────────────────────────────┐
│ Stage 4: Composite + Filmic Tonemapping + Color Grading        │
│   1. Add bloom * `bloom_intensity` to HDR scene                │
│   2. Apply `exposure`                                          │
│   3. Map HDR (>1.0) gracefully to [0..1] with the scene tone map │
│   4. Boost `saturation`, `vibrance`, and `contrast`            │
│   5. Output to swapchain surface OR headless PNG capture!      │
└───────────────────────────────┬────────────────────────────────┘
                                │
                                ▼
┌────────────────────────────────────────────────────────────────┐
│ Stage 5: Interface Pass (sRGB, after scene tone map)           │
│   Draws the graphics and text of each `UiDrawList` layer       │
│   over the picture                                             │
│   Bloom layers draw into the scene before stage 2              │
└────────────────────────────────────────────────────────────────┘
```


The Full scene writes to `Rgba16Float`, whose largest finite channel value is 65504. The shader limits each linear RGB value to that range before storage, after the direct-light formulas. The bloom prefilter shares 65000 of that range across the number of bloom mips. Each filter is a weighted average, and each upsample adds one mip to the next. The remaining headroom covers rounding in the half-float targets. Standard tone maps before its 8-bit target and does not need the Full HDR limit.

## Standard: One Forward Scene Pass

Standard draws the sky, 3D meshes and 2D sprites in one render pass. Each scene fragment applies the same scene tone map and exposure as Full (ACES by default). The color target has 8 bits per channel. The renderer uses sRGB unless the output specifies a compatible linear format. With bloom off or at zero intensity, each fragment also applies color grading and vignette, then writes directly to an 8-bit output. For other output formats, the scene pass writes to an 8-bit texture and the composite pass writes to the output.

With bloom on, the scene pass writes to a sampleable 8-bit texture before color grading. Each bloom target also uses linear 8-bit color, which WebGL2 can render without a float color buffer extension. The first bloom target is one quarter of the scene width and height (half the corresponding Full dimensions). It uses four levels instead of five, with the same soft-knee threshold and downsample and upsample filters. The threshold and knee are mapped on the CPU through the selected tone map and exposure before the filter. The composite pass adds bloom to the scene color and limits the result to the display range before color grading and vignette. It does not apply the tone map again.

| Property | Full | Standard |
| :--- | :--- | :--- |
| Scene texture | `Rgba16Float` | Compatible RGBA8 or BGRA8 output if bloom is inactive. Otherwise, an 8-bit intermediate. |
| Where tone mapping runs | After bloom | In the scene fragments |
| First bloom target | Half the scene width and height | One quarter of the scene width and height |
| Bloom levels | 5 | 4 |

The forward tonemap design comes from [Godot 4.4 Compatibility](https://github.com/godotengine/godot/blob/4.4-stable/drivers/gles3/shaders/scene.glsl) (MIT). Godot applies a separate tone map when glow is enabled. Phi keeps the tone map in the scene fragments with or without bloom. An 8-bit scene cannot keep HDR light energy or blend translucent sprites before the tone map. Thus Standard has weaker halos on very bright objects. With the composite pass, grading runs after sprites blend, not inside each fragment. This can change translucent colors when bloom is switched on, even if the scene has no bright area. Full keeps the wider HDR range and stronger bloom.

Both levels draw the interface after the scene and bloom. UI colors do not go through the scene tone map or bloom. An interface image applies the tone map only to its render texture source. A bloom layer is the exception: it draws into the scene before bloom (see [Bloom layers](#bloom-layers)).

## 3D texture cameras

Declare a render texture in `phi.toml`. Give an entity in a scene or prefab the `texture_camera3d` field.

```toml
[render_textures.portal-view]
scale = 0.5
```

```json
{
  "name": "PortalCamera",
  "transform3d": {
    "position": [0, 1.5, 4],
    "rotation": [0, 0, 0, 1],
    "scale": [1, 1, 1]
  },
  "texture_camera3d": {
    "target": "portal-view",
    "order": 0,
    "active": true,
    "layers": ["default"],
    "clear": "sky"
  }
}
```

The camera looks down its local -Z axis and has +Y up. Its position and direction come from the propagated world transform. The default perspective is 50 degrees with near and far distances of 0.1 and 200. The field of view must be above 0 and below 180 degrees. Set `fov_y_degrees`, `near` and `far` to change it. To clear to a colour instead of the sky, use `"clear": {"color": {"r": 0, "g": 0, "b": 0, "a": 1}}`. An unknown texture name gives an error with the file, entity and known names.

The main view, texture views, sun cascades and Basic get the perspective from `Camera3DDesc::projection`.

```mermaid
flowchart TD
    P[Prepare shared lights, meshes and images] --> S[Draw the shadow atlas for the main camera]
    S --> K[Update the sky light]
    K --> T[Draw active texture views in order]
    T --> A[Draw the main view AO on Full]
    A --> M[Draw the main view]
    M --> B[Bloom and post-process]
    B --> U[Draw debug lines and interface]
```

- Each view has its own camera and instance buffers. A 3D view also has joint buffers and clears the depth of the target.
- Texture views draw in ascending camera order, then entity ID order. If two cameras draw into one texture, the last one wins.
- An inactive camera does not draw. Its target keeps its last contents. A new or resized target is black until a camera draws into it.
- Texture views draw the 3D particles on their view layers (see [Particles in 3D texture views](#particles-in-3d-texture-views)).
- A 3D texture view with `clear: "sky"` draws the sky in the direction of its own camera. It has its own `SkyView` uniform, which stays while the view lives. A game sky draws with pipelines for the texture format. A view with a colour clear draws no sky.
- Texture views use one sample and no AO, bloom, tone map, FXAA, debug lines or interface. They sample the shadow atlas fitted once to the main view. A remote view can have no sun shadow outside the main view cascades.
- Full stores linear HDR colour in `Rgba16Float`. Standard stores colour in `Rgba8UnormSrgb`, which clips values above 1. Both skip exposure and grading in texture views.
- Fixed pixel sizes stay the same. Scaled textures use the current output size, rounded to the nearest pixel with a minimum of one pixel.
- The largest size of a texture depends on the GPU of the player. WebGL2 permits at least 2048 pixels on each axis, and WebGPU permits at least 8192. So a fixed size of at most 2048 by 2048 works on each device. `render.stats` gives the limit of the active GPU as `max_texture_size`.
- A fixed size above the limit stops the game at the first frame, on the desktop and in the browser: `render texture "feed" in phi.toml has size 32768 by 32768, but this GPU permits at most 8192 pixels on each axis`. A headless run and `render.capture` give the same error. Another render level cannot fix the file, so the browser page shows the error and does not try a lower level.
- A scaled size above the limit follows the window, so the game does not stop. The texture gets one smaller scale for both axes and keeps its aspect ratio, and the log gives one warning with the wanted and the used size. A new warning comes only after the texture fitted and then became too large again. Texture cameras, sprites, interface images, captures and `render.textures` use the used size.
- Basic ignores texture views and draws only the main view.

### Clip a texture view at a plane

Set the optional `clip_plane` field of a `texture_camera3d` in a scene or prefab:

```json
{
  "target": "portal-view",
  "clip_plane": {
    "point": [0, 0, 1],
    "normal": [0, 0, -1]
  }
}
```

The point and normal are in world space. The normal points into the part of the world to draw. Its length does not change the plane. The point and normal must be finite, and the normal must not be zero.

A texture camera at Z = 4 with the above plane draws the part of the world with Z at or below 1. The extract step moves the plane into camera space. The GPU projection moves the near plane to this plane. The far plane can tilt. It still meets the opposite far corner of the original view. The camera must be on the clipped side of the plane.

The sky of the view uses the projection without the clip plane, because the oblique near plane changes the depth row of the projection and would bend the sky rays. So a portal view shows the same sky as the same camera with no clip plane.

Without a clip plane, the camera keeps its usual perspective. If the moving camera is on the wrong side or the plane is outside the view depth, Phi skips that texture view. The target keeps its last picture. The main view continues to draw. Basic does not draw texture views.

Use `get(TextureCamera3D)` or `get(TextureCamera2D)` in a script to change a texture camera. The same names select the target and view layers. Main camera changes can also set layers. See [Texture cameras and view layers](SCRIPTING.md#texture-cameras-and-view-layers).

### Show a render texture on a mesh

Use a named texture in either material map. For example, these fields on a cube show the camera view in the emissive term.

```json
{
  "shape": "cube",
  "visible": true,
  "material": {
    "albedo": {"r": 0, "g": 0, "b": 0, "a": 1},
    "metallic": 0,
    "roughness": 1,
    "emissive": {"r": 1, "g": 1, "b": 1, "a": 1},
    "emissive_strength": 1,
    "emissive_texture": {"render_texture": "portal-view"},
    "texture_mapping": "screen",
    "unlit": true
  }
}
```

The default `texture_mapping` is `mesh`, which uses the first UV set of the mesh. Use `screen` to sample both maps at the fragment pixel position divided by the size of the view that draws the mesh. The texture and the view can have different sizes. Render textures use a linear filter and clamp at the edges.

With `"unlit": true`, the portal shows only the camera view, with no ambient light or sky light. See [Unlit surfaces](#unlit-surfaces).

An agent makes the same disk on a live mesh with a `material` patch in `scene.update`, such as `{"unlit": true, "texture_mapping": "screen", "base_color_texture": {"render_texture": "portal-view"}}`. The patch also changes `normal_scale`, `occlusion_strength` and the five map links, and null removes a link. See `scene_update_entity` in [MCP_SPEC.md](MCP_SPEC.md).

A texture camera cannot draw a mesh that samples its own target. The renderer skips that mesh in that view, before it binds the material. It logs the camera, texture and mesh names one time for each camera, target and mesh combination. Other views can still draw the mesh. A texture camera samples the current picture from an earlier view in the draw order, or the last picture from a later view.

## 2D texture cameras

Set `texture_camera2d` on an entity in a scene or prefab.

```json
{
  "name": "MapCamera",
  "transform2d": {
    "position": [10, 0],
    "rotation": 0,
    "scale": [1, 1],
    "z": 0
  },
  "texture_camera2d": {
    "target": "portal-view",
    "half_height": 8,
    "order": 1,
    "layers": ["default"],
    "clear": {"color": {"r": 0.02, "g": 0.03, "b": 0.05, "a": 1}}
  }
}
```

The camera draws sprites at its world position. Its half-height must be finite and above 0, and defaults to 12. The width follows the aspect ratio of its target. `clear` takes `"sky"` or `{"color": ...}`, as on a 3D camera. The default is the clear colour of the main 2D camera. A 2D camera with `"sky"` draws the sky behind its sprites (see [The 2D sky](#the-2d-sky)). The 2D and 3D texture cameras share one order. They draw before the main view.

A sprite can show the full render texture instead of an image file. These sprite fields go on an entity with a 2D transform:

```json
{
  "shape": "quad",
  "visible": true,
  "color": {"r": 1, "g": 1, "b": 1, "a": 1},
  "emissive": 1,
  "image": {"render_texture": "portal-view"},
  "filter": "smooth"
}
```

The sprite colour and emissive multiplier change the sampled linear colour. Set the filter to `smooth` or `pixelated`. A sprite region can use an image file only. Basic draws the sprite colour and emissive multiplier without the texture.

A 2D texture camera skips a sprite that shows its target. It gives the same error as a 3D camera. To prevent this error, put the sprite that shows the view on a layer that the texture camera does not draw.

## Render texture captures

Use RPC `render.textures` or MCP `render_textures` to list the declared textures and all their cameras, including inactive cameras and cameras with an invalid view. The list uses the same sizes and ordered views as the renderer. It also gives the active rendering level. Basic reports the textures but does not draw them.

A skipped view keeps its last picture. The renderer logs each cause once per camera.
A portal camera on the wrong side of its plane gives a debug message. Inactive cameras give no message.

The optional `render_texture` argument of `render.capture` selects a named texture for the PNG.
The default file name is `<texture name>.png` for a texture and `viewport.png` for the main view. The separate capture renderer draws the frame, then reads the selected target in linear RGBA. Full reads the 16-bit float channels. Standard converts its sRGB bytes to linear colour. The capture uses the scene exposure and shared tone map, then encodes sRGB bytes. It does not apply bloom, grading, vignette or the interface. This is the same colour operation as an untinted interface image of the texture. Basic cannot capture a texture. See [the MCP capture commands](MCP_SPEC.md#capture-a-render-texture).

### Browser portal test

The portal fixture in `tests/web/fixtures/portal` uses a script to move the texture camera with the main camera. Both portals turn a quarter turn around Y. The main camera looks along +X and the texture camera looks along -X. The script adds a clip plane and changes an entity's view layer. The script also makes the portal disk unlit. The five feed and frame meshes are unlit too. The scene has bright ambient light, so a lit disk misses each expected colour by more than 40. The web test builds this project and compares three Chrome WebGL2 frames with their desktop Standard captures. It checks the centre pixel and the two objects in the view.

## Particles on Full and Standard

The extract step moves the `ParticleDraws` of the last simulation step into `FrameDesc.particles`, a `ParticleFrame`, with no copy. The frame also has the view layer bit of the entity of each draw, and `soft_effects`. `soft_effects` is true when an entity uses a loaded effect with an emitter that has a `soft_distance` above 0. `soft_effect_paths` has the sorted paths of those effects, only when the frame asks for MSAA, for the Standard warning. A capture between two steps copies the particles of the last frame.

`ParticlePass` (`crates/phi_render_wgpu/src/particle_pass.rs`) draws the particles. It writes all instances of the frame into one vertex buffer that grows to the next power of two. Each emitter is one instanced draw of 6 vertices over its instance range, as in [bevy_firework 0.10.0](https://github.com/mbrea-c/bevy_firework/blob/v0.10.0/src/render.rs) (MIT or Apache 2.0). The vertex layout is the 4 `Float32x4` values of `ParticleInstance`.

The pass uses the 4 bind groups that WebGL2 allows:

| Group | Bindings |
| :--- | :--- |
| 0 | In 3D, the `Scene3DUniform` buffer of the view, for the camera and the fog. A texture view binds the buffer of that view in `Pass3D`. In 2D, the `Camera2DResources` group of the view, the same group as for sprites |
| 1 | On Standard, the tone map group, as for meshes and sprites. On Full, no group |
| 2 | The image texture and its sampler from `Texture2DBindings`. A shape binds a white 1×1 texture, so shapes and images use one pipeline |
| 3 | The draw uniform (`emissive`, the shape, the flipbook grid, the quad kind, the flat axes, and the `soft_distance` with the near and far planes) at a dynamic offset. Each draw has a slot of 256 bytes, the WebGL2 `min_uniform_buffer_offset_alignment`. Binding 1 is the depth of the opaque scene for soft edges. A draw with hard edges binds a 1×1 depth texture. On Standard, binding 2 is a nearest sampler for the depth, as in `screen.wesl` |

A later particle feature that needs more data must add bindings to group 3, not a new group.

`particle.wesl` draws each particle as a billboard, a streak or a flat quad (see [Flipbooks, streaks and flat quads](#flipbooks-streaks-and-flat-quads)). The first two rows of the view projection give the right and up axes of the camera, because the projection is symmetric. A shape uses the signed distances of `shape_sdf.wesl`, the same as sprites. The output goes through `scene_color()`, so Full keeps colours above 1 for bloom, and Standard tone maps them, as for sprites. The `add` pipelines add the colour times its alpha. The `alpha` pipelines use `ALPHA_BLENDING`, and their fragment gives the colour before the blend, so Standard tone maps it as it does for transparent meshes. Each pipeline has a four-sample MSAA variant.

The 3D draws go into `phi_forward_scene_pass` with `depth_compare: Less` and no depth write. So an opaque mesh hides the particles behind it. The camera `layer_mask` selects the draws, as for meshes. A frame with 3D particles and no mesh also draws the main 3D scene. Basic draws particles on the CPU (see [Particles on Basic](#particles-on-basic)).

### Soft edges

An emitter with a `soft_distance` above 0 fades where it meets an opaque surface. `particle_soft.wesl` changes the depth of the particle and the depth of the opaque scene behind it to view distances, and multiplies the alpha by `clamp((scene - particle) / soft_distance, 0, 1)`. A pixel with a fade of 0 is discarded. This is the proximity fade of Godot `BaseMaterial3D` with a linear ramp, from the soft particles of Lorach (NVIDIA, 2007).

| Level | Soft edges |
| :--- | :--- |
| Full | The shader reads the AO prepass depth, which has the opaque meshes only. A loaded soft effect keeps the prepass on when AO is off |
| Standard with MSAA off | `phi_depth_3d` gets `TEXTURE_BINDING`, as for screen effects that read depth. A pass cannot read its own depth target, so a frame with a visible soft draw splits the scene into three passes. The 3D pass draws the meshes and the hard particles. `phi_soft_particle_pass` has no depth target and draws the soft particles, far to near, after all transparent meshes. The fade discards the pixels behind the opaque scene. `phi_forward_2d_pass` takes the depth target again with `LoadOp::Load`, so sprites and 2D particles keep their Standard pipelines |
| Standard with MSAA | Hard edges. Standard has no frame depth with MSAA, so it logs one warning for each soft effect file: `assets/effects/smoke.vfx has soft edges, but Standard has no frame depth with MSAA. Use FXAA on Standard.` |
| Basic | Hard edges. Basic has no depth texture |

Texture views always draw hard edges, and 2D particles have no soft edges. The key of the prepass on Full and of `TEXTURE_BINDING` on Standard is `ParticleFrame.soft_effects`, a loaded soft effect, and not a visible soft draw, so the depth target is not built again when soft emitters go on or off the screen. A level with no depth draws hard edges and gives no error. The screenshot case `particles_soft_edges_near_floor` has a hard and a soft puff that go through the floor on each level. `sprites_draw_over_soft_particles` checks a sprite over the soft puff in a split Standard frame.

### 2D particles

The 2D draws use their own `add` and `alpha` pipelines with `particle_2d.wesl`. A 2D particle is a quad in the screen plane. `phi_particles` gives a `flat` 2D draw as a `billboard`, and a `velocity` 2D draw stretches along the 2D velocity. On Standard the main 2D pipelines have the depth state of sprites (`Always`, no write), because Standard draws 2D in the 3D pass. 2D particles have no fog, as sprites.

`SpriteBatch::new` makes one list of sprite runs and particle draws for each 2D view. `ParticleBatch::new_2d` keeps the 2D draws on the view layers of the camera and sorts them by `draw_order_2d`, the order of sprites: by `z`, then by entity. A particle draw goes before the first sprite with a higher key, so the particles of an entity draw over its own sprite. Each emitter is one item in the list, so a sprite cannot go between two particles of one emitter. Full draws the list in `phi_hdr_2d_pass`, and Standard draws it in `phi_forward_scene_pass`, after the 3D draws. The particles prepare before the sprites, because the sprite lists need the particle batches. The screenshot case `particles_2d_bursts_among_sprites` checks the order on Full and Standard, and that new particles of one emitter draw over old ones.

Each 2D texture view draws the 2D particles on its view layers in its own list, with the camera group of that view and the particle pipelines for the render texture format. The screenshot case `particles_in_2d_texture_view` checks this.

### Flipbooks, streaks and flat quads

`ParticleInstance.frame_u.x` gives the flipbook frame, and the draw uniform gives the columns and rows of the grid. The vertex shader maps each corner into the cell of the frame, and it finds the cell with integer division, because WGSL lets float division be 2.5 ULP off. Frames go along the rows from the top left cell. `phi_particles` gives the frame from the first frame of the particle and its age. With `fps` (more than 0, at most 1000), it adds `floor(age * fps)`. With no `fps`, it adds `floor(life fraction * frames)`, at most the last frame, so the frames play once over the life. The sum wraps at `frames`. `random_start` takes the first frame from the seed of the particle, as its last random value, so the other values of the particle do not change. Each image sample stays half a texel inside the cell of its frame, on all levels. So a `smooth` filter does not blend the next frame, and an MSAA edge pixel, whose fragment runs at its centre outside the quad, does not show the next cell. The GPU samples with the gradients of the position before the clamp, so the mip level does not change. At a lower mip level, a texel is larger than half a texel of the full image, so a small particle can still blend some of the next frame.

`ParticleDraw.quad` gives the kind of quad:

- **`velocity`.** The instance gives the world velocity times `stretch` in `axis_rotation.xyz`. The quad has its y axis along this axis, with a length of `size + |axis|`, and its width is `size`. It turns around the axis to face the camera, as Godot `PARTICLE_FLAG_ALIGN_Y_TO_VELOCITY`. The rotation of the particle does not apply. A particle at rest draws as a billboard. A stretch axis, or a streak side, with a square length of `1e-12` or less counts as zero on all levels (`MIN_SQUARED_LENGTH` in `particle_look.wesl` and `particle_axes.rs`). So a velocity that drag made very small draws a billboard and not a NaN.
- **`flat`.** The quad lies in the X and Y axes of the emitter in this frame, which the draw uniform gives as unit world vectors. It turns in that plane with the rotation of the particle. The scale of the entity changes only the size.

The screenshot cases `particles_flipbook_smoke`, `particles_velocity_streaks` and `particles_2d_flipbook_and_streaks` check a flipbook, a `pixelated` image, streaks and a flat ring on Full, Standard and Basic, in 3D and 2D. The cases `particles_large_flat_ring` and `particles_flat_quad_at_near_plane` check that a large flat ring and a flat quad that crosses the near plane cover nearly the same pixels on Basic and Full.

### Ribbons

A `ribbon` draw joins the instances of its emitter, oldest first, into one strip. `phi_particles` gives each point its width in `position_size.w`, its tangent in `axis_rotation.xyz` and its texture `u` in `frame_u.y`, from 0 at the oldest point to 1 at the newest. The tangent is the mean of the directions to the two neighbours of the point, as [THREE.MeshLine](https://github.com/spite/THREE.MeshLine/blob/master/src/THREE.MeshLine.js) (MIT). Two segments share the tangent and the width of their common point, so a corner has no gap. Phi does not scale the width at a corner, so a sharp corner is narrower. At an exact turn back, the point takes the direction to the next point, so the segment before it twists. A point where the entity stood still takes the tangent of the nearest point that has one. Rotation and flipbooks do not apply.

- **Two bindings of one buffer.** The ribbon pipelines bind the instance buffer twice, slot 1 one point after slot 0, and draw `count - 1` instances. Each instance is one segment from point `i` to point `i + 1`. This needs no storage buffer, which WebGL2 does not have. A draw with one point draws nothing.
- **The side.** `vs_ribbon` in `particle.wesl` makes the side of each point normal to its tangent and to the direction to the camera, so the strip faces each camera, also in a texture view. In 2D, the side is the tangent turned by 90 degrees. A side with a square length of `1e-12` or less uses the camera up axis, or the 2D Y axis.
- **The look.** An image maps `u` along the whole ribbon and `v` across it. A shape gives the profile across the ribbon, on the centre line of the shape. So the default `circle` gives a strip with soft edges.
- **Order.** The extract and the texture views do not sort the points of a ribbon, because the strip needs the spawn order.
- **Basic.** `ribbon_segment.rs` blends each segment as two triangles with the top-left rule of `screen_triangle.rs`, so a pixel on their shared edge blends once. The corner values blend linearly on the screen, not with the perspective blend of the GPU. A segment with a point behind the camera does not draw.

The screenshot cases `particles_ribbon` and `particles_2d_ribbon` check, on Full, Standard and Basic, that a ribbon behind a moving entity draws as one band with no gap at its corners. On Full and Standard they also check a ribbon in a 3D and in a 2D texture view.

### Particles on Basic

`crates/phi_render_cpu/src/particles.rs` draws `FrameDesc.particles` at the half size of Basic, with the same draws as Full and Standard (`ParticleFrame::draws_3d` and `draws_2d`).

- **3D.** The 3D draws on the camera layers come after the meshes and before the sprites, far to near by emitter. `particle_quad.rs` blends a billboard as a turned square in scene pixels, with the depth of its centre, because all of it has one depth. `world_quad.rs` blends a streak or a flat quad with the corner axes of `particle_axes.rs`. It uses the triangle path of the meshes in `screen_triangle.rs`, so the quad has perspective, a depth for each pixel and a clip at the near plane, as on Full and Standard. A pixel draws only in front of the depth that `Scene3d::depth_at` gives, and particles write no depth. Basic draws blend meshes as opaque, so particles behind a glass mesh do not show. A frame with 3D particles and no mesh draws the sky and the particles.
- **Blends and fog.** The `add` and `alpha` blends and the fog are the same as on Full. A billboard takes `fog_amount` of `lighting.rs` at its centre, and a streak or a flat quad takes it at each pixel.
- **Looks.** Shapes use the sprite distances of `shape_sdf.rs`, with an edge of one scene pixel. Images sample the full image region of `cpu_images.rs`. A flipbook samples the cell of the frame. Basic has no mip maps, so a small particle averages a grid of up to 4 × 4 samples over its pixel. A render texture image does not draw on Basic.
- **2D.** `draw_sprites` in `scene_2d.rs` puts each 2D draw before the first sprite with a higher `draw_order_2d` key, as on Full and Standard. 2D particles have no fog.

The screenshot cases of the ring, the wall, the glass, the fog, the view layers, the 2D sprites, the flipbook smoke, the streaks, the large flat quads, the 2D flipbook and streaks, and the ribbons have Basic references. Basic does not draw texture views, so the texture view cases have none.

### Particles in fog

The particle shader uses `fog_amount` of `view.wesl`, the same exponential fog as meshes. An `alpha` particle blends to the fog colour, as a mesh does. An `add` particle fades to 0, because the fog hides the light that it adds. The sky has no fog, so a far `alpha` particle in front of the sky shows in the fog colour. The screenshot case `particles_fade_into_fog` checks this on Full and Standard.

### Particles in 3D texture views

Each 3D texture view draws the 3D particles on the view layers of its camera, in the same far-to-near list as its transparent meshes. Texture views use their own particle pipelines for the render texture format, with one sample.

- **One uniform buffer.** The batches of the main view and of each texture view share one draw uniform buffer. Each batch starts at its own slot.
- **The sort for each view.** The extract sorts `alpha` particles for the main camera. For each texture view, `ParticlePass::prepare` copies the particles of each `alpha` draw, sorts the copy for the camera of that view, and writes the copies after the frame instances in the instance buffer.
- **The view group.** `Pass3D` makes the scene buffer of a texture view in its `prepare`, after the particle `prepare`. Then `ParticlePass::bind_texture_views` makes a view group over that buffer, and keeps it while the buffer stays the same.

The screenshot case `particles_in_3d_texture_view` checks that the sparks of the portal layer show in the texture and the sparks of the default layer do not.

### Transparent order

The main 3D view draws in this order:

1. The sky, then the opaque and masked meshes.
2. The extra passes of game materials.
3. The transparent meshes and the 3D particle draws as one list, far to near, as the [Bevy](https://github.com/bevyengine/bevy) `Transparent3d` phase.

The list uses view depth, the distance along the view axis of the camera. A transparent mesh uses the centre of its world box, and a particle draw uses the centre of its emitter, the world position of the entity. The draw that is farther goes first. When a mesh and a particle draw have the same depth, the mesh goes first. Each emitter is one item in the list, so a mesh cannot go between two particles of one emitter.

In each `alpha` 3D draw of quads, the extract sorts the particles far to near for the main camera, as Godot 4 `DRAW_ORDER_VIEW_DEPTH`. A ribbon keeps the spawn order of its points. The `add` blend gives the same image in each order, so `add` draws keep the spawn order. 2D draws also keep the spawn order, so new particles draw over old ones.

So an `alpha` emitter behind a glass mesh shows through the glass, and an emitter in front of the glass draws over it. The screenshot case `particles_alpha_behind_glass` checks this on Full and Standard.

## View layers

Declare extra layers in `phi.toml`:

```toml
[render]
view_layers = ["portal", "minimap"]
```

An entity in a scene or prefab can have one named `view_layer`. Without this field it is on `default`. A model placement gives the layer to every mesh that the engine makes from that model.

```json
{ "model": "assets/models/portal.glb", "view_layer": "portal" }
```

Set `"layers": ["default"]` on `camera2d`, `camera3d`, `texture_camera2d` or `texture_camera3d` to draw only the default layer. The value `"all"` and a missing field both draw all layers. An empty list draws no meshes or sprites. All three render levels apply the main camera masks. A texture camera on Full or Standard applies its own mask.

For example, the main camera can draw the portal layer while the texture camera draws only the default layer. A light lights the meshes on all layers, and the GPU views share one shadow atlas. A mesh that no camera draws because of its layer can still cast a shadow. A mesh in a [hidden tree](#hidden-trees) casts no shadow. See [Shadow caster layers](#shadow-caster-layers) to limit the shadows of a light to some layers. Layers do not hide the sky or the interface.

Unknown layer names give a load error with the file, field and known names. For an entity, the error also gives its name.

## Hidden trees

Set `"hidden": true` on an entity in a scene or a prefab to take it and all the entities below it out of the picture, as `visible` in Godot:

```json
{ "name": "Lamp", "hidden": true, "transform3d": { "position": [0, 2, 0] }, "children": [
  { "name": "Bulb", "transform3d": { "position": [0, 0, 0] }, "point_light": { "color": {"r": 1, "g": 0.8, "b": 0.5, "a": 1}, "intensity": 8, "radius": 4 } }
] }
```

- **Data and result**: `Hidden` is the data. Scene and prefab files, `scene.export`, `scene_list_entities` and `scene_get_tree` show it only on the entity that has it. `propagate_transforms` writes the result, `HiddenInTree`, on each entity with a transform in a hidden tree. No file, export, listing or script wire writes `HiddenInTree`. Read the result with `visible_in_tree(world, entity)`. `visible_in_tree_now(world, entity)` reads the ancestors now, for a world that changed after the last walk.
- **A child cannot show itself**: an entity with no `hidden` below a hidden parent stays out of the picture.
- **What goes**: the extract step leaves out the `Mesh3D` meshes (also the meshes of a model and of a skin), the `Sprite2D` sprites, the point lights, the spot lights and the particle and ribbon draws of a hidden tree. A hidden mesh casts no shadow, because it is not in the frame. Both extract paths read the same rule, so all levels (Full, Standard, Basic and the web) show the same result.
- **What stays**: the sun is a resource, not an entity, so `hidden` has no effect on it. A hidden texture camera still renders its view. The interface and the script debug lines do not change. The collider debug view still shows the colliders of a hidden tree, because a hidden tree still collides. This is a difference from Godot.
- **Only the picture**: physics, scripts, animation, sound and the particle simulation go on in a hidden tree.
- **Each kind of node**: on a model node, `hidden` puts `Hidden` on the root of the model, so its bones and all that hangs on them go too. Each mesh of the model keeps its own `visible`. On a prefab instance, `"hidden": true` or `false` replaces the value of the prefab root, and no value keeps the value of the prefab file. The other entities of the prefab keep their own value.
- **Agents**: `scene_update_entity` with `"hidden": true` adds `Hidden`, and `false` removes it. A `render.capture` after the change shows it, also while the game is paused, because a capture walks the tree before it extracts the frame.
- **Scripts**: `entity.visible = false` adds `Hidden`, and `true` removes it. `entity.isVisibleInTree` gives the result in the script tree (see [Hide a Tree](SCRIPTING.md#hide-a-tree)).
- **`visible`**: the `visible` field of `sprite2d` and `mesh3d` stays. It hides only that sprite or mesh, and not the entities below it.
- **Cost**: with no `Hidden` in the world and no old `HiddenInTree`, the walk does two table checks and writes no marker, and the extract step looks up the transform and the marker of each mesh, sprite, light and particle draw. When the last `Hidden` goes, the next walk removes all the old markers.

## Frame Description

The renderer does not read the ECS world. The extract step reads the world and writes one `FrameDesc` resource, and the renderer draws only that `FrameDesc`. Thus the tests, the editor and a later renderer with no GPU have one place to see what a frame shows.

```mermaid
flowchart LR
    W[ECS world] --> X[Extract step in PostUpdate]
    X --> F[FrameDesc resource]
    F --> H[Window host or capture]
    U[UiFonts resource] --> H
    H --> R[HdrPipeline]
```

- Add `RenderPlugin` after `UiPlugin` and `ScenePlugin`. The extract step then gets the draw list and world transforms of the same tick. Register any `PostUpdate` system that changes local transforms before `ScenePlugin`.
- Meshes use the full 3D world matrix. For invertible transforms, all three render levels use the inverse transpose for surface normals. This keeps the normals perpendicular to a sheared surface. Point lights use the world position. A spot light takes its aim from its rotation and parent transform, and its range from its light settings.
- Sprites use the world position, angle and scale. Sprite transforms cannot store shear. A zero scale in the 2D transform chain keeps the sprite area at zero. Sprites draw in world `z` order, then in entity ID order.
- **Contents**: the 2D camera with its clear (the sky or a colour), the 3D camera, active texture camera views and their texture size rules, the `Environment` of the scene (the sky colours, the ambient light and the fog), the `Sky` of the scene (its sky material and params), the sun, the point and spot lights, the visible meshes and their joint matrix ranges, the visible sprites, the particle draws of the last simulation step, the interface draw list with the shaped text of its text areas, the post-process settings and the game time. A world with no camera, no sun, no environment or no post-process settings gets the defaults of `phi_scene`, so the cameras and the sun are not optional. Meshes, sprites and lights with no transform, or in a [hidden tree](#hidden-trees), are not in the frame. A frame with no mesh and no 3D particles does not draw the main 3D scene. Active texture cameras can still draw the sky.
- **Differences from the HLDD sketch**: all 2D shapes are `Sprite2D` shapes today, so one `sprites` list holds them. The frame has no viewport yet. The size comes from the render targets, as before, until the display settings and the render scale need it.
- **Order**: the sprites are in draw order, from the lowest `z` to the highest. Sprites with the same `z` draw in ascending entity ID order. The meshes and the lights of each type are in the order of the world. The 3D pass uses the first 256 local lights, with point lights before spot lights (see "Light Lists" below).
- **Physics interpolation**: The hierarchy pass uses `InterpolatedPose3D` and `InterpolatedPose2D` instead of the body local pose. Its children, meshes, sprites and lights follow that render pose. Position uses a linear blend. Rotation uses a spherical blend in 3D and the shortest angle in 2D. Scale, depth and the authoritative ECS transforms do not change. The render pose can be up to one fixed step behind physics. An `InterpolatedPose3D` has an effect only on a moving 3D body, and an `InterpolatedPose2D` only on a moving 2D body. Each physics plugin supplies the pose history of its dimension. Animated model nodes use `RenderPose3D` when present and interpolation is on. A limp bone of a ragdoll, and a bone that blends back to its clip, has no `RenderPose3D`, and uses the `InterpolatedPose3D` of its part. In the first blend step, `phi_ragdoll` sets the first pose of the history of the hips to the pose that the last picture showed. It gives this pose below the parent as the next picture shows the parent. This stops a jump in the picture when the game moves the character to the hips. The same `PhysicsInterpolationEnabled` switch selects the render or simulation pose for both bones and bodies.
- **No GPU types**: `FrameDesc` holds plain values, `glam` matrices and `cosmic_text` buffers. The tests in `crates/phi_render/tests/frame_desc.rs` build small worlds and check the frame with no GPU.
- **Shared text**: the frame holds the same `Arc` of each shaped text as `UiLayout` (see `UiFrameDesc::texts`).
- **Fonts**: the fonts are not part of the frame (see `&mut UiFonts` in "Interface Text" below). The renderers take a `FrameDesc` and the `UiFonts` as two values. `with_frame` gives a renderer the `FrameDesc` resource and the fonts of the world. The window host uses it for each frame. Before the first tick the world has no `FrameDesc`, so `with_frame` gives the frame of the world as it is now. Thus the web test hook mode, which does not tick on its own, draws the loaded scene before the first step.
- `render.capture`, `phi run --screenshot` and the `capture()` test hook use `with_current_frame`. It updates world transforms before extraction, so a capture shows changes made between ticks. `with_frame` also updates transforms before the first tick.
- **World access**: in `phi_render`, outside the tests, only the extraction modules and `with_frame.rs` use `World`. The passes, `HdrPipeline`, `HeadlessRenderer` and `WindowedRenderer` do not.

## Collider Debug View

Turn on the view in the project manifest.

```toml
[physics]
debug_view = true
```

The view shows the colliders of the 3D world and of the 2D world, with the same colours. Each physics plugin reads the collider shapes and poses of its world from the current scene in `PostUpdate`, and adds them to `DebugLines::lines_3d` or `DebugLines::lines_2d`. A live capture refreshes the lines before it extracts the frame. Both paths use Rapier to draw the collider shapes without advancing the simulation.

`phi_render::debug_line_vertices` changes both kinds of line into clip space for the size of the target:

- A 3D line uses the view projection of the main 3D camera.
- A 2D line uses the main 2D camera, with `(p - position) / (half_height * aspect, half_height)`. The `z` of a 2D entity has no effect. `half_height` has the lower limit of the main 2D view, 0.5, as the sprite passes of all three levels have (`Camera2DDesc::drawn`).

Full and Standard draw both kinds over the scene after tone mapping and before the interface. The pipeline is ready at warm-up, and the depth buffer cannot hide a line. The same lines appear in headless captures. Basic draws the same clip-space lines on the output picture, after it scales up the scene and before the interface. Its tiny-skia hairlines are one pixel wide with no anti-aliasing, as the line list of the GPU. Basic cuts each 3D line at the near and the far plane, as the GPU does, so a line that goes behind the camera keeps only its front part.

Rapier gives the shapes of the lines, and Phi gives their colours. `phi_physics` selects the colour from the kind of the collider (`ColliderKind`): static, dynamic, sleeping dynamic, kinematic, character or sensor. A sensor has the sensor colour on all kinds of body. Only a dynamic body shows that it sleeps. `ColliderKind` gives the reasons and the source of the colours. The colours are constants, not a setting. Each enabled joint that physics makes adds white lines: one from the centre of each of its two bodies to the anchor, and one along a free axis in the picture (see [Joints](ARCHITECTURE.md#joints)). Each piece of cloth that runs adds a line for each edge of its grid, light yellow green in the pinned rows and dark yellow green in the free rows (see [Cloth soft bodies](ARCHITECTURE.md#cloth-soft-bodies)). The [2D physics guide](../site/guide/2d-physics.md#see-the-colliders) gives the table of the colours.

`debug_line_vertices` puts a black copy of each line one pixel down and to the right, before all the coloured lines. All edges come first, so that the edge of one collider cannot cover the line of a neighbour. The edge keeps a bright line easy to see on a light scene. On a line that goes down to the right, the edge is along the line, so the line hides most of it. The offset uses the size in pixels of the target that the lines are drawn on: the output target of Full and Standard, and the output picture of Basic.

## Renderer Crates

`phi_render` has the frame description, extraction, levels, display settings, statistics and the `FrameRenderer` trait. It builds without a GPU or window backend. `phi_render_wgpu` implements the Full and Standard levels. It contains `WindowedRenderer`, `HeadlessRenderer`, `HdrPipeline`, GPU errors and capabilities, render passes and the shader compiler. `phi_render_cpu` implements Basic with no GPU dependency.

The window host uses the frame interface to draw the frame. The trait accepts shaped UI text and fonts without any GPU types. Captures use a callback that gives RGBA pixels or an error, because a browser GPU readback can finish on a later frame. The existing screenshot entry points encode PNG. `phi_engine::render` continues to give access to both crates. `phi_engine::render_wgpu` identifies the GPU backend.

CI builds `phi_render` and `phi_render_cpu` separately and rejects GPU, glyphon and shader compiler dependencies in both. The frame interface also has no window dependency.

## Basic: Software Rendering

The Basic renderer draws 2D and 3D scenes from `FrameDesc` with no graphics device. It draws the scene at half the output width and height, rounded up. [tiny-skia](https://github.com/RazrFalcon/tiny-skia) gives the sprite coverage and interface shape paths. The scene uses linear HDR colors, the sprite halo and hot core, and the same five-level soft-knee bloom, scene tone map, color grading and vignette as the Full shader. The bloom filter uses output pixel spacing and starts with a target at half the output width and height. It shares the Full mip count and filter radius. The renderer scales the scene up with bilinear filtering before drawing the interface at the physical output size. The interface takes the shaped text from the frame and draws its glyphs with the same font system and swash. Basic blends interface shapes, images and glyphs in sRGB. The GPU blends them in linear light, which can make translucent areas and edges brighter.

On the desktop, [softbuffer](https://github.com/rust-windowing/softbuffer) presents the pixels directly to the window. Basic uses the host frame limit and window modes. When vsync is on, the host also limits redraws to the monitor refresh rate. The host uses 60 Hz when the monitor does not report a rate. This follows the [SDL timed fallback for software vsync](https://github.com/libsdl-org/SDL/blob/release-3.2.0/src/render/SDL_render.c#L4673-L4749). The Basic adapter is reported as CPU, including the F3 stats overlay.

Force Basic with `phi run <project> --render-level basic` or the `level = "basic"` setting in the project's `[render]` table. Automatic choice uses Basic when the primary GPU method and OpenGL cannot start, or a recoverable GPU failure leaves no usable GPU backend. A validation error stops the game instead of hiding a rendering bug. The headless screenshot and RPC capture also work on Basic.

The Basic browser build contains the same CPU renderer and no `wgpu`. It presents RGBA pixels with `putImageData` on the canvas 2D context. The browser uses the same game lifecycle, input and interface as the GPU builds.

The 3D pass uses the same built-in meshes and per-mesh light lists as Full and Standard. It clips triangles to the camera frustum and uses a depth buffer for opaque surfaces. Lambert lighting uses the sun, point and spot lights, and ambient light from the environment. Emissive materials light up independently of those lights. An unlit material gives its base colour plus its emissive colour, then fog. The environment supplies the sky gradient and distance fog. Basic does not use the metallic or roughness values for specular reflections. The 3D scene uses the same bloom, tonemap and interface passes as 2D.

The rasterizer starts from the Phi CPU renderer spike. Interpolation of world position and normals for each pixel lets a small point light reach the middle of a large triangle without subdividing the mesh.

## Engine Shaders

The shader sources in `crates/phi_render_wgpu/src/shaders` use WESL ([ADR 0008](adr/0008-wesl-shader-composer.md)). Cargo runs `build.rs` when the shader sources change. WESL composes each pass for the Full and Standard levels. The `full_level` flag selects the level. Naga parses and validates each result before the build can finish.

The levels share the shading and color-grading functions. WESL includes the tone map in the Standard scene shaders and in the Full post-process shader. The renderer selects the generated WGSL of the active GPU level. The WESL compiler composes engine shaders at build time. On the desktop, the `shader-composer` feature also lets the renderer compose game materials. The web dependency check refuses the composer as a runtime dependency of `phi_web`.

The workspace needs Rust 1.97.1 or newer.

```mermaid
flowchart LR
    A[Engine WESL sources] --> B[WESL in build.rs]
    B --> C[Naga validates Full and Standard]
    C --> D[WGSL in OUT_DIR]
    D --> E[wgpu shader modules]
```

## Pipeline Warm-up

`HdrPipeline` makes the pipelines of the active render level before the renderer returns from initialization. Each pass keeps only the pipeline it uses. This includes the sky, meshes, sprites, particles, bloom, post-process and interface graphics. Standard also prepares a shader for the tone-mapped camera background. These pipelines cover all scenes that use the built-in materials. A change to bloom does not need a new pipeline. The renderer warms the forward pipelines when it receives a game material. A vertex hook also needs shadow pipelines and, on Full, ambient occlusion pipelines.

The text pass also makes its first `TextRenderer` during initialization. [Glyphon 0.12](https://docs.rs/crate/glyphon/0.12.0/source/src/cache.rs) (MIT, Apache 2.0 or Zlib) stores pipelines by format, multisample state and depth state. More interface layers can allocate their own text renderers during play. Each renderer uses the same atlas and the same warmed pipeline variant.

`HeadlessRenderer::frame_stats()` and `WindowedRenderer::frame_stats()` return a `FrameStats` value with `pipelines_made_during_play`. After warm-up, the count adds observed increases in the live render pipeline count that wgpu reports, including pipelines from Glyphon. Releasing a pipeline does not reduce the total. If a creation and release cancel between samples, this count cannot record the creation. The browser WebGPU backend does not report these counters and returns zero. Glyphon keeps its one pipeline in its own cache, so allocating a text renderer does not change the count. There is no disk cache. The browser keeps its loading screen until the renderer submits its first frame. The desktop starts the renderer before the game requests its first frame. The test in `crates/phi_engine/tests/pipeline_warmup.rs` checks the count after every frame of 60 seconds of Lampwarden game time for Full and Standard.

## Frame Statistics

The window host writes a `FrameStats` resource after it submits a frame for presentation. The first submitted frame has zero fps because there is no interval yet. Later samples use the average frame interval over about half a second. When a hidden window returns, the clock starts a new history and keeps the last known fps until a new interval is available. CPU time covers app updates, frame extraction and draw work before presenting. It excludes the explicit frame-limit wait, surface image acquisition and presentation. A skipped or failed draw keeps the last sample. The level, adapter name and pipeline count come from the active renderer. The adapter name is Unavailable when the browser does not provide it. A new GPU device starts a new count.

Press F3 in the game window or browser canvas to turn the stats overlay on or off. It is off at startup. In a browser, Tab still moves focus out of the canvas. The overlay reads that same resource. It uses its own interface tree and layout without game element IDs or focus, and its layer is part of the `FrameDesc`. The renderer draws it above the game interface. The UI font and text scale are the same as the game's.

`render.stats` returns the resource as JSON and takes no parameters. The MCP tool is `render_stats`, and the CLI command is `phi rpc render-stats`. A headless RPC query can initialize the renderer and returns its actual level, adapter and pipeline count. A headless renderer that does not run its own frame loop has zero timing values.

## Light Lists

The renderer calculates squared light ranges, spot directions and cone factors once per frame. It keeps the original light indices when it skips lights with zero intensity. The sun cascades share one scan of the shadow casters. Each cascade still fits its own depth interval and snaps to its texel grid.

The 3D pass gives each mesh a short list of the point and spot lights that reach it. The shader loop of a mesh runs only for the lights in its list. Thus a scene with many lights stays fast when each light reaches only a few meshes. This design comes from the Compatibility renderer of Godot Engine 4 (MIT, see [THIRD_PARTY.md](../THIRD_PARTY.md)). It needs no compute shaders and no storage buffers, so it works on each level, also on WebGL2.

```mermaid
flowchart LR
    F[FrameDesc meshes and local lights] --> L[LightList::for_frame on the CPU]
    L --> I[Light indices in each mesh instance]
    F --> U[Light uniform with up to 256 point and spot lights]
    I --> S[Light loop in material/forward.wesl]
    U --> S
```

- **Reach**: the CPU makes a box around each mesh from the box of its built-in or loaded mesh and its transform. A light is in the list of a mesh when it is nearer to that box than its range. For a point light, the range is its radius, but at least 0.5 (`PointLightDesc::range`). For a spot light, its range is the maximum distance along the cone. The shader uses the same range. Godot tests the box of the light against the box of the object. Phi tests the sphere of the light, so fewer lights go into each list. For a spot light, Phi also tests the bounding sphere of the mesh box against the outer cone. A mesh that is fully behind the light or outside the cone cannot use a place in the bounded list. The sphere can include space outside the box, so it can retain a light that reaches that space.
- **Intensity 0**: a light with intensity 0 is in no list. Thus a game can turn a light off with intensity 0, and the light costs nothing.
- **Limits**: the 3D pass sends the first 256 local lights of the frame to the GPU (`MAX_FRAME_LIGHTS`), with point lights before spot lights. They use a separate 16 KiB uniform buffer, the guaranteed WebGL2 limit. A mesh gets the first 16 lights that reach it, in the order of the frame (`MAX_MESH_LIGHTS`). Godot also keeps the first lights of each object, 8 by default.
- **GPU data**: each mesh instance has 16 light indices of 8 bits in one `vec4<u32>`. The fourth material flag holds the light count. The fragment shader gets them as flat values (`material/forward.wesl` gives the sampling).
- **Look**: a scene with 16 point lights or fewer looks the same as with the pass that sent the first 16 lights to each mesh, because a light that does not reach a mesh gives it no light. The tests in `crates/phi_render/tests/light_list.rs` check the lists with no GPU.

### Spot lights

A `SpotLight` entity points along its negative Z axis in world space. Its `inner_angle` and `outer_angle` are cone half-angles in radians. Spot intensity has the same units and distance falloff as a point light. The light has full angular intensity inside the inner angle, fades to zero at the outer angle, and gives no light beyond its range. The cone uses Bevy 0.18.1's squared angular attenuation between both angle cosines. Phi tests the cone boundaries before division so a narrow cone still gets full intensity inside the inner angle. An equal-angle cone has a hard edge. Scene load, RPC and script updates in the engine limit the outer half-angle to 0 through pi/2 and the inner half-angle to 0 through the outer angle. The SDK throws a `RangeError` at a call that sets an angle outside these limits. Scene and RPC JSON and the script protocol require finite numbers. During frame extraction and before a script reads a native Rust component, a non-finite angle becomes zero and the engine limits both angles.

Full and Standard use the same forward light loop with its fixed bound. Basic uses the same cone with Lambert lighting. The optional `shadows` field defaults to false. See [Spot light shadows](#spot-light-shadows).

Scene files store the component as `spot_light`. Scripts and RPC can create and change it. See [Scripting](SCRIPTING.md#spot-lights) and [MCP tools](MCP_SPEC.md#available-mcp-tools-v01).

## Lit Materials

Full and Standard share the direct-light formulas in `material/hooks.wesl`: GGX distribution, height-correlated Smith visibility, Schlick Fresnel and Burley diffuse from [Bevy 0.18.1](https://github.com/bevyengine/bevy/blob/v0.18.1/crates/bevy_pbr/src/render/pbr_lighting.wgsl). The shader clamps perceptual roughness to 0.089 before it squares it for these formulas. The ambient light and the fixed light-list loop do not change. The direct light keeps the existing energy model; procedural image-based light uses Bevy's analytic F_AB and multiscatter compensation. Basic keeps Lambert lighting, including diffuse light on metals.

### Material templates

Cargo composes `material/forward.wesl` and `material/depth.wesl` for Full and Standard with WESL. Each has a variant for skinned meshes. Full also has a depth and normal variant for the AO prepass.

- `material/hooks.wesl` defines the vertex, surface and light types and their default functions. `material/builtin_hooks.wesl` calls the defaults.
- The forward, shadow and AO passes call the same vertex hook after skinning. `Vertex` gives the world position, normal, smooth normal, UV, colour and clip position. The shared vertex function decodes the smooth normal and transforms both normals with the same world or blended joint matrix. The vertex colour and UV come from the mesh. The default surface does not apply the vertex colour to the material, so the built-in look stays the same.
- The forward pass applies the maps and gives the surface hook the material values, world data, mesh UV, vertex colour and screen coordinates. The screen coordinates are pixel coordinates divided by the view size. Time is game time in seconds. The default surface hook returns the material values without changes.
- Each light that reaches the surface has one call to the light hook. Its input has the light colour times intensity, distance and cone falloff, shadow visibility and the normal-light dot product. The default hook calculates the diffuse and specular terms with these factors. The forward pass adds both terms, then adds indirect light, emissive light and fog as before.
- The shadow and AO passes do not call the surface hook. The AO pass still tests the base colour map and alpha cutoff.

The built-in material uses these templates on both GPU levels. Basic keeps its existing CPU material.

### Unlit surfaces

A mesh material with `"unlit": true` shows only its own colours. The default is `false`, and export leaves the field out when it is `false`. The design and the flag come from [Bevy 0.18.1](https://github.com/bevyengine/bevy/blob/v0.18.1/crates/bevy_pbr/src/pbr_material.rs) `StandardMaterial::unlit`.

- **Full and Standard.** The vertex and surface hooks run. After the alpha step, the forward pass gives the albedo of the surface plus its emissive colour, then applies fog. It samples no shadow, uses no sun, local, ambient or sky light, and calls no light hook. The flag is bit 4 of the instance flags, so an unlit mesh needs no new pipeline.
- **Shadows.** An unlit mesh still casts a shadow, unless it has `not_shadow_caster`.
- **Basic.** The CPU material gives the base colour plus the emissive colour, then applies fog.
- **glTF.** A material with the `KHR_materials_unlit` extension loads as unlit, and the loader gives no warning for the extension.

### Game surface shaders on the desktop

A game can put a material in `assets/materials/green.mat`:

```json
{
  "kind": "mesh",
  "shader": "assets/shaders/green.wesl"
}
```

The `.mat` file names a WESL file in the assets folder. The file has no part label. The mesh in a scene or prefab can set `material.file` to `"assets/materials/green.mat"`. It keeps its material factors and maps. A mesh with no file uses the project default. If the project has no default, it uses the built-in material.

Set one mesh material for the project in `phi.toml`.

```toml
[render]
default_material = "assets/materials/green.mat"
```

The file must have `"kind": "mesh"`. Built-in shapes and glTF primitives inherit the shader and keep their colour, maps and other factors.
Set `"file": "standard"` in the mesh material to keep the built-in shader. An explicit material path takes priority over the default.
A mesh can set `params` on the inherited material. A blended mesh cannot inherit a material with extra passes.

The game file can import the surface types and supply a function:

```wgsl
import phi::material::hooks::{Surface, SurfaceInput};

fn surface(input: SurfaceInput) -> Surface {
    var s = input.surface;
    s.albedo = vec4<f32>(0.1, 0.6, 0.3, 1.0);
    return s;
}
```

The surface function runs after the built-in material applies its texture maps. A file with no surface function uses the default.

On desktop Full and Standard, the composer uses the same forward template. It makes WGSL for rigid and skinned meshes and checks it with Naga. The renderer prepares all draw variants for the active level when the material asset reaches the renderer.

A missing or invalid material file or shader uses the built-in material when it has no last good version (see [Hot reload of materials](#hot-reload-of-materials)). On desktop, a pipeline creation error also uses the built-in material. `MaterialStates` gives the ready or failed state on desktop Full and Standard. The log names the file that failed. Shader errors give the original line or function when available. On Basic, the material uses its built-in values and the renderer logs one line for the file. The web build checks game shaders before it writes the output folder.

### Hot reload of materials

When a new asset version arrives, the renderer prepares its pipelines again. A save of a shader reloads each material that uses it. If the new shader or the new params have an error, or if the saved material file does not load, a mesh material, a screen effect and a sky keep their last good version. The log gives the error once, and `MaterialStates` holds it until a good save.

The last good version has these limits:

- The renderer keeps the last good version of a sky only while the scene uses the sky. After a change to a scene without it, a file that is still broken draws the gradient.
- The renderer keeps the last good version of a screen effect only if the scene uses the effect at the time of the broken save. Else the effect does not draw until a good save.
- A mesh can set its own value for a param. If a save renames or removes that param, the mesh draws with the built-in material, and the log gives the error.
- On Full, a screen material that changes its `stage` and has an error in the same save loses its last good version, because the two stages have different colour formats.

### Web game shaders

The CLI uses the desktop composer and Naga validator for every material in `assets/`, including materials outside the first scene.
A shader error stops the build. The message names the original file.
The build writes `game/composed/<shader path>.<use>.<level>.wgsl` for Full and Standard and lists these files in `files.json`.
For example, `assets/paint.wesl` can supply a forward shader, a pass and their skinned variants.
A mesh with a vertex hook also gets shadow variants and, on Full, ambient occlusion variants.
A sky shader gets one `sky` variant for each level.

The browser requests WGSL and a name index for its active level when it loads a material.
The index maps compiled names to game names and records vertex hooks, including hooks that run only in depth passes.
Naga validates the WGSL and reads the parameter offsets, texture bindings and frame inputs in the browser.
Basic uses the built-in values and requests no shader files.
The web dependency check excludes WESL from the browser engine.
A browser device can still reject a validated pipeline. This can stop the frame because the browser reports GPU errors asynchronously.

Standard aligns the uniform type to 16 bytes without moving the parameters.
WebGL2 reads scene depth with an unfiltered float binding and a nearest sampler. Its GLSL backend cannot load a depth sampler directly.

### Material parameters

The `.mat` file can set default parameter values in `params`. For example, a game shader can declare a colour and a texture.

```wgsl
struct Params { paint_tint: vec4<f32> }
@group(3) @binding(10) var<uniform> params: Params;
@group(3) @binding(11) var paint_map: texture_2d<f32>;
@group(3) @binding(15) var paint_sampler: sampler;
```

Use the camelCase names of these parameters in the material file.

```json
{
  "kind": "mesh",
  "shader": "assets/shaders/paint.wesl",
  "params": {
    "paintTint": [0.25, 0.6, 0.35, 1.0],
    "paintMap": "assets/images/paint.png"
  }
}
```

The uniform at binding 10 is optional. Use `f32`, `i32`, `u32`, `vec2<f32>`, `vec3<f32>` or `vec4<f32>` members. JSON vectors and colours are arrays. The four texture slots are bindings 11 to 14. Give each texture an image path or an object such as `{"render_texture": "monitor"}`. Use binding 15 for the linear repeat sampler.

A missing value uses zero. A missing texture value samples transparent black. A wrong name or type gives an error with the material file and parameter name.

A scene or prefab mesh can set `material.params` to override the defaults of its `material.file`. Each override applies to that mesh. The renderer shares the default uniform buffer across meshes and gives an override its own buffer and draw batch. A texture camera skips a mesh that samples the camera's own target through a parameter. A texture slot unused by the mesh shader binds the black fallback. On Basic, meshes use the built-in material values.

### Game light hooks on the desktop

A game material can supply `light` with or without `surface`. The engine calls `light` for the sun and each selected point and spot light in range. A sample outside a spot cone has zero attenuation. A file with no `light` function uses the default light calculation.

```wgsl
import phi::material::hooks::{LightInput, LightOutput};

fn light(input: LightInput) -> LightOutput {
    let radiance = input.light_color * input.attenuation * input.shadow;
    let diffuse = input.albedo * radiance * input.n_dot_l;
    return LightOutput(diffuse, vec3<f32>(0.0));
}
```

`light_color` includes the light intensity. `attenuation` includes distance and cone falloff and is one for the sun. `shadow` goes from zero in full shadow to one in full light. `is_sun` identifies the sun. The forward pass adds the diffuse and specular outputs, then applies the other lighting and fog.

### Extra mesh passes

A mesh material can draw the same geometry again. For example, a game can expand a hull along its smooth normals.

```json
{
  "kind": "mesh",
  "shader": "assets/shaders/stone.wesl",
  "passes": [
    { "shader": "assets/shaders/hull.wesl", "cull": "front", "params": { "width": 2 } }
  ]
}
```

Use `back` (default), `front` or `none` to select the faces to discard. Each pass makes its own choice, even for a double-sided mesh.
A mirrored mesh keeps the same visible faces. A pass uses the forward hooks and the same instance and skin pose as the first draw.
It must apply any vertex motion it needs.

Full and Standard draw these passes after opaque and masked meshes and before transparent meshes, including in texture views.
Each mesh uses the order in the file. The depth test accepts closer fragments and writes their depth.
Extra passes do not cast shadows or write the AO prepass. A mesh with `alpha_mode` set to `blend` cannot use extra passes.
Basic skips them.

A name in `params` gives one value to all shaders that declare the name. Set it once, on the material or in a pass.
The shaders must agree on its type. A mesh override changes that value for all the passes of the mesh.

### Game vertex hooks on the desktop

A game material can supply `vertex` independently of `surface` and `light`. Phi calls it after it applies the mesh transform or skin pose. It runs in the forward and shadow passes on Full and Standard. On Full it also runs in the ambient occlusion prepass. A mesh can use the hook to cast a shadow on a layer that the active camera does not draw.

```wgsl
import phi::material::hooks::Vertex;
import phi::view::clip;

fn vertex(input: Vertex) -> Vertex {
    var out = input;
    out.position += vec3<f32>(0.25, 0.0, 0.0);
    out.clip = clip(out.position);
    return out;
}
```

Call `clip(world_position)` to project a changed world position into the current view. In a shadow draw the current view is one tile of the shadow atlas. Call `pixel_offset(clip_position, direction, pixels)` to move the projected position in pixels. Positive X moves right and positive Y moves down. For a distance in pixels, use a unit direction. The helper keeps the clip depth and W value.

The vertex hook can read the same material parameters as the surface and light hooks. A vertex texture read uses an explicit mip level. Phi prepares all affected pipelines when it loads the material. On desktop, if a variant fails, all passes for the material use the built-in hooks. Shadow and AO draws use the game vertex hook and the built-in depth rules.

A render texture sampled by the vertex hook uses the picture at the start of the frame. A surface or light hook in the same draw also uses the copy if it shares that texture binding. A draw that uses the binding only in a surface or light hook follows the usual texture view order.

### Screen materials

Set `screen_effects` in the `[render]` section of `phi.toml`. The value is a list of material paths.
A scene can replace the list with `environment.screen_effects`. An empty list disables all effects for that scene.

```json
{
  "kind": "screen",
  "stage": "after-tonemap",
  "shader": "assets/shaders/invert.wesl"
}
```

```wgsl
import phi::screen::ScreenInput;

fn screen(s: ScreenInput) -> vec4<f32> {
    return vec4<f32>(vec3<f32>(1.0) - s.color.rgb, s.color.a);
}
```

On Full, `before-tonemap` (the default) runs on linear colour after the scene and before bloom.
The `after-tonemap` stage runs after the composite and before FXAA.
Standard runs both stages in that order on the 8-bit scene colour. Basic skips both stages.
Each stage keeps the list order. On desktop, a failed effect with no last good version leaves the previous colour in place.

The input gives the current colour, UV, pixel centre, frame size in pixels and time in seconds.
Import `color_at(pixel)`, `depth_at(pixel)` or `normal_at(pixel)` from `phi::screen` to read another pixel.
Check `has_depth()` and `has_normals()` before you use view depth in metres or world normals.
Full supplies both on request, even with ambient occlusion off.
Standard supplies depth only with MSAA off. Use FXAA when you need depth on Standard.
Screen parameters use group 3.

### Sky materials

A sky is a material file with `"kind": "sky"`. A scene names it in `environment.sky`. See [ADR 0020](adr/0020-skies-are-game-materials-with-a-sky-hook.md). `examples/material_gallery` shows a game sky with its sky light, an unlit portal disk, the material maps, a generated Meshy-style model and a 2D sky that moves slower than the sprites. Its Chrome test compares the 3D scene with the desktop captures on WebGL2 and WebGPU. The website guide [Add skies and materials](https://alexanderwanyoike.github.io/phi-engine/guide/skies-and-materials) teaches its files.

```json
{
  "kind": "sky",
  "shader": "assets/shaders/space.wesl",
  "params": { "starDensity": 1.0, "planetDirection": [0.55, 0.3, -1.0] }
}
```

- A sky material cannot set `stage` (only a screen material can) or `passes` (only a mesh material can). The loader gives the error with the file, for example `assets/materials/space-sky.mat: the file is not a valid Material: only a screen material can set stage`.
- `environment.sky` is `"gradient"` or `{ "material": "<path>", "params": { ... } }`. The scene params use the value forms of mesh material params: numbers, vectors, colours and texture links. With no `sky` field, the scene has the gradient.
- The scene load waits for the sky material and the images of its params, as it waits for mesh materials.
- A mesh material as the sky gives `ExpectedSky` with the path and the kind of the file: `environment.sky: assets/materials/stone.mat is a mesh material. The sky needs a material with "kind": "sky".` A sky material on a mesh gives `ExpectedMesh` with the field: `entities[4].mesh3d.material.file: assets/materials/space-sky.mat is a sky material. A mesh needs a material with "kind": "mesh".` A material that failed to load gives no kind error. The frame draws the gradient when the sky has no last good version.
- Export writes `environment.sky` from the `Sky` resource, and leaves it out for the gradient. The field has a default, so it needs no new scene version.
- The extract step copies the `Sky` resource into `FrameDesc.sky`. Full and Standard draw the sky shader on the desktop and in the browser (see [Sky shaders](#sky-shaders)). The sky light cubes show the game sky too (see [Sky light from the game sky](#sky-light-from-the-game-sky)). Basic draws the gradient of the `Environment` colours.

```json
"environment": {
  "sky": { "material": "assets/materials/space-sky.mat", "params": { "starDensity": 1.2 } },
  "fog_density": 0.01
}
```

### The sky hook

`shaders/sky.wesl` is the module `phi::sky`. It gives `SkyInput`, the gradient hook `default_sky` and `panorama_uv`. The fields of `SkyInput` follow the sky shaders of Godot 4.

| Field | What it holds |
| :--- | :--- |
| `ray` | The unit world direction from the camera. `(0, 0, -1)` in 2D |
| `screen` | 0 to 1 from the top left of the view, or the position on a face of the sky light cube |
| `camera_position` | The world position of the camera. In 2D, the camera x and y with z = 0 |
| `world_xy` | 2D only: the world x and y of the pixel. 0 in 3D and in the light pass |
| `time` | The game time in seconds. 0 in the light pass |
| `sun_direction` | The unit direction to the sun |
| `sun_color` | The linear sun colour times the sun intensity |
| `zenith`, `horizon`, `horizon_glow` | The sky colours of the `Environment` |
| `light_pass` | True when the sky draws into the sky light cube |

`default_sky` mixes by `ray.y` in the light pass and by `screen.y` in a view. Each branch does the same float operations on the same inputs as the sky shaders before the hook, so the pixels do not change. `panorama_uv(ray)` gives the panorama coordinates of the `PanoramaSkyMaterial` of Godot: `u` turns from -Z to +X and goes from 0 to 1, and `v` goes from 0 straight up to 1 straight down.

The template `shaders/material/sky.wesl` calls `hook_sky` of the built-in shim `material/sky_hook.wesl`, which calls `default_sky`. `build.rs` compiles it into `sky-full.wgsl` and `sky-standard.wgsl`.

- `vs_sky` draws one full-screen triangle at depth 0.9999.
- `fs_sky` makes the `SkyInput` of a view and returns `scene_color(color, 1.0, position)`, so Full keeps HDR for the bloom and Standard tone maps.
- `fs_sky_light` makes the `SkyInput` of a cube face and returns `max(color, 0) / scale`.

The main 3D view, the main 2D view, each texture view with `clear: "sky"` and each cube face have their own `SkyView` uniform of 240 bytes at `@group(0) @binding(0)`: the inverse of the projection times the view rotation, the camera position, the face direction, right and down vectors, the three sky colours, the direction to the sun, the sun colour times its intensity, the 2D plane, and the time, the light scale and the 2D flag. The ray of a 3D view is `normalize(p.xyz / p.w)` with `p = inverse_view_projection * vec4(ndc, 0.5, 1)`. With a `sky_turn`, the ray, the camera position and the sun of a 3D view and of a cube face are in the space of the sky (see [The turn of the sky](#the-turn-of-the-sky)). The view matrix has only the rotation, so a move of the camera does not change the ray, and the centre ray is the camera forward. The ray of a cube face is `normalize(face_direction + face_right * x + face_down * y)`, as the filters of the sky light cube use. In 2D, the ray is `(0, 0, -1)`, the camera position is `(x, y, 0)` and `world_xy = plane.xy + ndc * plane.zw`. The plane holds the camera x and y, and half the width and half the height of the view in world units. The main 2D view uses the half height that its sprites draw, at least 0.5 (`Camera2DDesc::drawn`). A 2D texture view uses its own half height, with no such limit.

| View | Uniform | Pass and depth |
| :--- | :--- | :--- |
| Main 3D | one `SkyView` in `SkyPass` | the 3D scene pass, `LessEqual`, no depth write |
| 3D texture view with `clear: "sky"` | one `SkyView` in `SkyPass` for each view entity, kept while the view lives. The ray uses the projection without the clip plane | the texture pipelines, one sample |
| Main 2D with `clear: "sky"` and no 3D scene | one `SkyView` in `SkyPass` | Full: the 2D pass, before the sprites, no depth. Standard: the 3D scene pass in place of the 2D background |
| 2D texture view with `clear: "sky"` | one `SkyView` in `SkyPass` for each view entity, kept while the view lives | the texture pipelines, one sample, no depth, before the sprites |
| Each face of the sky light cube | six `SkyView` buffers in `SkyLight` | `fs_sky_light`, no depth |

| Group | A view | A cube face |
| :--- | :--- | :--- |
| 0 | The `SkyView` of the view | The `SkyView` of the face |
| 1 | Standard: the tone map group. Full: none | None |

`SkyLight` writes its six face views only when its key changes and the sky light intensity is above 0 (see [Sky light from the game sky](#sky-light-from-the-game-sky)). A test compiles the old sky shaders, kept as test fixtures in `shaders/test_fixtures` and not in the engine builds, and draws them and the gradient hook into two targets on Full and Standard, and compares the bytes for the view and for each cube face.

### Sky shaders

A sky shader is a WESL file with one function, `fn sky(input: SkyInput) -> vec3<f32>`. It gives the linear colour of the sky in the direction `input.ray`. Full and Standard draw it in the main 3D view, in a main 2D view with `clear: "sky"` and in each texture view with `clear: "sky"`, on the desktop and in the browser. A desktop build with no shader composer draws the gradient and gives no error.

```wgsl
import phi::sky::SkyInput;

struct Params { tint: vec4<f32> }
@group(3) @binding(10) var<uniform> params: Params;

fn sky(input: SkyInput) -> vec3<f32> {
    return params.tint.rgb * max(input.ray.y, 0.0);
}
```

- The composer uses the template `shaders/material/sky.wesl` with `ShaderUse::Sky`. The shim `material/sky_hook` links `hook_sky` to the `sky` function of the game.
- The composer refuses a sky shader with no `fn sky`: `assets/shaders/space.wesl: a sky shader needs fn sky(input: SkyInput) -> vec3<f32>`. It refuses a sky shader with `vertex`, `surface` or `light`: `assets/shaders/space.wesl: a sky shader has only fn sky`.
- The params use group 3 at the bindings of mesh material params (`material_bind_group_layout`): the uniform at 10, the images at 11 to 14 and the sampler at 15. The scene params of `FrameDesc.sky.params` go over the params of the file. Param images upload as sRGB.

| Group | A game sky in the main 3D view |
| :--- | :--- |
| 0 | The `SkyView` of the view |
| 1 | Standard: the tone map group. Full: none |
| 2 | None |
| 3 | The params of the sky, when the shader has params |

`SkyMaterialPipelines` in `sky_pass/sky_material.rs` keeps the pipeline of the sky material of the frame. It makes the pipeline again when the handle or the version of the material changes, and packs the params again when the scene params or the render textures change.

**Errors.** A sky that is loading draws the gradient, and so does a sky that failed with no last good version (see [Hot reload of materials](#hot-reload-of-materials)). The renderer logs the error once, and `MaterialStates` holds it under the path of the material. A script that sets the same wrong param in each frame also gives one line. A new line comes only when the error changes:

- A WGSL error gives the file, line and message of the composer diagnostics, for example `assets/shaders/space.wesl: in fn sky (line 4): ...`.
- A param name that no shader of the material has gives the material file and the known names: `assets/materials/space-sky.mat: no shader of this material has a parameter "starDensty". Its parameters are planetDirection, starDensity`. The renderer checks the names of the file params and of the scene params.
- A param image that the renderer cannot upload, or a render texture that the frame does not have, gives the material file and the error. The frame goes on.

`engine.state` gives these errors in `sky_state` as `{ "state": "failed", "error": "..." }` when the files of the sky loaded.

**Web.** The web build composes each sky shader with the other game shaders and writes `game/composed/<shader path>.sky.<level>.wgsl` for Full and Standard (see [Web game shaders](#web-game-shaders)). A bad sky shader stops the build with the file and line. The browser reads the `sky` variant of its level, as the desktop composes it. The browser makes the sky pipeline with no validation error scope, as for mesh and screen materials, because the browser reports GPU errors asynchronously. The web build has validated the WGSL before, and the Chrome test draws a sky with an image param on WebGL2. The shaders fixture of the web tests (`tests/web/fixtures/shaders`) has a green test sky. Its screen effect keeps the right half, so a Chrome test compares the sky there with the desktop captures of Full on WebGPU and of Standard on WebGL2. The 2D sky fixture (`tests/web/fixtures/sky-2d`) has a 2D camera that clears to a blue and green sky with an edge that moves by a quarter of the camera move, and a red sprite over it. A Chrome test compares Standard on WebGL2 with the desktop capture.

**Basic.** Basic draws the gradient for a game sky, so a frame with a game sky matches `basic-sky-off`. It logs one line for the material file, for example `Basic draws the gradient for assets/materials/space-sky.mat`.

**Hot reload.** On the desktop, `ProjectWatch::check` calls `AssetServer::reload_changed` for a saved sky material, sky shader or param image. A new material version makes a new pipeline. After a broken save, the sky and its light keep the last good version (see [Hot reload of materials](#hot-reload-of-materials)), and `sky_state` gives the error until a good save. When the scene changes to another material file with an error, the gradient draws and not the sky of the old file. A scene param that a script sets to a wrong value is not a save, so it draws the gradient. A new image version uploads the image again.

### Sky light from the game sky

`SkyLight` draws the six source faces of the sky light cube with the `fs_sky_light` pipeline of the game sky and its params at group 3. The diffuse and specular filters then run as for the gradient. A sky that is loading or that failed with no last good version, and a desktop build with no shader composer, draw the gradient faces.

- In this pass `light_pass` is true and `time` is 0, so a shader can leave out small details such as stars. The sun is the sun of the frame of the redraw.
- `SkyKey` holds the three sky colours and, when the sky pipelines are ready, the material handle, its asset version, the scene params and the versions of the param images. The cubes draw again only when the key changes and `sky_light_intensity` is above 0. A change of time, sun or camera does not draw them again. A day cycle that shows the sun in its sky light must change a param when the sun moves far enough.
- The scale stays the largest colour of the zenith and horizon plus the largest colour of the glow, at least 1. Full stores `Rgba16Float` and Standard stores `Rgba8Unorm`, so a game sky brighter than the scale clips in the sky light on Standard.
- `sky_light_rotation` tilts the reflections of a game sky away from the visible sky. A game sky leaves it at 0.
- A change of `sky_turn` draws the cubes again, because the sun that the shader gets turns with the sky (see [The turn of the sky](#the-turn-of-the-sky)).

`tests/sky_light_game.rs` checks that a smooth sphere reflects a two-colour test sky and that a rough sphere gets its mean colour, on Full and Standard. A unit test counts the redraws for time, sun, params, reload, a broken save and colour changes. `tests/sky_light.rs` checks the gradient sky light.

### The sky light file

A game with a photo sky gives a prefiltered sky light that matches it. The Khronos glTF IBL Sampler writes one KTX2 file for each distribution, a Lambertian (diffuse) cube and a GGX (specular) cube with mip levels:

```bash
cli -inputPath storm.hdr -distribution Lambertian -targetFormat R16G16B16A16_SFLOAT -outCubeMap storm-diffuse.ktx2
cli -inputPath storm.hdr -distribution GGX -targetFormat R16G16B16A16_SFLOAT -outCubeMap storm-specular.ktx2
```

The scene names both files, as Bevy `EnvironmentMapLight` does:

```json
"environment": {
  "sky_light_file": {
    "diffuse": "assets/sky/storm-diffuse.ktx2",
    "specular": "assets/sky/storm-specular.ktx2"
  },
  "sky_light_intensity": 0.6
}
```

- **Files.** A `.ktx2` file is a `CubeMap` asset. `CubeMapLoader` reads it with the `ktx2` crate and accepts one cube (6 faces, 1 layer) with `R16G16B16A16_SFLOAT` texels and no supercompression. The IBL Sampler writes such files, so Phi needs no Zstandard decoder. Another format, a file that is not one cube, a cube array, a cube with no width or more mip levels than its size has gives `assets/sky/storm-diffuse.ktx2: needs a cube with R16G16B16A16_SFLOAT. Export it with -targetFormat R16G16B16A16_SFLOAT.` A supercompressed file gives `assets/sky/storm-specular.ktx2: Phi reads KTX2 files with no supercompression. The glTF IBL Sampler writes such files.` A level with the wrong byte count gives its level and size. A cube that is wider than the largest texture of the GPU does not upload. The renderer logs its file and the limit one time, and the drawn cubes light the scene.
- **Scene.** The scene load waits for both cubes, as it waits for images and materials. The `Sky` resource keeps the two cube handles in `light_file`. Export writes `sky_light_file` when the scene has one. A change of `sky` through `render.environment` or a script keeps the file.
- **GPU.** `SkyLight` uploads each file as an `Rgba16Float` cube with all its mips on Full and Standard, binds the two file cubes in place of the drawn cubes and draws nothing. The light scale is 1, and the last mip of the specular file sets the roughness mapping (`mip = roughness * last`), which is the mapping of the IBL Sampler. A new file, or a new version of a cube, uploads again, and each view makes its scene bind group again. A cube that loads or failed to load leaves the drawn cubes. WebGL2 filters half-float textures, so the browser uses the same loader and upload. Basic ignores the file.
- **Direction.** Cube maps are left-handed, so the sampler turns world Z, as Bevy `environment_map.wgsl` does. Thus the `-Z` face of a file shows the sky behind a camera that looks along world -Z, and the `+Z` face shows the sky ahead of it. The drawn cubes follow the same rule, so a file cube and a drawn cube point the same way.
- **Rotation.** `sky_light_rotation` tilts the file cubes about X as it tilts the drawn cubes. `sky_turn` turns them about Y with the drawn sky (see [The turn of the sky](#the-turn-of-the-sky)).

`crates/phi_scene/tests/cube_map_files.rs` loads small generated cubes and checks each error. The `sky_light::file_cubes_tests` unit test checks the device limit. `crates/phi_scene/tests/sky_light_files.rs` checks the scene wait, export and a sky change. `crates/phi_render_wgpu/tests/sky_light_file.rs` lights a sphere with a two-colour file and checks the face directions on Full and Standard. The `tests/web/fixtures/sky-light-file` project lights a rough sphere and a metal sphere with a file of six face colours, and its web test compares Chrome WebGL2 with the desktop Standard capture.

### The turn of the sky

`sky_turn` in `environment` turns the whole sky about world Y, in radians: the drawn sky, the drawn sky light cubes and the sky light file. A positive turn is counter-clockwise seen from above, as `Quat::from_rotation_y`. So a turn of `π/2` moves the sky at world +Z to world +X. Godot `Environment.sky_rotation` and the HDRI Sky `rotation` of Unity HDRP also turn the sky and its light together. Bevy has one rotation on `EnvironmentMapLight` and another on `Skybox`. Phi has one turn, so a turned light never shows the old sky behind it.

A photo sky is a sky material that reads its image with `panorama_uv(input.ray)`, with a sky light file from the same photo. Give the turn that moves the sun of the photo to the direction of the scene sun:

```json
"environment": {
  "sky": { "material": "assets/materials/storm-sky.mat" },
  "sky_light_file": {
    "diffuse": "assets/sky/storm-diffuse.ktx2",
    "specular": "assets/sky/storm-specular.ktx2"
  },
  "sky_light_intensity": 0.6,
  "sky_turn": 1.2
}
```

- **Drawn sky.** In a 3D view and in a face of the sky light cube, the ray, the camera position and the sun direction of `SkyInput` are in the space of the sky. `SkyView::view` puts the inverse turn in front of the inverse view projection. So a sky shader that draws its sun from `input.sun_direction` draws it at the scene sun with any turn. A 2D view has no turn, and its ray stays `(0, 0, -1)`.
- **Sky light.** The faces of the drawn cubes stay in the space of the sky. `sky_direction` in `ibl_sampling.wesl` takes away the tilt of `sky_light_rotation` first and then the turn, so the sky turns about its own vertical axis before the light tilts. The scene uniform gives the sine and the cosine of the turn in `sky_turn`. The diffuse light and the reflections both use it.
- **Redraws.** The gradient is the same all around Y, and a sky light file has no faces to draw, so a turn draws nothing again for them. The faces of a game sky have the sun in the space of the sky, and the engine cannot know if the shader uses it. So a change of the turn draws the faces and the two filters again, as a change of a param does. A turn that changes in each frame, for example for slow clouds, costs that redraw in each frame. A turn that changes only now and then costs one redraw. On lavapipe, a CPU renderer, a game sky at 640 x 360 with a turn in each frame goes from about 18 to 7 fps on Full and from about 69 to 18 fps on Standard. A GPU is much faster, but no GPU numbers are measured yet.
- **Basic** draws only the gradient and has no sky light, so the turn has no effect there.
- A turn that is not a finite number is an error: `environment.sky_turn: sky_turn must be a finite number of radians`. JSON has no infinity, but a number past the range of an `f32`, such as `1e39`, gives this error.

`crates/phi_scene/tests/sky_turn.rs` checks the file, export, the version and the error. `crates/phi_render_wgpu/tests/sky_light_file.rs` checks that a turned file lights and reflects on the turned side, and the order of the turn and the tilt, on Full and Standard. `tests/sky_light_game.rs` checks that a turned game sky draws its bright side where it lights a sphere, and that the drawn sun and its light stay on the scene sun. A unit test in `sky_light/cube_tests.rs` counts the redraws for a turn.

### The 2D sky

Set `"clear": "sky"` on `camera2d` or `texture_camera2d` to draw the sky of the scene behind the sprites. The main 2D sky draws only in a frame with no 3D scene, because a 3D scene draws the sky itself. With no game sky, the 2D view draws the gradient as a 3D view shows it on the screen: `default_sky` mixes by `screen.y`, so the pixels are the same.

A game sky in 2D reads `input.world_xy`, the world position of the pixel on the 2D plane, and `input.camera_position.xy`. A sky that moves slower than the sprites takes away part of the camera move. This sky moves by a quarter of the camera move:

```wgsl
import phi::sky::SkyInput;

fn sky(input: SkyInput) -> vec3<f32> {
    let camera = input.camera_position.xy;
    let far = input.world_xy - camera + camera * 0.25;
    return mix(input.horizon, input.zenith, 0.5 + 0.5 * sin(far.x));
}
```

`world_xy * 0.25` alone does not move slower. It only makes the pattern four times larger. A sky with no `world_xy` and no `camera_position` stays at the same place on the screen.

**Basic.** Basic draws the gradient behind the 2D sprites for a 2D camera with `clear: "sky"`, the same gradient as for a 3D view.

## Scene Environment

The `Environment` resource of `phi_scene` holds the sky, the ambient light and the fog of a 3D scene, as the `Environment` resource of Godot does. Each scene file has its own environment, so the 3D shaders have no colours of a game.

- **Floor grid**: the 3D shader draws each mesh with its material only. A game that wants lines on its floor puts them in its scene. Crystal Runner and the 3D template have a neon grid of thin emissive cubes (`"tag": "grid"`), so the bloom makes the lines glow. Neon Survivors and the 2D template put their grid lines in the scene as sprites. The engine has no built-in 2D grid. Full, Standard and Basic draw the sprites supplied by the game.

| Value | Default | What it does |
| :--- | :--- | :--- |
| `sky_zenith` | `(0.12, 0.17, 0.26)` | The sky colour straight up |
| `sky_horizon` | `(0.37, 0.39, 0.41)` | The sky colour at the horizon |
| `sky_horizon_glow` | black | A band of light that the sky adds at the horizon. Black adds no band. |
| `sky_ambient` | `(0.12, 0.17, 0.26)` | The ambient light from above |
| `ground_ambient` | `(0.04, 0.035, 0.03)` | The ambient light from below |
| `sky_light_intensity` | `0` | Procedural image-based light intensity; zero keeps the legacy ambient light |
| `sky_light_rotation` | `0` | Tilt of the sky light about world X, in radians |
| `sky_turn` | `0` | Turn of the sky and its light about world Y, in radians. See [The turn of the sky](#the-turn-of-the-sky). |
| `sky_light_file` | none | The diffuse and specular KTX2 cubes of the sky light, in place of the drawn cubes. See [The sky light file](#the-sky-light-file). |
| `fog_color` | the horizon colour | The colour of the fog. The alpha is the part of the colour that the fog gives to a surface at a very large distance. |
| `fog_density` | `0` | How fast the fog increases with the distance from the camera, for each world unit. `0` gives no fog. |

The colours are linear RGBA values. The defaults give a plain day sky with no glow and no fog. A world that loads no scene file, for example a world that a test makes in code, gets these defaults, not the purple sky and fog of version 1. A scene file can give only some values, and the other values get their defaults. An unknown value is an error that gives its path, for example `environment.procedural_sky`:

```json
"environment": {
  "sky_zenith": { "r": 0.012, "g": 0.016, "b": 0.026, "a": 1.0 },
  "fog_color": { "r": 0.06, "g": 0.05, "b": 0.14, "a": 0.55 },
  "fog_density": 0.016,
  "sky_light_intensity": 0.8,
  "sky_light_rotation": 0.0
}
```

- **Sky**: the gradient hook `default_sky` of `phi::sky` mixes the horizon colour and the zenith colour from the bottom of the picture to the top, and adds the horizon glow in a band at 52% of the height. See [The sky hook](#the-sky-hook).
- **Ambient light**: `material/forward.wesl` mixes the ground ambient and the sky ambient by the direction of the surface normal (a hemisphere light). Full and Standard add an ambient reflection, which is stronger at low view angles, and Basic does not.
- **Procedural sky light**: Full and Standard draw a cube of the sky colours (128 and 64 pixels per face). The sky gradient is evaluated by world direction, from the horizon to the zenith; the glow is centred at the horizon. Fragment passes create the diffuse irradiance cube and the GGX specular cube with one mip per roughness step. The shader uses Bevy's split-sum light and Karis's analytic environment BRDF; no BRDF lookup texture. Standard stores linear scaled values in an 8-bit cube, so WebGL2 needs no floating-point colour attachment. The three sky colours and the game sky invalidate the cubes. Intensity, rotation and `sky_turn` change the sample values and directions without a rebuild. Only a turn of a game sky draws its cubes again. Rotation tilts about world X because the procedural sky has no azimuthal variation about Y. The contribution is added to the existing ambient light. Basic keeps its ambient light. A scene with a `sky_light_file` uses its cubes in place of the drawn cubes (see [The sky light file](#the-sky-light-file)).
- **Fog**: `material/forward.wesl` uses the exponential distance fog of the `DistanceFog` of Bevy. The fog part is `1 - exp(-distance * fog_density)`, and the pixel moves to `fog_color` by that part times the alpha of `fog_color`. The fog does not change the sky.
- **Changes while the game runs**: `SceneCommand::SetEnvironment` with an `EnvironmentPatch` changes the values that the patch has. RPC gives it as `render.environment` (`render_set_environment` in MCP, `phi rpc fog <density>` for the fog density and `phi rpc sky` for the sky). A `sky` in the patch sets the sky material and its params, or `"gradient"` clears it. A `sky_light_file` sets the two light cubes, and `null` removes them (`phi rpc sky-light`). A `sky_turn` turns the sky (`phi rpc sky-turn <radians>`). A turn that is not finite gives `sky_turn must be a finite number of radians, such as 1.5. It got inf.` The command does not wait for files. It checks the kind of a loaded material, and it sets a material that still loads. `render.environment` waits for the files first. An unknown name is an error. A negative fog density gives no fog. A negative sky light intensity gives no sky light. `engine.state` gives the environment with `sky`, `sky_light_file` and `sky_state`. It always gives `sky_turn`, but a scene file has it only when it is not 0.

```mermaid
flowchart LR
    S[Scene file environment] --> E[Environment resource]
    R[render.environment and SetEnvironment] --> E
    E --> X[Extract step]
    X --> D[Environment in FrameDesc]
    D --> SKY[SkyPass: sky hook, sky and glow]
    D --> IBL[Procedural sky cubes]
    IBL --> PBR[material/forward.wesl: indirect light and fog]
    D --> PBR
```

### Scene File Versions

Version 1 scene files kept the sky colours in `camera3d` and the ambient light in `directional_light`, and the shaders added a fixed glow and a fixed fog to each scene. Version 2 keeps them in `environment`. Phi reads each scene through the upgrade in `scene_upgrade.rs`, also from the web start and from RPC. The upgrade moves the four colours into `environment`, and gives the glow and the fog that the shaders added before. A value that a version 1 scene did not give gets the old default. Version 3 removes the obsolete `show_grid` field from `camera2d`. Any arena grid must come from the game scene.

Version 4 puts trees of entities in scene files. An entity can hold `children`, a list of entities in the same format. The order in the file is the order of `Children`. The upgrade from version 3 removes the old `id` field. The loader gives the JSON path for an unknown field at the top level of a scene, in an entity, or in a part of an entity such as a light, a mesh, a material or a colour. This check applies to all supported scene versions.

Version 5 adds `post_process.tonemap`. The upgrade gives older scenes ACES when they do not state a tone map, so there is no change to their look.

Version 6 adds `post_process.vignette`. Older scenes without a value keep the original strength of 0.14.

Version 7 adds optional [physics data](ARCHITECTURE.md#physics-data-phi_scene) to any entity in the tree. The upgrade from version 6 changes only the version number. If an earlier file has physics data, the loader gives the path of the field, such as `entities[0].children[1].collider3d`.

```json
{
  "version": 7,
  "entities": [
    {
      "name": "ship",
      "transform2d": { "position": [0.0, 0.0], "rotation": 0.0, "scale": [1.0, 1.0], "z": 0.0 },
      "children": [
        { "name": "turret", "transform2d": { "position": [0.0, 0.5], "rotation": 0.0, "scale": [0.5, 0.5], "z": 0.1 } }
      ]
    }
  ]
}
```

`load_scene_into_world` makes each root in file order, then its children depth-first, and links each child with `set_parent`. `scene.export` writes each root in world order, with its children nested in `Children` order.

Version 8 adds prefab placements. A prefab of version 7 or later can contain physics data on any node. The same field and layer checks apply to scenes and prefabs. Earlier prefabs cannot contain physics fields. Place a prefab at a root or in `children` with its path in the project. The given values replace fields on the prefab root.

```json
{
  "version": 8,
  "entities": [
    {
      "prefab": "prefabs/door.pfb",
      "name": "Entrance",
      "transform3d": { "position": [2, 0, 0] },
      "props": { "Door": { "speed": 5 } }
    }
  ]
}
```

A placement can set `name`, `tag`, `hidden` and fields of either root transform. Use `props` to set properties of root script components or `Sprite2D`, `Mesh3D`, `PointLight`, `SpotLight`, `Body`, `Collider2D`, `Collider3D`, `CharacterBody` and `Joint`. Engine properties use the field names from the scene file. The loader reports a bad placement before it changes the active scene.

`load_scene_into_world` makes each root in file order, then its children depth-first. `scene.export` gives the expanded entity tree in `Children` order, except that bone mounts go back beside their models.

Version 9 adds two optional entity fields, `not_shadow_caster` and `not_shadow_receiver`. Each is false if it is absent. Version 10 adds the point light shadow settings. Version 11 adds spot light bias settings. Version 12 adds the procedural sky light intensity and rotation. Both default to zero in older scenes.

Version 13 adds sprite image paths and regions. Version 14 adds a labelled glTF primitive path to mesh components; built-in shapes keep their shape field. Version 15 adds material alpha mode, cutoff and double-sided fields. They default to opaque, 0.5 and false. The cutoff must be finite and at or above 0. Version 16 adds model placements in scene and prefab trees. Version 17 adds `bone_attachment` on entity nodes. Version 18 adds the two optional material texture paths. Old materials have no map. Version 19 adds 2D and 3D texture cameras, view layers, material and sprite render texture links, screen mapping and optional world clip planes. Old scenes and prefabs have no texture cameras and use mesh mapping. Version 20 adds optional mesh material file paths and `material.params` overrides. Older scenes keep the built-in material. Version 21 adds the `particles` field of an entity: the `.vfx` effect path, `playing`, `seed`, `tint`, `despawn_when_done` and a patch for each emitter by name. Older scenes and prefabs load with no change. Version 22 moves `clear_color` of `camera2d` and of each `texture_camera2d` into `clear`, as on 3D cameras. The upgrade writes `{"color": ...}` with the old colour, in scenes and in prefabs. A version 22 file with `clear_color` gives an unknown field error. Version 23 adds the `animator` field of model nodes with animation markers. Its upgrade changes only the version. A scene or prefab below version 23 with an `animator` field gives an error. Version 24 adds `motion_mode` to `character_body`. Its upgrade changes only the version. A scene or prefab below version 24 with `motion_mode` gives an error, also in the props of a prefab instance. Version 24 also adds `shadow_caster_layers` on `point_light`, `spot_light` and `directional_light`. A scene or prefab below version 24 with this field gives an error. Version 24 also adds `sky_turn` in `environment`, which is 0 when it is absent. A scene below version 24 with `sky_turn` gives an error. Version 24 also adds `shape_half_size` on `sprite2d`, which is 1 when it is absent. Its upgrade writes 0.82 into each shape sprite with no image, in scenes and in prefabs, and into each prefab instance whose `props.Sprite2D` sets `image` to null. A scene or prefab below version 24 with `shape_half_size` gives an error, also in the props of a prefab instance. Version 24 also adds the `joint` field of an entity (see [Joints](ARCHITECTURE.md#joints)). A scene or prefab below version 24 with `joint` gives an error. Version 24 also adds the `physics_rig` field of a model node (see [Physics rigs](ARCHITECTURE.md#physics-rigs)). A scene or prefab below version 24 with `physics_rig` gives an error.
Version 25 adds the `cloth` list of a `physics_rig`, and `parts` becomes optional (see [The cloth list](ARCHITECTURE.md#the-cloth-list)). Its upgrade changes only the version. A scene or prefab below version 25 with `cloth`, or with a rig that has no `parts`, gives an error.
Version 26 adds the `hidden` field of an entity and of a prefab instance (see [Hidden trees](#hidden-trees)). A model node had the field before. Its upgrade changes only the version. A scene or prefab below version 26 with `hidden` on another node gives an error. `scene.export` writes version 26. A scene with a later version gives an error.

#### Model nodes

A model path names a glTF file or one of its scenes with a label such as `#Scene0`. A scene or prefab can use a model node:

```json
{
  "model": "assets/models/crate.glb#Scene0",
  "name": "Crate",
  "transform3d": { "position": [2, 0, 0] },
  "hidden": false
}
```

A model node can give `name`, `tag`, `transform3d`, `hidden` (see [Hidden trees](#hidden-trees)) and `animator`, which holds the markers of its clips (see [ARCHITECTURE.md](ARCHITECTURE.md)). It cannot give `children`, `scripts` or `props`. Put a script on an entity above the model. The scene waits for its model assets before it replaces the active scene. The exported model node keeps the changed root values.

#### Bone attachments

An entity can follow a node of a sibling model in a scene or prefab:

```json
{
  "name": "mount",
  "bone_attachment": { "model": "body", "bone": "Tip" },
  "transform3d": {
    "position": [0.25, 0, 0],
    "rotation": [0, 0, 0, 1],
    "scale": [1, 1, 1]
  }
}
```

Give the model node the name `body`. The first node named `Tip` in the model tree is the parent of the mount. The local transform of the mount is in bone space, so it follows the position, rotation and scale of the bone. A missing transform gives the identity offset. A mount with a 2D transform, body or character body is an error. When the model despawns, its mounts and their children also despawn. The loader also reports a missing or ambiguous model name, a missing bone name and an unknown attachment field with its JSON path. The arrangement in the file can put the mount before or after the model. A live mount created by a script must also have a 3D transform to export. Export refuses a mount under a bone detached from its model, under a generated primitive, or under a later node with a duplicate bone name.

## Interface Pass

`ui_pass.rs` draws the interface draw list of the `FrameDesc` after the composite pass. The windowed and the headless renderers use the same pass, so `phi run --screenshot` and `render.capture` show the interface.

- **Draw sets**: `UiPass::render` draws a `UiDrawSet` into a target of a format. A draw set has layers in draw order, and each layer has all its graphics and a subset of its texts. `UiScenePass` gives the bloom layers to the scene site, and `HdrPipeline` gives the other layers and the overlay to the output site. `UiScenePass` prepares the bloom layers and then the emissive texts at the scene site in one set, so the emissive texts use the glyphs of the bloom layers in its atlas.
- **Draw sites**: each place in the frame where the pass draws is a draw site with its own pipelines, instance and screen buffers, and `glyphon` atlas and renderers, in the format of its target. `UiPass::new` makes the site of the output picture. A feature that draws the interface at another place adds its own site with `UiPass::add_site` at start, so its first frame has no pipeline hitch. `glyphon` takes any target format. The sites share the image bind groups of the frame and one `glyphon` cache.
- **One site, one draw**: a site draws once in each frame. Queue writes wait for the submit, so two draws of one site in one encoder would both draw the buffers of the last draw. Two draws of the same format use two sites. Only `UiPass::add_site` makes a site, and a debug build stops when a target has another format than its site. A site keeps its text preparation while its draw set does not change, so each draw of a frame keeps its own cache.
- **Load, not clear**: the pass loads the target picture and draws over it. If the draw set has no graphics and no text, the pass does not start.
- **Layers**: the pass draws the layers in the order of the draw set. Each layer draws its shapes and images in graphic order, then its text. Adjacent graphics with the same pipeline and texture use one instanced draw. A later layer covers the graphics and text of an earlier layer.
- **Bloom layers**: see [Bloom layers](#bloom-layers) below.
- **Shapes**: `shaders/ui_shapes.wesl` draws rounded rectangles, outlines, circles, diamonds, triangles, check marks and the left and right arrows of a choice with signed distance functions. The distances are in physical pixels, so each edge is soft for one pixel at each window size.
- **Images**: `ui_image.wesl` draws an image file or a named render texture in its box. Both GPU levels sample image files as sRGB and render textures as linear colour. The image shader applies the scene exposure and selected tone map to a render texture, except on the Full scene site of bloom layers (see [Bloom layers](#bloom-layers)). It then multiplies the result by the linear tint. The file image skips the tone map. Neither source uses scene grading, bloom or FXAA.
- **Bindings**: `Texture2DBindings` shares the texture binding code with sprites. The interface uses a smooth filter with edge clamping. A new image version or resized render texture replaces the binding. The image pipeline uses the screen group 0, the shared tone map group 1 and the texture group 2.
- **Buffers**: shapes and images have separate instance buffers. The pass increases their capacity to the next power of two when they are too small. `phi_ui` limits the number of elements.
- **Basic**: image files use the original image colours with the tint. A render texture image draws its tint as a rectangle without the texture.
- **Colors**: interface colors are sRGB values, as in CSS. `UiColor::to_linear` changes them to linear values, and the sRGB output changes them back. Thus `#D98A4E` in the draw list is `#D98A4E` in the picture. The GPU blends in linear values, so a color that is not opaque and the soft edges of a shape blend in linear light. CSS blends in sRGB values, so these pixels are a little different from a browser.
- **Text**: `ui_text.rs` draws text with `glyphon` 0.12 (MIT, Apache 2.0 or Zlib). Each layer has its own `glyphon` `TextRenderer`, because one renderer keeps the glyphs of only one `prepare` call. The pass does not shape text. It takes the shaped `cosmic_text::Buffer` of each text element from the frame, which shares the buffers of `UiLayout::text`, and the `FontSystem` from the `UiFonts` that the renderer gets with the frame (see "Interface Text" below).
- **Text colors**: the text color is an sRGB value, as for the shapes. `glyphon` changes it to a linear value for the sRGB output.
- **WebGL2**: the pass uses uniform buffers, sampled textures and instance vertex buffers. It uses no storage buffers. On GLES and WebGL2, `wgpu` gives the first instance of each draw through the vertex buffer offset.

### Bloom layers

A layer with `bloom: true` glows with the bloom of the scene. [ADR 0022](adr/0022-interface-bloom-layers-draw-into-the-scene-before-bloom.md) gives the reasons.

- **Where**: on Full and Standard, the interface pass draws the bloom layers into the scene picture after the scene passes and the screen effects before the tone map, and before bloom. `HdrPipeline` adds a draw site in the scene format at start (`Rgba16Float` on Full, the 8-bit scene format on Standard), so the first bloom layer gives no pipeline hitch. The shapes, images and text blend with alpha blending, as in a normal layer.
- **Order**: bloom layers draw under all layers without bloom, whatever their `order`. `LayerProps::draw_key` gives `(!bloom, order)`, and `UiDrawList::build` and the focus scope both sort the layers by it with a stable sort. Thus the top modal layer for the focus is the top modal layer in the picture. A glowing heading cannot be inside a menu panel of a layer without bloom.
- **Colours**: on Full, the layer is linear colour in the HDR scene, so the exposure, the tone map, the grade and the vignette apply to it, as to a sprite. White text is a little darker than in a normal layer. The Full scene site keeps a render texture image in linear colour, so the post pass applies the exposure and the tone map to it once. On Standard, the scene fragments already apply the tone map, so the layer draws with its own colours, as a normal layer does, and its halo is weaker than on Full. The effects after the tone map and FXAA also apply to bloom layers. With bloom off, a bloom layer still draws into the scene, so it has no halo.
- **MSAA and the direct path**: the pass draws into the resolved single-sample scene, so a bloom layer has the same pixels with and without MSAA. On the direct Standard path (no bloom and no screen effects), the scene is the output. The scene fragments apply the grade and the vignette there, and the bloom layer draws after them, so it gets no grade and no vignette, and a text edge in a bloom layer is the same as in a normal layer. With bloom on or with screen effects, the composite pass applies the grade and the vignette to the bloom layer.
- **Basic**: Basic has no bloom. It draws bloom layers as normal layers in the sorted order, so they are under the layers without bloom, as on the GPU levels. It ignores `emissive`, because its colours stop at 1.
- **Emissive text**: the `emissive` value of a `Text` multiplies its colour in a bloom layer, so a value above 1 glows and a value below 1 makes the text darker. The value is finite and 0 or more, and the default is 1. A layer without bloom ignores it.
- **The emissive steps**: glyphon gives each glyph an 8-bit colour, so it cannot write a value above 1. Thus `UiScenePass` (`ui_scene_pass.rs`) draws the bloom layers into the scene, and then does three steps for each value other than 1 in the bloom layers. It clears the emissive picture (the scene format and size) to transparent black. It draws the texts with that value into it at the scene site, so the colour of the picture is the text colour times its alpha and its coverage. This is the part that the text adds to the scene with alpha blending. Then `ui_scene.wesl` adds the colour of the picture to the scene `emissive - 1` times with `One` and `One` blending, or subtracts it `1 - emissive` times with `ReverseSubtract`. The alpha of the scene does not change. So each text pixel gets `emissive` times the part of the text, and the shapes and images under the text keep their colours.
- **The bounds of a value**: the three steps clear and draw only in the bounds of the texts with that value, with a scissor rectangle. The bounds are the boxes of the texts, each grown by one line height, because a glyph can draw outside its box, such as the hook of an italic letter. The clear is a draw, because a load operation clears the whole picture. Each value costs a clear, a text draw and an add in its bounds. A single word that is wider than its box (word wrap cannot break it) can draw past the grown bounds, and its glow stops at the bounds.
- **Emissive and the layers above**: the steps come after all bloom layers draw, as the HLDD gives. So the emissive part of a text also adds over the bloom layers above it, and a value below 1 makes the panels of those layers darker where the text is under them.
- **Start and Standard**: `HdrPipeline` makes the pipelines and the scene site at start, and the pass makes the picture when a frame first has an emissive text. On Standard, the 8-bit scene stops at 1, so a value above 1 brightens only colours below 1, and the halo is weaker than on Full.
- **Render textures**: texture views do not get interface layers, as before.

### Interface Text

- **Fonts**: `UiFonts` holds one `cosmic_text::FontSystem`. It starts with an empty font database and adds Hanken Grotesk Regular and SemiBold, which are in `crates/phi_ui/fonts`. Then it adds the font files in the `[ui]` table of `phi.toml`, such as `fonts = ["fonts/NotoSansJP-Regular.ttf"]`, in the order of `phi.toml`. It never reads the fonts of the computer, so the text is the same on each system. Each path in `[ui] fonts` must be a path in the project that ends in `.ttf` or `.otf`, in any case. `ProjectManifest` refuses an absolute path, a `.` or `..` part and another extension, because the web build writes each font to its path under `game/`.
- **Faces**: each project font file is one face. `UiFonts::faces` gives a `FontFace` for each file, in the order of `phi.toml`, with its `FontPath`, family, weight, style, stretch (the OS/2 width class), cap height and line spacing. The cap height comes from `sCapHeight` in the OS/2 table. If the value is absent or 0, it is the top of the outline of the glyph `H`. A variable font file is one face and uses its default instance. `UiFonts::check` accepts a path of `[ui] fonts`. For another path it gives an error with the paths of `phi.toml`, the nearest path, and a note that Phi reads `phi.toml` at start. The project does not start if a file has more than one face (a TTC or OTC collection), if two files have the same family, weight, style and stretch, if a file has a face of the engine font, or if a face has no cap height and no `H`. Each error gives the path of the file. Thus the attributes of a face select exactly that face.
- **Fallback**: `PhiFallback` gives the fallback order of `cosmic-text`. A letter that the selected face does not have comes from Hanken Grotesk first. Then it comes from the other faces in the order of the `cosmic-text` match key: the smallest difference of weight, stretch and style from the text, with the order of `phi.toml` for ties. The shape of the list follows the `Fallback` and `PlatformFallback` of cosmic-text 0.19 (see [THIRD_PARTY.md](../THIRD_PARTY.md)). Unlike `PlatformFallback`, it names no system family, so the order is the same on each platform. Text still draws in Hanken Grotesk.
- **Font errors**: `phi_ui` reads no files. `LoadedProject::from_sources` takes the bytes of the font files by their paths in the project, as it takes the scene text. On the desktop, `LoadedProject::load` reads the fonts of `phi.toml` from files. If a font file is missing or cannot be read, the project does not start, and the error gives the path and the cause. If a file has no font in it, the error gives its path. On the web, the loader downloads the font files of `phi.toml` with the other project files, and the web start gives their bytes to `from_sources`. A font file that the host does not give stops the game with the `missing-file` error and its path.
- **Selection**: the `font` of a `Text` is a path of `[ui] fonts`. The layout shapes the text with the family, weight, style and stretch of that face, so the face of the path draws it. The `font` of a `Choice` selects the face of its options. With no `font`, a text uses Hanken Grotesk. A path that is not in `phi.toml` is a bug, because each writer of the tree checks its paths. The layout then uses Hanken Grotesk and logs one error for each path.
- **Sizes**: a text size is a token or a letter height in UI units from 18 to 160. On the wire it is `"body"`, `"heading"`, `"title"` or a number. The tree refuses a number below 18, above 160 or not finite, with `size needs a letter height from 18 to 160 UI units, such as 24`. The upper limit keeps each glyph image smaller than the atlas. The WebGL2 limits of wgpu give textures of 2048 pixels, and at 3840x2160 with text scale 2 a letter height of 160 makes capitals 640 pixels high, so one display glyph such as `W` or `@` stays below about 1000 pixels. Many such glyphs together do not fit, so a large text uses smaller glyph images (see the atlas bullets below). There are three size tokens. `body` letters are 18 UI units high, `heading` letters are 1.35 times that, and `title` letters are 1.8 times that. The letter height is the cap height of the face of the text, so the font size is the letter height divided by that cap height, and the line height is the font size times the line spacing of the face. Thus `body` letters are 18 pixels high at 1920x1080 and 36 pixels high at 3840x2160 in each face. The text scale of the player multiplies all three sizes. In Hanken Grotesk, a letter height below 24.3 UI units (`heading`) uses Regular, and a larger one uses SemiBold, so `body` is Regular and `heading` and `title` are SemiBold. The contrast report takes a letter height from 24.3 as large text, which needs a contrast of 3:1 in place of 4.5:1. This rule is stricter than WCAG, which measures the font size and not the cap height: a cap height of 24.3 is a font size of about 35 in Hanken Grotesk, above the 24 pixels of WCAG large text. A project face has its own weight for all sizes.
- **Outlines**: the `outline` of a `Text` is a stroke of the glyph curves under its letters, with a width in UI units above 0 and up to 16 and a colour. The outline does not change the layout. `UiDrawList` gives each text area the width in physical pixels: the width times the UI scale times the text scale, so the outline grows with the letters. `GlyphOutlines` in `phi_render` makes the outline mask of each glyph with the swash stroke. It builds the scaler with the settings of cosmic-text `swash_image` (size, hinting, subpixel offset, weight of a variable font and fake italic), so the stroke follows the fill pixel for pixel. The stroke is two times the width and is centred on the curves, so `width` pixels show outside the letters and the letters cover the inner half. A width snaps to steps of 1/4 pixel. A bitmap glyph and a space have no curves to stroke, so they get no outline. A colour glyph (COLR layers, or a colour bitmap in CBDT or sbix) gets no outline, also when the font has curves for it, because the outline would show under the colours. Each glyph mask blends on its own, as in Godot, so where the outlines of two glyphs overlap, a semi-transparent outline is darker. An opaque outline has the same colour everywhere. The renderer trims the masks once a frame, so the cache holds only the glyphs of the last frame. Basic draws the outline masks of all glyphs of a text area with the outline colour, then its letters, so the outline of each line is under all letters of the area. Full and Standard give the masks to glyphon 0.12 as custom glyphs (`ui_outline_glyphs.rs`): one `CustomGlyph` for each glyph of the area, with the size and place of its mask, the outline colour, `ContentType::Mask` and a snap to whole pixels. Glyphon draws the custom glyphs of a text area before its letters in the same draw, so the result is the same as on Basic. A test checks this order, so a glyphon update that changes it fails at once. The width and height of a custom glyph are the size of its mask, because glyphon panics if the bytes of a glyph do not fill its size. Glyphon caches the image of a custom glyph by its `u16` id, so each mask has one id for the life of the glyph atlas. Each draw site (the bloom layers in the scene, and the other layers over the picture) has its own glyph atlas and its own 65536 ids. When all 65536 ids of a site are used, the pass makes a new atlas and new text renderers and gives the ids again. A layer whose outline glyphs need more ids than a new atlas has draws no text and is a text error of the renderer, and the other layers still draw. Such a layer makes the pass start a new atlas again in each frame. A mask stays ready for the rasterize callback until the next trim, because glyphon rasterizes all glyphs used since the last trim again when its atlas grows. A change of outline prepares the layer again, as a change of colour does. This follows the label outline of Godot `TextServerAdvanced` and Unreal Slate `FFontOutlineSettings`, which stroke the glyph curves under the fill (behaviour only, Phi copies no code from them).
- **Ink overflow**: the element of a text has the line boxes from the ascent, descent and line gap of its face. Glyph ink that goes past them, such as a descender below the descent, draws in full outside the element, as CSS ink overflow does in a browser. The text bounds of the GPU pass are the full target.
- **Layout**: a taffy measure function shapes each text element with `cosmic-text` and gives taffy its size. Text wraps at words in the width that the layout gives it, and a line break starts a new line.
- **Text reuse**: The GPU pass keeps the last successful text preparation for each layer. It checks the target size and text areas in draw order. If a layout replaces a shaped buffer, it compares the line positions, glyph keys, screen coordinates, colors and metadata. A match skips glyph preparation and atlas trimming. Graphics can still change. A missing font system or a text error prevents reuse.
- **Large text**: a text whose line is taller than a quarter of the largest texture of the GPU puts smaller glyph images in the atlas. The divisor is the smallest whole number that brings the line to that quarter, so a full atlas holds at least 16 squares of the tallest line. The texts of a layer with the same divisor draw into their own picture first, at the target size divided by the divisor and rounded up (`ui_reduced_picture.rs`). Then `ui_reduced_text.wesl` puts the picture on the target with a linear filter, so an edge has no steps of whole squares. The edge is softer than the edge of a text with glyph images at its size. With the WebGL2 limits of wgpu (2048 pixels), a title at the largest size at 3840x2160 and text scale 2 draws with a divisor of 3. A GPU with textures of 8192 pixels or more draws all allowed sizes up to 3840x2160 with text scale 2 with glyph images at their size. The UI scale has no upper limit, so a larger screen can also give a divisor above 1 on such a GPU. The outline of a reduced text has its masks at the same reduced size, with the outline width divided by the divisor, and draws with the letters into the picture of its divisor, so it scales up with them. The reduced texts of a layer draw after its other texts, so a reduced text covers a normal text that it overlaps, whatever their order in the layer.
- **Pictures of large text**: `UiText::prepare` draws the pictures in its own submit, before the pass of the target starts, and draws them again only when it prepares the texts again. Each picture has the format of its draw site. Its colour is already multiplied by its alpha, so it blends with premultiplied alpha and gives the result of a direct draw. This is also correct for the emissive picture of bloom layers. The part of the picture that the target shows is the target size divided by the picture size times the divisor, so the text stays in its place when the divisor does not divide the target size. The renderer makes a new picture only for a new divisor of a layer or a new target size. If no text has a divisor above 1, there is no picture and no more passes. The linear filter is not on the atlas, because `glyphon` puts no space between the glyphs there, and the filter would take pixels of the glyphs next to them.
- **Atlas errors**: `glyphon` makes the glyph atlas larger when it is full, up to the largest texture of the GPU. If the atlas cannot become larger, the text of that layer does not draw, and the other layers still draw. Outline masks share the R8 mask atlas with the letters, and each mask is larger than its letter, so outlines fill the atlas sooner. The renderer then trims the atlas and prepares the earlier layers again, so the glyphs of the failed layer do not keep the space that the next layers need, and the next layers do not write over the glyphs of the earlier layers. The renderer logs the error once and keeps it in its own `UiStatus` (`HeadlessRenderer::ui_status()`). After a frame that draws all its text, the status has no text error, and the renderer logs the next error again.
- **Other text errors**: a text area with no shaped text in the frame does not draw, and the other text areas still draw. Text in the draw list when the renderer gets no `UiFonts` does not draw. Each one is a text error in the status of the renderer.
- **One version**: `phi_ui`, `phi_render` and `glyphon` must use the same `cosmic-text` version, and `phi_render` and cosmic-text the same `swash` version. [ADR 0006](adr/0006-one-cosmic-text-version.md) gives the reason. `crates/phi_render/tests/one_font_stack_version.rs` checks that `Cargo.lock` has one version of `cosmic-text`, `swash` and `skrifa`.
- **Font license**: Hanken Grotesk uses the SIL Open Font License 1.1. `crates/phi_ui/fonts/OFL.txt` is next to the font files. A game can include the fonts, but the fonts must not be sold alone.
- **`&mut UiFonts`**: `glyphon` needs `&mut FontSystem` to prepare text, so the fonts are not part of the `FrameDesc`. Thus `HeadlessRenderer::render_to_rgba8`, `render_to_png`, `render_to_png_bytes`, `WindowedRenderer::render`, `WindowedRenderer::capture` and `HdrPipeline::render` take `Option<&mut UiFonts>` next to the `FrameDesc`.

### Screenshots at a Size

`phi run <project> --screenshot out.png --size 1920x1080` makes the picture at that size. Each side of an explicit `--size` must be at least 16 pixels. Without `--size`, the CLI uses the window size in `phi.toml`. CLI and RPC headless captures raise sides from project settings to 16 pixels if they are smaller.

### Frames from a Window

`WindowedRenderer::capture` draws a `FrameDesc` into a texture of the window size, and reads the texture back from the GPU as a PNG file, as `HeadlessRenderer::render_to_png_bytes` does. A browser screenshot of a GPU canvas is not reliable, so the `capture()` test hook of `phi_web` uses it. In a browser, the GPU copy is ready at the submit of a later frame, so the function gives the file to a callback. The readback (`readback.rs`) takes 8-bit RGBA and BGRA frames, and gives RGBA pixels.

RPC and MCP capture requests release the cached renderer when wgpu reports a lost device. Phi creates another renderer with the requested level and retries the capture once. This follows the device resource recovery order in [the Microsoft guide to device loss](https://learn.microsoft.com/en-us/windows/uwp/gaming/handling-device-lost-scenarios).

## Frame Work on the Web

The frame work is the CPU time and the GPU time of one frame. The interval between two frames is not the frame work, because the display limits it. On a 144 Hz display, each interval is a multiple of 6.94 ms. Thus a frame with 14 ms of work shows for 20.8 ms (3 refreshes).

`yarn measure:web-frame <build folder>` measures the frame work of a web build in Chrome on the GPU of the computer, with no window (`--headed` opens one). It serves the folder, starts the game with `?play`, and times the next frames (600, or the number that `--frames` gives):

- **CPU time**: the time of each `requestAnimationFrame` callback, which holds all the engine work of a frame in the page: the systems, the scripts, the interface and the commands of the render passes.
- **GPU time**: an `EXT_disjoint_timer_query_webgl2` query around the WebGL2 commands of each callback. It holds all the render passes and the copy to the canvas. It does not hold the compositor of the browser.
- **Options**: `--size 1920x863` sets the page size in CSS pixels, at a device pixel ratio of 1. `--press Enter` presses a key after the start, such as Start in the Lampwarden title menu. `--hold KeyS` holds a key during the measurement. The script waits 3 s after the start and after each key.
- **Node**: the script needs Node 22.18 or later, which runs a TypeScript file with no build.
- **Noise**: the result gives the load average of the computer. Builds on the same computer make the CPU time longer, so compare builds in turns, with the same load.

On Linux, Chrome with `--use-angle=gl --enable-gpu --ignore-gpu-blocklist` uses the hardware GPU also with no window. This is the same GPU and the same ANGLE back end that a Chrome window uses.

### Lampwarden on an Intel UHD (TGL GT1) GPU

Measured in December 2026 on an i5-11400H with its Intel UHD Graphics (TGL GT1), Chrome 158, ANGLE on OpenGL, in the first night with the HUD, `opt-level = "z"`. Each value is the median of 200 to 600 frames, at a load average of 3 to 5.

| Measurement | Result |
| :--- | :--- |
| CPU time, warden walks and the oil burns | 1.8 to 2.2 ms when each new oil value made a new layout, 1.4 to 1.7 ms after the `UiLayout` change (see `UiLayout` in [ARCHITECTURE.md](ARCHITECTURE.md)) |
| GPU time, canvas 1920 x 863 | 13.8 to 16.5 ms (a Chrome window: 17.8 ms) |
| GPU time, canvas 1280 x 800 | 10.0 to 10.9 ms |
| GPU time, canvas 1152 x 720 (a Chrome window) | 8.7 ms |

The GPU time increases with the number of pixels, by about 10 ms for each million pixels. Changes to the scene in copies of the build show the parts of the GPU time at 1920 x 863:

| Part | GPU time |
| :--- | :--- |
| All passes with no meshes and no bloom: sky, tonemap, interface and the copy to the canvas | 3.7 ms |
| Bloom | 2 to 4 ms |
| The ground alone with the PBR shader, which covers almost all of the picture | about 9 ms |
| The point light loop of the PBR shader (7 lights) | about 3.8 ms |
| The meshes in front of the ground | about 1.5 ms |
| The unlit lamps (intensity 0) in the point light loop | about 1 ms |
| The interface pass | less than the noise (0.5 ms) |

Thus the PBR shading of each pixel of the 3D pass is the largest part, and the CPU is a small part. `opt-level` changes only the CPU time: "z" 1.5 ms, "s", 2 and 3 1.2 ms (with a GPU time of 15.8 to 16.6 ms for each, which is in the noise), for a gzip size of 1497, 1627, 1918 and 1988 kB.

### The Web Game Spike

The web game spike of 2026-12-02 drew a frame in 8.94 ms on the same GPU, and Lampwarden from `dev` drew a frame in a median of 20.7 ms in a Chrome window. The two values are not of the same work. The canvas of the spike was 1280 x 800 (1.02 million pixels), and the canvas of a web build fills the window (1920 x 863, 1.66 million pixels). The spike value is a mean of the frame intervals, and the 20.7 ms is a median of 3 refreshes of the 144 Hz display. With the same measurement at 1280 x 800, the spike takes 11.6 to 12.9 ms for each frame, and Lampwarden takes 10.2 ms.

## Graphics Start

`WindowedRenderer::new` is `async`. A browser page must not block while it waits for the GPU adapter and device. The desktop window host waits for the renderer with `pollster::block_on`.

- **Levels**: Full uses the real adapter limits on Vulkan, Metal, DirectX 12 or WebGPU. Standard uses `Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits())`. These defaults ask for four color attachments. WebGL2 guarantees four. The texture sizes come from the adapter. Basic uses the CPU renderer on the desktop and draws to a 2D canvas in the browser.
- **Choice**: the renderer asks for the high-performance GPU. On desktop it first asks for Vulkan, Metal or DX12. If that attempt fails, it opens a new instance for OpenGL and tries Standard. macOS skips OpenGL. This follows the fallback design of Godot 4.4 (see [THIRD_PARTY.md](../THIRD_PARTY.md)). `choose_level` applies the available levels and the player's maximum. The web output has a WebGL2-only Standard build, a WebGPU-only Full build and a CPU-only Basic build. The loader chooses before the engine download. It skips fallback WebGPU adapters. Desktop Linux uses WebGL2 first unless the player selects Enable WebGPU or opens `?level=full`. Android uses the normal browser order. The project level from `phi.toml` caps the choice. If a GPU level cannot start, the loader tries the next level with a new canvas.
- **Loss of the GPU device**: wgpu reports a lost device through its callback. The host tries OpenGL if the primary device is lost or reports an internal or out-of-memory error while the window starts or draws. A failure to configure the window surface at start or resize also starts this recovery. The game keeps its world and starts drawing again when the new device is ready. If OpenGL also fails, or macOS has no usable primary device, the host starts Basic on the CPU. A shader validation error is not a backend failure. The window does not poll the GPU explicitly: wgpu 30 can panic if a poll detects device loss. Headless readback polls the shared wgpu instance and checks the capture device's status before it takes the pixels. This lets RPC and MCP recover when the device is lost during the wait.
- **Checks**: `WGPU_BACKEND=gl` limits the GPU backends for a test, so the primary attempt fails. On the owner's laptop, OpenGL on Intel works. OpenGL on NVIDIA still reports a lost parent device with wgpu 30. The engine does not disable validation.
- **Settings**: the `[render]` table of `phi.toml` has a `level` value of `auto`, `full`, `standard` or `basic`. The settings file of the player can replace it. `phi run --render-level standard` takes precedence over both files, also with `--screenshot` and `--mcp`. The selected level never exceeds this maximum.
- **RPC**: `render.level` gives the current level, adapter name and requested level. With a `level` argument, it requests a new maximum. The game starts the requested renderer before the next frame. A later query gives the new active level. The CLI command is `phi rpc render-level [level]`. A request for Basic starts the CPU renderer on the desktop.
- **sRGB output**: the renderer uses an sRGB surface format when the surface has one. If the surface has no sRGB format (a WebGPU canvas), the renderer adds the sRGB form of the format to `view_formats` and draws through an sRGB view. Without this view, the picture is too dark.
- **Web back ends**: Standard enables only the `wgpu` `webgl` feature. Full enables only `webgpu`. Basic uses a 2D canvas and has no `wgpu` dependency.
- **Display handle**: the window renderer gives the display handle of the window to the `wgpu` instance. EGL on Wayland needs it when the instance starts. The headless renderers have no window, so their instance has no display handle.
- **No frame from the surface**: if the window surface gives no frame (for example, it is outdated or lost), `WindowedRenderer::render` returns `RenderError::NoSurfaceFrame` with a `SurfaceFrameError`. The window host logs a warning and draws the next frame. Before the first WebGPU frame, a lost surface stops startup so that the loader can try the next renderer. If the window cannot be seen (`wgpu` gives `Occluded`), the renderer skips the frame with no error. While winit says that the window is hidden, the window host asks for no frames (see "Window Host" in [ARCHITECTURE.md](ARCHITECTURE.md#window-host)).

## Display Settings

The `DisplaySettings` of `phi_render` set how the desktop window shows the frames. `phi.toml` gives them, and the `DisplayControl` resource owns the live values:

| Setting | Default | What it does |
| :--- | :---: | :--- |
| `vsync` | `true` | `true` waits for each refresh of the display with `PresentMode::AutoVsync` (`FifoRelaxed` or `Fifo`). `false` uses `PresentMode::AutoNoVsync`: `Immediate` or `Mailbox` where the backend has them, and `Fifo` where it has neither. |
| `frame_limit` | `0` | The largest number of frames in each second. `0` is no limit. A limit must be 20 or more, because the window host counts a frame as at most 0.05 s long (`FrameLimit::LONGEST_FRAME_SECONDS`), so a lower limit makes the game slower. |
| `window_mode` | `"windowed"` | `"windowed"` is a window with a frame, of the size in `phi.toml`. `"borderless"` is a window with no frame that covers the display, at the video mode of the display. `"fullscreen"` is exclusive fullscreen at the video mode that the player selected. With no selected mode, it uses the mode of the display now, so the display does not change its mode. |

The default lets a 144 Hz display show 144 frames in each second.

```toml
[display]
vsync = false
frame_limit = 120 # 0 means no limit
window_mode = "borderless" # windowed, borderless or fullscreen
```

- **Where the settings come from**: first the `[display]` table of `phi.toml`. Then the settings file of the player replaces each value that the file has. While the game runs, `render.set_display` of RPC (`render_set_display` in MCP, `phi rpc vsync <on|off>` and `phi rpc frame-limit <n>`) changes each value that it has. `phi rpc window-mode <windowed|borderless|fullscreen>` changes the window mode, and this change waits for a confirm (see [Confirm or revert](#confirm-or-revert)). The window host applies `vsync` and `frame_limit` at the start of the next frame. It applies the window mode at the end of each iteration of the event loop, and when the window opens.
- **Which runs use the settings file of the player**: `phi run` with a window uses it, also with `--rpc`. A run with `--screenshot` or `--mcp` does not look for it. Such a run uses only `phi.toml` and the options of the command line, so a test or an agent gets the same result on each computer. Each run with `--saves <dir>` uses `<dir>/settings.toml`, and not the file of the player.
- **Settings file of the player**: `phi/games/<game name>/settings.toml` in the configuration folder of the user that `etcetera` (MIT or Apache 2.0) gives: `$XDG_CONFIG_HOME` or `~/.config` on Linux, `~/Library/Preferences` on macOS and `%APPDATA%` on Windows. The log has the path. A missing file changes no settings, and a missing value keeps the value of `phi.toml`. [The settings file](#the-settings-file) describes the form of the file and a file that the game cannot use. [ARCHITECTURE.md](ARCHITECTURE.md#the-folder-of-a-game) gives the rules for the folder name.
- **Frame limit**: before each frame, the window host waits until the planned start of the frame. The operating system can wake a sleeping thread more than 1 ms late, and up to 16 ms late on Windows. Thus `spin_sleep` (Apache 2.0) sleeps for most of the wait and spins for the last part. A frame that starts late by less than one interval keeps the plan, so the next frame is shorter and the rate stays at the limit. A frame that starts later than that makes a new plan, so the frames after a long frame, such as a scene load, do not run at once. With vsync on, the display rate is also a limit.
- **Exclusive fullscreen** (`window_modes.rs`) uses the selected mode, or else the mode with the size and the refresh rate of the display now. If more than one mode fits, it uses the mode with the most bits for each pixel. Bevy chooses the current video mode in the same way. If the display has no mode for the values of now, the window uses borderless fullscreen and logs this, but `current` still says `fullscreen`. The match must be exact, so a Retina Mac, where the list of modes often has no HiDPI mode, and a turned display on X11, where the width and the height can change places, can also get borderless fullscreen. On Wayland, winit ignores exclusive fullscreen. There, a game that starts with `"fullscreen"` also gets borderless fullscreen, but a later change to `"fullscreen"` gives an error. `current` is then `borderless` and the kept value stays `fullscreen`, so the same settings file gives fullscreen again on a system that has it. If the player then selects `borderless`, that is the kept value, with no wait. [The limits of each system](#the-limits-of-each-system) has a table.
- **Window mode at start**: a window for `"borderless"` or `"fullscreen"` opens as borderless fullscreen, so the player sees no window first. Exclusive fullscreen comes after the window opens, because it needs the display of the window. The window opens with the saved size and on the saved monitor (`window_start.rs`). [What the next start has](#what-the-next-start-has) gives the rules.
- **A change from the system**: when the system or the player changes the fullscreen state, for example with the green button of macOS or a key of the window manager, the host puts the new mode in `DisplayControl` (`window_mode_now.rs`). A window that the system made fullscreen is `"borderless"`. Thus RPC gives the real mode, and a later change back works. winit 0.30 does not see a change of the window manager on X11, so there the setting keeps the old mode.
- **Browser**: a page can change only the window mode, because the browser gives each frame (`requestAnimationFrame`) and has the monitors. Its `support` has `windowed` and `fullscreen`, or only `windowed` if the page or its frame does not permit fullscreen (`page_display.rs`). A page starts as `windowed`, also with a different `window_mode` in `phi.toml`. [Fullscreen in a browser](#fullscreen-in-a-browser) gives the rules.

### The settings file

`settings.toml` keeps the choices of the player. The engine writes it, and a person can also change it:

```toml
version = 3

[display]
vsync = true
frame_limit = 0
window_mode = "borderless"
monitor = "DP-1"

[display.window_size]
width = 1600
height = 900

[display.fullscreen_mode]
width = 2560
height = 1440
refresh_rate = 144

[graphics]
msaa = 4
fxaa = false
shadow_quality = "low"
shadow_atlas_size = 0
max_shadowed_point_lights = 0
max_shadowed_spot_lights = 0
ambient_occlusion = "high"

[render]
level = "standard"

[audio]
volume = 1.0

[audio.buses.music]
volume = 0.6
muted = false

[input]
vibration = 0.6

[ui]
text_scale = 1.5
```

- **Names**: `[display]`, `[graphics]` and `[render]` have the names of `phi.toml`. `[audio]` has the master volume, and the volume and the mute of each bus of `[audio.buses]`. `[input]` is not the input map of `phi.toml`. It has only `vibration`, the strength of all gamepad vibration, from 0 (off) to 1. With no value, it is 1. `text_scale` is the size of the interface text, from 1 to 2. `version`, `vibration`, `text_scale`, the master volume and `muted` are only for this file. An unknown name in any table of `phi.toml` stops the game.
- **Order at start**: the values of `phi.toml`, then the settings file, then the options of the command line. All of them are in the world before the window opens and before the first step of a script.
- **A save writes each value**, not only the values that differ from `phi.toml`. Thus an update of the game does not change a choice of the player. The save replaces the file, so the comments of a person are lost. If `settings.toml` is a link, the save replaces the link with a normal file.
- **Values that can be absent**: `monitor`, `window_size` and `fullscreen_mode` are in the file only after the player selected them. Without them, the game uses the monitor that the system selects, the size of `[window]` in `phi.toml` and the current mode of the monitor.
- **A bus that is not in `phi.toml`**: an update of the game can remove a bus. Phi logs this and does not use the saved volume of that bus, and the next save removes it from the file.
- **Not saved**: a display change that still waits for a confirm, and the level of `--render-level`. A save writes the level of the player instead. If a tool selects a different level with `render.level` while the game runs, a save writes that level. If the tool selects the level of `--render-level` again, a save does not write it.
- **Version**: a file with no `version` is from release 0.13.0 or before. It has the same names, and the next save adds the version. Each release that adds a name to the file adds 1 to the version. Version 2 added `monitor`, `window_size`, `fullscreen_mode` and `[audio]`. Version 3 added `[input]`. A file of version 2 loads with no change.

A bad file does not stop the game:

| File at the start | Result | First save |
| :--- | :--- | :--- |
| Bad TOML, an unknown name or a wrong value | The game uses nothing of the file. The log has the path, the field and the line. | Keeps the file as `settings.bad.toml` |
| A newer version | The game uses nothing of the file, and logs this. | Keeps the file as `settings.newer.toml` |
| Phi cannot read it | The game uses the values of `phi.toml`, and logs an error with the path. | Gives an error. The file stays, and no save works until the next start |

A person can correct a bad file while the game runs. The game does not have the new values, so the first save also keeps the corrected file, with the same name as in the table. The log has the path of each kept file.

If a kept file has the name, the next one gets a number, such as `settings.bad-2.toml`. No kept file is replaced. [ARCHITECTURE.md](ARCHITECTURE.md#the-settings-file) describes the write. A script saves and resets the settings with `Settings` of `phi-engine/settings` (see [SCRIPTING.md](SCRIPTING.md#save-the-settings-of-the-player)). The tools `settings_state`, `settings_set`, `settings_save` and `settings_reset` do the same for an agent (see [MCP_SPEC.md](MCP_SPEC.md#test-the-settings-of-the-player)).

A web build keeps the same text in the storage of the page, under a key of the game (`phi/<game>/settings`). The rules for a bad and a newer text are those of the table, and the kept text gets the key `phi/<game>/settings.bad` or `phi/<game>/settings.newer`. The console of the browser shows a warning with the reason for such a text. A page saves only `[graphics]`, `[audio]`, `[ui]` and the `window_mode` of `[display]`. It does not write `[render]` and the other display values, and it ignores them in the storage. If two tabs of one game save, the last save wins. [ARCHITECTURE.md](ARCHITECTURE.md#the-settings-of-a-page) gives the details.

### Confirm or revert

A bad display mode can give a black screen. Thus a change of the window waits for a confirm, and the old values come back if nobody gives one. The rules are in `DisplayControl` of `phi_render`. It has no `winit` types, so the tests need no window.

`DisplayControl` has the values that the display uses now (`current`) and the values that the player kept (`kept`). It also gives what the target supports (`support`), the monitors and the video modes. `apply` takes a `DisplayPatch`:

| Value of the patch | What it does | Needs a confirm |
| :--- | :--- | :---: |
| `mode` | Goes to exclusive fullscreen at this mode, and keeps it as the fullscreen mode | Yes |
| `size` | Goes to a window of this size, and keeps it as the window size | Yes |
| `window_mode` | Changes only the window mode. Fullscreen uses the last fullscreen mode if the monitor has it, or else the current mode of the monitor. A window uses its last size, or else the size of `[window]` in `phi.toml` | Yes |
| `monitor` | Moves the window. In exclusive fullscreen, it uses the current mode of the new monitor | Yes |
| `vsync`, `frame_limit` | Apply at once and are kept values at once | No |

The window size and the fullscreen mode are two values. Thus a player who leaves fullscreen gets the old window size back, and a player who goes to fullscreen gets the old mode back.

- **The wait**: 15 seconds, or 5 to 60 seconds if the caller asks. `change` gives `Waiting` with the time that is left.
- **Confirm**: `confirm` makes the new values the kept values, and `change` is `Kept`.
- **The old values come back**: `change` is `Reverted` with a reason. The reason is `Player` after `revert`, `Timeout` at the end of the wait, `Refused` if the system refuses the mode, or `WindowLost` if the window closes.
- **A second change during the wait** starts the timer again. The old values stay the values from before the first change.
- **No wait**: `Confirm::NotNeeded` makes the change a kept value at once. Only the tools of an agent use it, with `keep: true` in RPC and MCP and `--keep` in the CLI. If a different change waits, a window change with no confirm ends that wait. It applies to the kept values, so the values that waited go away. A patch with only `vsync` or `frame_limit` does not change the wait.
- **The values of now**: a patch with the values that the display has now starts no wait, and `change` is `None`. The monitor that the window is on is also a value of now, so the fullscreen mode stays.
- **A reset**: `reset` goes back to the values that the game starts with, which is `Settings.reset()` in a script. A window change of it waits 15 seconds for a confirm. It checks no support, because the game also starts with these values on each target. A reset to the window that the player kept ends a wait, and `change` is `Reverted` with the reason `Player`. With no wait to end, such a reset changes no window value, and `change` is `None`.
- **Errors**: a value that the target does not support, or that is not in the lists, gives a `DisplayError` and changes nothing. A `mode` with a `size` is also an error, because one is for fullscreen and the other is for a window. A target with no exclusive fullscreen refuses `fullscreen` and gives the list of its window modes. Wayland is such a target.
- **Scripts**: `Display` of `phi-engine/settings` makes the same calls (see [SCRIPTING.md](SCRIPTING.md#change-the-display)).
- **Tools of an agent**: `render.set_display` changes the display with the same rules and the same wait as a player, `render.confirm_display` and `render.revert_display` end the wait, and `render.display` gives the lists and the state. [MCP_SPEC.md](MCP_SPEC.md#change-the-display) has the answers and the CLI commands.
- **The timer** is in the engine, so a pause of the game or a script error cannot stop it. In a game with a window, the host gives it the real time (`display_clock.rs`). In a game with no window, it advances by the time of each step, so a test needs no real wait.
- **The display of a game with no window** has two monitors and a fixed list of modes. A test can make it refuse a mode (`refuse_mode`) or remove exclusive fullscreen (`remove_fullscreen`).
- **`phi.toml`** accepts only `vsync`, `frame_limit` and `window_mode`. A game cannot know the monitor of a player, so `fullscreen_mode`, `window_size` and `monitor` are errors there.
- **What the window host changes**: each value of the patch. On Wayland, and on X11 without `libXrandr`, `support.monitors` is `false` and a patch with a different monitor is an error. A new monitor gets the window in its middle. A hidden window draws no frame, but its wait also ends in time, because the host wakes at the end of the wait (`ControlFlow::WaitUntil`).

### What the next start has

`Settings.save()` keeps the window size, the window mode, the mode of exclusive fullscreen and the monitor. The next start uses them with no confirm, because the player kept them before.

- **The window follows the player**: when the player drags, resizes or moves the window to a different monitor, `current` and the kept values get the new size and monitor. While a change waits, only `current` gets them. The next save writes them. These sizes are not a window size: the size of a fullscreen, minimized or maximized window, and a size that is equal to the size of the monitor. The game keeps the last window size then.
- **Changes of the system**: a window manager can place a window some time after a change of the host. So a new size or monitor in the first second after a change of the host is not a choice of the player (`window_watch.rs`). When a monitor goes away, the system moves its window, and this move is not a choice of the player either. The monitor stays a kept value, but `current` has no monitor then. When the monitor comes back, the window stays where it is until the player selects this monitor or moves the window to it.
- **A monitor with a different display scale**: a saved size is in physical pixels, so it does not change with the scale. With no saved size, the size of `phi.toml` gets the scale of the monitor of the window. When the host moves the window to a monitor, the window comes to the middle of it (`middle_place.rs`).
- **A size in the file** has a width and a height of 1 to 16384 pixels. The game does not follow a window that is larger. A file with a different size is damaged, because winit on X11 ends the game for a size that is too large.
- **A saved mode or monitor that is not there** does not stop the start. The game uses the current mode, or the monitor that the system selects, and logs this. The kept values do not change, so a save in this run keeps them, and they work again when the monitor is there. They go away only when the player keeps a different value. macOS can give a monitor a new id after a restart, and then the system selects the monitor.

#### A saved mode that ends the game

A saved mode can stop working, for example after an update of the driver. winit then ends the game, and without a guard it would end at each start. The guard is the file `fullscreen-start.toml` next to `settings.toml` (`start_guard.rs`). It is only on the desktop, and only for a saved `fullscreen_mode`.

1. Immediately before the host goes to the saved mode for the first time, it writes the mode and its monitor to the file. The host waits for the renderer first, so a slow or failed start of the renderer leaves no file. The write ends only when the disk has the file. If the write fails, the window is borderless, and the log has the reason.
2. When this change ends and the game still runs, the host deletes the file. It does this when the monitor has the mode, and also when the monitor refused it. A normal end of the game also deletes the file of this run, and it tries again if the system did not let the file go before.
3. If the next start finds a file of an earlier run, the window is borderless for each saved mode and monitor, and the log has the reason. The scripts of the first frame already see `borderless`. The host does not write over this file. The kept values do not change, so a save in this run keeps the mode. A revert goes back to borderless.
4. The file of an earlier run stays until the player keeps an exclusive mode again. No start deletes it.

The file also stays when a person or the system kills the game before the monitor has the mode. The game cannot see the difference, so the next start is also borderless.

### The list of modes

- **When the host reads it**: when the window opens, when the window goes to a different monitor, when the display scale changes and before each change of the window. So a mode that is gone since then gives `Refused` and does not stop the game.
- **What it has**: each size and refresh rate one time, largest first. The refresh rate is a whole number, so 59.94 Hz and 60 Hz are one item, and the host uses the mode that is nearest to 60 Hz.
- **When it is empty**: when the monitor uses a mode that is not in its own list, such as a turned monitor on X11 or many Retina displays. `support.modes` is then `false`.
- **X11**: a mode must fit in the X screen, which is the area of all monitors together. winit stops the game for a mode that does not fit, so the list does not have it. The host measures the area only while the desktop has its own mode. If not, the large modes would go away after a change to a small mode.
- **The check after a change**: winit gives no error when a driver ignores a mode. So the host compares the real mode with the selected mode for at most 1 second. A different mode gives `Refused`, and the old window comes back.

### Fullscreen in a browser

A browser permits fullscreen only a short time after a click or a key press of the player. `WebFullscreen` (`web_fullscreen.rs`) keeps the request of the game and calls `requestFullscreen` on the canvas.

- **The start**: a change from a click on a button of the game starts at once. Without a click or a key press, the request waits for the next one on the canvas. The browser does not see the press of a gamepad as an action of the player, so such a request also waits.
- **The real state**: `current` has the window mode that the browser shows. While a request waits for a click, `current` is `windowed` and `change` is `Waiting`.
- **The timer** starts at the change, so a request that never starts also ends. It starts again when the browser enters fullscreen. A hidden page runs no frame, so its wait ends at its next frame.
- **Escape**: the browser leaves fullscreen. The game cannot prevent it and does not get the key. With a locked cursor, one Escape ends the lock and fullscreen, and the game gets one Escape tap (`BrowserEscape`). During the wait, the change is `Reverted` with the reason `Player`. After a confirm, `windowed` is also the kept value.
- **A refusal of the browser** gives `Reverted` with the reason `Refused`. The page does not ask again until the game does.
- **A saved `fullscreen`** starts at the first click or key press after a load, with no confirm. Until then, `current` is `windowed`, and the kept value stays `fullscreen`.
- **A revert to `fullscreen`** also waits for the next click or key press if the browser does not permit it at once.
- **A page in a frame** from a different origin has fullscreen only if the frame has `allow="fullscreen"`.

### The limits of each system

| System | Exclusive fullscreen | The mode of the desktop comes back |
| :--- | :--- | :--- |
| Linux with X11 | Yes, at each mode that fits in the X screen. Not on a turned monitor, and not without the library `libXrandr`, because the game then cannot see that a mode is gone (`x11_monitor_events.rs`). The list has no mode with the RandR flag DoubleScan or Interlace, because winit 0.30 gives a wrong refresh rate for it (`x11_true_rates.rs`). If the desktop uses such a mode, the list is empty and fullscreen is borderless. | At the end of the game, also after a panic, because the host asks for it. Not after a signal such as Ctrl+C or `kill`, and not when the X server ends the connection, because the game cannot run code then. `xrandr --output <name> --auto` sets it by hand. |
| Linux with Wayland | No. `support.window_modes` has no `fullscreen`, and there is no list of modes. | The mode never changes. |
| Windows | Yes. Before a change, the host asks Windows with `CDS_TEST` if the monitor can use the mode. | At each end of the process, because Windows does it. |
| macOS | Yes, if the display uses a mode of its list. | At each end of the process, because macOS does it. |
| Browser | No. `fullscreen` shows the canvas on the full monitor at the mode of the desktop (see [Fullscreen in a browser](#fullscreen-in-a-browser)). | The mode never changes. |

The tests in `crates/phi_cli/tests/window_modes.rs` change the mode of a virtual X11 screen, and CI runs them. The rows for Windows and macOS come from the documentation and the code of winit 0.30.

## Sun Shadows

A scene turns on sun shadows with `directional_light.shadows`. The default is false. Full and Standard draw shadow casters into a `Depth32Float` shadow atlas before the 3D scene pass. A caster can be on a layer that the camera does not draw. The atlas reserves part of its area for local lights.

Phi fits each sun cascade to the camera and mesh bounds before it runs vertex hooks. A vertex can move outside that volume and clip its shadow.

Full draws four sun cascades, and Standard draws two, including on WebGL2. Each cascade covers part of the camera view with its own orthographic projection. The first range is 0.1 to 10 world units from the camera. The remaining far bounds grow by a constant ratio up to 150 units. Adjacent maps overlap over 20 percent of the previous far bound. The renderer blends both samples in that range.

Each projection has a fixed width for its camera range and field of view. Its centre moves in whole texels in light space so small camera movements keep the same shadow grid. A border reserves one texel for the snap, the receiver normal bias in texels, and room for the comparison filter. This keeps biased receivers and their filter taps inside the projection. See [NVIDIA's Cascaded Shadow Maps paper](https://developer.download.nvidia.com/SDK/10.5/opengl/src/cascaded_shadow_maps/doc/cascaded_shadow_maps.pdf) for the depth ranges and [Bevy's cascade code](https://github.com/bevyengine/bevy/blob/v0.18.1/crates/bevy_light/src/cascade.rs) for the texel snap.

The default atlas size is 4096 on Full and 2048 on Standard. The `shadow_atlas_size` setting applies up to the device limit. The renderer uses a comparison sampler. `shadow_quality` of `high` uses the Bevy nine-tap Gaussian filter, `low` uses one bilinear comparison, and `off` skips the shadow pass. Basic draws without shadows.

`directional_light.shadow_depth_bias` defaults to 0.02 world units. It moves the point towards the sun for the depth test. `directional_light.shadow_normal_bias` defaults to 1.8 times the diagonal of a shadow texel. It moves the point along its surface normal. Shadows reduce direct sun light. The scene keeps its ambient and local light.

### Point light shadows

A shadowed point light draws six 90-degree views into the same atlas. Full reserves up to eight point lights, and Standard reserves up to four. Each view uses its own square slot below the sun slots. The renderer selects the nearest emitting lights with shadows on, up to the level limit and the requested limit. The face with the largest absolute axis of the light-to-surface direction supplies the depth sample. The shader uses the same comparison filter as the sun. The normal offset scales with distance from the point light.

Scene files use `shadows` (false by default), `shadow_depth_bias` (0.08) and `shadow_normal_bias` (0.6) in `point_light`. Scripts use `PointLight.shadows`, `shadowDepthBias` and `shadowNormalBias`. The Lampwarden light emitters use the caster marker because the light is inside the mesh. Lampwarden puts the fittings next to a light on their own view layer, and that light leaves the layer out (see [Shadow caster layers](#shadow-caster-layers)).

### Spot light shadows

Each shadowed spot light draws one perspective map around the outer cone. The receiver uses the same comparison filter and a normal offset that scales with distance, as Bevy does. The projection reserves a border for bias and filter taps. It limits the normal offset so at least half of each slot covers the lit cone. On wide cones, the normal offset cannot move the receiver behind the light. Full draws up to eight emitting spot lights with shadows. Standard draws up to four. The renderer selects the nearest lights within the requested limit. The slots follow the reserved point light faces and cannot overlap them.

The spot light has `shadows` (false), `shadow_depth_bias` (0.02) and `shadow_normal_bias` (1.8). These fields can change with a script or RPC. Basic keeps spot light illumination without shadows.

See [ADR 0014](adr/0014-one-shadow-atlas.md) for the atlas layout.

A mesh casts and receives shadows by default. The `NotShadowCaster` marker removes a mesh from the atlas depth pass. `NotShadowReceiver` lets the surface keep its full direct light. In a scene file, set `not_shadow_caster` or `not_shadow_receiver` to `true` on the entity. See [Scripting](SCRIPTING.md#mesh-shadow-markers) for live changes from a game.

### Shadow caster layers

Two fields decide which lights cast the shadow of a mesh:

| Field | Where | Effect |
| --- | --- | --- |
| `not_shadow_caster` | On the mesh entity | The mesh casts no shadow from any light. |
| `shadow_caster_layers` | On `point_light`, `spot_light` and `directional_light` | The light casts the shadows of the meshes on these view layers only. |

`shadow_caster_layers` takes `"all"` or a list of view layer names from `[render] view_layers` in `phi.toml`. `"all"` is the default, and export does not write it. An empty list `[]` casts no shadow, the same as `"layers": []` on a camera draws no meshes. A point or spot light with `[]` takes no shadow slot, so a farther light with shadows can take that slot. An unknown name gives a load error with the path of the light, for example `entity "Lamp" at entities[0].point_light.shadow_caster_layers: unknown view layer "fitings"`.

For example, a lamp post on the `lamp_fittings` layer does not cast a shadow from the light in its own lamp if that light has `"shadow_caster_layers": ["default"]`. The `directional_light` has `"all"`, so the post still casts a shadow from the sun.

```json
{ "name": "Lamp", "point_light": { "color": {"r": 1, "g": 0.8, "b": 0.5, "a": 1}, "intensity": 8, "radius": 6, "shadows": true, "shadow_caster_layers": ["default"] } }
```

Scripts use `PointLight.shadowCasterLayers` and `SpotLight.shadowCasterLayers`. See [Shadow caster layers of a light](SCRIPTING.md#shadow-caster-layers-of-a-light).

A mesh has one view layer, and this layer also decides which texture cameras see the mesh. If a light must not shadow a mesh and a texture camera must not see it, put the mesh on one layer for both.

The sun, each point light and each spot light in `FrameDesc` have a `shadow_caster_mask`. A mesh casts into the shadow views of a light only if that mask includes the view layer of the mesh. Two meshes with the same mesh data stay in one instanced draw, and each shadow view draws only the instances on its layers. The sun depth range reads only the casters in the sun mask, so the mask of a local light does not change it.

## Graphics Settings

The `GraphicsSettings` resource sets the requested render effect quality. The renderer receives it in `FrameDesc`. The defaults are:

```toml
[graphics]
msaa = 4
fxaa = false
shadow_quality = "high"
shadow_atlas_size = 0
max_shadowed_point_lights = 0
max_shadowed_spot_lights = 0
ambient_occlusion = "high"
```

- `msaa`: 1 or 4 samples. Full and Standard use four samples by default when the colour and depth formats permit them.
- `fxaa`: true turns on the FXAA filter. The default is false. Full and Standard also turn it on if four samples are not available.
- `shadow_quality`: `off`, `low` or `high`.
- `shadow_atlas_size` and the two light limits: the atlas accepts 0 or a power of two from 256 to 4096 pixels. Each light limit accepts 0 through 8. Zero selects the default for the rendering level. The rendering level can limit both requests further.
- `ambient_occlusion`: `off`, `low`, `medium`, `high` (default) or `ultra`. Full only.

The game sets its defaults in `phi.toml`. In a run with a window, the `[graphics]` table of the settings file of the player can override each value. A browser uses the graphics settings of `phi.toml`, and then the settings that the page saved. The game uses nothing of saved settings with a bad value (see [The settings file](#the-settings-file)). A page has no RPC. `render.set_graphics` writes no file, but the next save of the settings has its values.

Use `phi rpc graphics` to read the settings of a running game. Use `phi rpc set-graphics '{"shadow_quality":"low"}'` to change the shadow quality. The corresponding RPC methods are `render.graphics` and `render.set_graphics`. An invalid update leaves all settings unchanged.

Both GPU levels use multisampled colour and depth targets when four samples are available. The last scene pass resolves to a single-sample texture with the hardware resolve, as in Bevy. Standard keeps its 8-bit colour target. The interface and text draw after the resolve.

FXAA uses Bevy's FXAA 3.11 shader with the high edge thresholds. It draws the tonemapped scene into the output before the interface. If it is off, it makes no extra render pass.

Full screen-space ambient occlusion uses Bevy's visibility bitmask technique (XeGTAO). A single-sample depth and normal prepass supplies a five-mip depth compute pass, an AO compute pass and a 3x3 edge-preserving denoise. The main scene keeps its requested MSAA. Low, Medium, High and Ultra use 1, 2, 3 and 9 slices respectively. Low and Medium use two samples on each side per slice; High and Ultra use three. The visibility term affects only indirect light. Off makes no prepass or compute dispatch. Full disables the effect if the device has fewer than five storage textures per shader stage. Standard and Basic never run the compute passes.

The graphics RPC results include `ambient_occlusion_available` and `effective_ambient_occlusion`, in addition to `msaa4_available`, `effective_msaa` and `effective_fxaa`. `effective_msaa` is 1 if the adapter cannot use four samples. `effective_fxaa` is true if FXAA is active. These values are null before a renderer starts. Basic always uses one sample and no FXAA. The requested `msaa` value does not change when the renderer uses one sample.

On Full and Standard, changes to `msaa`, `fxaa`, `shadow_quality`, `shadow_atlas_size`, `max_shadowed_point_lights` and `max_shadowed_spot_lights` take effect on the next frame. On an AO-capable Full renderer, changes to `ambient_occlusion` also take effect on the next frame. Basic draws without shadows.

## High-Density Displays

The renderer draws at the physical pixels of the window, so the picture is sharp at each display scale. The window size in `phi.toml` is in logical pixels. Thus a 1280 x 800 window on a display with a scale of 2 has 2560 x 1600 pixels. The interface gets the display scale in `UiViewport` (see "Units" in [ARCHITECTURE.md](ARCHITECTURE.md#game-interface-phi_ui)).

When the display scale changes, for example when the player moves the window to a different display, winit sends `ScaleFactorChanged` and chooses the new size. A window keeps its size in logical pixels, so its physical size changes with the scale. If the window goes to the monitor because of a change of the host, the host gives winit the size of the player instead. A fullscreen or maximized window keeps its size. The host gives the interface the new scale with the size of the window now (`WindowMetrics`), and the renderer gets the new size from the `Resized` event that follows. Thus the renderer does not make its targets again for a size that winit then changes. On X11, `WINIT_X11_SCALE_FACTOR=2` sets the scale for a test, for example in Xvfb.

### GPU Choice in the Browser

A laptop with two GPUs can give a web game the weaker GPU. The page asks for the strong GPU with the `powerPreference: "high-performance"` attribute of the WebGL2 context.

- **When the GPU is chosen**: the browser sets the GPU of a WebGL2 context when the page makes the context. `wgpu` makes the context in `create_surface`, before `request_adapter`. So the power preference of the adapter request comes too late for WebGL2.
- **The option**: `GlBackendOptions::webgl_power_preference` gives the power preference to the instance. The WebGL2 back end of `wgpu` gives it to the browser when it makes the context. `WindowedRenderer::new` gives `PowerPreference::HighPerformance` to this option and to the adapter request. The desktop back ends do not use the option. On WebGPU, `wgpu` already gives the power preference of the adapter request to the browser.
- **The patch**: `wgpu` 30 does not have the option. Phi takes `wgpu-types` and `wgpu-hal` with the option from the [Phi fork of `wgpu`](https://github.com/alexanderwanyoike/wgpu) (branch `phi/vulkan-loader-lock-30`, on top of the v30.0.2 tag), at a fixed commit through `[patch.crates-io]`. The comment at that table in `Cargo.toml` gives the commits, the other crates that come from the fork, and the steps to remove the patch when a `wgpu` release has the option. Each `wgpu` upgrade must check the patch. The owner approved this design and the fork on 2026-12-04. The change is not sent to the `wgpu` project yet.
- **Browsers**: the attribute is a request, and the browser can ignore it. Chrome on Linux does not change the GPU for it. The real check needs a Windows or macOS laptop with two GPUs. The browser test `tests/web/powerPreference.spec.ts` checks the context attributes of the game canvas.

### Vulkan Loader Lock

The Vulkan loader is the system library between `wgpu` and the GPU driver. Versions before 1.4.345 can crash when one thread makes an instance, or makes or destroys a GPU device, while another thread uses a different device. Ubuntu 26.04 has version 1.4.341.

- **Cause**: the loader keeps a list of its devices. `vkCreateDevice` and `vkDestroyDevice` change the list under one lock, and `loader_get_icd_and_device` reads it under a different lock. A new device is in the list before it is complete. A thread that reads it at that moment stops with SIGSEGV. If a thread that names an object or makes a swapchain does not find its own device, the loader stops the process with SIGABRT. The list of the GPU drivers has the same fault: the loader changes it for a new instance and for an adapter search.
- **Where the loader reads the list**: when `wgpu` gives a name to a GPU object (`vkSetDebugUtilsObjectNameEXT`, only in debug builds), makes a swapchain (`vkCreateSwapchainKHR`), or loads a device function that the loader does not know.
- **The lock**: the [Phi fork of `wgpu`](https://github.com/alexanderwanyoike/wgpu) has one lock in `wgpu-hal` around these calls. The same lock is around the calls that make an instance, look for adapters, and make or destroy a device. It applies to the window and to all headless renderers in the process. The number of instances makes no difference, because the loader looks through the devices of all instances.
- **When to remove it**: [commit 5ee27b30](https://github.com/KhronosGroup/Vulkan-Loader/pull/1866) corrects the loader, and 1.4.345 is the first version with it. Remove the lock when all supported systems have that version. Each `wgpu` upgrade must keep the lock until then.

### WebGPU first-frame check

In headless Chrome on Linux, the first-frame check cleared an offscreen WebGPU texture and a canvas texture to the same known orange. With [Chromium's SwiftShader test flags](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/third_party/blink/web_tests/FlagSpecificConfig), the offscreen readback returned that color. Chrome could not allocate a shared image for the canvas, so the canvas stayed black and its readback returned an abort error. A separate Vulkan attempt returned no adapter.

This experiment found an explicit canvas failure. In a second test, the shipped Full build ran scripts in Chrome on Linux with software WebGPU, but the canvas stayed blank without an error. A submitted frame does not prove that the browser showed it. The loader does not use pixel brightness or a timer to infer a renderer failure. See [ADR 0010](adr/0010-select-the-browser-renderer-before-download.md).

## Desktop Screenshot Checks

CI draws a fixed 2D sprite scene and a fixed 3D mesh scene at 256 by 144 pixels. Full, Standard and Basic each have a reference PNG in `crates/phi_render_wgpu/tests/references`. Standard uses the WebGL2 limits on the same desktop adapter as Full.

The comparison follows the reference image and changed-pixel ratio pattern of [Playwright visual comparisons](https://playwright.dev/docs/test-snapshots). The mean absolute RGB channel difference must be at most 1 on an 8-bit scale. At most 1 percent of pixels can have an RGB channel difference greater than 16. These two limits detect widespread color changes and large changes to individual pixels.

The Linux job requires Vulkan lavapipe. A local Linux run still checks Basic if no Vulkan adapter opens. On Windows the tests request DX12 WARP. The macOS job builds the desktop workspace and runs Basic on every runner. It runs Full and Standard when Metal can open a device with the Standard limits. The job log states the reason when Metal is unavailable.

The particle cases in `crates/phi_render_wgpu/src/particle_screenshots.rs` run the `phi_particles` simulation with a fixed seed for a fixed number of steps.

Run `cargo test --locked -p phi_render_wgpu --lib screenshot_tests -- --nocapture --test-threads=1` to compare the images locally. Set `PHI_SCREENSHOT_DIR` to save the actual PNGs for review. CI uploads them for all three systems.

The shared references come from Linux lavapipe. On macOS and Windows, the test first looks for a reference in `tests/references/macos` or `tests/references/windows` and uses the shared file when there is no platform file. Add a platform file only when the render on that platform is correct but its GPU rounds 8-bit values differently and the mean difference goes above the limit. Never raise the limit. This is the same approach that Chromium, Skia and Flutter use. To update a platform file, download the CI artifact `render-screenshots-<os>`, look at each image to make sure that it is correct, and copy only the files that need it into the platform folder with `git add -f`, because `.gitignore` ignores `*.png`. A platform file replaces the shared file, so when you change a shared reference, update its platform files too. The failure message names the reference path that the test used.

## Tunable Post-Process Parameters

All parameters live in `PostProcessSettings`. AI agents can change them while the game runs with `render_set_post_process`:

| Parameter | Default | What it does |
| :--- | :---: | :--- |
| `vignette` | `0.14` | Strength of edge darkening. Zero disables it. |
| `tonemap` | `aces` | `aces`, `pbr_neutral` or `tony_mc_mapface` |
| `bloom_enabled` | `true` | Toggle bloom pass on/off |
| `bloom_threshold` | `0.85` | Minimum HDR brightness before a pixel starts glowing |
| `bloom_intensity` | `0.55` | Strength of the glow halo added back onto the scene |
| `bloom_knee` | `0.35` | Soft transition curve around threshold (prevents harsh flicker) |
| `exposure` | `1.12` | Overall scene brightness multiplier before tonemapping |
| `saturation` | `1.28` | Global color saturation multiplier (>1.0 = punchier colors) |
| `vibrance` | `0.22` | Smart saturation that boosts muted colors without clipping neon |
| `contrast` | `1.06` | S-curve contrast around mid-gray |


### Vignette

For a pixel at normalized screen coordinates `uv`, let `p = 2 * uv - 1`. The renderer multiplies the graded scene colour by `clamp(1 - dot(p, p) * vignette, 0, 1)` before it draws the interface. The strength must be finite and zero or more.

Set `post_process.vignette` in a scene file or set `vignette` in the `[post_process]` table of `phi.toml`. A manifest strength overrides the scene strength at startup and during script scene changes. RPC scene loads use the strength in the scene file.

### Tone Map Choice

Full applies the tone map after bloom. Standard applies it in the forward scene fragments and maps the bloom threshold through the same curve. It does not apply the tone map a second time in the composite pass. Basic uses the same formulas with trilinear sampling of the Tony lookup table on the CPU.

ACES keeps the existing Narkowicz curve. Khronos PBR Neutral and TonyMcMapface retain more highlight color. TonyMcMapface uses the Bevy 0.18.1 RGB9E5 lookup table, uploaded once as a 3D texture on each GPU level. The asset comes from the engine, not the game. See [THIRD_PARTY.md](../THIRD_PARTY.md).

The choice applies to 2D and 3D. The `[post_process]` table in `phi.toml` overrides only the settings it specifies. An unknown key in this table stops the project load. Set `post_process.tonemap` in a scene file, `PostProcess.set({ tonemap: "pbr_neutral" })` in a script, or `{"tonemap":"tony_mc_mapface"}` in the `render.post_process` RPC method.

## Extensibility: Future Ray Tracing

Full writes linear HDR light into its scene buffer before the bloom and color-grading passes. Standard applies the tone map in the scene shader. The levels share the frame description and the scene-shading functions:

1. **Built now**: One `wgpu` adapter for all headless renderers in a process (each renderer has its own device), `Rgba16Float` HDR target, multi-pass mip-chain bloom, scene-selected tone mapping + saturation/vibrance grading, the instanced 2D SDF/sprite renderer, and the interface pass with `glyphon` text. The 3D PBR pass (`pass_3d.rs`) draws the built-in and glTF meshes into the scene target of the selected level, with a `Depth32Float` buffer. It has one directional light, at most 256 point and spot lights and a hemisphere ambient light from the `Environment` of the scene. It is a forward pass with a light list for each mesh (see "Light Lists" above) and no light clusters.
2. **Future: optional `RayTracingPlugin`**
   * `wgpu` is actively expanding hardware ray-tracing support (BLAS/TLAS acceleration structures + WGSL ray queries across Vulkan `VK_KHR_ray_query`, DXR, and Metal RT).
   * A future `RayTracingPlugin` can run a ray-traced shadows/reflections/GI pass (or a cross-platform compute SDF raymarcher for WebGPU/potato GPUs) and write directly into the same `Rgba16Float` HDR target — so ray-traced bounce light and reflections automatically feed into our existing bloom and color-grading passes!
