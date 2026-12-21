import type { NameOf } from '../game/NameOf';

/** The path of a font file of `[ui] fonts` in phi.toml, such as `fonts/Bangers-Regular.ttf`. */
export type FontPath = NameOf<'fonts'>;

/**
 * A font file of `[ui] fonts`, or null for the engine font. The tuple form keeps the type valid
 * when a game has no fonts and `FontPath` is never.
 */
export type TextFont = [FontPath, null][number];
