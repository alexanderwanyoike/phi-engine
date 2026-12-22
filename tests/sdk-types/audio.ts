import { Audio, type AudioBusName, type PlayingSound } from 'phi-engine/audio';
import type { SoundPath } from 'phi-engine/assets';

const sound: SoundPath = 'assets/sounds/step.wav';
export const playing: PlayingSound = Audio.play(sound, { volume: 0.5, loop: true });
playing.volume = 0.8;
playing.fadeTo(0.2, { seconds: 1 });
export const bus: AudioBusName | null = playing.bus;
export const volume: number = playing.volume;
playing.stop();

// @ts-expect-error The bus of a playing sound is read-only.
playing.bus = 'music';

// @ts-expect-error An image path is not a sound path.
Audio.play('assets/images/hero.png');
// @ts-expect-error The old names are not asset paths.
Audio.play('jump');
type HasPlaybackState = 'isPlaying' extends keyof PlayingSound ? true : false;
type HasAttach = 'attach' extends keyof typeof Audio ? true : false;
export const hasPlaybackState: HasPlaybackState = false;
export const hasAttach: HasAttach = false;
