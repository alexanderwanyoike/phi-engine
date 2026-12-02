/** A property value as Rust gets it. A colour is `[r, g, b, a]` and an offset is `[x, y]`. */
export type WireValue = number | string | boolean | null | readonly number[];
