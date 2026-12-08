import type { SoundPath } from '../assets/SoundPath';
import type { PlayingSound } from './PlayingSound';
import type { SoundOptions } from './SoundOptions';

export interface AudioService {
  /** Starts a sound when its file is ready. The game does not wait. */
  play(sound: SoundPath, options?: SoundOptions): PlayingSound;
}
