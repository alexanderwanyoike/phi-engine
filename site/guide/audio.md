---
title: Add music and sound effects
---

# Add music and sound effects

A game plays sound files with `Audio.play()`. Buses put the sounds into groups, such as the music and the effects, so that the player can set the volume of each group. This page uses the music, the effects and the settings of Lampwarden and Neon Survivors.

The code on this page is the code of the games in `examples/lampwarden` and `examples/neon_survivors`. CI runs Lampwarden, its music, its pause menu and its sliders on the desktop and in Chrome, and Neon Survivors on the desktop, so CI checks this code on each change.

## Add the sound files

Put WAV and Ogg files in `assets/`. Use WAV for short effects, because Phi keeps them in memory and they start at once. Use Ogg for music. Phi streams an Ogg file that is longer than 10 seconds while it plays, on the desktop and in the browser, and keeps a shorter Ogg file in memory, as it keeps a WAV file. So a long track uses little memory, and it starts at once. A damaged short Ogg file is a load error. A damaged long Ogg file stops at the damage while it plays, and Phi logs a warning.

Lampwarden has its effects in `assets/sounds/` and its music in `assets/music/cool-adventure.ogg`. Run `phi types` after you add a file, so that TypeScript knows its path. A wrong path is then a TypeScript error.

## Name the buses

Name the buses in the `[audio.buses]` table of `phi.toml`:

```toml
[audio.buses]
music = {}
effects = {}
```

- A bus can have a start `volume`, such as `music = { volume = 0.8 }`. The default is 1, the level of the file.
- `phi types` writes the bus names to `phi-names.d.ts`. `AudioBusName` is one of these names, so a misspelt bus is a TypeScript error.
- Phi reads `phi.toml` at start. Restart the game after you add a bus.

A sound with no bus goes only through the master volume, `Audio.volume`. The output volume of a sound is its volume, times the volume of its bus, times the master volume.

## Play the music

One module keeps the music track:

<<< ../../examples/lampwarden/scripts/music.ts

