/**
 * A property value as Rust gets it. A colour is `[r, g, b, a]`, an offset is `[x, y]` and the
 * options of a choice are a list of strings.
 */
export type WireValue = number | string | boolean | null | readonly number[] | readonly string[];
