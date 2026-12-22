import { Audio, type AudioBus, type AudioBusName } from 'phi-engine/audio';

export const music: AudioBusName = 'music';
// @ts-expect-error 'musik' is not an audio bus of phi-names.d.ts.
export const misspelt: AudioBusName = 'musik';

export const musicBus: AudioBus = Audio.bus('music');
musicBus.volume = 0.5;
export const busName: AudioBusName = musicBus.name;
Audio.play('assets/sounds/step.wav', { bus: 'effects', volume: 0.6 });

// @ts-expect-error 'musik' is not an audio bus of phi-names.d.ts.
Audio.bus('musik');
// @ts-expect-error 'sfx' is not an audio bus of phi-names.d.ts.
Audio.play('assets/sounds/step.wav', { bus: 'sfx' });
