/** A monitor of the player. */
export interface DisplayMonitor {
  /**
   * The id for `Display.apply()` and the settings file. It is not a name for the player, so show
   * the position in the list and the size, such as `Monitor 1 (2560 x 1440)`.
   */
  readonly id: string;
  /** The width in physical pixels. */
  readonly width: number;
  /** The height in physical pixels. */
  readonly height: number;
  readonly primary: boolean;
}
