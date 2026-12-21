import type { AudioBusName } from 'phi-engine/audio';

export const music: AudioBusName = 'music';
// @ts-expect-error 'musik' is not an audio bus of phi-names.d.ts.
export const misspelt: AudioBusName = 'musik';
