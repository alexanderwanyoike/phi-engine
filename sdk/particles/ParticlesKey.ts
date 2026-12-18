import type { particlesKey } from '../runtime/internal';

export interface ParticlesKey<E extends string> {
  readonly [particlesKey]: true;
  readonly effect: E;
}
