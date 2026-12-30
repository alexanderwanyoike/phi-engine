/** A change of a piece of cloth, as the scripts send it to Rust. */
export interface ClothChange {
  enabled?: boolean;
  set?: Record<string, number | readonly string[]>;
  reset?: boolean;
}

/** The rig side of a piece of cloth. */
export interface ClothLink {
  /** The state at the start of this script phase. */
  enabled(): boolean;
  send(change: ClothChange): void;
  /** The layers of phi.toml now, as a reload can change them. */
  layers(): readonly string[];
}
