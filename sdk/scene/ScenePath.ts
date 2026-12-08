import type { NameOf } from '../game/NameOf';

/**
 * The path of a `.scn` file in the folder of the entry scene, such as `'scenes/title.scn'`.
 * phi-names.d.ts gives the paths. Without that file, no path is valid. Run `phi types` to write it.
 */
export type ScenePath = NameOf<'scenes'>;
