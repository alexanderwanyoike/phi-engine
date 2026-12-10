import type { ModelPath } from '../assets/ModelPath';

export interface PlayOptions<F extends ModelPath = ModelPath> {
  from?: F;
  crossfade?: number;
  speed?: number;
  loop?: boolean;
  time?: number;
}
