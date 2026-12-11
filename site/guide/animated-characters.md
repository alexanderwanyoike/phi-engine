---
title: Animate a 3D character
---

# Animate a 3D character

Phi loads skins and animation clips from glTF 2.0 files. All three rendering levels draw the same animated pose. The animation clock runs in fixed updates, with render interpolation between updates.

## Prepare the model

Export a `.glb` or `.gltf` file with these properties:

| Property          | Requirement                                                                                                        |
| ----------------- | ------------------------------------------------------------------------------------------------------------------ |
| Units             | Metres, with local and inherited skeleton root scales of 1.                                                        |
| Skins             | One skin for each model, with at most 256 joints in a skin.                                                        |
| Weights           | At most four bone weights per vertex. The weights add up to 1.                                                     |
| Bone names        | Unique names for attachments. Keep the same name paths from the scene root to the bones in files that share clips. |
| Clip names        | Give every animation a different name.                                                                             |
| Locomotion        | Make clips in place. Phi plays root motion as the file gives it.                                                   |
| Key interpolation | Use LINEAR for dense motion. STEP holds each key until the next one.                                               |
| Meshes            | Triangle lists, without morph targets.                                                                             |

Check the file before you place it:

```bash
phi asset inspect assets/models/character.glb
```

The report gives the skins, bone tree, mesh counts, clip lengths, key counts, sampling rates, interpolation modes and horizontal root motion. It gives warnings for preparation problems, including skeleton root motion greater than 0.05 m. Rigid animated meshes with no skin do not get skeleton preparation warnings. A file with too many joints or weights does not load. Phi normalizes weights that do not add up to 1.

Run `phi types` after you add or change model files. The generated names let TypeScript check the model and clip names.

## Place and play a model

Put the model under an entity that has a script. For example, give a character entity a child named `body`:

```json
{
  "name": "body",
  "model": "assets/models/character.glb"
}
```

Get the Animator of that model root with `get(Animator.of(modelPath))`. Use `play(clip, options)` to play a clip. Set `loop: true` to repeat it, `speed: 0` to hold it, or `time` to start at a specified time in seconds. Give a `crossfade` greater than 0 in seconds to blend a change of clip. Play the same active clip to keep its time. Play a finished clip that does not loop to start it at 0. A positive crossfade blends from its end pose. For a clip that does not loop, check `finished` or call `play()` only once.

The browser test project uses two models and holds different poses until the player presses Space. The same script runs on the desktop.

<<< ../../tests/web/fixtures/animation/scripts/index.ts

Read `animator.time`, `animator.length` and `animator.finished` to check the state of a clip. A second file can supply a clip if its bone name paths match the model. Load it with `Assets.preload()` before play, then give its path in the `from` option. A clip-only GLB can contain the skeleton and clips without a mesh. During a reload, the last good clips remain usable. If the reload changes the joint count or order, the engine skips the skin and gives a warning. Load the scene again to use the new bone bindings.

## Attach an object to a bone

Add an entity next to the model in the scene or prefab. Give it `bone_attachment` with the sibling model name and bone name:

```json
{
  "name": "attachment",
  "bone_attachment": { "model": "body", "bone": "Hand" }
}
```

The entity's local 3D transform gives the offset from the bone. It follows the animated bone, including during interpolation. A mount cannot have a 2D transform, body or character body. When the model despawns, its mounts and their children also despawn.

## Check the pose without a window

Start the game with `phi run <project> --mcp`. Use `scene_list_entities` to find the model root, then call `animation_play_clip` with its ID, clip name, time in seconds and zero speed. Call `render_capture_viewport` to save the pose. Do not step the game.

For 2D games, use sprite sheet animation instead of skeletal animation.
