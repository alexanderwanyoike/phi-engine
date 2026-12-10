import type { ModelPath } from '../assets/ModelPath';

export type PlayOptions<F extends ModelPath = never> = {
  crossfade?: number;
  speed?: number;
  loop?: boolean;
  time?: number;
} & ([F] extends [never] ? { from?: never } : { from: F });
