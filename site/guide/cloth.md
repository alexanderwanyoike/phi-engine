---
title: Add cloth
---

# Add cloth

Cloth makes a grid of bones of a 3D model move as a soft body, for a scarf, a tail, a cape or a flag. The first rows follow the model, and the other rows swing, hang and touch the hit boxes of the model. This page gives a character two tails that touch its torso and each other. Then the character runs, stops and goes back to the start.

The code on this page is the code of the project in `tests/guides/cloth`. CI plays it on the desktop and checks each step. The project uses the cloth character of the engine tests, which the test writes to `assets/models/runner.glb`. To play it in a copy of the Phi repository, run `cargo test -p phi_engine --test guide_cloth` one time, then `phi run tests/guides/cloth`.

## Turn on cloth

Cloth is a plugin. Turn it on in `phi.toml`, and give the hit boxes and the cloth a collision layer each:

<<< ../../tests/guides/cloth/phi.toml#cloth{toml}

The hit boxes need the ragdoll plugin. A rig with only cloth, such as a flag, needs only `cloth = true`.

## Make the grid

A piece of cloth is a list of bones of the model, in rows. Row 0 is at the collar. `bones[row * columns + column]` is the bone of that row and column, so the list has a whole number of rows. The first `pinned_rows` rows follow the model, and the other rows are free. Put the `cloth` list in the `physics_rig` of the model, next to the `parts`:

<<< ../../tests/guides/cloth/prefabs/runner.pfb{json}

Each tail of this model has 5 rows of 3 bones, and 2 rows are pinned. A tail of a game character can have 31 rows of 3 bones. Each piece has a stretch stiffness, a bend stiffness, a damping and a mass with good defaults. [The cloth list](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/ARCHITECTURE.md#the-cloth-list) gives each field and its default.

## What touches what

A contact needs the mask of each side to have a layer of the other side:

| Pair                                     | Masks                                                                 | Contact                       |
| ---------------------------------------- | --------------------------------------------------------------------- | ----------------------------- |
| Tail and torso                           | The mask of the tail has `parts`, and the mask of the rig has `cloth` | Yes                           |
| Tail and tail                            | The mask of each tail has `cloth`                                     | Yes                           |
| Part and part                            | The mask of the rig does not have `parts`                             | No                            |
| Tail and the character body of its model | Cloth never touches it                                                | No, with all layers and masks |

A load error tells you when a mask of a piece names the layer of the parts and the mask of the rig has no layer of the piece.

Keep the free rows outside each part that the cloth touches. Free rows inside a light limp part push it around, and it does not come to rest. If a small part, such as a neck, has free rows inside it, make its shape smaller, or pin those rows with a larger `pinned_rows`.

## Characters far from the camera

For a character far from the camera, remove `cloth` from the mask of the tails. The tails then touch the torso and not each other, and the contact of the two tails is a large part of the cost of cloth. On a laptop with an Intel Core i5-11400H, a fixed step of a scene with one character and two tails of 93 bones each took 2.4 ms when the tails touched each other, 1.9 ms with the mask `["world", "parts"]` on the tails and 0.8 ms with no cloth (release build, with no window).

## Look at the debug lines first

If a grid looks wrong, turn on the debug view with `debug_view = true` under `[physics]` in `phi.toml`. It draws each edge of each piece of cloth that runs. The edges of the pinned rows are light yellow green, and the edges of the free rows are dark yellow green. A wrong `columns` with the same number of bones, such as 5 in place of 3 for the tails of this page, passes the checks. The light lines then go over the wrong bones, and not only along the pinned rows.

## Run, stop and go back

Move the character in `onFixedUpdate()`. The tails trail behind it in the run, and swing onto the torso when it stops:

<<< ../../tests/guides/cloth/scripts/Runner.ts#run

A teleport of the character needs no cloth call. Reset the interpolation of the character body, and the cloth below it moves with it and keeps its shape:

<<< ../../tests/guides/cloth/scripts/Runner.ts#respawn

Without the reset, the jump is a motion, and the tails stretch after the character. A model with no body above it, such as a flag on a pole that a script moves, cannot teleport its cloth. Turn the piece off and on in the same phase. It then starts again from its rest shape at the new place.

A piece of cloth that does not move can sleep. At a very small model scale, a still piece can sleep in the air before it hangs.

## Next steps

- Read [Cloth](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#cloth) in the scripting notes to turn a piece off and on, tune it and reset it from a script, and for the errors of each call.
- Read [Teleport a Body](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/SCRIPTING.md#teleport-a-body) for the bodies that can teleport.
- An agent reads and changes cloth with the MCP tools `cloth_get_state` and `cloth_set`. See [Turn off, tune and reset cloth](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/MCP_SPEC.md#turn-off-tune-and-reset-cloth).
- Read [Physics rigs and ragdolls](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/PHYSICS_RIGS.md#cloth) for the rules of cloth on hit boxes and in saved files.
