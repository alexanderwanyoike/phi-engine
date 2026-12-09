import type { SoundName } from './SoundName';

export interface AudioService {
  play(sound: SoundName): void;
}
