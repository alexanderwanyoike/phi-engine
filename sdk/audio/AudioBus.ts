import type { AudioBusName } from './AudioBusName';

/** A bus of `[audio.buses]` in phi.toml. Its volume scales each sound that plays on it. */
export interface AudioBus {
  readonly name: AudioBusName;
  /** A linear volume. 1 is the level of the files. The start value comes from phi.toml. */
  volume: number;
}
