import { Audio, type PlayingSound } from 'phi-engine/audio';
import type { SoundPath } from 'phi-engine/assets';

const sound: SoundPath = 'assets/sounds/step.wav';
export const playing: PlayingSound = Audio.play(sound, { volume: 0.5, loop: true });
playing.stop();

// @ts-expect-error An image path is not a sound path.
Audio.play('assets/images/hero.png');
// @ts-expect-error The old names are not asset paths.
Audio.play('jump');
// @ts-expect-error PlayingSound does not expose device-dependent playback state.
playing.isPlaying;
// @ts-expect-error The audio service does not expose its engine attachment to game code.
Audio.attach(null);
