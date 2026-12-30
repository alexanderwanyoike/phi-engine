---
title: Add skies and materials
---

# Add skies and materials

A sky is a material file with a WESL shader. Its colours draw behind the 3D scene or the 2D sprites, and they light the 3D meshes. A mesh material can be unlit, show a camera view, and use metal, rough, occlusion and normal maps. Full and Standard draw these features on the desktop and in the browser. Basic draws a simpler picture (see [Render levels](#render-levels)).

The files on this page are the files of `examples/material_gallery`. CI draws its two scenes on the desktop and in Chrome, so the files are always correct for this version of Phi. Run it with `phi run examples/material_gallery`.

Press Space or the North button of a gamepad to change between the 3D scene and the 2D scene. In the 3D scene, press C or the West button to change the colour of the aurora. In the 2D scene, press A and D or the arrow keys to move the camera.

## A sky material

A sky material has `"kind": "sky"` and names its shader. Its `params` go to the uniform of the shader:

<<< ../../examples/material_gallery/assets/materials/aurora-sky.mat{json}

The shader has one function, `fn sky(input: SkyInput) -> vec3<f32>`. It gives the linear colour of the sky in the direction `input.ray`:

<<< ../../examples/material_gallery/assets/shaders/aurora-sky.wesl{wgsl}

- The uniform of the params is at group 3, binding 10. Use bindings 11 to 14 for images and 15 for the sampler.
- `input.zenith` and `input.horizon` are the sky colours of the scene environment, so one shader can have a different colour in each scene.
- `input.light_pass` is true when the sky draws into the sky light, so the shader leaves out the stars there.

Put the sky in the `environment` of the scene. With `sky_light_intensity` above 0, the sky also lights the meshes:

```json
"environment": {
  "sky": { "material": "assets/materials/aurora-sky.mat" },
  "sky_light_intensity": 1.0
}
```

The sky light draws again only when the sky changes, not when the time or the camera changes. The aurora uses no time, so it draws its sky light one time.

## A panorama sky

`panorama_uv(input.ray)` gives the coordinates of a panorama image for the ray. Sample the image with `textureSampleLevel`, not `textureSample`. At the seam where `u` goes from 1 back to 0, `textureSample` picks a small mip and draws a line.

```wgsl
import phi::sky::SkyInput;
import phi::sky::panorama_uv;

@group(3) @binding(11) var panorama: texture_2d<f32>;
@group(3) @binding(15) var panorama_sampler: sampler;

fn sky(input: SkyInput) -> vec3<f32> {
    return textureSampleLevel(panorama, panorama_sampler, panorama_uv(input.ray), 0.0).rgb;
}
```

Give the image in the material params, for example `"params": { "panorama": "assets/images/storm.png" }`, with the name of the texture variable.

## A sky light file

A photo sky looks best with a prefiltered sky light. The Khronos glTF IBL Sampler writes a diffuse cube and a specular cube as KTX2 files with `R16G16B16A16_SFLOAT` texels. Put both in the environment, in place of the drawn sky light:

```json
"environment": {
  "sky_light_file": {
    "diffuse": "assets/sky/storm-diffuse.ktx2",
    "specular": "assets/sky/storm-specular.ktx2"
  },
  "sky_light_intensity": 0.6
}
```

`docs/RENDERING.md` in the repository gives the IBL Sampler commands and the errors of the loader.

## Turn the sky

`sky_turn` turns the sky and its light about the vertical axis, in radians. A positive turn is counter-clockwise when you look down from above. Turn a photo sky until its sun is in the direction of the scene sun:

```json
"environment": {
  "sky": { "material": "assets/materials/storm-sky.mat" },
  "sky_light_file": {
    "diffuse": "assets/sky/storm-diffuse.ktx2",
    "specular": "assets/sky/storm-specular.ktx2"
  },
  "sky_turn": 1.2
}
```

The drawn sky and the sky light turn together. A sky shader gets `input.sun_direction` in the space of the sky, so a sun that the shader draws stays on the scene sun. A turn of a sky shader draws its sky light again.

A script turns the sky while the game runs with `Environment.set({ skyTurn: 1.2 })`, and an agent with `phi rpc sky-turn 1.2`. A turn in each frame draws the sky light of a sky shader in each frame, so it costs much more than a turn now and then. The [scripting notes](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#sky-and-sky-light) give the numbers.

## A portal with an unlit disk

A texture camera draws into a render texture. A mesh shows the texture in its emissive map. The project names the render texture and a view layer for the things that only the portal shows:

<<< ../../examples/material_gallery/phi.toml{toml}

The texture camera is far from the gallery and looks at the rift crystal. The crystal is on the `rift` layer, and the main camera draws only the `default` layer:

```json
{
  "name": "Rift camera",
  "transform3d": {
    "position": [40, 1.7, 7.5],
    "rotation": [-0.0465, 0, 0, 0.99892],
    "scale": [1, 1, 1]
  },
  "texture_camera3d": { "target": "rift-view", "clear": "sky", "active": true, "layers": ["rift"] }
}
```

The disk is a flat cylinder with an unlit material:

```json
"material": {
  "albedo": { "r": 0, "g": 0, "b": 0, "a": 1 },
  "metallic": 0,
  "roughness": 1,
  "emissive": { "r": 1, "g": 1, "b": 1, "a": 1 },
  "emissive_strength": 1,
  "emissive_texture": { "render_texture": "rift-view" },
  "texture_mapping": "screen",
  "unlit": true
}
```

- `"unlit": true` shows only the albedo plus the emissive colour, with no sun, ambient or sky light. Thus the disk shows the camera view with no change.
- `"texture_mapping": "screen"` samples the texture at the pixel position on the screen. The texture camera has the same view as the main camera, moved 40 units to the side, so the disk shows the crystal as a window would.

## Material maps

The floor uses three small PNG files. Each map keeps its value in one channel, as glTF does:

```json
"material": {
  "albedo": { "r": 0.55, "g": 0.6, "b": 0.7, "a": 1 },
  "metallic": 1,
  "roughness": 1,
  "emissive": { "r": 0, "g": 0, "b": 0, "a": 1 },
  "emissive_strength": 0,
  "metallic_roughness_texture": "assets/images/tiles-metal-rough.png",
  "occlusion_texture": "assets/images/tiles-occlusion.png",
  "normal_texture": "assets/images/tiles-normal.png"
}
```

- `metallic_roughness_texture` has the roughness in green and the metal in blue. They multiply `roughness` and `metallic`, so a factor of 1 uses the map as it is. The metal tiles of the floor reflect the sky.
- `occlusion_texture` has the occlusion in red. It darkens only the indirect light, so the rims of the metal tiles reflect less of the sky. `occlusion_strength` sets how much, from 0 to 1.
- `normal_texture` turns the light on the bevels of the tiles. `normal_scale` makes the bevels stronger or weaker.
- The three maps are linear data. Phi does not convert them from sRGB.

A glTF model brings its maps with it. The gallery has a generated Meshy-style model with base colour, metal and rough, emissive and normal maps.

## A 2D sky that moves slower than the sprites

Set `"clear": "sky"` on the 2D camera to draw the sky of the scene behind the sprites. In 2D, `input.world_xy` is the world position of the pixel. A layer that subtracts part of the camera move moves slower than the sprites:

<<< ../../examples/material_gallery/assets/shaders/dusk-sky.wesl{wgsl}

The camera of the 2D scene moves with the `pan_x` axis:

<<< ../../examples/material_gallery/scripts/CameraPan.ts

## Change the sky from a script

`Environment.set` changes the sky, its params, the sky light file and the turn while the game runs. The gallery changes the glow of the aurora when the player presses `change_sky`:

<<< ../../examples/material_gallery/scripts/SkyColour.ts

`phi types` gives the sky material paths, so TypeScript refuses a misspelt path or a mesh material. `{ sky: 'gradient' }` goes back to the gradient, and `null` for `skyLightFile` removes the file. See [`phi-engine/render`](/reference/render/) for the full API.

## Render levels

Full and Standard draw all the features on this page, on the desktop and in the browser. Basic draws the gradient of the sky colours in place of a game sky, and draws the material factors with no maps.
