import type { AudioBusName } from './AudioBusName';
import type { FadeOptions } from './FadeOptions';
import type { StopOptions } from './StopOptions';

/** A bus of `[audio.buses]` in phi.toml. Its volume scales each sound that plays on it. */
export interface AudioBus {
  readonly name: AudioBusName;
  /** A linear volume. 1 is the level of the files. The start value comes from phi.toml. */
  volume: number;
  /** A mute keeps the volume, so an unmute goes back to the same level. */
  muted: boolean;
  /** Fades the volume from its current value with an equal power curve. */
  fadeTo(volume: number, options: FadeOptions): void;
  /** Stops each sound on this bus, also the sounds of agents. */
  stopAll(options?: StopOptions): void;
}