- The title calls `playMusic(THEME)` in `onStart()` of `TitleMenu`, and the courtyard calls it in `onStart()` of `Night`.
- A sound plays on when the scene changes. Thus the same track plays on from the title to the courtyard, and back to the title. A return to the title starts no second loop.
- A new track fades in over 2 seconds, and the old track fades out over the same time.
- `fadeMusic()` fades only the track. It does not change the volume of the music bus. See [Lower the music in the pause menu](#lower-the-music-in-the-pause-menu).

In the browser, the first key press or mouse press on the game starts the sound output. A loop waits for that press and then starts at its current volume. A fade also runs while the loop waits.

## Play the effects

Each effect of Lampwarden plays on the `effects` bus. For example, `Lamp` plays this sound when the warden lights a lamp:

```ts
Audio.play('assets/sounds/pickup.wav', { bus: 'effects' });
```

`Audio.play()` also takes `volume`, `loop` and `fadeInSeconds`. In the browser, Phi drops an effect that comes before the first press.

## Give the player a slider for each bus

The settings menu makes a slider for each bus with one function, such as `busSlider('Music', 'music')`:

<<< ../../examples/lampwarden/scripts/busSlider.ts

- `Audio.bus(name)` gives the bus. Each call with the same name gives the same object.
- The slider goes from 0 to 100 in steps of 10. The callback sets `bus.volume` from 0 to 1.
- The slider starts at the volume of the bus. A bus volume above 1 shows as 100, and it changes only when the player moves the slider.
- The title and the pause menu have their own settings menu. Each one sets `slider.value` to `sliderValue()` when it opens, so it shows the volume that the bus has now.

To keep the volumes for the next start, call `Settings.save()`. See [Keep the settings of the player](./settings).

The volume of a bus belongs to the player. A game sets it only from the settings of the player, and never for its own effects.

## Lower the music in the pause menu

The pause menu fades the music track to 0.3 over 0.4 seconds when it opens. It fades the track back to 1 when it closes:

<<< ../../examples/lampwarden/scripts/PauseMenu.ts

- `show()` and `hide()` call `fadeMusic()` of `music.ts`. They do not change the music bus. Thus a player who set the music to 0.2 hears it at 0.2 again after the menu.
- Fades run while the game is paused, because they use the frame time.
- Title changes the scene, so the pause menu gets no more updates. `onDestroy()` fades the music back to 1 in that case.

For more about this menu, see [Add a pause menu](./pause-menu).

## Do the same in a 2D game

Buses, volumes and fades are the same in 2D and 3D games. Neon Survivors in `examples/neon_survivors` is a 2D game. Its effects play on `effects`, and its music loop plays on `music`. Its pause menu has a slider for each bus and a slider for the vibration, and fades the music track as the menu of Lampwarden does:

<<< ../../examples/neon_survivors/scripts/PauseMenu.ts

- `show()` reads the volume of each bus and the vibration strength each time that the menu opens, because a tool or a script can change them while the menu is closed.
- The Vibration slider sets `Settings.vibration`. It shows only when `Input.vibration` is not `unsupported`.
- `hide()` saves the settings one time when the menu closes, so the next start of the game uses the volumes and the strength. A browser has [its own rules](settings.md#know-the-rules-of-a-browser).
- The music loop plays in `Soundtrack.ts`, on the same entity, and `fadeTo()` of that component fades the track.

## Mistakes that Phi refuses

TypeScript finds these mistakes before the game runs:

```ts
Audio.play('assets/sounds/hit.wav', { bus: 'sfx' });
// Type '"sfx"' is not assignable to type '"effects" | "music" | undefined'.
Audio.bus('music').fadeTo(0.3, 0.4);
// Argument of type 'number' is not assignable to parameter of type 'FadeOptions'.
sound.playing = false;
// Cannot assign to 'playing' because it is a read-only property.
```

These mistakes give an error at the call while the game runs:

```ts
Audio.bus('music').volume = -0.5;
// RangeError: AudioBus.volume needs a volume of 0 or more, such as 0.5. It got -0.5.
Audio.bus('music').fadeTo(0.3, { seconds: -1 });
// RangeError: AudioBus.fadeTo needs a time of 0 seconds or more, such as 0.5. It got -1.
```

A JavaScript game has no type check, so a wrong bus name gives an error at the call. The message names the buses of `phi.toml`:

```js
Audio.bus('musik');
// Error: Audio.bus needs a bus of [audio.buses] in phi.toml, such as music. It got musik. The buses are effects, music.
```

## Read and change the audio with the agent tools

An agent, a CLI command and a script change the audio with the same commands and the same checks. Start the game with `--rpc` (or `--mcp` for an MCP client):

```bash
cd examples/lampwarden
phi run . --rpc
```

Then, in another terminal in the same folder:

```bash
phi rpc audio-state
phi rpc audio-bus music --volume 0.5
phi rpc audio-sound-volume 1 0.3 --seconds 0.4
```

The music of Lampwarden has the ID 1, because it is the first sound of the game. `audio-state` gives the ID of each sound.

| MCP tool                 | CLI                                                                                | What it does                                                  |
| ------------------------ | ---------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| `audio_state`            | `phi rpc audio-state`                                                              | Gives the output, the master volume, each bus and each sound. |
| `audio_play`             | `phi rpc audio-play <path> [--bus <name>] [--volume <v>] [--loop] [--fade-in <s>]` | Plays a sound file, and gives its ID.                         |
| `audio_stop`             | `phi rpc audio-stop <id> [--fade <s>]`                                             | Stops a sound.                                                |
| `audio_set_sound_volume` | `phi rpc audio-sound-volume <id> <v> [--seconds <s>]`                              | Sets or fades the volume of a sound.                          |
| `audio_set_volume`       | `phi rpc audio-volume <v>`                                                         | Sets the master volume.                                       |
| `audio_set_bus`          | `phi rpc audio-bus <name> [--volume <v>] [--mute or --unmute] [--seconds <s>]`     | Sets or fades the volume of a bus, or mutes it.               |
| `audio_stop_bus`         | `phi rpc audio-stop-bus <name> [--fade <s>]`                                       | Stops all sounds of a bus, also the sounds of the scripts.    |

Each sound in `audio_state` has its `volume` and its `output_volume`, the volume after the bus, the mute and the master volume. In the pause menu of Lampwarden, with the music bus at 0.2, the music track has a `volume` of 0.3 and an `output_volume` of 0.06. [MCP_SPEC.md](https://github.com/alexanderwanyoike/phi-engine/blob/main/docs/MCP_SPEC.md) gives all the fields.

## Do it in your project

1. Put your sound files in `assets/`, and name your buses in `[audio.buses]` of `phi.toml`.
2. Run `phi types`.
3. Copy `music.ts`. Call `playMusic()` in `onStart()` of a component in each scene that has music.
4. Give each effect its bus in `Audio.play()`.
5. Add a slider for each bus to your settings menu.
6. Run the game. Change the sliders, and open the pause menu, to hear the change.
