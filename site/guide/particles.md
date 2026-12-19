---
title: Add particle effects
---

# Add particle effects

A particle effect is a text file (`.vfx`) in `assets/`. An entity plays it with a `particles` component. The same file works in 2D and 3D scenes, on all render levels and in the browser.

The files on this page are the files of `examples/particle_gallery`. CI draws its two scenes on the desktop and in Chrome, so the files are always correct for this version of Phi. Run it with `phi run examples/particle_gallery`, and press Space or the North button of a gamepad to change between the 3D scene and the 2D scene.

## Put an effect on an entity

Give the entity a `particles` component with the path of the effect file:

```json
{
  "name": "Fire",
  "transform3d": { "position": [1, 0.1, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
  "particles": { "effect": "assets/effects/fire.vfx" }
}
```

In a 2D scene, use a `transform2d` in place of the `transform3d`. The effect plays when the scene starts. Run `phi types` after you add an effect file, so that TypeScript knows the effect path and the names of its emitters.

## Sparks on a ring

An effect file has a list of emitters. Each emitter has a name and a `lifetime`. The other fields have defaults.

<<< ../../examples/particle_gallery/assets/effects/ring-sparks.vfx{json}

- `emission_shape` puts each new particle on a ring, and `tangential_acceleration` pushes it around the ring.
- `size` is a start value times a curve over the life of the particle, so each spark gets smaller.
- Colour values more than 1 glow with bloom. `blend: add` adds the light of each spark.
- `prewarm` runs the effect for one second before the first frame, so the ring is full at the start.

## A smoke column with a flipbook

<<< ../../examples/particle_gallery/assets/effects/smoke-column.vfx{json}

- `image` with a `flipbook` plays the cells of a sprite sheet over the life of each particle. The smoke sheet has 4 columns and 2 rows.
- `blend: alpha` draws the smoke over what is behind it, far to near.
- `soft_distance` fades the smoke where it meets the floor, so it shows no hard line. Soft edges need Full, or Standard with MSAA off.

## Fire with bloom

One effect can have more than one emitter. The fire has flames and embers.

<<< ../../examples/particle_gallery/assets/effects/fire.vfx{json}

- The flames use a colour gradient from yellow to red. The gradient keys are `[t, colour]`, with `t` from 0 at birth to 1 at death.
- The embers use `draw: velocity`, so each one is a streak along its movement.

## A ribbon behind a moving entity

<<< ../../examples/particle_gallery/assets/effects/trail.vfx{json}

- `rate_per_unit` spawns particles for each unit that the entity moves, so a fast move gives no gaps.
- `space: world` keeps each particle where it was spawned, so the particles stay behind the entity.
- `draw: ribbon` joins the particles into one strip.

A script moves the entity on a circle:

<<< ../../examples/particle_gallery/scripts/Orbit.ts

## Control an effect from a script

Get the `Particles` of an entity with `get(Particles.of(path))`. It can play, stop and restart the effect, change the values of an emitter and spawn bursts. See [`phi-engine/particles`](/reference/particles/) for the full API.

`docs/PARTICLES.md` in the repository gives each field of an effect file, with its default and its limits.
