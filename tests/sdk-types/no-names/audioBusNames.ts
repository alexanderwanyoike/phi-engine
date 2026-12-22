import type { AudioBusName } from 'phi-engine/audio';

// @ts-expect-error Without phi-names.d.ts, no audio bus name is valid.
export const music: AudioBusName = 'music';
