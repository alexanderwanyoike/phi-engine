# Agentic MCP Specification (`phi_mcp`)

Phi Engine is built to be **first-class controllable by AI agents** via the **Model Context Protocol (MCP)** over JSON-RPC 2.0 (`stdio` or local TCP).

## Core Principle

Every visual editor action maps to a `phi_scene::SceneCommand`. Every audio action maps to a `phi_audio::AudioCommand`. The save tools use the `phi_storage::Storage` of the game. The settings tools use the `phi_storage::SettingsActions` of the game, as the scripts do. `phi_mcp` exposes those exact commands as MCP tools, plus visual inspection (`render_capture_viewport`) and deterministic playtesting (`playtest_inject_input`, `playtest_step_frames`).

## Available MCP Tools (v0.1)

| Tool Name | Purpose |
| :--- | :--- |
| `engine_get_state` | Returns frame count, elapsed time, entity count, camera state, the current `PostProcessSettings` and the current `Environment`. The `environment` also gives `sky` (`"gradient"` or `{ "material", "params" }`), `sky_light_file` (`{ "diffuse", "specular" }` or `null`) and `sky_state`. A sky light file that Phi cannot write as paths makes `sky_light_file` `null` and `sky_state` `failed` with the error. `sky_state` is `null` for the gradient, or `{ "state": "loading" }`, `{ "state": "ready" }` or `{ "state": "failed", "error": "..." }` from the load state of the sky files. A sky material of a wrong kind is `failed` as soon as its file loads, also while the images of its params still load. When the sky files loaded, a sky shader error with its file and line, or a param name that the shader does not have, with the material file and the known names, is `failed` from the material states of the renderer. When Phi cannot write the live sky as a file, `sky` is `null` and `sky_state` is `failed` with the error. Each camera state gives its named `layers` list if it does not draw all layers. |
| `scene_list_entities` | Lists all entities in the active world (RPC method `scene.list`) with IDs, names, tags, the `parent` ID (null for a root), the child IDs in `children`, in child order, `prefab` (the file) on the root of a prefab instance, `hidden` on an entity with `Hidden`, 2D and 3D transforms, `world_transform2d` and `world_transform3d`, sprite settings, optional physics components, the `joint` of a body, `animator` on model roots and `particles` in the form of the scene file. `transform2d` and `transform3d` are local to the parent. The world transforms have the same fields and the values of `worldTransform2d` and `worldTransform3d` of a script. They are correct directly after a change, with no step between, and do not use the render interpolation. |
| `scene_get_tree` | Lists the same entities (RPC method `scene.tree`), with the root IDs in `roots`. CLI: `phi rpc tree`. |
| `scene_set_parent` | Puts an entity and the tree below it under another entity, as the last child, or makes it a root (RPC method `scene.set_parent`, `SceneCommand::SetParent`). Give `id` and `parent`, an ID or null. `keep_world` is `true` by default, as in `setParent()` of a script, and keeps the world transform. `false` keeps the local transform, so the entity moves with its new parent, and a body teleports. A parent in the tree of the entity gives `-32000`, such as `entity 8 is in the tree of entity 3, so it cannot be its parent`. An entity or a parent that is gone also gives `-32000`, and an error changes nothing. A 2D entity can be under a 3D parent, but it does not move with it (see [World Transforms](ARCHITECTURE.md#world-transforms)). The scripts do not get the new parent in `entity.parent`, but their world transforms are correct. CLI: `phi rpc set-parent <id> <parent-id or none> [--keep-world <true or false>]`. |
| `scene_set_world_position` | Moves an entity to a position in the world (RPC method `scene.set_world_position`, `SceneCommand::SetWorldPosition`). Give `id` and `position`, `[x, y]` for a 2D transform or `[x, y, z]` for a 3D transform. Phi calculates the local position under the parent, and the local rotation and scale do not change. A body teleports, as with `scene_update_entity`. An entity with no transform of that kind gives `-32000`, such as `entity 3 has no 2D transform`. |
| `animation_play_clip` | Plays a glTF clip (RPC method `animation.play`). Give `id` and `clip`. Optional: `from` (a model file in assets/), `crossfade` in seconds (0 by default), `speed` (1 by default, 0 holds the clip), `loop` (false by default), `time` in seconds and `layer` (the base by default). Gives the AnimatorState. The next capture shows the pose at an explicit time without stepping. |
| `animation_get_state` | Reads the AnimatorState (RPC method `animation.state`). Give the model root `id`. `passed_markers` lists the markers of this animator that the last fixed step passed, with `name`, `clip`, `from`, `layer` (null for the base), `time` and `weight`. The state has no `passed_markers` when no marker passed, also before the first fixed step after a scene load. |
| `animation_get_markers` | Reads the markers of an animator (RPC method `animation.markers`). Give the model root `id`. Gives `markers` by clip name, `clip_files` by file and clip name, and `source`. `source` gives the `file` and the JSON path `node` of the placement that gave the markers. `file` is the prefab file, or the scene file, or null for a scene with no file. A model that no scene or prefab placed has a `source` of null. |
| `animation_set_markers` | Replaces all the markers of one clip (RPC method `animation.set_markers`, `SceneCommand::SetAnimationMarkers`). Give `id`, `clip` and `markers`, a map of names to a time or a list of times in seconds. An empty map removes the markers of the clip. Optional: `from`, the model file of the clip (the placed model by default). With `from`, the call waits for the file, as `animation_play_clip` does. The checks are those of a scene load, and a bad value changes nothing. Gives the markers as `animation_get_markers` does. |
| `animation_set_layer` | Adds a layer or changes it (RPC method `animation.set_layer`). Give `id` and `layer`. Optional: `bones` (bone names, needed for a new layer) and `weight` from 0 to 1 (1 for a new layer). Gives the AnimatorState. |
| `animation_stop_layer` | Stops the clip of a layer (RPC method `animation.stop`). Give `id` and `layer`. Optional: `crossfade` in seconds (0 by default). With 0, the next capture shows the pose below without stepping. Gives the AnimatorState. |
| `particles_set` | Puts an effect file on an entity, or changes its `Particles` (RPC method `particles.set`, `SceneCommand::SetParticles`). Give `id`. Optional: `effect` (a `.vfx` file in assets/), `playing`, `tint` (`[r, g, b, a]`), `seed`, `despawn_when_done` and `reset`. A value that is not given keeps its value. `reset: true` removes all emitter values of the entity before the other fields, also for emitter names that the effect does not have, so the error of an unknown emitter name clears at the next step. The live particles stay. Without `effect`, the entity must have `Particles`. A new effect drops the emitter values of the old effect, and a new effect or a new seed plays the effect from the start. `playing: true` on a finished effect also plays it from the start, so a one-shot burst can play again. A stopped effect is finished when all its particles died, so a stop and then a play after that time also start the cycle again, with the bursts at time 0, the prewarm and the duration. The call waits until the effect file loads, and an effect that never loaded gives its load error. Gives `{"kind": "updated", "id": ...}`. |
| `particles_clear` | Removes the live particles of an entity at the next step (RPC method `particles.clear`, `SceneCommand::ClearParticles`). Give `id`. The effect plays on. |
| `particles_set_emitter` | Changes the values of one emitter for one entity (RPC method `particles.set_emitter`, `SceneCommand::SetParticleEmitter`). Give `id` and `emitter`. `set` takes the emitter fields of an effect file except `name`, such as `{"rate": 20, "emitting": false}`, and merges them over the values of the entity. `reset: true` removes the values of the entity before `set`. Live particles stay. A new `space` moves them into that space, so they stay where they draw. A bad value gives the path and message of an effect file, such as `set.spread_degrees: needs a value from 0 to 180. It got 200.` |
| `particles_burst` | Spawns `count` particles of one emitter at the next step, also when the emitter does not emit (RPC method `particles.burst`, `SceneCommand::BurstParticles`). Give `id`, `emitter` and `count` (1 or more). |
| `particles_get_state` | Reads the effect path and the state of the last step (RPC method `particles.state`). Give `id`. Gives `effect`, `playing`, `finished`, `emitters` (the `name`, `emitting` and live particle `count` of each) and `error`. The error is the load error of the effect file, with the file and the JSON path, or else of the first image of the effect, in path order, that did not load, or else the first emitter value that the effect could not take. After a failed reload the effect plays with the last good file, and the error stays until a save fixes the file. An effect that never loaded has no `emitters`, draws nothing and keeps its error. Before the first step, `emitters` is empty. |
| `particles_list_effects` | Lists each effect file that the game loaded (RPC method `particles.effects`). Each item gives `path`, `state` (`loading`, `ready` or `failed`), its `emitters` names, the entity IDs in `users`, and the load `error`. The state and the error include the images of the effect, as `Assets.state` does for scripts. Takes no parameters. |
| `physics_ray_cast` | Asks what a ray hits (RPC method `physics.ray_cast`, `phi_physics::RayQuery2D` or `RayQuery3D`). Give `dimension` (`2d` or `3d`), `from`, `direction` and `max_distance`. Optional: `mask`, `exclude` and `include_sensors`. Gives `hit`, or `null` with no hit. See [Ask the physics world](#ask-the-physics-world). |
| `physics_shape_cast` | Asks what a moving shape hits first (RPC method `physics.shape_cast`, `ShapeCastQuery2D` or `ShapeCastQuery3D`). Takes the fields of `physics_ray_cast` and `shape`. Gives `hit`, or `null` with no hit. |
| `physics_overlap` | Asks which entities a shape touches at a place (RPC method `physics.overlap`, `ShapeOverlapQuery2D` or `ShapeOverlapQuery3D`). Give `dimension`, `shape` and `position`. Optional: `mask`, `exclude` and `include_sensors`. Gives `entities`. |
| `physics_set_body` | Adds, changes or removes the body of an entity (RPC method `physics.set_body`, `SceneCommand::SetBody`). Give `id` and `body`, with fields of `body` in a scene file. `null` removes the body. A change on a bone with a part of a physics rig gives `-32602`, because the `physics_rig` field of the model owns it (see [Physics rigs](ARCHITECTURE.md#physics-rigs)). |
| `physics_set_collider` | Adds, changes or removes the 2D or the 3D collider of an entity (RPC method `physics.set_collider`, `SceneCommand::SetCollider2D` or `SetCollider3D`). Give `id`, `dimension` (`2d` or `3d`) and `collider`, with fields of `collider2d` or `collider3d` in a scene file. `null` removes the collider. A change on a bone with a part of a physics rig gives `-32602`, because the `physics_rig` field of the model owns it (see [Physics rigs](ARCHITECTURE.md#physics-rigs)). |
| `physics_set_character_body` | Adds, changes or removes the character body of an entity (RPC method `physics.set_character_body`, `SceneCommand::SetCharacterBody`). Give `id` and `character_body`, with fields of `character_body` in a scene file. `null` removes the character body. A change on a bone with a part of a physics rig gives `-32602`, because the `physics_rig` field of the model owns it (see [Physics rigs](ARCHITECTURE.md#physics-rigs)). |
| `physics_set_joint` | Adds, changes or removes the joint of a body (RPC method `physics.set_joint`, `SceneCommand::SetJoint`). Give `id` and `joint`, with fields of `joint` in a scene file. `null` removes the joint. A change on a bone with a part of a physics rig gives `-32602`, because the `physics_rig` field of the model owns it. See [Add and change a joint](#add-and-change-a-joint). |
| `physics_apply_impulse` | Pushes a dynamic body with an impulse (RPC method `physics.apply_impulse`, `SceneCommand::ApplyImpulse2D` or `ApplyImpulse`). Give `id` and `impulse`, with 2 numbers for a 2D body and 3 numbers for a 3D body. `at` is an optional point in the world with the same count of numbers. The body moves at the next fixed step. |
| `physics_settings` | Reads the physics settings of the running game (RPC method `physics.settings`, `phi_physics::PhysicsSettings`). Gives `gravity`, `gravity_2d`, `interpolation`, `debug_view` and `layers`. |
| `physics_set_settings` | Changes the physics settings of the running game (RPC method `physics.set_settings`). Give one or more of `gravity`, `gravity_2d`, `interpolation` and `debug_view`. `phi.toml` does not change. Gives all fields of `physics_settings`. |
| `ragdoll_start` | Starts a ragdoll on the physics rig of a model root (RPC method `ragdoll.start`, `SceneCommand::StartRagdoll`), as `PhysicsRig.startRagdoll()` of a script does. Give `id`. Optional: `strength` from 0 to 1 (0 by default, limp; above 0 each started part drives toward its clip pose) and `from`, the bone of a part, so only that part and the parts below it start. A second start sets the strength on all started parts. Gives the state of `ragdoll_get_state`. |
| `ragdoll_stop` | Stops the ragdoll of a model root (RPC method `ragdoll.stop`, `SceneCommand::StopRagdoll`). The started parts become kinematic, and their bones blend back to the clip in `blend` seconds (0.2 by default, as in a script). With 0, the clip pose is back at once. A stop in a blend can only make the blend shorter. Gives the state of `ragdoll_get_state`. |
| `ragdoll_get_state` | Reads the ragdoll of a model root (RPC method `ragdoll.state`). Give `id`. Gives `ragdoll` (`off`, `limp`, `powered` or `blending`), `settled`, `strength` (`null` with no powered part), `parts` in the order of the rig file, `source` and `file_error`. Each part has `bone`, the entity `id` and `kind` (`kinematic` or `dynamic`). A part with a ball has `angles` `{swing, twist}`, and a part with a hinge `angles` `{angle}`, in degrees from the rest pose of its joint in the part above, to a tenth of a degree, also for an animated part. `outside_limits` tells if they are past the limits of the joint. The joint solver lets a dynamic part go up to about 1 degree past its limit, so `outside_limits` can be true for a limp part at its limit. `source` gives the scene or prefab file and the JSON path of the placement, as in `animation_get_markers`. `file_error` is the last error of a reload of that file, or `null`. |
| `ragdoll_set_rig` | Gives a model root a new physics rig (RPC method `ragdoll.set_rig`, `SceneCommand::SetPhysicsRig`). Give `id` and `rig`, the `physics_rig` field of a scene file. The checks are those of a scene load, and a refused rig changes nothing. A new rig stops the ragdoll at once and makes new parts, and the same rig changes nothing. A piece of cloth that the new rig changes starts again with the new values and loses the values of `cloth_set`, and the other pieces stay as they are. A rig with a `cloth` list and no `parts` needs only the cloth plugin, so it works in a game with `ragdoll = false` and `cloth = true`. `scene_export_json` then writes the new rig. Gives the state of `ragdoll_get_state`. |
| `cloth_set` | Changes one piece of the cloth of a model root (RPC method `cloth.set`, `SceneCommand::SetCloth`), as `ClothPiece` of a script does. Give `id` and `cloth`, the name of the piece in the `cloth` list of the rig. Optional: `enabled`, `set` and `reset`. The command runs `reset`, then `set`, then `enabled`. `enabled` `false` gives the free bones of the piece to the clip, and `true` after `false` starts the piece again from its rest shape at the place of now. `set` takes `stretch_stiffness` and `bend_stiffness` (above 0 up to 1), `damping` (0 or more), `mass` (above 0, in kilograms, for the whole piece) and `mask`. A value that is not given keeps its value, and the values stay until a reset, also while the piece is off. `set` keeps the particles where they are. `reset` gives the piece the values of the rig file. Gives the state of `cloth_get_state`. |
| `cloth_get_state` | Reads the cloth of a model root (RPC method `cloth.state`). Give `id`. Gives `pieces` in the order of the `cloth` list of the rig, `source` and `file_error`. Each piece has `name`, `enabled`, `values` (the values of now, with the values of `cloth_set`) and `file` (the values of the rig file), each with `stretch_stiffness`, `bend_stiffness`, `damping`, `mass` and `mask`. A piece with no `mask` in the file has the mask of the rig in `values` and `null` in `file`. `source` and `file_error` are those of `ragdoll_get_state`. |
| `audio_state` | Reads the audio mix (RPC method `audio.state`). Takes no parameters. Gives `output` (`device`, `waiting_for_press` in a browser before the first press, or `none` with no device), `volume` (the master volume), `buses` and `sounds`. Each bus of `[audio.buses]` of `phi.toml` gives `name`, `volume`, `muted` and `fade` (`{ "to", "seconds_left" }`, or `null`). Each sound that waits, plays or stops with a fade gives `id`, `path`, `bus` (`null` for no bus), `volume`, `output_volume`, `state` (`waiting`, `playing` or `stopping`), `loop` and `seconds` of play on the frame clock. `output_volume` is the volume after the bus, the mute and the master volume, so a sound at 0.8 on a bus at 0.5 gives 0.4. |
| `audio_play` | Plays a WAV or Ogg file of `assets/` (RPC method `audio.play`, `phi_audio::AudioCommand::Play`). Give `path`. Optional: `bus` (a bus of `phi.toml`), `volume` (1 if not given), `loop` and `fade_in_seconds`. A sound with no bus uses only its volume and the master volume. The call waits until the file loads, and a file that does not load gives its load error. Gives `{ "id": ... }`. |
| `audio_stop` | Stops a sound (RPC method `audio.stop`, `AudioCommand::Stop`). Give `id`. Optional: `fade_seconds`. With a fade, a sound that plays is `stopping` until the fade ends. A sound that did not start yet (`waiting`) ends at once, also with a fade. A second stop with a fade does nothing, and a stop with no fade ends the sound at once. Gives the new audio state. |
| `audio_set_sound_volume` | Sets the volume of a sound (RPC method `audio.set_sound_volume`, `AudioCommand::SetSoundVolume`). Give `id` and `volume`. Optional: `seconds`, the fade time (0 sets the volume at once). A stopping sound keeps its stop fade. Gives the new audio state. |
| `audio_set_volume` | Sets the master volume (RPC method `audio.set_volume`, `AudioCommand::SetVolume`). Give `volume`. Gives the new audio state. |
| `audio_set_bus` | Changes a bus (RPC method `audio.set_bus`, `AudioCommand::SetBus`). Give `bus`. Optional: `volume`, `muted` and `seconds`, the fade time of `volume` (0 sets it at once). A mute keeps the volume of the bus. A value that is not given keeps its value. Give `volume`, `muted` or both, and give `seconds` only with `volume`. Else the call changes nothing and gives `-32602`, such as `audio.set_bus (in MCP audio_set_bus) needs volume or muted, such as {"bus": "music", "volume": 0.5}.` Gives the new audio state. |
| `audio_stop_bus` | Stops all sounds of a bus, also the sounds of scripts (RPC method `audio.stop_bus`, `AudioCommand::StopBus`). Give `bus`. Optional: `fade_seconds`. Each sound stops as with `audio_stop`, so a sound that did not start yet ends at once. Gives the new audio state. |
| `saves_list` | Lists the saves of the player (RPC method `saves.list`, `phi_storage::Storage`). Takes no parameters. Gives `saves` and `unlisted`. Each save gives `file`, `slot`, `version`, `size` (the bytes of the JSON text of its data) and `state`. The state is `new`, `loaded`, `recovered`, `newer`, `saving`, `saved` or `failed`, as in [SCRIPTING.md](SCRIPTING.md#save-the-data-of-the-player), and `failed` also gives a `reason`. `version` and `size` are `null` if the game cannot use the data. `unlisted` has each save folder that Phi could not list, as `file` and `reason`. There, a `file` of `null` means all saves of the game. CLI: `phi rpc saves-list`. |
| `saves_read` | Reads one slot (RPC method `saves.read`). Give `file`. Optional: `slot` (`main` if not given). Gives the fields of `saves_list` and `data`. A slot that the game cannot use, or that has no data, gives `null` as its `data`. The data is as in the save, before the upgrade steps and the defaults of the game. CLI: `phi rpc saves-read <file> [--slot <slot>]`. |
| `saves_write` | Replaces the data of one slot (RPC method `saves.write`). Give `file`, `version` and `data` (an object or an array). Optional: `slot`. A script loads the data in the next step of the game. The write has the checks of `SaveFile.save()`. Gives the fields of `saves_list`. CLI: `phi rpc saves-write <file> --version <n> --data '<json>' [--slot <slot>]`. |
| `saves_delete` | Deletes the data of one slot with its backup (RPC method `saves.delete`). Give `file`. Optional: `slot`. A script sees an empty slot in the next step of the game. Gives the fields of `saves_list`. CLI: `phi rpc saves-delete <file> [--slot <slot>]`. |
| `settings_state` | Reads the settings of the player (RPC method `settings.state`). Takes no parameters. Gives `settings` and `save_state`. `settings` has the values that a save writes, with the names of [the settings file](RENDERING.md#the-settings-file). A display change that waits for a confirm is not in them. `save_state` gives the `state` of the last save in this run, which is `none`, `saving`, `saved` or `failed`, and `failed` also gives a `reason`. CLI: `phi rpc settings-state`. |
| `settings_set` | Sets the text scale or the vibration strength of the player, or both (RPC method `settings.set`). Give `text_scale`, from 1 to 2, `vibration`, from 0 (off) to 1, or both. A call with neither gives `-32602`, such as `settings.set (in MCP settings_set) needs text_scale or vibration, such as { "vibration": 0.5 }`. The scripts and the picture get the values in the next step of the game, and a new strength changes the pulses that play now. A value out of range changes nothing, also when the other value is correct, and gives `-32602`, such as `invalid settings.set params: /text_scale must be between 1.0 and 2.0.` It changes no file, so call `settings_save` to keep the values. `render_set_display`, `render_set_graphics`, `render_level`, `audio_set_volume` and `audio_set_bus` change the other settings. Gives the fields of `settings_state`. CLI: `phi rpc settings-set [--text-scale <n>] [--vibration <n>]`. |
| `settings_save` | Saves all settings of the player (RPC method `settings.save`), as `Settings.save()` of a script does. Takes no parameters. The next start of the game uses them. A save that the store refuses gives `-32000` with the reason. Gives the fields of `settings_state`. With a file, `save_state` is first `saving`. Call `settings_state` until it is `saved`, or `failed` with the reason. The answer of `settings_save` can also have `failed`. See [Test the settings of the player](#test-the-settings-of-the-player). CLI: `phi rpc settings-save`. |
| `settings_reset` | Gives each setting the value that the game has with no saved settings (RPC method `settings.reset`), as `Settings.reset()` of a script does. Takes no parameters. It changes no file. A change of the window mode, the window size or the monitor waits for a confirm. The answer then also has `display`, with `change`, `seconds_left`, `next` and `current`, as in [Change the display](#change-the-display). Until the confirm, `settings` has the old window values. To keep all values, call `render_confirm_display` first and then `settings_save`. With no change that waits, call only `settings_save`. Gives the fields of `settings_state`. CLI: `phi rpc settings-reset`. |
| `input_vibration` | Reads the gamepad vibration (RPC method `input.vibration`, `phi_input::Vibration`). Takes no parameters. Gives `status`, `motors` and `pulses`. `status` is `ready`, `off`, `no-gamepad`, `no-motors` or `unsupported`, as `Input.vibration` of a script gives it. `motors` has the levels `low` and `high` now, after the strength of the player. `pulses` has the last 256 pulses, oldest first. Each pulse has `step` (the fixed step of the call), `low`, `high` and `seconds` before the strength of the player, and `status` at the call. An app with no input plugin gives `-32000`. CLI: `phi rpc vibration`. |
| `input_vibrate` | Plays a pulse on the active gamepad (RPC method `input.vibrate`), as `Input.vibrate()` of a script does. Give `seconds`, more than 0 and at most 5, and `strength`, or `low` and `high`, each from 0 to 1. A wrong value plays nothing and gives `-32602`. A value out of range gives the field and the limits, such as `invalid input.vibrate params: /strength must be between 0.0 and 1.0.` A strength with a level, or one level alone, gives the rule of the script error, such as `input.vibrate (in MCP input_vibrate) needs one strength or a low and a high level, not both, such as { "strength": 0.5, "seconds": 0.2 } or { "low": 0.8, "high": 0.2, "seconds": 0.2 }`. An app with no input plugin gives `-32000`. The pulse goes into the log, but the motors move only while the game window has the focus. Gives the fields of `input_vibration`. CLI: `phi rpc vibrate --strength <n> --seconds <s>`, or `--low <n> --high <n>` in place of `--strength`. |
| `input_stop_vibration` | Stops all pulses on the gamepad (RPC method `input.stop_vibration`), as `Input.stopVibration()` of a script does. Takes no parameters. An app with no input plugin gives `-32000`. Gives the fields of `input_vibration`. CLI: `phi rpc stop-vibration`. |
| `scene_spawn_entity` | Spawns a new entity with name, tag, `parent` (an ID; the transform is then local to it), position, scale, rotation, shape (`quad`, `circle`, `ring`, `diamond`, `triangle`), `shape_half_size` (the half size of the shape at a scale of 1, default 1, a number above 0), RGBA color, and HDR `emissive` glow intensity. `scene_spawn_mesh3d` also takes `parent`. |
| `scene_spawn_spot_light` | Creates a spot light entity (RPC method `scene.spawn_spot_light`). Give an optional `name`, `tag`, `position` and `rotation` (three XYZ Euler angles in radians) and the required `light` object. The light points along local negative Z. |
| `scene_set_spot_light` | Sets a spot light on an existing entity (RPC method `scene.set_spot_light`). Give `id`, the full `light` object, and optional `position` and `rotation`. The light object has `color` (linear RGBA object), `intensity`, `range`, `inner_angle` and `outer_angle` (half-angles in radians, limited to 0 <= inner <= outer <= pi/2), and optional `shadows` (false by default), `shadow_depth_bias` (0.02), `shadow_normal_bias` (1.8) and `shadow_caster_layers` (`"all"` by default, or a list of view layer names; see [Shadow caster layers](RENDERING.md#shadow-caster-layers)). An unknown layer name gives an error and changes nothing. |
| `scene_update_entity` | Updates the transform, color, shape, `shape_half_size`, `hidden` or emissive intensity of an entity (RPC method `scene.update`, `SceneCommand::UpdateEntity`). `"hidden": true` takes the entity and all the entities below it out of the picture, and `false` shows them again (see [Hidden trees](RENDERING.md#hidden-trees)). A `shape_half_size` that is not above 0 gives an error, and the entity does not change. Use `rotation3d: [x, y, z, w]` for a quaternion. The scalar `rotation` still sets the 2D angle or 3D yaw. `material` changes the material of the 3D mesh of the entity. It takes `unlit`, `normal_scale` (a finite number), `occlusion_strength` (0 to 1), `texture_mapping` (`mesh` or `screen`) and the five links `base_color_texture`, `emissive_texture`, `metallic_roughness_texture`, `occlusion_texture` and `normal_texture`. A link is an image path such as `assets/images/bumps.png` or `{"render_texture": "<name>"}`, and null removes the link. A missing value keeps its setting. New image links make the call wait until the images load. A load error, a value out of range or an entity with no `Mesh3D` gives an error, such as `scene.update material.occlusion_strength: needs a number from 0 to 1, such as 1. It is 1.5`, and the entity does not change. A portal disk is `{"unlit": true, "texture_mapping": "screen", "base_color_texture": {"render_texture": "portal-view"}}`. CLI: `phi rpc mesh-material <id> '<json>'`. |
| `scene_set_shadow_markers` | Changes the mesh shadow markers on an entity (RPC method `scene.set_shadow_markers`). Give its `id` and a `patch` with `not_shadow_caster`, `not_shadow_receiver`, or both. `true` adds a marker and `false` removes it. An omitted key keeps its value. |
| `scene_despawn_entity` | Removes an entity, all its descendants and the link from its parent, by ID (`phi_scene::despawn_tree`). |
| `assets_inspect_file` | Gives the model report of a local glTF or GLB file (RPC method `assets.inspect`). Give `path` in `assets/`, with a `.glb` or `.gltf` extension (case-insensitive). The report has the skins, source node tree, meshes, animation clips and preparation warnings. The call does not load an entity or advance the game. |
| `prefab_export_json` | Exports a prefab file with the live animation markers and the changed physics rigs of one of its instances (RPC method `prefab.export`). Give `path`, the `.pfb` file, and `id`, the root entity of an instance of that prefab. Phi reads the file, writes the markers of each model member of the instance into its `animator` field and a changed rig into its `physics_rig` field, and gives the prefab as a file of version 26. Only these fields change, and the other fields stay as they are in the file. Another instance of the prefab under the instance keeps its markers out of the export. Other live instances of the prefab keep their own markers until the next scene load. If a member's node in the file is no longer its model, the export gives an error, such as `prefabs/harrow.pfb changed after load: root.children[0] is not model assets/models/characters/harrow.glb. Load the scene again.` An `id` that is not the root of an instance of `path` gives `-32602`, such as `entity 40 is not an instance of prefab prefabs/harrow.pfb`. |
| `scene_export_json` | Exports the entire active scene as a scene file of version 26. It keeps physics data and the `particles` field of each entity, with only the values that the scene gave. Image sprites, material image maps, game materials and loaded meshes export their project paths. Meshes export game material overrides in `material.params`. Model placements keep their changed root values, their animation markers and their `physics_rig`. Each root has its children nested in `children`, in their order. Bone mounts export beside their model with `bone_attachment`. Texture cameras export their target names. Material and sprite links to a render texture export `{"render_texture": name}`. Entities and models export view layer names, and cameras export their layer lists. If the loader would refuse a physics field of the export, the tool gives the error of the loader in place of a file. The error names the id and the name of the entity, such as `entity 42 "Door".joint: a joint needs a body on an entity above it`. |
| `scene_load_file` | Loads a scene file of the project into the world (RPC method `scene.load`). `path` is a relative path in the project, without `..`, to a `.scn` file. A path with another extension is an error. For a `.scene.json` path, the error tells you to rename the file to `.scn`. An invalid physics field gives its JSON path. An unknown scene view layer gives the file, field and known names before the asset wait. Before it waits for assets, Phi also checks the render texture names in material maps and the prefab placements. An error keeps the active scene. The call waits for the scene assets without stepping the game. |
| `render_set_post_process` | Live-tunes `bloom_enabled`, `bloom_threshold`, `bloom_intensity`, `saturation`, `vibrance`, `exposure`, `contrast`, `tonemap` and `vignette` (RPC method `render.post_process`). Tone map choices: `aces`, `pbr_neutral`, `tony_mc_mapface`. Use a finite vignette strength of zero or more. A missing value keeps its setting, and an unknown name is an error. |
| `render_set_environment` | Changes the sky, the ambient light and the fog of the 3D scene while the game runs (RPC method `render.environment`, `SceneCommand::SetEnvironment`). The values are `sky_light_intensity`, `sky_light_rotation` (radians about world X), `sky_turn` (radians about world Y, for the sky and its light), `sky_zenith`, `sky_horizon`, `sky_horizon_glow`, `sky_ambient`, `ground_ambient` and `fog_color` (linear RGBA objects such as `{"r": 0.1, "g": 0.1, "b": 0.2, "a": 1.0}`), and `fog_density`. `sky` is `"gradient"` or `{ "material": "<path.mat>", "params": { ... } }`. A new sky material makes the call wait until the material file and the images of its params load. `sky_light_file` is `{ "diffuse": "<path.ktx2>", "specular": "<path.ktx2>" }` or `null`. The two prefiltered cubes light the meshes in place of the cubes of the sky, and `null` removes the file. A new file makes the call wait until both cubes load. A load error, a material that is not a sky material or a cube that is not valid gives the error, and the environment does not change. A missing value keeps its setting, and an unknown name is an error. A `sky_turn` that is not a finite number gives `sky_turn must be a finite number of radians, such as 1.5. It got inf.` A change of `sky_turn` draws the sky light of a sky material again, so a turn in each frame costs that redraw in each frame. The result gives the flat environment, `sky` and `sky_light_file`, as `engine.state` gives them. `sky_light_file` is `null` when the scene has no file. The gradient is `"gradient"`. CLI: `phi rpc sky gradient`, `phi rpc sky <path.mat> [--params '<json>']`, `phi rpc sky-light <diffuse.ktx2> <specular.ktx2>`, `phi rpc sky-light none` or `phi rpc sky-turn <radians>`. See "Scene Environment" in [RENDERING.md](RENDERING.md#scene-environment). |
| `render_level` | Gives the active rendering level, adapter name and requested maximum (RPC method `render.level`). An optional `level` of `auto`, `full`, `standard` or `basic` requests a maximum. Another query gives the active level after the device starts. Basic uses the CPU renderer on the desktop and in headless MCP. |
| `render_stats` | Gives the active `FrameStats`: `fps`, `cpu_frame_ms`, `level`, `adapter`, `msaa4_available`, `ambient_occlusion_available`, `pipelines_made_during_play` and `max_texture_size` (RPC method `render.stats`). `max_texture_size` is the largest width or height of a texture on the GPU, and null on Basic. It takes no parameters. F3 in the game window or browser canvas shows or hides the same stats. The headless MCP mode has no window frame loop, so it returns zero for fps and CPU time. |
| `render_display` | Reads the display of the game (RPC method `render.display`). `supports` gives what the target can change, `monitors` and `modes` give the lists, `window_monitor` gives the `id` of the monitor that has the window (`null` when the display gives no list of monitors, or when the system gives no monitor of the list for the window), `current` gives the values of now, and `change` gives the state of the last change. Takes no parameters. CLI: `phi rpc display`. See [Change the display](#change-the-display). |
| `render_set_display` | Changes the display while the game runs (RPC method `render.set_display`). `vsync` is `true` or `false`. `frame_limit` is the largest number of frames in each second, 20 or more, and `0` removes the limit. These two apply at once. `window_mode` is `windowed`, `borderless` or `fullscreen`. `mode` is an item of the `modes` of `render_display`, `size` is `{"width", "height"}` in pixels, and `monitor` is the `id` of a monitor. These four wait for a confirm, and the old values come back if nobody confirms in time. `confirm_seconds` (5 to 60, default 15) sets the time of the wait, and `keep: true` skips the wait. A missing value keeps its setting, and an unknown name is an error. A value that the target does not have, such as `fullscreen` on Wayland, is an error. The result gives the change and the current values. The display is not part of the scene, so this tool uses no `SceneCommand`. CLI: `phi rpc vsync`, `frame-limit`, `window-mode`, `display-mode`, `window-size` and `monitor`. |
| `render_confirm_display` | Keeps the display change that waits (RPC method `render.confirm_display`). The result gives the change and the current values. Takes no parameters. CLI: `phi rpc confirm-display`. |
| `render_revert_display` | Puts the old display values back now, if a change waits (RPC method `render.revert_display`). The result gives the change and the current values. Takes no parameters. CLI: `phi rpc revert-display`. |
| `render_graphics` | Reads the requested graphics settings (RPC method `render.graphics`). Gives `msaa4_available`, `effective_msaa`, `effective_fxaa`, `ambient_occlusion_available` and `effective_ambient_occlusion` for the active renderer. These values are null before a renderer starts. Takes no parameters. CLI: `phi rpc graphics`. |
| `render_set_graphics` | Changes the graphics settings (RPC method `render.set_graphics`). Accepts the fields of the [graphics table](RENDERING.md#graphics-settings). A missing field keeps its value. Invalid values leave all settings unchanged. Returns the requested and effective settings, as `render.graphics` does. Use `phi rpc set-graphics '{"shadow_quality":"low"}'` to change the shadow quality. MSAA, FXAA, shadow quality and atlas size take effect on Full and Standard. Screen-space ambient occlusion takes effect on Full with at least five storage textures per shader stage. |
| `render_textures` | Lists project render textures (RPC method `render.textures`). It gives their pixel sizes, all cameras in draw order with each camera state and whether they draw at the current level. Takes no parameters. |
| `ui_list_fonts` | Lists the font faces that interface text can use (RPC method `ui.fonts`). The result is `{"faces": [...]}`. The engine faces (Hanken Grotesk Regular and SemiBold) come first with a `null` path, and then each face of `[ui] fonts` in the order of `phi.toml`. Each face gives `path`, `family`, `weight`, `style` (`normal`, `italic` or `oblique`), `stretch` (the width class, 1 to 9) and `cap_height` (a part of the em size). A `Text` selects a project face by its `path`. Takes no parameters. CLI: `phi rpc fonts`. |
| `render_capture_viewport` | Renders the live scene to a PNG file and gives its path and dimensions (RPC method `render.capture`). Give the optional `render_texture` name to capture that texture instead. Basic main view captures use the CPU renderer. The optional `file_name` names a file in `<project>/.phi/captures/`. The default is `viewport.png` for the main view or `<texture name>.png` for a named texture. Give a file name if the texture name is `viewport` (in any letter case) or contains characters other than letters, digits, `-` or `_`. Other paths are not permitted. The result gives the absolute path. |
| `playtest_inject_input` | Sets synthetic input for actions, axes and mouse movement. `actions` maps an action name to `true` (pressed) or `false` (released). `axes` maps an axis name to a value from -1 to 1. `mouse_delta` contains `[dx, dy]` in pixels, with positive y down. Phi adds it once to the next frame. `clear: true` first removes synthetic actions and axes. It does not remove mouse movement that waits for the next frame. The names are those of `[input]` in `phi.toml` and the UI actions `ui_up`, `ui_down`, `ui_left`, `ui_right`, `ui_accept`, `ui_back` and `pause`. A synthetic value replaces the devices for its action or axis until `clear`. The game reads the input in the next frame, so the result gives the input of the last frame. The result is `{"input": {...}}` with the input in the frame view. `step` gives the last fixed step. Each button that was pressed has a record in `actions` or `keys`. The record contains `down`, `pressed`, `released`, `pressed_step` and `released_step`. The result also gives `axes`, `mouse_ndc` and `last_device`. `cursor_mode` gives the requested mode. `cursor_state` gives the actual state. `mouse_delta` gives the movement in the last frame. `step_mouse_delta` gives the movement in the last fixed step. Mouse movement is in pixels, with positive y down. See "Input in Each Phase" in [SCRIPTING.md](SCRIPTING.md#input-in-each-phase). |
| `playtest_step_frames` | Steps the engine simulation deterministically by `N` frames at a fixed `dt` (default `1/60s`). Before each frame, it waits for the loads that `Assets.preload` holds, so a loading wait does not use frames. A held load that does not end in 30 s stops the step with an error. |

## Example Agent Visual Feedback Loop

```text
Agent                          Phi Engine (MCP Server)
  │                                      │
  ├─ scene_spawn_entity (neon boss) ────▶│ Spawns boss with emissive = 3.5
  ├─ render_set_post_process (bloom) ───▶│ Adjusts bloom_intensity = 0.65
  ├─ playtest_step_frames (count: 30) ──▶│ Advances simulation 0.5s
  ├─ render_capture_viewport ───────────▶│ Renders HDR + Bloom PNG via wgpu
  │◀── returns .phi/captures/viewport.png┤
  │  (Agent inspects PNG visually!)      │
  ├─ render_set_post_process (tune) ────▶│ Refines saturation & bloom
```

## Press a Menu Button

The game reads synthetic input in the same way as the input of a key or a gamepad button. Thus an agent presses a button of a menu as a player does. The focused button activates in the frame where `ui_accept` is just pressed:

```text
playtest_inject_input { "actions": { "ui_accept": true } }    the next frame shows the press
playtest_step_frames  { "count": 1 }
playtest_inject_input { "actions": { "ui_accept": false } }   the next frame shows the release
playtest_step_frames  { "count": 1 }
playtest_inject_input { "clear": true }                       the devices control the actions again
```

Each frame shows at most one change of an action. If the press and the release both come before one frame, the game shows the press in one frame and the release in the next frame, as for a quick tap of a key. Do not send `clear` between the press and the release, because `clear` also removes the changes that wait for the next frames. `ui_up`, `ui_down`, `ui_left` and `ui_right` move the focus. A modal menu, such as the Lampwarden title, gives the focus to its first button. A game of `phi run --rpc` also steps itself in its window, so its frames continue between the calls. Mouse movement goes to the next frame that the game runs. In headless mode, it goes to the first frame of `playtest_step_frames`.

## Argument Validation

The MCP tool list and the native RPC methods use the same input schemas. A game method must have a schema in the registry before the dispatcher can run it. Each tool sets `additionalProperties: false`. A call with an unlisted argument gives JSON-RPC error `-32602` with the argument and the accepted names. A value outside the schema's range gives the same error with the field and its allowed range. For example, `playtest_step_frames` accepts `count` from 1 to 3600; `frames` or `count: 12000` gives an error without advancing the game.

Phi checks the schemas with the MIT-licensed [jsonschema](https://docs.rs/jsonschema/0.65.0/jsonschema/) crate without HTTP or file retrieval features.


## Check a clip pose

Start a headless game with `phi run <project> --mcp`. It steps only on request.

1. Call `scene_list_entities` to get the ID of the model root with an `animator`.
2. Call `animation_play_clip` with `{"id":7,"clip":"Bend","time":0.25,"speed":0}`.
3. Call `render_capture_viewport` with `{"file_name":"bend-025.png"}`. Do not step the game.
4. Play the same clip with another time and capture it again. Read the animator's clip clock with `animation_get_state`. Use `engine_get_state` to check that the game frame and elapsed time did not change.

The state has `model`, `clip`, `from`, `time`, `length`, `speed`, `loop` and `finished`. An idle animator has null `clip` and `from`. If the external source file loads or reloads, the call can wait up to 30 seconds without a game step. After a failed reload, the last good clips remain usable. If the requested clip is not available, the error gives the load state. A missing file or unknown clip gives an error. Invalid speed, crossfade or time gives `-32602`. Time must be from zero to the clip length.

With a crossfade greater than 0, the capture shows the current blend of the clips. Start a different clip with zero crossfade to remove the outgoing clips before a pose check. A windowed game of `phi run --rpc` runs its own frames. Speed 0 holds the clip clock, but a script can play a clip between calls. Pause the game before a pose check. If a modal menu controls the input, close it first.

1. Call `playtest_inject_input` with `{"actions":{"pause":true}}`.
2. Run one frame with `playtest_step_frames` and `{"count":1}`.
3. Call `playtest_inject_input` with `{"clear":true}`.

For the CLI commands below, start a separate game with `phi run <project> --rpc`. Press Escape in the game window to pause it.

```text
phi rpc play-clip 7 Bend --time 0.25 --speed 0
phi rpc capture bend-025.png
phi rpc clip-state 7
```

`play-clip` also accepts `--from <file>`, `--crossfade <seconds>`, `--loop` and `--layer <name>`.

## Check a pose of two clips

A layer plays its own clip on a part of the body, over the base clip. Each name in `bones` selects the first node with that name and all the nodes below it. Layers apply in the order that they are added.

1. Call `animation_set_layer` with `{"id":7,"layer":"upperBody","bones":["Spine01"]}`. A new layer needs `bones` and has a weight of 1. Call it again with `weight` from 0 to 1, or with other `bones`, to change the layer. The clip of the layer continues to play.
2. Call `animation_play_clip` with `{"id":7,"clip":"Walk","time":0.25,"speed":0}` for the base.
3. Call `animation_play_clip` with `{"id":7,"clip":"Aim","layer":"upperBody","time":0,"speed":0}`.
4. Call `render_capture_viewport` with `{"file_name":"walk-and-aim.png"}`. Do not step the game.

`animation_stop_layer` with `{"id":7,"layer":"upperBody","crossfade":0.15}` fades the layer out to the pose below. With no crossfade, the next capture shows the pose below without a game step. A layer with no clip does not change the pose.

The state, `scene_list_entities` and `scene_get_tree` give `layers` when the animator has a layer. Each layer has `name`, `bones` and `weight`, and the same clip fields as the base. An unknown bone or layer, a layer with no name or no bones, a weight that is not from 0 to 1, and a clip with no track for the bones of the layer give `-32602`.

```text
phi rpc set-layer 7 upperBody --bones Spine01,Neck --weight 0.5
phi rpc play-clip 7 Aim --layer upperBody --time 0 --speed 0
phi rpc stop-layer 7 upperBody --crossfade 0.15
```

## Tune a marker

A marker is a name at a clip time. An agent finds the contact time of a hit and moves it with no display.

1. Call `animation_play_clip` with `{"id":41,"clip":"Right_Hook"}`.
2. Call `playtest_step_frames` with `{"count":1,"dt":0.016666668}`.
3. Call `animation_get_state` with `{"id":41}`. `passed_markers` gives the markers of that fixed step.
4. Call `animation_set_markers` with `{"id":41,"clip":"Right_Hook","markers":{"lunge":0.2,"contact":0.4167}}`. The new markers fire from the next fixed step. A marker before the current time of a looped clip fires in the next cycle.
5. Call `animation_get_markers` with `{"id":41}`. `source` tells which file to save.
6. For a scene file, call `scene_export_json`. For a prefab file such as `prefabs/harrow.pfb`, call `prefab_export_json` with `{"path":"prefabs/harrow.pfb","id":40}`, where 40 is the root of the instance. Save the result in the file.

`passed_markers` holds only the last fixed step, so step one fixed step at a time near a marker. A time out of the clip, the same time two times and an empty name give `-32602` with the JSON path of the value, such as `markers.contact: needs a time from 0 to 0.87 seconds, such as 0.44. It is 1.5.` An unknown clip also gives `-32602`, with the clips of the file, such as `clip: assets/models/characters/harrow.glb has no clip Run. It has Crusher, Right_Hook.` `scene_export_json` writes the markers of each model placement of the scene. The export writes the members of a prefab instance into the scene, so a placement in a prefab instance also keeps its `animator` and its `physics_rig` there. `prefab_export_json` writes the markers in the prefab file.

```text
phi rpc markers 41
phi rpc set-markers 41 Right_Hook '{"lunge":0.2,"contact":0.4167}'
phi rpc set-markers 41 Crusher '{"contact":0.5}' --from assets/models/characters/harrow-moves.glb
phi rpc export-prefab prefabs/harrow.pfb 40
```

## Check a one-shot burst

An agent can put an effect on an entity, play a burst and look at it with no display.

1. Call `particles_set` with `{"id":12,"effect":"assets/effects/hit-burst.vfx","seed":3,"despawn_when_done":true}`.
2. Call `playtest_step_frames` with `{"count":6,"dt":0.016666668}`.
3. Call `particles_get_state` with `{"id":12}` to read the live particles of each emitter.
4. Call `render_capture_viewport` with `{"file_name":"hit-burst-frame-6.png"}`.

A headless game of `phi run --mcp` steps only when a tool steps it, so the fixed seed and the fixed steps give the same particles in each run. When the burst is over, the entity despawns at the end of that step.

From the CLI, start the game with `phi run <project> --rpc`. A windowed game runs its own frames between the calls, so the capture shows the burst at a later time than frame 6, and two runs can differ. Do not pause the game for this check: a paused game gives the particles no time, also in `step`. For an exact frame, use the tools of `phi run --mcp`. In another terminal:

```sh
phi rpc particles-set 12 --effect assets/effects/hit-burst.vfx --seed 3
phi rpc step 6
phi rpc particles-state 12
phi rpc capture hit-burst-frame-6.png
```

`particles-set` also takes `--play`, `--stop`, `--tint r,g,b,a`, `--despawn-when-done` and `--reset`. This example does not use `--despawn-when-done`, because in a windowed game the burst usually ends and despawns the entity before the next command, and then `particles-state` gives an error. `phi rpc particles-emitter 12 sparks --set '{"rate":20}' --reset` changes one emitter, `phi rpc particles-burst 12 sparks 24` spawns a burst, `phi rpc particles-clear 12` removes the live particles, and `phi rpc effects` lists the effect files. `phi rpc list` shows the `particles` field of each entity.

A particles call on an entity with no `Particles` gives `The entity 12 has no Particles. Give an effect with particles.set.` When the effect is loaded, an unknown emitter name gives the nearest name, such as `Particles of assets/effects/wraith-ink.vfx has no emitter 'trial'. Did you mean 'trail'?` The emitter values and the names of an effect that is not loaded get their checks when it loads, and `particles_get_state` gives the first error.

## Check a mix

An agent can play a sound, change a bus and read the mix with no audio device. The audio tools change the mixer through `phi_audio::apply_audio_command`, as scripts do, so they get the same checks.

1. Call `audio_play` with `{"path":"assets/sounds/theme.ogg","bus":"music","volume":0.8,"loop":true}`. It gives `{"id":1}`.
2. Call `audio_set_bus` with `{"bus":"music","volume":0.5}`.
3. Read `output_volume` of the sound in the result, or call `audio_state`. It is 0.4, with the rounding of an `f32` value (`0.4000000059604645`), as for the other numbers of the tools.

Sounds and fades advance only with the steps of the game. A sound starts at the next step, and a fade moves by the time of each step. A headless game of `phi run --mcp` steps only when a tool steps it, so call `playtest_step_frames` to start a sound or to move a fade. A stop with a fade before that step ends the sound at once, because the sound did not start yet.

After an agent writes or changes a sound file, it steps the game one time before the next `audio_play` of that file. A tool call uses the last load result of a file, as `particles_set` does for an effect file, and the game loads the changed file again only at a step.

`audio_state` gives the state of the mixer. If the sound device refuses a sound, the mixer keeps the sound, and only the log of the game tells about the error.

From the CLI, start the game with `phi run <project> --rpc`. In another terminal:

```sh
phi rpc audio-play assets/sounds/theme.ogg --bus music --volume 0.8 --loop
phi rpc audio-bus music --volume 0.5
phi rpc audio-state
```

`audio-play` also takes `--fade-in <s>`. `phi rpc audio-bus music --mute` or `--unmute` changes the mute, and `--seconds <s>` fades the volume, so it needs `--volume`. `phi rpc audio-sound-volume <id> <v> [--seconds <s>]` sets the volume of a sound, `phi rpc audio-volume <v>` sets the master volume, `phi rpc audio-stop <id> [--fade <s>]` stops a sound and `phi rpc audio-stop-bus <name> [--fade <s>]` stops the sounds of a bus.

A bus that `phi.toml` does not name gives `-32602` with the buses of `phi.toml` and the nearest name, such as `phi.toml has no audio bus musik. It has effects, music. Did you mean music? Phi reads phi.toml at start, so restart the game after you add a bus.` A volume or a time below 0 gives `-32602`, such as `volume needs a finite value of 0 or more, such as 0.8. It got -1.` A stop or a volume change of a sound that ended gives `-32000` with `no sound with ID 42 plays. audio.state (in MCP audio_state) lists the sounds.`

## Ask the physics world

An agent that builds a level can ask what is at a place. The three query tools use the same Rust queries as `Physics` and `Physics2D` of the scripts. The game needs no scripts, and it can be paused.

1. Call `physics_ray_cast` with `{"dimension":"2d","from":[0,1],"direction":[1,0],"max_distance":8}`. The answer is `{ "hit": { "id": 12, "name": "Wall", "point": [3, 1], "normal": [-1, 0], "distance": 3 } }`, or `{ "hit": null }`.
2. Call `physics_shape_cast` with the same fields and `"shape":{"circle":{"radius":0.5}}`. `distance` is how far the shape moves before it touches the entity.
3. Call `physics_overlap` with `{"dimension":"3d","shape":{"sphere":{"radius":2}},"position":[0,1,0]}`. The answer is `{ "entities": [{ "id": 12, "name": "Wall" }] }`.

An entity with no name has no `name` field.

Each query first syncs the physics world with the scene, so it finds a collider that `scene_load_file` or `scene_update_entity` put there a moment ago. It runs no physics step. If a tool adds or removes entities between two steps and a query runs between these calls, the bodies can get another order in the physics world, so the next steps can differ from a run without the query. A query also applies each change of a body that came before it, as the next step would do. So a body that a tool moves away and back, with a query between the two moves, loses its velocity.

This is the input schema of `physics_ray_cast`:

```json
{
  "type": "object",
  "required": ["dimension", "from", "direction", "max_distance"],
  "properties": {
    "dimension": { "type": "string", "enum": ["2d", "3d"] },
    "from": { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 3 },
    "direction": { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 3 },
    "max_distance": { "type": "number", "minimum": 0 },
    "mask": { "type": "array", "items": { "type": "string" } },
    "exclude": { "type": "array", "items": { "type": "integer" } },
    "include_sensors": { "type": "boolean" }
  },
  "additionalProperties": false
}
```

`physics_shape_cast` has the same schema, with `shape` as one more required field. `physics_overlap` has this schema:

```json
{
  "type": "object",
  "required": ["dimension", "shape", "position"],
  "properties": {
    "dimension": { "type": "string", "enum": ["2d", "3d"] },
    "shape": { "type": "object" },
    "position": { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 3 },
    "mask": { "type": "array", "items": { "type": "string" } },
    "exclude": { "type": "array", "items": { "type": "integer" } },
    "include_sensors": { "type": "boolean" }
  },
  "additionalProperties": false
}
```

- `shape` has the form of a collider in a scene file. `2d` has `rectangle`, `circle`, `capsule` and `polygon`. `3d` has `box`, `sphere`, `capsule` and `cylinder`.
- `mask` has names of `physics.layers` in `phi.toml`. With no `mask`, the query hits all layers. An empty `mask` hits none.
- A query does not hit sensors, but for `include_sensors`.
- An ID in `exclude` must be the ID of a live entity. If not, the tool gives `-32000` with `entity 40 does not exist or was despawned`.
- A wrong vector, shape or layer gives `-32602` with the RPC method, such as `physics.ray_cast with dimension 2d needs from with 2 numbers. It got 3.`

From the CLI, start the game with `phi run <project> --rpc`. In another terminal:

```sh
phi rpc ray-cast 2d --from 0,1 --direction 1,0 --max-distance 8
phi rpc shape-cast 2d --shape '{"circle":{"radius":0.5}}' --from 0,1 --direction 1,0 --max-distance 8 --mask walls
phi rpc overlap 3d --shape '{"sphere":{"radius":2}}' --position 0,1,0 --exclude 12,13 --include-sensors
```

## Add and change bodies, colliders and character bodies

An agent can give an entity a body and a collider while the game runs. The game needs no scripts, and it can be paused.

1. Call `physics_set_collider` with `{"id":12,"dimension":"2d","collider":{"shape":{"circle":{"radius":0.5}}}}`. The answer is `{ "kind": "updated", "id": 12 }`. A physics query finds the collider at once.
2. Call `physics_set_body` with `{"id":12,"body":{"kind":"dynamic"}}`. The entity starts to fall at the next fixed step.
3. Call `physics_set_body` with `{"id":12,"body":{"gravity_scale":0.5}}`. The body stays dynamic.
4. Call `physics_set_body` with `{"id":12,"body":null}`. The body goes away, and the entity stays where it is.

`scene_list_entities` shows the result, and `scene_export_json` writes it.

`physics_set_character_body` does the same for a character body, such as `{"id":12,"character_body":{"max_step_height":0.5}}`. Physics does not move a character body. `moveAndSlide()` of a script uses these fields in 2D and 3D. To change a dynamic body to a character body, remove the body first:

1. Call `physics_set_body` with `{"id":12,"body":null}`.
2. Call `physics_set_character_body` with `{"id":12,"character_body":{}}`.

These are the input schemas:

```json
{
  "type": "object",
  "required": ["id", "body"],
  "properties": {
    "id": { "type": "integer" },
    "body": { "type": ["object", "null"] }
  },
  "additionalProperties": false
}
```

```json
{
  "type": "object",
  "required": ["id", "dimension", "collider"],
  "properties": {
    "id": { "type": "integer" },
    "dimension": { "type": "string", "enum": ["2d", "3d"] },
    "collider": { "type": ["object", "null"] }
  },
  "additionalProperties": false
}
```

```json
{
  "type": "object",
  "required": ["id", "character_body"],
  "properties": {
    "id": { "type": "integer" },
    "character_body": { "type": ["object", "null"] }
  },
  "additionalProperties": false
}
```

- `body` has `kind` (`static`, `kinematic` or `dynamic`), `linear_damping`, `angular_damping`, `gravity_scale`, `ccd` and `lock_rotation`.
- `character_body` has `motion_mode`, `floor_max_angle` (in radians), `floor_snap_length`, `safe_margin`, `max_step_height` and `min_step_width`. `motion_mode` is `"grounded"` (the default) or `"floating"`. A floating character does not use `floor_max_angle`, `floor_snap_length`, `max_step_height` and `min_step_width`, and these fields keep their values. A wrong `motion_mode` gives an error that names the two modes.
- `collider` has `shape`, `offset`, `sensor`, `friction`, `restitution`, `density`, `layers`, `mask` and `contact_events`. With `contact_events`, the collider calls the [contact hooks](SCRIPTING.md#contact-events) of the scripts.
- A field that the call does not give keeps its value. In a new component, it gets the default of a scene file. A new `shape` replaces the old one. `"mask": null` makes the collider hit all layers.
- `null` for a component that the entity does not have also gives `updated`.
- Physics sees a change at the next fixed step or query. So a body that goes away and comes back before that, for example in a paused game, keeps its velocity and the impulses that wait.
- The checks are those of the scene loader. A refused change gives `-32602` and changes nothing, such as `entity 12.collider2d.shape.circle.radius: the size must be positive and finite`. An unknown field gives an error with its name.
- An entity cannot have both colliders. Remove the old one before you add a collider of the other dimension.
- A 2D collider without its own body cannot join a 3D body above it, and a 3D collider without its own body cannot join a 2D body above it. A change of a body also gives this error, for a collider below that body.
- An entity with a character body cannot have a body, and it cannot lose its collider. Remove the character body first.
- A scene file has no physics fields for a model. So an entity of a model file gives an error. Use an entity above the model, or an entity on one of its bones. An entity on a bone can have a collider, but no body and no character body. A bone with a part of a physics rig has the body and the collider of the rig. A change of them gives an error that names the `physics_rig` field of its model.
- `scene_export_json` writes the entities of a prefab instance as entities of the scene, with the change. The prefab file does not change.

From the CLI, start the game with `phi run <project> --rpc`. In another terminal:

```sh
phi rpc set-collider 12 2d '{"shape":{"circle":{"radius":0.5}}}'
phi rpc set-body 12 '{"kind":"dynamic"}'
phi rpc set-body 12 null
phi rpc set-character-body 12 '{"max_step_height":0.5}'
```

## Add and change a joint

A joint holds the body of an entity to the nearest body above it, in 2D or 3D. An agent can hang a panel on a drone while the game runs. Entity 12 is the panel, a child of the drone. The two entities have a body.

1. Call `physics_set_joint` with `{"id":12,"joint":{"kind":"hinge","anchor":[-0.5,0,0],"axis":[0,0,1]}}`. The answer is `{ "kind": "updated", "id": 12 }`. The panel hangs from its left edge at the next fixed step.
2. Call `physics_set_joint` with `{"id":12,"joint":{"limits_degrees":[-80,10]}}`. The hinge keeps its other fields and stops at its limits.
3. Call `physics_set_joint` with `{"id":12,"joint":{"enabled":false}}`. The joint breaks, and the panel falls if its body is dynamic.
4. Call `physics_set_joint` with `{"id":12,"joint":null}`. The joint goes away.

`scene_list_entities` shows the result, and `scene_export_json` writes it. The table in [Joints](ARCHITECTURE.md#joints) has the fields of each kind.

This is the input schema:

```json
{
  "type": "object",
  "required": ["id", "joint"],
  "properties": {
    "id": { "type": "integer" },
    "joint": { "type": ["object", "null"] }
  },
  "additionalProperties": false
}
```

- A new joint needs `kind`. Its rest pose is the pose of this moment, if the call gives no `rest`. The angles and the distances start at 0 there.
- A field that the call does not give keeps its value, and so does the rest pose. `null` in `anchor`, in the `axis` of a ball or in a limit gives the default of a scene file. For a limit, this is no limit.
- With another `kind`, the fields that the new kind does not have go away. So `{"kind":"fixed"}` works on a hinge. A field that the call gives and that the kind does not have is an error, such as `entity 12.joint.swing_degrees: a hinge has no swing_degrees`.
- A new joint needs a body on the entity and a body above it. Without the second one, the error is `entity 12.joint: a joint needs a body on an entity above it`.
- The checks are those of the scene loader. A refused change gives `-32602` and changes nothing.

```sh
phi rpc set-joint 12 '{"kind":"hinge","axis":[0,0,1]}'
phi rpc set-joint 12 null
```

## Push a body and change the physics settings

An agent can push a body and change the physics while the game runs, for example to look at the colliders. The game needs no scripts.

1. Call `physics_set_settings` with `{"debug_view":true}`. Then `render_capture_viewport` shows the lines of the 2D and the 3D colliders. The colour of a line gives the kind of the collider. The [2D physics guide](../site/guide/2d-physics.md#see-the-colliders) gives the table.
2. Call `physics_apply_impulse` with `{"id":12,"impulse":[0,5]}`. The answer is `{ "kind": "updated", "id": 12 }`. It tells that the game took the impulse. The body moves at the next fixed step. To push the body at a point, and so also turn it, add `at` with a point in the world, such as `{"id":12,"impulse":[0,5],"at":[0.5,1]}`. The `point` of `physics_ray_cast` works directly. If the hit is a collider part, use the `id` of the entity with the body. Without `at`, the impulse acts at the centre of mass.
3. Call `physics_set_settings` with `{"gravity_2d":[0,-20]}`. The answer has all settings after the change:

```json
{
  "gravity": [0, -9.81, 0],
  "gravity_2d": [0, -20],
  "debug_view": true,
  "layers": ["default"],
  "interpolation": true
}
```

The numbers have the rounding of an `f32` value.

These are the input schemas of `physics_apply_impulse` and `physics_set_settings`. `physics_settings` takes no arguments.

```json
{
  "type": "object",
  "required": ["id", "impulse"],
  "properties": {
    "id": { "type": "integer" },
    "impulse": { "type": "array", "items": { "type": "number" } },
    "at": { "type": "array", "items": { "type": "number" } }
  },
  "additionalProperties": false
}
```

```json
{
  "type": "object",
  "required": [],
  "properties": {
    "gravity": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 },
    "gravity_2d": { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 2 },
    "interpolation": { "type": "boolean" },
    "debug_view": { "type": "boolean" }
  },
  "additionalProperties": false
}
```

- In a paused game, an impulse waits. It acts one time, at the first fixed step after the pause.
- The dimension comes from the physics components of the entity. A wrong count of numbers gives `-32602`, such as `physics.apply_impulse needs impulse with 2 numbers, because entity 12 is in 2D physics. It got 3.` The rule for `at` is the same.
- An entity that does not live or that has no dynamic body gives `-32000` with the ID.
- `physics_set_settings` checks all values first, so a wrong value changes nothing. With no field, it gives `-32602` with the names of the four fields.
- A new gravity applies from the next fixed step. `interpolation` and `debug_view` change no physics step.
- The change ends with the game. To keep a value, write it in `[physics]` of `phi.toml`.
- `layers` is only for reading, because the game makes its layers when it starts.

From the CLI, start the game with `phi run <project> --rpc`. In another terminal:

```sh
phi rpc physics
phi rpc set-physics --debug-view on --gravity-2d 0,-20
phi rpc set-physics --gravity 0,-9.81,0 --interpolation off
phi rpc apply-impulse 12 --impulse 0,5
phi rpc apply-impulse 12 --impulse 0,5 --at 0.5,1
```

## Start, stop and change a ragdoll

An agent tunes the rig of `Harrow` (model root 8) in a running game.

1. Call `ragdoll_get_state` with `{"id":8}`. The answer has `"ragdoll":"off"` and each part with its `angles`. A walk clip that turns `Spine02` past its `swing_degrees` gives `"outside_limits":true` on that part.
2. Call `ragdoll_set_rig` with `{"id":8,"rig":{...}}`, the `physics_rig` of the model with a larger `swing_degrees`. A wrong field gives `-32602` with the text of a scene load, such as `model.physics_rig.parts[1].bone: assets/models/harrow.glb has no bone Spine2. Did you mean Spine02?`, and the rig stays.
3. Call `ragdoll_start` with `{"id":8,"strength":0.6,"from":"Spine02"}`, step the game with `playtest_step_frames`, and call `render_capture_viewport`. With the debug view on (`physics_set_settings`), the capture shows the colliders of the parts.
4. Call `ragdoll_stop` with `{"id":8,"blend":0}`. The clip pose is back in the next step.
5. Call `scene_export_json` and save the scene. For a model of a prefab, call `prefab_export_json` with the `file` of `source` and the root of the instance, and save the prefab file.

A wrong option gives `-32602`, such as `StartRagdoll needs a finite strength from 0 to 1. It got 2.`, and `-32000` for an entity with no rig, or for a start or a stop in a game with no ragdoll plugin. A new rig with parts in a game with no ragdoll plugin, or with cloth in a game with no cloth plugin, gives `-32602` with the text of a scene load. The CLI has the same calls:

```sh
phi rpc ragdoll 8
phi rpc start-ragdoll 8 --strength 0.6 --from Spine02
phi rpc stop-ragdoll 8 --blend 0.3
phi rpc set-rig 8 '{"layers":["enemy_parts"],"mask":["world"],"parts":[...]}'
```

## Turn off, tune and reset cloth

An agent tunes the tail `tail_a` of a model root 8 in a running game.

1. Call `cloth_get_state` with `{"id":8}`. Each piece has its `values` and its `file` values.
2. Call `cloth_set` with `{"id":8,"cloth":"tail_a","set":{"stretch_stiffness":0.8,"damping":6}}`, step the game with `playtest_step_frames`, and call `render_capture_viewport` to see the tail. With the debug view on (`physics_set_settings`), the capture also shows the edges of each piece, with the pinned rows in light yellow green.
3. Call `cloth_set` with `{"id":8,"cloth":"tail_a","enabled":false}`. The free bones of the piece follow the clip in the next step. `{"enabled":true}` starts the piece again.
4. Call `cloth_set` with `{"id":8,"cloth":"tail_a","reset":true}`. The piece has the values of the rig file again. To keep new values, write them in the `cloth` list of the rig file and save it, or call `ragdoll_set_rig`. Only the pieces that the save changes start again.

A wrong piece or value gives `-32602`, such as `The rig of assets/models/hero.glb has no cloth tail_c. Did you mean tail_a?`. An entity with no cloth, or a game with no cloth plugin, gives `-32000`. A script and an agent with the same calls give the same steps. The CLI has the same calls:

```sh
phi rpc cloth 8
phi rpc set-cloth 8 tail_a --set '{"stretch_stiffness":0.8}'
phi rpc set-cloth 8 tail_a --enabled false
phi rpc set-cloth 8 tail_a --reset
```

## Check the vibration

An agent can play pulses and read the log with no gamepad, for example to check one pulse for each hit and none on a dodge. The vibration tools call the same functions as the scripts, so they get the same checks.

1. Call `input_vibrate` with `{"strength":0.35,"seconds":0.1}`.
2. Call `input_vibration`. `pulses` has the pulse, with the `step` of the call and the `status` at the call. With no gamepad, the status is `no-gamepad` and `motors` stays at 0.
3. Play the game, and read `pulses` again. A pulse of a script goes into the same log, so the agent can count the pulses of each hit.

The levels have the rounding of an `f32` value, as the other numbers of the tools.

A pulse of a tool moves the real motors only while the game window has the focus. A person who types the CLI command in a terminal gives the focus to the terminal. The log then has the pulse, and `motors` stays at 0. To feel a pulse, play it from a script or a menu of the game.

From the CLI, start the game with `phi run <project> --rpc`. In another terminal:

```sh
phi rpc vibrate --strength 0.35 --seconds 0.1
phi rpc vibrate --low 0.8 --high 0.2 --seconds 0.2
phi rpc vibration
phi rpc stop-vibration
```

The CLI checks the pulse with the rules of the game before it connects, so a wrong pulse gives no call.

## Test a save

An agent can prepare a save and look at what the game does with it, for example with the data of an older version. Use a folder of its own for the saves, so that the test does not change the saves of the player:

```sh
phi run <project> --mcp --saves /tmp/test-saves
```

1. Call `saves_write` with `{"file":"progress","version":1,"data":{"level":7}}`.
2. Call `playtest_step_frames`. The scripts get the new data in this step, and an old version goes through the upgrade steps of the game.
3. Call `saves_read` with `{"file":"progress"}`. After the game saves, it gives the new form of the data.

If an upgrade step throws, the game first gets the defaults and the state `recovered`. With files, it gets the backup of the save one or more steps later, if there is a good backup. With the saves in memory there is no backup, so the state stays `recovered`. At the start of a game, the scripts get the backup at once. To test that, make a save and its backup, because one write gives only a save:

1. Call `saves_write` with old data that the step accepts.
2. Call `saves_write` with old data that makes the step throw. Do not step the game between the two writes, because the game can also save in a step.
3. Stop the game and start it again with the same folder. The scripts get the data of the first write, after its upgrade steps.

The tool does not know the version of the game. If you write data of a higher version than the game has, the answer of the tool is `saving` or `saved`, but the game gets the state `newer`.

`--saves <dir>` works with each kind of `phi run`. The files are `<dir>/saves/<file>/<slot>.json`, and the next run with the same folder loads them. The settings of the player are in `<dir>/settings.toml`. Use one folder for each game, because the path does not have the name of the game. With no `--saves`, `phi run --mcp` keeps its saves in memory. A game window uses the saves of the player, so there `saves_write` and `saves_delete` change the real saves.

With files, the answer of `saves_write` has the state `saving`. A later `saves_read` gives `saved`, or `failed` with the reason.

From the CLI, start the game with `phi run <project> --rpc --saves /tmp/test-saves`. In another terminal:

```sh
phi rpc saves-write progress --version 1 --data '{"level":7}'
phi rpc saves-read progress
phi rpc saves-list
```

A name that a save cannot have gives `-32602`, such as `'nul' is the name of a device on Windows, so a save cannot have this name`. A write that the store refuses gives `-32000` and changes nothing. The store refuses:

- a version lower than the version in the slot
- data of more than 1 MiB
- a slot that a newer version of Phi wrote, or whose data Phi cannot read
- a slot in a folder that Phi could not list, which `saves_list` gives in `unlisted`
- a name that differs from an existing name only in upper and lower case

A key that an object has two times and half of an emoji make the JSON incorrect, so the call gives an error before the write.

## Test the settings of the player

Use a folder of its own, so that the test does not change the settings of the player:

```sh
phi run <project> --mcp --saves /tmp/test-settings
```

1. Call `settings_set` with `{"text_scale":1.5}`, and then `playtest_step_frames`. The scripts get the new text scale in this step.
2. Call `settings_save`, and then `settings_state` until `save_state` is `saved`, or `failed` with the reason. The file is `/tmp/test-settings/settings.toml`.
3. Stop the game and start it again with the same folder. `settings_state` gives the saved values.

With no `--saves`, `phi run --mcp` keeps the settings in memory and writes no file. A game window uses the settings file of the player, so there `settings_save` changes the real settings.

From the CLI, start the game with `phi run <project> --rpc --saves /tmp/test-settings`. In another terminal:

```sh
phi rpc settings-set --text-scale 1.5
phi rpc settings-save
phi rpc settings-state
```

## Change the display

A bad display mode can give a black screen. Thus a change of `window_mode`, `mode`, `size` or `monitor` waits for a confirm, also when an agent makes it. The old values come back after 15 seconds if nobody confirms. Call `render_set_display`:

```json
{ "window_mode": "borderless" }
```

The answer tells the agent what to do next:

```json
{
  "change": "waiting",
  "seconds_left": 15.0,
  "next": "Call render.confirm_display (in MCP render_confirm_display) to keep this change, or it goes back. To skip the wait, send the change again with keep: true.",
  "current": { "window_mode": "borderless", "vsync": true, "frame_limit": 0 }
}
```

`change` is one of these values:

- `none`: the window has the values from the start of the game, or the last change asked for the values of now.
- `waiting`: the change waits, and `seconds_left` gives the time.
- `kept`: the new values are the kept values.
- `reverted`: the old values came back. `reason` is `player` after a revert, `timeout`, `refused` if the system refused the mode, or `window_lost` if the window closed.

`change` is about the last change of the window. So a call with only `vsync` or `frame_limit` gives the state from before it.

`current` has `window_size`, `fullscreen_mode` and `monitor` only after a change, the player or the settings file gave them a value.

- **No wait**: `{ "window_mode": "borderless", "keep": true }` gives `kept` at once. If a different change waits, its values go away, because nobody confirmed them. `keep: true` or `confirm_seconds` with no `window_mode`, `mode`, `size` or `monitor` is an error and changes nothing. To keep a change that waits, call `render_confirm_display`.
- **Two values that cannot go together** give an error and change nothing. These are `keep: true` with `confirm_seconds`, and `mode` with `size`.
- **A late confirm** changes nothing. The answer then has `reverted` with the reason `timeout`.
- **A game with no window**, such as `phi run --mcp`, has a test display with two monitors and three modes. The steps of `playtest_step_frames` advance its wait. In a game with a window, the wait uses the real time.
- **A game with a window** can change each value, but no monitor on Wayland. `supports` tells this. `modes` is empty where the system has no exclusive fullscreen.

From the CLI, `--keep` skips the wait. `display-mode`, `window-size` and `monitor` are for a target that supports them:

```sh
phi rpc display
phi rpc window-mode borderless
phi rpc confirm-display
phi rpc window-mode windowed --keep
phi rpc display-mode 1920x1080@60 --keep
phi rpc window-size 1280x720 --keep
```

## Capture a render texture

Call `render_textures` with no arguments. The response gives the active `level` and a `textures` list in name order. Each item has its `name`, `width` and `height` in pixels. A scaled texture above the limit of the GPU gives the smaller size that the renderer uses. Its `cameras` list gives each camera's entity `id`, `name` (entity path), `order` and `kind` (`2d` or `3d`). An empty list means that no camera targets the texture.
The list follows camera draw order and includes each camera's `active` flag and `state`.
The state is `drawing`, `inactive`, `missing_transform`, `invalid_axes`, `bad_projection`, `bad_clip_plane` or `unsupported` (Basic). The `drawn` value is true on Full and Standard if a camera draws into the texture. Basic lists the cameras but gives false for `drawn`.

For example, the Neon Survivors project has a `minimap` texture. Call `render_capture_viewport` with these arguments:

```json
{ "render_texture": "minimap" }
```

The result includes `render_texture`, its pixel dimensions and the absolute `saved_path`. The capture draws the current frame and reads the named texture. It applies the scene exposure and tone map, not bloom, grading, vignette or interface elements. An unknown name gives the known names. On Basic the tool gives the error "Basic does not draw render textures". These errors do not save a file.

From the CLI, start Neon Survivors with `phi run examples/neon_survivors --rpc`. In another terminal:

```sh
phi rpc --project examples/neon_survivors render-textures
phi rpc --project examples/neon_survivors capture minimap.png --render-texture minimap
```

Use `--render-texture=<name>` if the name starts with two hyphens.

A scaled texture uses the current positive window size for the list and capture. If the window has no positive size, it uses the project window size. Headless MCP uses the project window size, with a minimum of 16 pixels on each axis. The main viewport capture keeps that minimum size. Without `render_texture`, capture gives the main viewport as before.

## Inspect a model file

Use `phi asset inspect assets/models/character.glb` to read a model without a running game. Give `--json` for the full `ModelReport`. The tool `assets_inspect_file` takes `{"path":"assets/models/character.glb"}` and gives the same JSON as the CLI for the same path. It reads local model buffers but does not load images or make changes to the file.

The report gives the glTF version, generator and default scene. It gives the skins, joints and skeleton root scales in local and world space. It gives the node names and parent indices, mesh primitives, vertex counts, skin labels, weight counts and clips. Each clip gives its length in seconds, key time count, fps, interpolation modes and horizontal root motion. The key time count excludes repeats. The fps is the inverse of the median time between these keys. Root motion is the distance in the file world XZ plane from the first to the last clip time. With skins, the report measures each root joint. For a clip-only file with no skin or mesh, it measures each top animated bone with translation keys. The JSON root motion entry uses `"clip-only"` in `skin` for these bones. The report also checks the scale of each bone and its ancestors. A rigid animated mesh with no skin has no skeleton root motion report.

Warnings show a local or inherited skeleton root scale other than 1, multiple skins, and corrected weights. They also show unnamed or duplicate clip names, root motion greater than 0.05 m, dense STEP samples and duplicate joint names. Dense STEP samples have three or more regularly spaced keys at about 24 fps or more. The gaps are within 10% of the median. They are different from sparse held poses. Phi gives these warnings but plays the original clip. A mesh or animation format that Phi does not support gives the same labelled error as the loader.

## Error Codes of the TCP Port

These codes come from the port of `phi run --rpc`. The stdio MCP server gives the same codes for a line that is not JSON or that has a key two times, and it keeps the connection open after an error.

| Code | Meaning |
| :--- | :--- |
| `-32700` | A line is not JSON. The server closes the connection. |
| `-32600` | A line is JSON, but it is not a JSON-RPC 2.0 request, or an object outside `params` has a key two times. The message gives the JSON path, such as `method: the object has the key "method" two times`. The server closes the connection. |
| `-32001` | The first line is not `session.authenticate` with the token of the session, or it has a key two times. The server closes the connection. A first line that is too long or too slow gets no reply. |
| `-32002` | Too many clients wait for their first line. The server closes the connection. |
| `-32602` | An argument does not satisfy the method schema, an object in `params` has a key two times, an animation parameter is outside its valid range, a layer, bone or layer clip is wrong, an audio bus, volume or time is wrong, or a save cannot have the name. The message of a repeated key gives its JSON path, such as `params.name: the object has the key "name" two times`. The request does not change the scene, and the connection stays open. |
| `-32000` | A method failed. The message gives the reason. |

## Transport

* **`stdio` mode (`--mcp`)**: Newline-delimited JSON-RPC 2.0 on stdin/stdout (logs go strictly to `stderr` so stdout stays clean MCP protocol traffic). Works directly with any MCP-compatible host (Antigravity, Claude Desktop, Cursor, etc.).
* **Live game (`phi rpc --project <dir> mcp-bridge`)**: Attaches to a game that was started with `phi run <dir> --rpc`. The bridge connects only while a game holds the lock on `<dir>/.phi/rpc.lock`. It reads the address and token from `<dir>/.phi/rpc.json` and authenticates. A normal game window does not open a port. See [ADR 0003](adr/0003-opt-in-authenticated-rpc.md).
