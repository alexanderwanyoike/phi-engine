import type { SoundPath } from 'phi-engine/assets';
import { Audio, type PlayingSound } from 'phi-engine/audio';

let current: { path: SoundPath; sound: PlayingSound } | null = null;

/** The music module of the API review. */
export function playMusic(path: SoundPath, seconds = 2): void {
  if (current?.path === path && current.sound.playing) return;
  current?.sound.stop({ fadeSeconds: seconds });
  current = { path, sound: Audio.play(path, { bus: 'music', loop: true, fadeInSeconds: seconds }) };
}

// @ts-expect-error playing is read-only.
Audio.play('assets/sounds/step.wav').playing = false;
