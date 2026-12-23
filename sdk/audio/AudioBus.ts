import type { AudioBusName } from './AudioBusName';
import type { FadeOptions } from './FadeOptions';
import type { StopOptions } from './StopOptions';

/** A bus of `[audio.buses]` in phi.toml. Its volume scales each sound that plays on it. */
export interface AudioBus {
  readonly name: AudioBusName;
  /**
   * A linear volume. 1 is the level of the files. The start value comes from the saved settings of
   * the player, or else from phi.toml. The volume belongs to the player: set it for the settings of
   * the player, and change the volume of a sound for an effect of the game.
   */
  volume: number;
  /** A mute keeps the volume, so an unmute goes back to the same level. */
  muted: boolean;
  /**
   * Fades the volume from its current value with an equal power curve. Use it for the settings of
   * the player, not for an effect of the game such as a quiet pause menu.
   */
  fadeTo(volume: number, options: FadeOptions): void;
  /** Stops each sound on this bus, also the sounds of agents. */
  stopAll(options?: StopOptions): void;
}
