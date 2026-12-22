import type { AudioBusName } from './AudioBusName';

export interface SoundOptions {
  /** A finite volume of 0 or more that fits in a 32-bit float. The default is 1. */
  volume?: number;
  /** Repeat until stopped. The default is false. */
  loop?: boolean;
  /** With no bus, the sound goes to the master volume only. */
  bus?: AudioBusName;
  /** The time of the fade in from silence. The default is 0. */
  fadeInSeconds?: number;
}
