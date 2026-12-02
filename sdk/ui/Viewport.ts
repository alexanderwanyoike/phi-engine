/** The window of the game. A UI unit is one pixel on a 1920 by 1080 window. */
export interface Viewport {
  /** The width in UI units. */
  readonly width: number;
  /** The height in UI units. */
  readonly height: number;
  /** Physical pixels for each UI unit. */
  readonly scale: number;
  /** The text size that the player selects, from 1 to 2. */
  readonly textScale: number;
}
