import type { ModelPath } from '../assets/ModelPath';
import type { BoneName } from './BoneName';

/** The layers of a model. Each layer moves its bones and all the bones below them. */
export interface LayerOptions<M extends ModelPath, L extends string> {
  layers: Record<L, { bones: readonly BoneName<M>[] }>;
}
