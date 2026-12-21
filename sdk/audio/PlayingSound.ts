import type { StopOptions } from './StopOptions';

export interface PlayingSound {
  /** True while the sound waits for its file, plays, or fades out after stop(). */
  readonly playing: boolean;
  /** Stop this playback. Does nothing if it already ended. */
  stop(options?: StopOptions): void;
}
