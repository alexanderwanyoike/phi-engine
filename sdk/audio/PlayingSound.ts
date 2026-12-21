import type { AudioBusName } from './AudioBusName';
import type { FadeOptions } from './FadeOptions';
import type { StopOptions } from './StopOptions';

/**
 * A bus, or null for a sound with no bus. The tuple form keeps the type valid when a game has no
 * buses and `AudioBusName` is never.
 */
type SoundBus = [AudioBusName, null][number];

export interface PlayingSound {
  /** A linear volume. 1 is the level of the file. */
  volume: number;
  /** True while the sound waits for its file, plays, or fades out after stop(). */
  readonly playing: boolean;
  /** The bus of the sound, or null when it plays on the master volume only. */
  readonly bus: SoundBus;
  /** Fades the volume from its current value with an equal power curve. */
  fadeTo(volume: number, options: FadeOptions): void;
  /** Stop this playback. Does nothing if it already ended. */
  stop(options?: StopOptions): void;
}
