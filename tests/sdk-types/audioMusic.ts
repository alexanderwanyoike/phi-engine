import type { SoundPath } from 'phi-engine/assets';
import { Audio, type PlayingSound } from 'phi-engine/audio';
import { Game } from 'phi-engine/game';

let current: { path: SoundPath; sound: PlayingSound } | null = null;

/** The music module of the API review. */
export function playMusic(path: SoundPath, seconds = 2): void {
  if (current?.path === path && current.sound.playing) return;
  current?.sound.stop({ fadeSeconds: seconds });
  current = { path, sound: Audio.play(path, { bus: 'music', loop: true, fadeInSeconds: seconds }) };
}

/** Fades the music track. The volume of the music bus stays the choice of the player. */
export function fadeMusic(volume: number, seconds = 0.4): void {
  current?.sound.fadeTo(volume, { seconds });
}

/** The pause menu lowers the music track, and not the bus. */
export function openPauseMenu(): void {
  Game.pause();
  fadeMusic(0.3);
}

export function closePauseMenu(): void {
  fadeMusic(1);
  Game.resume();
}

// @ts-expect-error playing is read-only.
Audio.play('assets/sounds/step.wav').playing = false;
