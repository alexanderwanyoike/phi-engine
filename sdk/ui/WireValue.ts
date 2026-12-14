import type { RenderTextureWire } from '../render/TextureLink';

/**
 * A property value as Rust gets it. A colour is `[r, g, b, a]`, an offset is `[x, y]` and the
 * options of a choice are a list of strings. A render texture link has a project name.
 */
export type WireValue =
  number | string | boolean | null | readonly number[] | readonly string[] | RenderTextureWire;
