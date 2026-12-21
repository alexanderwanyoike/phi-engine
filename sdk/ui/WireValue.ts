import type { RenderTextureWire } from '../render/TextureLink';

/** The outline of a text as Rust gets it. */
export interface OutlineWire {
  readonly width: number;
  readonly color: readonly number[];
}

/**
 * A property value as Rust gets it. A colour is `[r, g, b, a]`, an offset is `[x, y]` and the
 * options of a choice are a list of strings. A render texture link has a project name, and an
 * outline has a width and a colour.
 */
export type WireValue =
  | number
  | string
  | boolean
  | null
  | readonly number[]
  | readonly string[]
  | RenderTextureWire
  | OutlineWire;
