import type { NameOf } from '../game/NameOf';

/**
 * The name of an action of `phi.toml`, or of an engine action such as `pause` or `ui_back`.
 * phi-names.d.ts gives the names. Without that file, no name is valid. Run `phi types` to write it.
 */
export type ActionName = NameOf<'actions'>;
