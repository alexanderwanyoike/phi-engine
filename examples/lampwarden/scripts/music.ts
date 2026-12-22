import type { SoundPath } from 'phi-engine/assets';
import { Audio, type PlayingSound } from 'phi-engine/audio';

/** The music of the title and the courtyard. */
export const THEME: SoundPath = 'assets/music/cool-adventure.ogg';

let current: { path: SoundPath; sound: PlayingSound } | null = null;

/** Plays one music loop. The same track plays on, and a new track crossfades in. */
export function playMusic(path: SoundPath, seconds = 2): void {
  if (current?.path === path && current.sound.playing) return;
  current?.sound.stop({ fadeSeconds: seconds });
  current = { path, sound: Audio.play(path, { bus: 'music', loop: true, fadeInSeconds: seconds }) };
}

/**
 * Fades the music track. The volume of the music bus belongs to the player, so the game fades
 * the track.
 */
export function fadeMusic(volume: number, seconds: number): void {
  current?.sound.fadeTo(volume, { seconds });
}
