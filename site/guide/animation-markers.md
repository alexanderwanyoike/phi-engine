---
title: Time events to animation frames
---

# Time events to animation frames

A marker is a name at a time in a clip, such as `contact` at 0.15 seconds of `Punch`. When the clip clock passes the marker, your script gets a callback. Use markers for hit frames, footsteps, sounds and particles, so a change of the clip timing needs no script change. Markers work the same in 3D and in a 2D side view, on all three rendering levels and without a window.

The files on this page are the files of `examples/animation_gallery`. Run it with `phi run examples/animation_gallery`, and press Space or the North button of a gamepad to change between the 3D scene and the side view.

## Put markers in a scene or prefab file

Give the model placement an `animator` field. Its `markers` key holds the clips of the placed model. Each clip holds marker names, and each name has one time or a list of times in seconds. The animation gallery keeps its fighter in a prefab:

<<< ../../examples/animation_gallery/prefabs/fighter.pfb{json}

The clips of another file, which you play with the `from` option, go under `clip_files`, keyed by the file path. Phi checks the markers when it loads the file. A clip that is not in the model, a time outside the clip, an empty name and a time that repeats give an error with the file and the JSON path of the value.

Run `phi types` after you change markers. Then TypeScript knows the marker names of each model and the clips that have each name.

## Run code at a marker

Call `onMarker(name, callback)` on the Animator in `onStart()` of a component. The callback gets a frozen event with `name`, `clip`, `clipFile`, `layer`, `time` and `weight`. The gallery fighter walks on the base and punches on an `upperBody` layer. A step plays a sound. A contact bursts sparks and flashes a light at the fist:

<<< ../../examples/animation_gallery/scripts/Fighter.ts

A callback runs in the fixed step in which the clock passes the marker, after the animation step. A `play()` in a callback starts in the next fixed step. A callback goes away with its component. A second `onMarker` with the same name from the same component replaces the first one.

## Layers and weight

Each layer fires the markers of its main clip. `marker.layer` gives the layer name, or `null` for the base. `marker.weight` is the clip weight times the layer weight, from 0 to 1. A crossfade fires the new clip at its fade-in weight, and the old clip fires nothing. A layer at weight 0 still fires with weight 0, so check the weight when a quiet event must not play, as the fighter does for its steps.

## Move a marker with an agent

An agent finds and moves a marker with no display. Start the game with `phi run <project> --mcp`, then:

1. Call `animation_play_clip` and `playtest_step_frames` to play the clip one step at a time.
2. Read `passed_markers` from `animation_get_state`. It gives the markers of the last fixed step.
3. Call `animation_set_markers` with the new times. They apply from the next fixed step.
4. Save the change. `scene_export_json` writes the markers of a model in the scene. `prefab_export_json` with the prefab path and the instance id writes the markers of a model in a prefab, and changes only the `animator` fields of the file.

The same calls are in the CLI as `phi rpc markers`, `phi rpc set-markers` and `phi rpc export-prefab`.

## Rules of the clock

| Case                                    | Result                                                                                                          |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Speed 0, or a clip of length 0          | Nothing fires.                                                                                                  |
| A fast looped clip                      | One event for each pass of the marker in the step.                                                              |
| A play with a time                      | The skipped range fires nothing. A marker at exactly the new time fires in the next step.                       |
| A replay of a clip that still plays     | The clock keeps its time, so nothing fires two times.                                                           |
| A restart at 0                          | The marker at 0 fires.                                                                                          |
| A pose from an agent                    | The pose does not move the clock, so nothing fires.                                                             |
| A layer stop                            | The layer fires nothing while it fades out.                                                                     |
| A pause or a loading hold               | No fixed step runs, so nothing fires, and no late markers fire after it.                                        |
| A long frame                            | Each fixed step fires its own markers. Phi drops whole steps above eight, and the clock does not move for them. |
| A clip file reloads with a shorter clip | A marker after the new end does not fire, and Phi gives one warning.                                            |
| A scene load                            | The events of the old scene are cleared.                                                                        |

Two markers in one step come in clock order. Two markers at the same time come in name order.
