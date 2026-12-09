import { Audio, type PlayingSound } from 'phi-engine/audio';
import type { SoundPath } from 'phi-engine/assets';

const sound: SoundPath = 'assets/sounds/step.wav';
export const playing: PlayingSound = Audio.play(sound, { volume: 0.5, loop: true });
playing.stop();

// @ts-expect-error An image path is not a sound path.
Audio.play('assets/images/hero.png');
// @ts-expect-error The old names are not asset paths.
Audio.play('jump');
type HasPlaybackState = 'isPlaying' extends keyof PlayingSound ? true : false;
type HasAttach = 'attach' extends keyof typeof Audio ? true : false;
export const hasPlaybackState: HasPlaybackState = false;
export const hasAttach: HasAttach = false;
