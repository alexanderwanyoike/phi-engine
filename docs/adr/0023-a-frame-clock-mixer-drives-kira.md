# ADR 0023: A frame-clock mixer drives kira

- **Status**: Accepted
- **Date**: 2026-12-21

## Context

The Audio buses and volume feature gives games named buses, a master volume, sound volumes, mute and fades. Today rodio plays each sound with one volume, and it has no buses and no fades. The owner chose kira for this feature (PRD decision 1). kira has a mixer with tracks and sub-tracks, and a volume change with a tween. Bevy users get kira through bevy_kira_audio. Godot has buses in its audio server and fades with a `Tween` on `volume_db`.

Scripts, agents and headless tests must read the same volumes and fade values that the player hears. With no audio device, the values must still change. kira tweens run on the audio clock, and kira gives no value back to the game.

## Decision

Audio uses kira 0.12 with `default-features = false` and only the `cpal` feature. hound and lewton decode WAV and Ogg Vorbis, so the symphonia decoder of kira is not necessary.

A pure Rust `AudioMixer` in `phi_audio` holds the master volume, the buses of `phi.toml` and the sounds, and is the one source of truth. Fades use one equal power curve and advance by `Time.delta`, so they also run while the game is paused. Each frame, `AudioOutput` sends only the changed volumes to kira, each with a tween of one frame. With no device, the mixer runs alone. All changes go through `AudioCommand`, for scripts and for the agent tools.

The master volume is on a master track under the kira main track, and each bus has a track under the master track. kira makes each track, also the main track, at the volume of its builder with no ramp. A later `set_volume` moves the volume across a render block. The main track is made when the manager opens (`try_open` on the desktop, `resume` on the first press in the browser), and the output has no mixer volume at that time. So the master volume would come later with `set_volume`, and a loop that waited for the first press would start too loud for a moment. The master and bus tracks are made from the mixer when the output starts, so they start at their current volumes. The kira main track stays at 0 dB.

The first step replaces rodio with kira and keeps the behaviour of today. The loader decodes WAV and Ogg into kira `StaticSoundData`. `AudioOutput` plays each sound on a kira manager, and a loop uses a loop region over the whole file. Each track has room for 1024 sounds at the same time, because kira gives 128 by default and rodio had no limit. Later cards add the mixer, the buses, desktop Ogg streaming and the commands.

## Consequences

`audio.state`, the script getters and the headless tests give the same values as the sound. A volume change reaches the device one frame later. kira always depends on `triple_buffer`, which has the MPL-2.0 license. The owner accepted it. Phi uses it with no change. An Ogg longer than 10 s streams from its file bytes, and a shorter one plays from decoded frames, on the desktop and in the browser. On the desktop, kira decodes each stream on its own thread. A kira stream needs a thread, so it cannot play in the browser. There, a long Ogg plays as a pulled Ogg. This is a kira `Sound` that decodes the next Vorbis packet in its own `process` call. cpal runs the kira mixer on the main thread, in the `ended` listener of each WebAudio buffer of 2048 frames, so the decode is in that listener. The pulled Ogg copies the resampling loop and the stop fade of the kira stream, and a loop rewinds the decoder after the last frame. In Chromium, the 108 s test loop starts in 11 ms, and the wasm memory grows by 7.4 MB. This is the file bytes and one copy of them. A full decode at load took 603 ms and 80.4 MB. The longest audio callback was 1.3 ms with one long track, 0.9 ms at a loop seam, and 1.4 ms with two long tracks. A buffer plays for about 43 ms. The mixer and the game share the main thread, so a game frame that is longer than about two buffers delays the next buffer, and the sound has a gap. This is also true of a static sound in the browser. The audio `ended` events continue in a background tab, but CI cannot check this, because headless Chromium keeps each page visible.

Rejected options:

- Fades as kira tweens. The state with no device has no value, kira has no equal power curve, and the audio clock and the frame clock disagree.
- The kira mock backend for headless. It must process samples in each frame and gives no output to a test.
- kira with its default features. symphonia is a second decoder for formats that Phi does not load.
- Audio changes as scene commands. `phi_scene` does not depend on `phi_audio`, and audio is not scene data.
- A browser decoder in the frame loop of the game, which fills a ring of frames for the mixer. The frame loop stops in a background tab, so the music would stop there. The decoder of the pulled Ogg runs in the audio callbacks, which continue.
- An AudioWorklet. The cpal worklet host needs a wasm build with shared memory, so each game page needs cross-origin isolation headers, and the engine needs a second build with atomics.
- A media element or `decodeAudioData` in the page. The music would not go through the kira mixer, so the buses, the fades and the stop would need a second mixer in WebAudio.

## Sources

- [kira 0.12](https://github.com/tesselode/kira) and [bevy_kira_audio](https://github.com/NiklasEi/bevy_kira_audio)
- [Godot audio buses](https://docs.godotengine.org/en/stable/tutorials/audio/audio_buses.html)
- Audio buses and volume HLDD, in the Phi Project in Notion
