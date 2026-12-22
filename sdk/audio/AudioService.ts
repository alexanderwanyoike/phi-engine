import type { SoundPath } from '../assets/SoundPath';
import type { AudioBus } from './AudioBus';
import type { AudioBusName } from './AudioBusName';
import type { PlayingSound } from './PlayingSound';
import type { SoundOptions } from './SoundOptions';

export interface AudioService {
  /** Starts a sound when its file is ready. The game does not wait. */
  play(sound: SoundPath, options?: SoundOptions): PlayingSound;
  /** A bus of `[audio.buses]`. Each call with the same name gives the same object. */
  bus(name: AudioBusName): AudioBus;
  /** The master volume of all output. The default is 1. */
  volume: number;
}
