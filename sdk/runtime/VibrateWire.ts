/** A pulse in the form that Rust gets: one level for each motor. */
export interface VibrateWire {
  low: number;
  high: number;
  seconds: number;
}
