import type { NameOf } from '../game/NameOf';

/**
 * The name of an axis of `phi.toml`. phi-names.d.ts gives the names. Without that file, no name
 * is valid. Run `phi types` to write it.
 */
export type AxisName = NameOf<'axes'>;
