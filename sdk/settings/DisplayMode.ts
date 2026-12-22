/** A video mode of a monitor. */
export interface DisplayMode {
  /** The width in physical pixels. */
  readonly width: number;
  /** The height in physical pixels. */
  readonly height: number;
  /** The refresh rate in hertz. */
  readonly refreshRate: number;
}
