import type { NameOf } from '../game/NameOf';

/** The name of a bus of `[audio.buses]` in phi.toml, such as `music`. */
export type AudioBusName = NameOf<'audioBuses'>;
