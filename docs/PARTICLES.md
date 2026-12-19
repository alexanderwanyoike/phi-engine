# Particles

A particle effect is a text file (`.vfx`) in `assets/`. It holds 1 to 16 named emitters. An entity plays an effect with a `particles` component. Rust simulates the particles on the CPU on all levels and targets, so Full, Standard, Basic and the browser show the same particles. `examples/particle_gallery` shows each part of this page in a 3D scene and a 2D scene. Press Space or the gamepad North button to change the scene.

The games also use effect files. In `examples/neon_survivors`, each hit spawns an entity with `hit-burst.vfx`, the colour of the hit as the tint, and `despawnWhenDone`. In `examples/lampwarden`, each lamp plays `lamp-sparks.vfx` while it burns.

This page is the reference for the file and the component. These pages tell more:

- [ARCHITECTURE.md](ARCHITECTURE.md#particles-phi_particles): the simulation steps, the order in `PostUpdate` and the same bits on each run.
- [RENDERING.md](RENDERING.md#particles-on-full-and-standard): the particle pass on each level, the transparent order, 2D, fog, texture views and soft edges.
- [SCRIPTING.md](SCRIPTING.md#control-particles): `phi-engine/particles` for scripts.
- [MCP_SPEC.md](MCP_SPEC.md): the `particles_*` tools and the `phi rpc particles-*` commands.
- [ADR 0019](adr/0019-cpu-particles-from-effect-files.md): why the particles are on the CPU.

## Put an effect on an entity

```json
{
  "name": "Fire",
  "transform3d": { "position": [1, 0.1, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
  "particles": { "effect": "assets/effects/fire.vfx" }
}
```

Only `effect` is necessary. A 2D entity has a `transform2d` in place of the `transform3d`. An entity with both transforms uses the 3D one.

| Field | Default | Description |
| :--- | :--- | :--- |
| `effect` | necessary | The path of the effect file |
| `playing` | `true` | `false` stops the spawns. The live particles finish their life |
| `seed` | the next seed of the scene | The seed of the random values. A fixed seed gives the same particles on each run |
| `tint` | `[1, 1, 1, 1]` | A colour that multiplies each particle |
| `despawn_when_done` | `false` | Removes the entity when the effect is done. A one-shot effect needs a `duration` to be done |
| `emitters` | `{}` | Values for this entity only, by emitter name, with the fields of the file except `name` |

Scenes of version 21 and prefabs can have `particles`. A prefab placement can change `playing`, `seed`, `tint` and `emitters`.

## Effect files

```json
{
  "emitters": [
    {
      "name": "sparks",
      "rate": 60,
      "lifetime": [0.8, 1.2],
      "emission_shape": { "kind": "ring", "radius": 0.7, "thickness": 0.05 },
      "size": { "start": [0.08, 0.14], "curve": [[0, 1], [1, 0]] },
      "shape": "diamond",
      "color": [[0, [0.6, 2.4, 4.0, 1]], [1, [0.2, 0.6, 2.0, 1]]],
      "blend": "add"
    }
  ]
}
```

Each emitter has a unique name. The loader refuses an unknown field and a bad value. The error gives the file, the JSON path and the cause, for example `assets/effects/fire.vfx: the file is not a valid Effect: emitters[0]: unknown field "spred_degrees". Did you mean "spread_degrees"?`. Run `phi types` to give the effect paths and the emitter names to TypeScript.

### Value forms

- A **range** is a number or `[min, max]` with `min <= max`. Each particle gets a random value in it.
- A **curve** is a list of `[t, value]` keys, with `t` from 0 (birth) to 1 (death) in order. The value between two keys is a linear blend. Before the first key and after the last key, the nearest key gives the value.
- A **life value** is a range, or `{ "start": range, "curve": curve }`. The value is the start value times the curve.
- A **gradient** is a colour `[r, g, b, a]`, or a list of `[t, colour]` keys. Colours are linear and can be more than 1, so that bloom makes them glow. Alpha is from 0 to 1.
- A **vector** is `[x, y, z]`. A 2D file can give `[x, y]`.

### Emitter fields

| Field | Form | Default | Check |
| :--- | :--- | :--- | :--- |
| `name` | string | necessary | `[A-Za-z][A-Za-z0-9_-]*` |
| `emitting` | bool | `true` | |
| `max` | integer | 256 | 1 to 16384 |
| `rate` | particles each second | 0 | 0 or more |
| `rate_per_unit` | particles for each world unit that the emitter moves | 0 | 0 or more |
| `bursts` | list of `{ "time", "count" }` | `[]` | `time` 0 or more and less than `duration`, `count` 1 to `max` |
| `duration` | seconds | no end | more than 0 |
| `loop` | bool | `false` | needs `duration` |
| `prewarm` | seconds | 0 | 0 to 10 |
| `lifetime` | range, seconds | necessary | more than 0 |
| `emission_shape` | object, see below | `{ "kind": "point" }` | |
| `axis` | vector | `[0, 0, 1]` | not zero |
| `direction` | vector | `[0, 1, 0]` | not zero |
| `spread_degrees` | number | 0 | 0 to 180 |
| `speed` | range | 0 | 0 or more |
| `inherit_velocity` | number | 0 | 0 to 1, `space: world` only |
| `gravity` | vector | `[0, 0, 0]` | |
| `drag` | each second | 0 | 0 or more |
| `radial_acceleration`, `tangential_acceleration` | number | 0 | |
| `size` | life value | 0.1 | more than 0 at the start |
| `rotation_degrees` | range | 0 | |
| `spin_degrees` | life value, degrees each second | 0 | |
| `color` | gradient | `[1, 1, 1, 1]` | rgb 0 or more |
| `alpha` | curve | none | 0 to 1 |
| `emissive` | number | 1 | 0 or more |
| `draw` | `{ "kind", "stretch" }` | `{ "kind": "billboard" }` | see below |
| `image` | image path | none | |
| `shape` | `quad`, `circle`, `ring`, `diamond`, `triangle` | `circle` | not with `image` |
| `filter` | `smooth` or `pixelated` | `smooth` | `image` only |
| `flipbook` | object, see below | none | `image` only |
| `blend` | `add` or `alpha` | `alpha` | |
| `space` | `local` or `world` | `local` | |
| `soft_distance` | world units | 0 (hard edges) | 0 or more |

Each number must fit in an f32.

### Emission shapes

The scale of the entity also scales the shape, so a ring on an entity with a non-uniform scale is an ellipse.

| `kind` | Fields | 3D | 2D |
| :--- | :--- | :--- | :--- |
| `point` | none | the origin | the origin |
| `sphere` | `radius` | in the ball | in the disc |
| `sphere_surface` | `radius` | on the sphere | on the circle |
| `box` | `extents` (half sizes) | in the box | in the rectangle |
| `ring` | `radius`, `thickness` | in the plane at a right angle to `axis` | in the screen plane |

### Draw kinds

- `billboard` is a quad that faces the camera and turns with its rotation.
- `velocity` is a streak along the velocity. Its length is `size + |velocity| * stretch`. `stretch` is more than 0, and 1 when it is absent. A particle at rest draws as a billboard.
- `flat` is a quad in the X and Y axes of the emitter.
- `ribbon` is one strip through the live particles of the emitter, from the oldest to the newest. Use it with `rate_per_unit` and `space: world` for a trail behind a moving entity. A shape gives the profile across the strip. An image maps along the full strip.

In 2D, `billboard` and `flat` are the same flat quad.

### Flipbooks

`{ "columns", "rows", "frames", "fps", "start_frame", "random_start" }` plays the cells of `image` from left to right and from top to bottom.

- `frames` is 1 to `columns * rows`. All the cells are frames when it is absent.
- With `fps` (more than 0, at most 1000), the frames loop at that rate. With no `fps`, they play one time over the life of the particle.
- `start_frame` is the first frame. `random_start: true` gives each particle a random first frame.

## Levels and targets

- **Full** draws each emitter with one instanced draw, with bloom, fog and soft edges.
- **Standard** draws the same particles. Its scene is 8-bit, so bright particles have weaker bloom halos. It has soft edges only with MSAA off. With MSAA and a soft effect, it writes one warning for each effect file and draws hard edges. Use FXAA on Standard for soft edges.
- **Basic** draws the particles on the CPU, with no soft edges.
- **The browser** uses Standard on WebGL2, Full on WebGPU and Basic on a 2D canvas.

A saved effect file changes the running game on the desktop. The live particles stay when the emitter names stay the same.

## Sources

The design and the code come from Godot `CPUParticles3D`, bevy_hanabi, bevy_firework, bevy_enoki and THREE.MeshLine. [THIRD_PARTY.md](../THIRD_PARTY.md) gives each source, its license and the Phi files that use it.

The soft edges use the idea of T. Lorach, "Soft Particles", NVIDIA, 2007. Phi copies no code from the paper.
