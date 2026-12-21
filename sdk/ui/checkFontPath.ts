import type { FontPath, TextFont } from './FontPath';

/** Gives the font path, or null for the engine font. Rust checks that phi.toml lists the path. */
export function checkFontPath(property: string, path: unknown): TextFont {
  if (path === null) return null;
  if (typeof path !== 'string' || !/\.(ttf|otf)$/i.test(path)) {
    throw new RangeError(
      `${property} needs a .ttf or .otf path from [ui] fonts, such as fonts/Bangers-Regular.ttf. It got ${JSON.stringify(path)}.`,
    );
  }
  return path as FontPath;
}
